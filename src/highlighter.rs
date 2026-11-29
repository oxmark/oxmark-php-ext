use std::sync::{LazyLock, PoisonError, RwLock, RwLockReadGuard};

use oxmark::ast::Document;
use oxmark::oxlight::{Error, Highlighter, Language, Result};

use crate::required_languages;

struct Grammar {
    name: &'static str,
    aliases: &'static [&'static str],
    json: &'static str,
}

macro_rules! grammar {
    ($name:literal $(, $alias:literal)*) => {
        Grammar {
            name: $name,
            aliases: &[$($alias),*],
            json: include_str!(concat!("../../oxlight/tests/fixtures/langs/", $name, ".json")),
        }
    };
}

static GRAMMARS: &[Grammar] = &[
    grammar!("css"),
    grammar!("html"),
    grammar!("java"),
    grammar!("javascript", "js", "cjs", "mjs"),
    grammar!("json"),
    grammar!("php"),
    grammar!("rust", "rs"),
    grammar!("sql"),
    grammar!("typescript", "ts", "cts", "mts"),
    grammar!("xml"),
];

static HIGHLIGHTER: LazyLock<Result<RwLock<Highlighter>>> = LazyLock::new(|| {
    let mut highlighter = Highlighter::new();
    highlighter.load_theme_json(include_str!(
        "../../oxlight/tests/fixtures/themes/github-light.json"
    ))?;
    highlighter.load_theme_json(include_str!(
        "../../oxlight/tests/fixtures/themes/github-dark.json"
    ))?;
    Ok(RwLock::new(highlighter))
});

fn grammar_for(name: &str) -> Option<&'static Grammar> {
    GRAMMARS
        .iter()
        .find(|grammar| grammar.name == name || grammar.aliases.contains(&name))
}

fn collect_grammar(
    highlighter: &Highlighter,
    grammar: &Grammar,
    pending: &mut Vec<Language>,
) -> Result<()> {
    if highlighter.language(grammar.name).is_some()
        || pending.iter().any(|language| language.name == grammar.name)
    {
        return Ok(());
    }

    let language = Language::from_json(grammar.json)?;
    let dependencies = language
        .embedded_langs
        .iter()
        .map(|name| grammar_for(name).ok_or_else(|| Error::UnknownLanguage(name.clone())))
        .collect::<Result<Vec<_>>>()?;
    // Mark this language before following dependencies so cycles terminate.
    pending.push(language);
    for dependency in dependencies {
        collect_grammar(highlighter, dependency, pending)?;
    }
    Ok(())
}

pub(crate) fn for_document(
    document: &Document<'_>,
) -> std::result::Result<RwLockReadGuard<'static, Highlighter>, String> {
    let cache = HIGHLIGHTER.as_ref().map_err(ToString::to_string)?;
    let mut required: Vec<&Grammar> = Vec::new();
    required_languages::collect(document, |name| {
        if let Some(grammar) = grammar_for(name) {
            if !required.iter().any(|g| g.name == grammar.name) {
                required.push(grammar);
            }
        }
    });

    let highlighter = cache.read().unwrap_or_else(PoisonError::into_inner);
    if required
        .iter()
        .all(|grammar| highlighter.language(grammar.name).is_some())
    {
        return Ok(highlighter);
    }
    drop(highlighter);

    {
        let mut highlighter = cache.write().unwrap_or_else(PoisonError::into_inner);
        let mut pending = Vec::new();
        for grammar in required {
            collect_grammar(&highlighter, grammar, &mut pending)
                .map_err(|error| error.to_string())?;
        }
        for language in pending {
            highlighter.load_language(language);
        }
    }
    Ok(cache.read().unwrap_or_else(PoisonError::into_inner))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caches_only_requested_grammars_and_their_dependencies() {
        let load = |markdown| for_document(&oxmark::parse(markdown)).unwrap();

        let plain = load("Plain Markdown, `code`, and a fence:\n\n```unbundled\nexample\n```");
        assert!(plain.loaded_languages().is_empty());
        drop(plain);

        let html = load("```html[site.html]{1}\n<script>let x = 1</script>\n```");
        assert_eq!(html.loaded_languages(), ["css", "html", "javascript"]);
        let html_grammar = std::ptr::from_ref(html.language("html").unwrap());
        drop(html);

        let php = load("```php\n<?php echo 1;\n```");
        assert_eq!(
            php.loaded_languages(),
            [
                "css",
                "html",
                "java",
                "javascript",
                "json",
                "php",
                "sql",
                "xml"
            ]
        );
        assert!(std::ptr::eq(php.language("html").unwrap(), html_grammar));
        drop(php);

        let inline = load("An inline `const x = 1`{lang=ts}.");
        assert_eq!(
            inline.loaded_languages(),
            [
                "css",
                "html",
                "java",
                "javascript",
                "json",
                "php",
                "sql",
                "typescript",
                "xml"
            ]
        );
        let typescript = std::ptr::from_ref(inline.language("ts").unwrap());
        drop(inline);

        let again = load("```mts\nconst x = 1;\n```");
        assert!(std::ptr::eq(again.language("mts").unwrap(), typescript));
        assert!(again.language("rust").is_none());
    }

    #[test]
    fn bundled_grammar_lookup_matches_fixture_metadata() {
        for grammar in GRAMMARS {
            let language = Language::from_json(grammar.json).unwrap();
            assert_eq!(grammar.name, language.name);
            assert_eq!(grammar.aliases, language.aliases);
            assert!(
                language.inject_to.is_empty(),
                "injection: {}",
                language.name
            );
            for name in language.embedded_langs {
                assert!(grammar_for(&name).is_some(), "missing dependency {name}");
            }
        }
    }
}
