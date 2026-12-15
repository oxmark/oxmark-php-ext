use std::collections::BTreeMap;

use ext_php_rs::prelude::PhpResult;
use ext_php_rs::types::{ArrayKey, ZendHashTable, Zval};
use regex::RegexSet;

use crate::argument_error;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Catalog {
    entries: BTreeMap<String, Grammar>,
    aliases: BTreeMap<String, String>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Grammar {
    pub(crate) digest: [u8; 32],
    pub(crate) aliases: Vec<String>,
    pub(crate) dependencies: Vec<String>,
}

pub(crate) type DetectionRules = BTreeMap<String, String>;

/// A PHP catalog as written: the fields that [`Catalog::from_php`] reads, so
/// that the next call recognizes the same array without parsing it again.
pub(crate) struct Written {
    auto_detect: bool,
    entries: Vec<WrittenEntry>,
}

struct WrittenEntry {
    name: String,
    sha256: String,
    /// `None` when the field is absent (or not read, without auto-detection).
    detect: Option<String>,
    aliases: Option<Vec<String>>,
    dependencies: Option<Vec<String>>,
}

impl Written {
    /// Whether `input` holds what this catalog held when it was parsed. It
    /// reads the PHP array in place and allocates nothing. Entry order does
    /// not matter, as in [`Catalog`]; list order does, as in the input.
    pub(crate) fn matches(&self, input: &ZendHashTable, auto_detect: bool) -> bool {
        // Same count and every (distinct) name found: same set of keys.
        self.auto_detect == auto_detect
            && input.len() == self.entries.len()
            && self.entries.iter().all(|entry| {
                input
                    .get(entry.name.as_str())
                    .and_then(Zval::array)
                    .is_some_and(|fields| entry.matches(fields, auto_detect))
            })
    }
}

impl WrittenEntry {
    fn matches(&self, fields: &ZendHashTable, auto_detect: bool) -> bool {
        fields.get("sha256").and_then(Zval::str) == Some(self.sha256.as_str())
            && (!auto_detect
                || fields.get("detect").map(Zval::str) == self.detect.as_deref().map(Some))
            && list_matches(fields.get("aliases"), self.aliases.as_deref())
            && list_matches(fields.get("dependencies"), self.dependencies.as_deref())
    }
}

fn list_matches(value: Option<&Zval>, written: Option<&[String]>) -> bool {
    match (value, written) {
        (None, None) => true,
        // Same count and keys 0 to n - 1 all found: a list. Index lookups
        // are much cheaper than the hash table iterator.
        (Some(value), Some(written)) => value.array().is_some_and(|list| {
            list.len() == written.len()
                && written.iter().enumerate().all(|(index, name)| {
                    list.get(index as i64).and_then(Zval::str) == Some(name.as_str())
                })
        }),
        _ => false,
    }
}

pub(crate) struct Detector {
    languages: Vec<String>,
    patterns: RegexSet,
}

impl Detector {
    pub(crate) fn new(rules: &DetectionRules) -> PhpResult<Self> {
        Ok(Self {
            patterns: RegexSet::new(rules.values())
                .map_err(|error| argument_error(format!("Invalid detection regex: {error}")))?,
            languages: rules.keys().cloned().collect(),
        })
    }

    pub(crate) fn detect(&self, code: &str) -> Option<&str> {
        let matches = self.patterns.matches(code);
        let mut matches = matches.iter();
        let language = &self.languages[matches.next()?];
        matches.next().is_none().then_some(language.as_str())
    }
}

impl Catalog {
    pub(crate) fn from_php(
        input: &ZendHashTable,
        auto_detect: bool,
    ) -> PhpResult<(Self, DetectionRules, Written)> {
        let mut entries = BTreeMap::new();
        let mut rules = DetectionRules::new();
        let mut written = Written {
            auto_detect,
            entries: Vec::with_capacity(input.len()),
        };
        for (key, value) in input.iter() {
            if key.is_long() {
                return Err(argument_error(
                    "Grammar catalog keys must be language names",
                ));
            }
            let name = String::try_from(key)
                .map_err(|_| argument_error("Grammar names must be valid UTF-8"))?;
            if !valid_name(&name) || is_plain_text(&name) {
                return Err(argument_error(format!("Invalid grammar name {name:?}")));
            }
            let fields = value.array().ok_or_else(|| {
                argument_error(format!("Catalog entry {name:?} must be an array"))
            })?;
            let (sha256, hash) = fields
                .get("sha256")
                .and_then(|value| value.str())
                .and_then(|hex| Some((hex, parse_digest(hex)?)))
                .ok_or_else(|| argument_error(format!("Invalid sha256 for grammar {name:?}")))?;
            let mut detect = None;
            if auto_detect {
                if let Some(value) = fields.get("detect") {
                    if name.starts_with("mermaid") || info_language(&name) != name {
                        return Err(argument_error(format!(
                            "Grammar {name:?} cannot be inferred as a fence language"
                        )));
                    }
                    let pattern = value
                        .str()
                        .filter(|pattern| !pattern.is_empty())
                        .ok_or_else(|| {
                            argument_error(format!(
                                "Grammar {name:?} detect must be a nonempty regex string"
                            ))
                        })?;
                    rules.insert(name.clone(), pattern.to_owned());
                    detect = Some(pattern.to_owned());
                }
            }
            let written_aliases = string_list(fields, &name, "aliases")?;
            let written_dependencies = string_list(fields, &name, "dependencies")?;
            let mut aliases = written_aliases.clone().unwrap_or_default();
            aliases.sort_unstable();
            aliases.dedup();
            aliases.retain(|alias| alias != &name);
            entries.insert(
                name.clone(),
                Grammar {
                    digest: hash,
                    aliases,
                    dependencies: written_dependencies.clone().unwrap_or_default(),
                },
            );
            written.entries.push(WrittenEntry {
                name,
                sha256: sha256.to_owned(),
                detect,
                aliases: written_aliases,
                dependencies: written_dependencies,
            });
        }

        let mut aliases = BTreeMap::new();
        for (name, entry) in &entries {
            for alias in &entry.aliases {
                if is_plain_text(alias) {
                    return Err(argument_error(format!(
                        "Reserved plain-text alias {alias:?}"
                    )));
                }
                if entries.contains_key(alias.as_str())
                    || aliases.insert(alias.clone(), name.clone()).is_some()
                {
                    return Err(argument_error(format!("Ambiguous grammar alias {alias:?}")));
                }
            }
        }

        Ok((Self { entries, aliases }, rules, written))
    }

    pub(crate) fn resolve(&self, name: &str) -> Option<&str> {
        self.entries
            .get_key_value(name)
            .map(|(name, _)| name.as_str())
            .or_else(|| self.aliases.get(name).map(String::as_str))
    }

    pub(crate) fn grammar(&self, name: &str) -> &Grammar {
        &self.entries[name]
    }
}

fn is_plain_text(name: &str) -> bool {
    matches!(name, "plaintext" | "txt" | "text" | "plain")
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && !name.chars().any(|ch| ch.is_whitespace() || ch.is_control())
}

/// A list of names, as written, or `None` when the field is absent.
fn string_list(input: &ZendHashTable, name: &str, field: &str) -> PhpResult<Option<Vec<String>>> {
    let Some(value) = input.get(field) else {
        return Ok(None);
    };
    let invalid = || argument_error(format!("Grammar {name:?} {field} must be a list of names"));
    let list = value.array().ok_or_else(invalid)?;
    list.iter()
        .enumerate()
        .map(|(index, (key, value))| {
            if key != ArrayKey::Long(index as i64) {
                return Err(invalid());
            }
            value
                .str()
                .filter(|name| valid_name(name))
                .map(str::to_owned)
                .ok_or_else(invalid)
        })
        .collect::<PhpResult<_>>()
        .map(Some)
}

fn parse_digest(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let mut digest = [0; 32];
    for (i, byte) in digest.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(digest)
}

/// The language of a code block's info string, as oxmark reads it: the
/// first word, which ends at a space or at the start of a filename,
/// highlights or attributes.
pub(crate) fn info_language(info: &str) -> &str {
    let info = info.trim_start();
    let end = info
        .find(|c: char| c.is_whitespace() || "[{}\"'<>`".contains(c))
        .unwrap_or(info.len());
    &info[..end]
}
