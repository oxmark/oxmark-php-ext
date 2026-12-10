//! The `$options` array of `oxmark_render()`.

use ext_php_rs::prelude::PhpResult;
use ext_php_rs::types::{ZendHashTable, Zval};
use oxmark::oxlight::Transformer;
use oxmark::{HtmlStyle, Options, RawHtml};

use crate::argument_error;

/// How Mermaid fences are rendered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MermaidMode {
    Svg,
    Component,
    Off,
}

/// Everything `oxmark_render()` reads from `$options`, with its defaults.
pub(crate) struct RenderSettings<'a> {
    pub(crate) parse: Options,
    pub(crate) style: HtmlStyle,
    pub(crate) raw_html: RawHtml,
    pub(crate) sanitize: bool,
    pub(crate) dangerous_urls: bool,
    pub(crate) tagfilter: bool,
    pub(crate) unwrap: bool,
    pub(crate) mermaid: MermaidMode,
    pub(crate) id_prefix: Option<String>,
    pub(crate) catalog: Option<&'a ZendHashTable>,
    pub(crate) load_grammar: Option<&'a Zval>,
    pub(crate) auto_detect: bool,
    /// Highlight with the embedded grammars when no catalog is given.
    pub(crate) bundled_grammars: bool,
    /// Shiki line transformers applied to highlighted code blocks.
    pub(crate) transformers: Vec<Transformer>,
}

const SYNTAX_KEYS: [&str; 12] = [
    "tables",
    "strikethrough",
    "tasklists",
    "autolinks",
    "heading_ids",
    "nested_heading_ids",
    "footnotes",
    "components",
    "attributes",
    "frontmatter",
    "alerts",
    "html",
];

fn flag<'o>(parse: &'o mut Options, key: &str) -> Option<&'o mut bool> {
    Some(match key {
        "tables" => &mut parse.tables,
        "strikethrough" => &mut parse.strikethrough,
        "tasklists" => &mut parse.tasklists,
        "autolinks" => &mut parse.autolinks,
        "heading_ids" => &mut parse.heading_ids,
        "nested_heading_ids" => &mut parse.nested_heading_ids,
        "footnotes" => &mut parse.footnotes,
        "components" => &mut parse.components,
        "attributes" => &mut parse.attributes,
        "frontmatter" => &mut parse.frontmatter,
        "alerts" => &mut parse.alerts,
        "html" => &mut parse.html,
        _ => return None,
    })
}

fn boolean(key: &str, value: &Zval) -> PhpResult<bool> {
    value
        .bool()
        .ok_or_else(|| argument_error(format!("Option {key:?} must be a bool")))
}

fn string<'z>(key: &str, value: &'z Zval) -> PhpResult<&'z str> {
    value
        .str()
        .ok_or_else(|| argument_error(format!("Option {key:?} must be a string")))
}

/// The `transformers` option: a list of `@shikijs/transformers` names.
fn transformers(value: &Zval) -> PhpResult<Vec<Transformer>> {
    let names = || {
        Transformer::ALL
            .iter()
            .map(|t| format!("{:?}", t.name()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let list = value
        .array()
        .filter(|list| list.has_sequential_keys())
        .ok_or_else(|| {
            argument_error(format!(
                "Option \"transformers\" must be a list of names: {}",
                names()
            ))
        })?;
    let mut out = Vec::with_capacity(list.len());
    for item in list.values() {
        let name = item
            .str()
            .ok_or_else(|| argument_error("Option \"transformers\" must be a list of strings"))?;
        let transformer = name.parse::<Transformer>().map_err(|_| {
            argument_error(format!("Unknown transformer {name:?}: use {}", names()))
        })?;
        if !out.contains(&transformer) {
            out.push(transformer);
        }
    }
    Ok(out)
}

impl<'a> RenderSettings<'a> {
    /// The defaults of `oxmark_to_html()`: Comark syntax, safe HTML, Mermaid
    /// as inline SVG, no highlighting.
    pub(crate) fn new() -> Self {
        RenderSettings {
            parse: Options::default(),
            style: HtmlStyle::Comark,
            raw_html: RawHtml::Escape,
            sanitize: true,
            dangerous_urls: false,
            tagfilter: true,
            unwrap: true,
            mermaid: MermaidMode::Svg,
            id_prefix: None,
            catalog: None,
            load_grammar: None,
            auto_detect: false,
            bundled_grammars: false,
            transformers: Vec::new(),
        }
    }

    /// Reads `$options`: the defaults of `oxmark_to_html()`, plus highlighting
    /// with the embedded grammars. Unknown keys and wrong types are a
    /// `ValueError`, so that a typo does not silently fall back to a default.
    pub(crate) fn from_php(options: Option<&'a ZendHashTable>) -> PhpResult<Self> {
        let mut s = Self::new();
        s.bundled_grammars = true;
        let Some(options) = options else {
            return Ok(s);
        };
        // The preset first: the other syntax keys refine it.
        if let Some(preset) = options.get("preset") {
            s.parse = match string("preset", preset)? {
                "comark" => Options::default(),
                "gfm" => Options::gfm(),
                "commonmark" => Options::commonmark(),
                other => {
                    return Err(argument_error(format!(
                        "Unknown preset {other:?}: use \"comark\", \"gfm\" or \"commonmark\""
                    )))
                }
            };
        }
        for (key, value) in options.iter() {
            let key = String::try_from(key)
                .map_err(|_| argument_error("Option names must be strings"))?;
            let key = key.as_str();
            if let Some(slot) = flag(&mut s.parse, key) {
                *slot = boolean(key, value)?;
                continue;
            }
            match key {
                "preset" => {}
                "style" => {
                    s.style = match string(key, value)? {
                        "comark" => HtmlStyle::Comark,
                        "commonmark" => HtmlStyle::CommonMark,
                        other => {
                            return Err(argument_error(format!(
                                "Unknown style {other:?}: use \"comark\" or \"commonmark\""
                            )))
                        }
                    }
                }
                "raw_html" => {
                    s.raw_html = match string(key, value)? {
                        "escape" => RawHtml::Escape,
                        "omit" => RawHtml::Omit,
                        "allow" => RawHtml::Allow,
                        other => {
                            return Err(argument_error(format!(
                                "Unknown raw_html {other:?}: use \"escape\", \"omit\" or \"allow\""
                            )))
                        }
                    }
                }
                "sanitize" => s.sanitize = boolean(key, value)?,
                "dangerous_urls" => s.dangerous_urls = boolean(key, value)?,
                "tagfilter" => s.tagfilter = boolean(key, value)?,
                "unwrap" => s.unwrap = boolean(key, value)?,
                "mermaid" => {
                    s.mermaid = match string(key, value)? {
                        "svg" => MermaidMode::Svg,
                        "component" => MermaidMode::Component,
                        "off" => MermaidMode::Off,
                        other => {
                            return Err(argument_error(format!(
                                "Unknown mermaid {other:?}: use \"svg\", \"component\" or \"off\""
                            )))
                        }
                    }
                }
                "id_prefix" => {
                    let prefix = string(key, value)?;
                    let valid = !prefix.is_empty()
                        && prefix.len() <= 64
                        && prefix.starts_with(|c: char| c.is_ascii_alphabetic())
                        && prefix
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
                    if !valid {
                        return Err(argument_error(
                            "id_prefix must be 1 to 64 ASCII letters, digits, - or _, starting with a letter",
                        ));
                    }
                    s.id_prefix = Some(prefix.to_owned());
                }
                "catalog" => {
                    s.catalog = Some(
                        value
                            .array()
                            .ok_or_else(|| argument_error("Option \"catalog\" must be an array"))?,
                    )
                }
                "load_grammar" => {
                    if !value.is_callable() {
                        return Err(argument_error("Option \"load_grammar\" must be callable"));
                    }
                    s.load_grammar = Some(value);
                }
                "auto_detect" => s.auto_detect = boolean(key, value)?,
                "highlight" => s.bundled_grammars = boolean(key, value)?,
                "transformers" => s.transformers = transformers(value)?,
                other => {
                    return Err(argument_error(format!(
                        "Unknown option {other:?}; the options are preset, {}, style, raw_html, \
                         sanitize, dangerous_urls, tagfilter, unwrap, mermaid, id_prefix, \
                         highlight, transformers, catalog, load_grammar and auto_detect",
                        SYNTAX_KEYS.join(", ")
                    )))
                }
            }
        }
        Ok(s)
    }
}
