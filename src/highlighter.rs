use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, PoisonError, RwLock};

use ext_php_rs::prelude::{PhpException, PhpResult, ZendCallable};
use oxmark::ast::Document;
use oxmark::oxlight::{Highlighter, Language};
use sha2::{Digest, Sha256};

use crate::catalog::{Catalog, Detector};
use crate::{argument_error, required_languages};

type SharedHighlighter = Arc<RwLock<Highlighter>>;

static CATALOGS: LazyLock<Mutex<HashMap<Catalog, SharedHighlighter>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn highlighter_for(catalog: &Catalog) -> PhpResult<SharedHighlighter> {
    let mut catalogs = CATALOGS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(highlighter) = catalogs.get(catalog) {
        return Ok(Arc::clone(highlighter));
    }

    let mut highlighter = Highlighter::new();
    load_themes(&mut highlighter).map_err(|error| PhpException::from_message(error.to_string()))?;
    let highlighter = Arc::new(RwLock::new(highlighter));
    catalogs.insert(catalog.clone(), Arc::clone(&highlighter));
    Ok(highlighter)
}

/// Shiki's grammars (tm-grammars 1.31.0), embedded and parsed on first use.
/// Regenerate with Oxlight's `scripts/fixtures/bundle-grammars.mjs`.
static BUNDLED: &[u8] = include_bytes!("../assets/grammars/shiki-grammars.bin");

static BUNDLED_HIGHLIGHTER: LazyLock<Result<SharedHighlighter, String>> = LazyLock::new(|| {
    let mut highlighter =
        Highlighter::with_bundled_grammars(BUNDLED).map_err(|error| error.to_string())?;
    load_themes(&mut highlighter).map_err(|error| error.to_string())?;
    Ok(Arc::new(RwLock::new(highlighter)))
});

/// The highlighter of the embedded grammars, shared by the whole process.
pub(crate) fn bundled() -> PhpResult<SharedHighlighter> {
    BUNDLED_HIGHLIGHTER
        .as_ref()
        .map(Arc::clone)
        .map_err(|error| PhpException::from_message(error.clone()))
}

fn load_themes(highlighter: &mut Highlighter) -> oxmark::oxlight::Result<()> {
    for theme in [
        include_str!("../assets/themes/github-light.json"),
        include_str!("../assets/themes/github-dark.json"),
    ] {
        highlighter.load_theme_json(theme)?;
    }
    Ok(())
}

enum Visit<'a> {
    Load(&'a str),
    Register(Language),
}

fn load_pending(
    catalog: &Catalog,
    required: Vec<&str>,
    loaded: HashSet<String>,
    loader: &ZendCallable<'_>,
) -> PhpResult<Vec<Language>> {
    let mut stack: Vec<_> = required.into_iter().rev().map(Visit::Load).collect();
    let mut visited = HashSet::new();
    let mut pending = Vec::new();
    while let Some(visit) = stack.pop() {
        let name = match visit {
            Visit::Register(language) => {
                pending.push(language);
                continue;
            }
            Visit::Load(name) if !loaded.contains(name) && visited.insert(name) => name,
            Visit::Load(_) => continue,
        };

        let grammar = catalog.grammar(name);
        let value = loader.try_call(vec![&name])?;
        let json = value.str().ok_or_else(|| {
            argument_error(format!(
                "Grammar loader must return a UTF-8 string for {name:?}"
            ))
        })?;
        if Sha256::digest(json.as_bytes())[..] != grammar.digest {
            return Err(argument_error(format!(
                "SHA-256 mismatch for grammar {name:?}"
            )));
        }
        let mut language = Language::from_json(json)
            .map_err(|error| argument_error(format!("Invalid grammar {name:?}: {error}")))?;
        if language.name != name {
            return Err(argument_error(format!(
                "Catalog grammar {name:?} has registration name {:?}",
                language.name
            )));
        }
        language.aliases.clone_from(&grammar.aliases);

        let dependencies = grammar
            .dependencies
            .iter()
            .chain(&language.embedded_langs)
            .map(|dependency| {
                catalog.resolve(dependency).ok_or_else(|| {
                    argument_error(format!(
                        "Grammar {name:?} depends on {dependency:?}, which is missing from the catalog"
                    ))
                })
            })
            .collect::<PhpResult<Vec<_>>>()?;
        stack.push(Visit::Register(language));
        stack.extend(dependencies.into_iter().rev().map(Visit::Load));
    }
    Ok(pending)
}

pub(crate) fn for_document(
    document: &mut Document<'_>,
    catalog: &Catalog,
    loader: &ZendCallable<'_>,
    detector: Option<&Detector>,
    svg_mermaid: bool,
) -> PhpResult<SharedHighlighter> {
    let cache = highlighter_for(catalog)?;
    let mut required = Vec::new();
    required_languages::collect(
        document,
        |name, mermaid| {
            if let Some(name) = catalog.resolve(name) {
                // A Mermaid fence only reaches highlighting when SVG parsing fails.
                if !required.contains(&name)
                    && (!svg_mermaid
                        || mermaid.is_none_or(|source| oxmark::oxmaid::parse(source).is_err()))
                {
                    required.push(name);
                }
            }
        },
        |code| detector.and_then(|detector| detector.detect(code)),
    );

    let loaded = {
        let highlighter = cache.read().unwrap_or_else(PoisonError::into_inner);
        if required
            .iter()
            .all(|name| highlighter.language(name).is_some())
        {
            return Ok(Arc::clone(&cache));
        }
        highlighter.loaded_languages().into_iter().collect()
    };
    // PHP may call back into this extension. Resolve the entire closure before taking a lock.
    let pending = load_pending(catalog, required, loaded, loader)?;
    {
        let mut highlighter = cache.write().unwrap_or_else(PoisonError::into_inner);
        let pending: Vec<_> = pending
            .into_iter()
            .filter(|language| highlighter.language(&language.name).is_none())
            .collect();
        // Oxlight resolves includes by scope; a later registration must not replace one.
        let mut scopes = HashMap::new();
        for name in highlighter.loaded_languages() {
            if let Some(language) = highlighter.language(&name) {
                scopes.insert(language.scope_name.as_str(), language.name.as_str());
            }
        }
        for language in &pending {
            if let Some(other) = scopes.insert(&language.scope_name, &language.name) {
                return Err(argument_error(format!(
                    "Grammars {other:?} and {:?} share the TextMate scope {:?}",
                    language.name, language.scope_name
                )));
            }
        }
        for language in pending {
            highlighter.load_language(language);
        }
    }
    Ok(cache)
}
