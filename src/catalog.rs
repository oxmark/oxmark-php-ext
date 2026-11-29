use std::collections::BTreeMap;

use ext_php_rs::prelude::PhpResult;
use ext_php_rs::types::{ArrayKey, ZendHashTable};

use crate::argument_error;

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

impl Catalog {
    pub(crate) fn from_php(input: &ZendHashTable) -> PhpResult<Self> {
        let mut entries = BTreeMap::new();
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

        Ok(Self { entries, aliases })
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
