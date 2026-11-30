use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::PoisonError;

use ext_php_rs::binary_slice::BinarySlice;
use ext_php_rs::prelude::*;
use ext_php_rs::types::ZendHashTable;
use ext_php_rs::zend::ce::value_error;
use oxmark::oxmaid::RenderOptions;
use oxmark::{Highlight, HtmlOptions, Mermaid};

mod catalog;
mod highlighter;
mod required_languages;

static DOCUMENT_ID: AtomicU64 = AtomicU64::new(0);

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

    let document_id = DOCUMENT_ID.fetch_add(1, Ordering::Relaxed);
    let svg = RenderOptions {
        id_prefix: format!("oxmark-{}-{document_id}", std::process::id()),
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

#[php_module]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    module
        .name("oxmark")
        .function(wrap_function!(oxmark_to_html))
}
