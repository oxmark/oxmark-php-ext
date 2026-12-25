use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, PoisonError, RwLock};

use ext_php_rs::prelude::{PhpException, PhpResult, ZendCallable};
use ext_php_rs::types::ZendHashTable;
use oxmark::ast::Document;
use oxmark::oxlight::{Highlighter, Language};
use sha2::{Digest, Sha256};

use oxmark::{CodeRef, HtmlOptions};

use crate::argument_error;
use crate::catalog::{info_language, Catalog, DetectionRules, Detector, Written};

type SharedHighlighter = Arc<RwLock<Highlighter>>;

/// A grammar catalog with what the process built from it.
pub(crate) struct Prepared {
    written: Written,
    catalog: Catalog,
    rules: DetectionRules,
    detector: Option<Arc<Detector>>,
    highlighter: SharedHighlighter,
}

/// The catalogs seen last, most recent last. Bounded, so that a process fed
/// many different catalogs (one per tenant, one per page) does not keep
/// every highlighter and its compiled grammars forever.
static PREPARED: LazyLock<Mutex<Vec<Arc<Prepared>>>> = LazyLock::new(|| Mutex::new(Vec::new()));
const MAX_PREPARED: usize = 16;

/// The prepared form of a PHP catalog. A catalog seen recently is recognized
/// in place, without parsing it again; that parse costs far more than a short
/// render once the catalog holds all of Shiki's grammars.
pub(crate) fn prepare(input: &ZendHashTable, auto_detect: bool) -> PhpResult<Arc<Prepared>> {
    {
        let mut prepared = PREPARED.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(index) = prepared
            .iter()
            .rposition(|entry| entry.written.matches(input, auto_detect))
        {
            let entry = prepared.remove(index);
            prepared.push(Arc::clone(&entry));
            return Ok(entry);
        }
    }

    let (catalog, rules, written) = Catalog::from_php(input, auto_detect)?;
    let mut prepared = PREPARED.lock().unwrap_or_else(PoisonError::into_inner);
    // Equivalent catalogs written differently share grammars and detectors.
    let highlighter = match prepared.iter().find(|entry| entry.catalog == catalog) {
        Some(entry) => Arc::clone(&entry.highlighter),
        None => {
            let mut highlighter = Highlighter::new();
            load_themes(&mut highlighter)
                .map_err(|error| PhpException::from_message(error.to_string()))?;
            Arc::new(RwLock::new(highlighter))
        }
    };
    let detector = match prepared.iter().find(|entry| entry.rules == rules) {
        Some(entry) => entry.detector.clone(),
        None if rules.is_empty() => None,
        None => Some(Arc::new(Detector::new(&rules)?)),
    };
    let entry = Arc::new(Prepared {
        written,
        catalog,
        rules,
        detector,
        highlighter,
    });
    if prepared.len() == MAX_PREPARED {
        prepared.remove(0);
    }
    prepared.push(Arc::clone(&entry));
    Ok(entry)
}

/// Shiki's grammars (tm-grammars 1.31.0), embedded and parsed on first use.
/// Regenerate with Oxlight's `scripts/fixtures/bundle-grammars.mjs`.
static BUNDLED: &[u8] = include_bytes!("../assets/grammars/shiki-grammars.bin");

static BUNDLED_HIGHLIGHTER: Mutex<Option<SharedHighlighter>> = Mutex::new(None);

/// The highlighter of the embedded grammars, shared by the whole process.
pub(crate) fn bundled() -> PhpResult<SharedHighlighter> {
    let mut bundled = BUNDLED_HIGHLIGHTER
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if let Some(highlighter) = bundled.as_ref() {
        return Ok(Arc::clone(highlighter));
    }
    let mut highlighter = Highlighter::with_bundled_grammars(BUNDLED)
        .map_err(|error| PhpException::from_message(error.to_string()))?;
    load_themes(&mut highlighter).map_err(|error| PhpException::from_message(error.to_string()))?;
    let highlighter = Arc::new(RwLock::new(highlighter));
    *bundled = Some(Arc::clone(&highlighter));
    Ok(highlighter)
}

/// Compiled grammars weigh up to several MB each, outside PHP's
/// `memory_limit`. The most that one language loads with its dependencies is
/// 25 (Twig), so ordinary pages stay well below this limit.
const MAX_LOADED_LANGUAGES: usize = 64;

/// Ends the use of a highlighter by one render. Past
/// [`MAX_LOADED_LANGUAGES`], the process forgets it and the next render
/// starts a new one, so that documents naming many languages cannot fill the
/// memory of a long-lived PHP worker.
pub(crate) fn release(highlighter: SharedHighlighter) {
    let loaded = highlighter
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .loaded_languages()
        .len();
    if loaded <= MAX_LOADED_LANGUAGES {
        return;
    }
    BUNDLED_HIGHLIGHTER
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take_if(|bundled| Arc::ptr_eq(bundled, &highlighter));
    PREPARED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .retain(|entry| !Arc::ptr_eq(&entry.highlighter, &highlighter));
    drop(highlighter);
    // glibc keeps freed memory for later allocations; hand it back.
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        extern "C" {
            fn malloc_trim(pad: usize) -> std::ffi::c_int;
        }
        // SAFETY: a thread-safe glibc function without preconditions.
        unsafe { malloc_trim(0) };
    }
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
    prepared: &Prepared,
    loader: &ZendCallable<'_>,
    options: &HtmlOptions<'_>,
) -> PhpResult<SharedHighlighter> {
    let catalog = &prepared.catalog;
    let cache = &prepared.highlighter;
    let mut required = Vec::new();
    oxmark::for_each_code(document, options, |mut code| {
        if let (CodeRef::Block(block), Some(detector)) = (&mut code, prepared.detector.as_deref()) {
            if block.fenced && info_language(&block.info).is_empty() {
                let source = block.literal.strip_suffix('\n').unwrap_or(&block.literal);
                if !source.trim().is_empty() {
                    if let Some(detected) = detector.detect(source) {
                        block.info = format!("{detected} {}", block.info).into();
                    }
                }
            }
        }
        if let Some(name) = code.language().and_then(|name| catalog.resolve(name)) {
            if !required.contains(&name) {
                required.push(name);
            }
        }
    });

    let loaded = {
        let highlighter = cache.read().unwrap_or_else(PoisonError::into_inner);
        if required
            .iter()
            .all(|name| highlighter.language(name).is_some())
        {
            return Ok(Arc::clone(cache));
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
    Ok(Arc::clone(cache))
}
