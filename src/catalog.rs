use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use ext_php_rs::prelude::PhpResult;
use ext_php_rs::types::{ArrayKey, ZendHashTable};
use regex::RegexSet;

use crate::argument_error;
use crate::required_languages::is_info_separator;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Catalog {
    entries: BTreeMap<String, Grammar>,
    aliases: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Grammar {
    pub(crate) digest: [u8; 32],
    pub(crate) aliases: Vec<String>,
    pub(crate) dependencies: Vec<String>,
}

type DetectionRules = BTreeMap<String, String>;

static DETECTORS: LazyLock<Mutex<HashMap<DetectionRules, Arc<Detector>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) struct Detector {
    languages: Vec<String>,
    patterns: RegexSet,
}

impl Detector {
    pub(crate) fn for_rules(rules: DetectionRules) -> PhpResult<Option<Arc<Self>>> {
        if rules.is_empty() {
            return Ok(None);
        }
        let mut detectors = DETECTORS.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(detector) = detectors.get(&rules) {
            return Ok(Some(Arc::clone(detector)));
        }

        let detector = Arc::new(Self {
            patterns: RegexSet::new(rules.values())
                .map_err(|error| argument_error(format!("Invalid detection regex: {error}")))?,
            languages: rules.keys().cloned().collect(),
        });
        detectors.insert(rules, Arc::clone(&detector));
        Ok(Some(detector))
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
    ) -> PhpResult<(Self, DetectionRules)> {
        let mut entries = BTreeMap::new();
        let mut rules = DetectionRules::new();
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
            let hash = fields
                .get("sha256")
                .and_then(|value| value.str())
                .and_then(parse_digest)
                .ok_or_else(|| argument_error(format!("Invalid sha256 for grammar {name:?}")))?;
            if auto_detect {
                if let Some(value) = fields.get("detect") {
                    if name.starts_with("mermaid") || name.contains(is_info_separator) {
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
                }
            }
            let mut aliases = string_list(fields, &name, "aliases")?;
            aliases.sort_unstable();
            aliases.dedup();
            aliases.retain(|alias| alias != &name);
            entries.insert(
                name.clone(),
                Grammar {
                    digest: hash,
                    aliases,
                    dependencies: string_list(fields, &name, "dependencies")?,
                },
            );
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

        Ok((Self { entries, aliases }, rules))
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

fn string_list(input: &ZendHashTable, name: &str, field: &str) -> PhpResult<Vec<String>> {
    let Some(value) = input.get(field) else {
        return Ok(Vec::new());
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
        .collect()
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
