use std::fmt::Write;
use std::sync::PoisonError;

use ext_php_rs::binary_slice::BinarySlice;
use ext_php_rs::prelude::*;
use ext_php_rs::types::ZendHashTable;
use ext_php_rs::zend::ce::value_error;
use oxmark::oxmaid::RenderOptions;
use oxmark::{Highlight, HtmlOptions, Mermaid};
use sha2::{Digest, Sha256};

mod catalog;
mod highlighter;
mod required_languages;

fn argument_error(message: impl Into<String>) -> PhpException {
    PhpException::new(message.into(), 0, value_error())
}

/// Renders UTF-8 Comark Markdown with inline Mermaid SVG and optional highlighting.
#[php_function]
#[php(defaults(auto_detect = false))]
pub fn oxmark_to_html(
    markdown: BinarySlice<'_, u8>,
    catalog: Option<&ZendHashTable>,
    load_grammar: Option<ZendCallable<'_>>,
    auto_detect: bool,
) -> PhpResult<String> {
    let markdown = std::str::from_utf8(markdown.into())
        .map_err(|_| argument_error("Markdown must be valid UTF-8"))?;
    let mut document = oxmark::parse(markdown);
    let cache = match (catalog, load_grammar) {
        (Some(input), Some(loader)) => {
            let (catalog, rules) = catalog::Catalog::from_php(input, auto_detect)?;
            let detector = catalog::Detector::for_rules(rules)?;
            Some(highlighter::for_document(
                &mut document,
                &catalog,
                &loader,
                detector.as_deref(),
            )?)
        }
        (None, None) if !auto_detect => None,
        _ => {
            return Err(argument_error(
                "Pass both catalog and load_grammar to enable highlighting",
            ))
        }
    };
    let highlighter = cache
        .as_ref()
        .map(|cache| cache.read().unwrap_or_else(PoisonError::into_inner));

    let svg = RenderOptions {
        id_prefix: id_prefix(markdown),
        ..RenderOptions::default()
    };
    let html = HtmlOptions {
        highlight: highlighter
            .as_deref()
            .map(|highlighter| Highlight::new(highlighter).themes("github-light", "github-dark")),
        mermaid: Mermaid::Svg(&svg),
        ..HtmlOptions::default()
    };
    let mut output = String::with_capacity(markdown.len() + markdown.len() / 4);
    oxmark::render_html_to(&document, &html, &mut output);
    Ok(output)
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
    use super::id_prefix;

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
}
