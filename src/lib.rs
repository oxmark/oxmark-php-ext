use std::sync::atomic::{AtomicU64, Ordering};

use ext_php_rs::binary_slice::BinarySlice;
use ext_php_rs::prelude::*;
use ext_php_rs::zend::ce::value_error;
use oxmark::oxmaid::RenderOptions;
use oxmark::{Highlight, HtmlOptions, Mermaid};

mod highlighter;
mod required_languages;

static DOCUMENT_ID: AtomicU64 = AtomicU64::new(0);

/// Renders UTF-8 Comark Markdown with syntax highlighting and inline Mermaid SVG.
#[php_function]
pub fn oxmark_to_html(markdown: BinarySlice<'_, u8>) -> PhpResult<String> {
    let markdown = std::str::from_utf8(markdown.into())
        .map_err(|_| PhpException::new("Markdown must be valid UTF-8".into(), 0, value_error()))?;
    let document = oxmark::parse(markdown);
    let highlighter = highlighter::for_document(&document).map_err(|error| {
        PhpException::from_message(format!("Oxmark highlighting setup failed: {error}"))
    })?;

    let document_id = DOCUMENT_ID.fetch_add(1, Ordering::Relaxed);
    let svg = RenderOptions {
        id_prefix: format!("oxmark-{}-{document_id}", std::process::id()),
        ..RenderOptions::default()
    };
    let html = HtmlOptions {
        highlight: Some(Highlight::new(&highlighter).themes("github-light", "github-dark")),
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
