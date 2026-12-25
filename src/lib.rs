use std::fmt::Write;
use std::sync::PoisonError;

use ext_php_rs::binary_slice::BinarySlice;
use ext_php_rs::boxed::ZBox;
use ext_php_rs::prelude::*;
use ext_php_rs::types::{ZendHashTable, Zval};
use ext_php_rs::zend::ce::value_error;
use oxmark::oxlight::{Highlighter, Transformer};
use oxmark::oxmaid::RenderOptions;
use oxmark::{Highlight, HtmlOptions, Mermaid};
use sha2::{Digest, Sha256};

mod catalog;
mod highlighter;
mod options;

use options::{MermaidMode, RenderSettings};

fn argument_error(message: impl Into<String>) -> PhpException {
    PhpException::new(message.into(), 0, value_error())
}

/// Renders UTF-8 Comark Markdown with inline Mermaid SVG and optional highlighting.
#[php_function]
#[php(defaults(auto_detect = false))]
pub fn oxmark_to_html(
    markdown: BinarySlice<'_, u8>,
    catalog: Option<&ZendHashTable>,
    load_grammar: Option<&Zval>,
    auto_detect: bool,
) -> PhpResult<String> {
    let markdown = utf8(markdown)?;
    let mut settings = RenderSettings::new();
    settings.catalog = catalog;
    // A PHP `null` arrives as a null zval, not as `None`.
    settings.load_grammar = load_grammar.filter(|loader| !loader.is_null());
    settings.auto_detect = auto_detect;
    Ok(render(markdown, &settings)?.html)
}

/// Renders UTF-8 Markdown with options, and returns the HTML with the data a
/// page needs around it: `['html' => string, 'frontmatter' => ?string (JSON),
/// 'headings' => list<array{level: int, id: ?string, text: string}>,
/// 'css' => ?string]`. `css` holds the rules of the `style-to-class`
/// classes when that transformer is on.
#[php_function]
pub fn oxmark_render(
    markdown: BinarySlice<'_, u8>,
    options: Option<&ZendHashTable>,
) -> PhpResult<ZBox<ZendHashTable>> {
    let markdown = utf8(markdown)?;
    let settings = RenderSettings::from_php(options)?;
    let rendered = render(markdown, &settings)?;
    let error = |e: ext_php_rs::error::Error| PhpException::from_message(e.to_string());
    let mut out = ZendHashTable::new();
    out.insert("html", rendered.html).map_err(error)?;
    out.insert("frontmatter", rendered.frontmatter)
        .map_err(error)?;
    let mut headings = ZendHashTable::new();
    for (level, id, text) in rendered.headings {
        let mut heading = ZendHashTable::new();
        heading.insert("level", i64::from(level)).map_err(error)?;
        heading.insert("id", id).map_err(error)?;
        heading.insert("text", text).map_err(error)?;
        headings.push(heading).map_err(error)?;
    }
    out.insert("headings", headings).map_err(error)?;
    out.insert("css", rendered.css).map_err(error)?;
    Ok(out)
}

fn utf8(markdown: BinarySlice<'_, u8>) -> PhpResult<&str> {
    std::str::from_utf8(markdown.into()).map_err(|_| argument_error("Markdown must be valid UTF-8"))
}

struct Rendered {
    html: String,
    frontmatter: Option<String>,
    headings: Vec<(u8, Option<String>, String)>,
    /// The CSS of the `style-to-class` classes, when that transformer is on.
    css: Option<String>,
}

fn render(markdown: &str, settings: &RenderSettings<'_>) -> PhpResult<Rendered> {
    let mut document = oxmark::parse_with(markdown, &settings.parse);
    let svg_mermaid = settings.mermaid == MermaidMode::Svg;
    let svg = RenderOptions {
        id_prefix: match &settings.id_prefix {
            Some(prefix) => prefix.clone(),
            None if svg_mermaid && may_have_mermaid(markdown) => id_prefix(markdown),
            // No diagram can be rendered, so the prefix is never used.
            None => String::new(),
        },
        ..RenderOptions::default()
    };
    let mut html = HtmlOptions {
        style: settings.style,
        raw_html: settings.raw_html,
        sanitize: settings.sanitize,
        dangerous_urls: settings.dangerous_urls,
        tagfilter: settings.tagfilter,
        unwrap: settings.unwrap,
        highlight: None,
        mermaid: match settings.mermaid {
            MermaidMode::Svg => Mermaid::Svg(&svg),
            MermaidMode::Component => Mermaid::COMPONENT,
            MermaidMode::Off => Mermaid::Off,
        },
    };
    let cache = match (settings.catalog, settings.load_grammar) {
        (Some(input), Some(loader)) => {
            let loader = ZendCallable::new(loader)
                .map_err(|_| argument_error("load_grammar must be callable"))?;
            let prepared = highlighter::prepare(input, settings.auto_detect)?;
            Some(highlighter::for_document(
                &mut document,
                &prepared,
                &loader,
                &html,
            )?)
        }
        (None, None) if !settings.auto_detect => settings
            .bundled_grammars
            .then(highlighter::bundled)
            .transpose()?,
        _ => {
            return Err(argument_error(
                "Pass both catalog and load_grammar to enable highlighting",
            ))
        }
    };
    let highlighter = cache
        .as_ref()
        .map(|cache| cache.read().unwrap_or_else(PoisonError::into_inner));
    html.highlight = highlighter.as_deref().map(|highlighter| {
        Highlight::new(highlighter)
            .themes("github-light", "github-dark")
            .transformers(&settings.transformers)
    });
    let mut output = String::with_capacity(markdown.len() + markdown.len() / 4);
    oxmark::render_html_to(&document, &html, &mut output);
    let css = settings
        .transformers
        .contains(&Transformer::StyleToClass)
        .then(|| {
            highlighter
                .as_deref()
                .map(Highlighter::style_to_class_css)
                .unwrap_or_default()
        });
    drop(highlighter);
    // Only highlighted code, which carries this class, loads grammars.
    if let Some(cache) = cache.filter(|_| output.contains("shiki")) {
        highlighter::release(cache);
    }
    Ok(Rendered {
        css,
        html: output,
        frontmatter: document.frontmatter_json(),
        headings: document
            .headings()
            .into_iter()
            .map(|h| (h.level, h.id.map(str::to_owned), h.text))
            .collect(),
    })
}

/// Whether the Markdown may hold a Mermaid code block, whose info string
/// starts with `mermaid` once character references are decoded. Hashing the
/// whole document costs several percent of a render, so it is skipped when
/// no diagram is possible.
fn may_have_mermaid(markdown: &str) -> bool {
    markdown.contains("mermaid") || markdown.contains("&#")
}

/// The prefix of the Mermaid SVG ids: derived from the Markdown, so the same
/// document always renders to the same HTML (HTTP caching, snapshot tests),
/// while different documents on one page get different ids.
fn id_prefix(markdown: &str) -> String {
    let digest = Sha256::digest(markdown.as_bytes());
    let mut prefix = String::from("oxmark-");
    for byte in &digest[..6] {
        let _ = write!(prefix, "{byte:02x}");
    }
    prefix
}

#[cfg(test)]
mod tests {
    use super::{id_prefix, may_have_mermaid};

    #[test]
    fn mermaid_blocks_are_never_missed() {
        assert!(may_have_mermaid("```mermaid\ngraph TD\n```"));
        assert!(may_have_mermaid("```&#109;ermaid\ngraph TD\n```"));
        assert!(!may_have_mermaid("# Title\n\n```rust\nfn main() {}\n```"));
    }

    #[test]
    fn id_prefix_depends_only_on_the_markdown() {
        assert_eq!(id_prefix("a"), id_prefix("a"));
        assert_ne!(id_prefix("a"), id_prefix("b"));
        assert_eq!(id_prefix("a"), "oxmark-ca978112ca1b");
    }
}

#[php_module]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    module
        .name("oxmark")
        .function(wrap_function!(oxmark_to_html))
        .function(wrap_function!(oxmark_render))
}
