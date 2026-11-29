use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

use ext_php_rs::binary_slice::BinarySlice;
use ext_php_rs::prelude::*;
use ext_php_rs::zend::ce::value_error;
use oxmark::oxlight::{self, Highlighter};
use oxmark::oxmaid::RenderOptions;
use oxmark::{Highlight, HtmlOptions, Mermaid, Options};

static HIGHLIGHTER: OnceLock<oxlight::Result<Highlighter>> = OnceLock::new();
static DOCUMENT_ID: AtomicU64 = AtomicU64::new(0);

fn load_highlighter() -> oxlight::Result<Highlighter> {
    let mut highlighter = Highlighter::new();
    for grammar in [
        include_str!("../../oxlight/tests/fixtures/langs/css.json"),
        include_str!("../../oxlight/tests/fixtures/langs/html.json"),
        include_str!("../../oxlight/tests/fixtures/langs/javascript.json"),
        include_str!("../../oxlight/tests/fixtures/langs/json.json"),
        include_str!("../../oxlight/tests/fixtures/langs/php.json"),
        include_str!("../../oxlight/tests/fixtures/langs/rust.json"),
        include_str!("../../oxlight/tests/fixtures/langs/sql.json"),
        include_str!("../../oxlight/tests/fixtures/langs/typescript.json"),
        include_str!("../../oxlight/tests/fixtures/langs/xml.json"),
    ] {
        highlighter.load_language_json(grammar)?;
    }
    highlighter.load_theme_json(include_str!(
        "../../oxlight/tests/fixtures/themes/github-light.json"
    ))?;
    highlighter.load_theme_json(include_str!(
        "../../oxlight/tests/fixtures/themes/github-dark.json"
    ))?;
    Ok(highlighter)
}

/// Renders UTF-8 Comark Markdown with syntax highlighting and inline Mermaid SVG.
#[php_function]
pub fn oxmark_to_html(markdown: BinarySlice<'_, u8>) -> PhpResult<String> {
    let markdown = std::str::from_utf8(markdown.into())
        .map_err(|_| PhpException::new("Markdown must be valid UTF-8".into(), 0, value_error()))?;
    let highlighter = HIGHLIGHTER
        .get_or_init(load_highlighter)
        .as_ref()
        .map_err(|error| {
            PhpException::from_message(format!("Oxmark highlighting setup failed: {error}"))
        })?;

    let document_id = DOCUMENT_ID.fetch_add(1, Ordering::Relaxed);
    let svg = RenderOptions {
        id_prefix: format!("oxmark-{}-{document_id}", std::process::id()),
        ..RenderOptions::default()
    };
    let html = HtmlOptions {
        highlight: Some(Highlight::new(highlighter).themes("github-light", "github-dark")),
        mermaid: Mermaid::Svg(&svg),
        ..HtmlOptions::default()
    };
    Ok(oxmark::to_html_with(markdown, &Options::default(), &html))
}

#[php_module]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    module
        .name("oxmark")
        .function(wrap_function!(oxmark_to_html))
}
