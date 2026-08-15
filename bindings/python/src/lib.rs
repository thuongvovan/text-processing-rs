//! Python binding surface for text-processing-rs (PyO3).
//!
//! Module-level functions rather than classes — the core API is a set of pure
//! string transforms with no state to carry, so classes would only add
//! ceremony. Two directions, each with a single-expression and a sentence
//! form:
//!
//! ```python
//! import text_processing_rs as tp
//!
//! tp.normalize("two hundred")                       # "200"        (ITN)
//! tp.normalize_sentence("I have twenty one apples")  # "I have 21 apples"
//! tp.tn_normalize("$5.50")                          # "five dollars fifty cents" (TN)
//! tp.tn_fst("$2", "en")                             # byte-exact NeMo parity
//! ```
//!
//! The variants the Rust core spells out as separate functions (`_lang`,
//! `_with_options`, `_with_max_span`) collapse into keyword arguments here,
//! which is what a Python caller expects. Where an option has no meaning for
//! the requested language, it raises `ValueError` rather than being silently
//! ignored — see [`check_english_only`].
//!
//! Built into an installable extension by maturin; `pip install` compiles it
//! from source (see `pyproject.toml`). Imported as `text_processing_rs`.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

use ::text_processing_rs as tp;

/// Version of the underlying text-processing-rs core.
#[pyfunction]
fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Whether this build bundles the byte-exact NeMo parity engine at all.
///
/// True does not mean every language is available — grammars are selected per
/// language at build time. Use `fst_languages()` to see which.
#[pyfunction]
fn has_fst_engine() -> bool {
    !tp::FST_LANGUAGES.is_empty()
}

/// Language codes whose NeMo parity grammars this build embeds, i.e. exactly
/// the codes for which `tn_fst` can return a value.
#[pyfunction]
fn fst_languages() -> Vec<String> {
    tp::FST_LANGUAGES.iter().map(|s| s.to_string()).collect()
}

/// Language codes with dedicated taggers. Anything else falls back to English
/// inside the core, so this is only used to validate option combinations.
const LANGS: [&str; 7] = ["en", "fr", "es", "de", "zh", "hi", "ja"];

/// Reject English-only options when a non-English language is requested.
///
/// `concat_compound_numbers` and `disable_bare_second` are implemented in the
/// English tagger pipeline only. Passing them alongside `lang="fr"` would
/// otherwise do nothing at all, which is the kind of silent no-op that costs
/// an afternoon to track down.
fn check_english_only(lang: &str, options: &[(&str, bool)]) -> PyResult<()> {
    if lang == "en" {
        return Ok(());
    }
    for (name, set) in options {
        if *set {
            return Err(PyValueError::new_err(format!(
                "{name}=True is only supported for lang='en' (got lang={lang:?})"
            )));
        }
    }
    Ok(())
}

fn build_options(
    concat_compound_numbers: bool,
    max_span_tokens: Option<usize>,
    disable_bare_second: bool,
) -> tp::NormalizeOptions {
    tp::NormalizeOptions {
        concat_compound_numbers,
        max_span_tokens,
        disable_bare_second,
    }
}

// ── ITN: spoken → written ──────────────────────────────────────────────

/// Normalize a single spoken-form expression to written form.
///
/// The whole input is treated as one expression; use `normalize_sentence` for
/// spans inside running text. Returns the input unchanged when no tagger
/// matches.
///
/// Args:
///     text: Spoken-form input, e.g. `"two hundred thirty two"`.
///     lang: One of `"en"`, `"fr"`, `"es"`, `"de"`, `"zh"`, `"hi"`, `"ja"`.
///         Unrecognized codes fall back to English.
///     concat_compound_numbers: Read consecutive number words as
///         concatenation rather than addition — `"seven eighty eight"` →
///         `"788"`. English only.
///     disable_bare_second: Keep the bare word `"second"` literal instead of
///         rewriting it to `"2nd"`. English only.
#[pyfunction]
#[pyo3(signature = (text, lang="en", *, concat_compound_numbers=false, disable_bare_second=false))]
fn normalize(
    text: &str,
    lang: &str,
    concat_compound_numbers: bool,
    disable_bare_second: bool,
) -> PyResult<String> {
    check_english_only(
        lang,
        &[
            ("concat_compound_numbers", concat_compound_numbers),
            ("disable_bare_second", disable_bare_second),
        ],
    )?;
    if lang == "en" {
        Ok(tp::normalize_with_options(
            text,
            build_options(concat_compound_numbers, None, disable_bare_second),
        ))
    } else {
        Ok(tp::normalize_with_lang(text, lang))
    }
}

/// Normalize a full sentence, replacing spoken-form spans with written form.
///
/// Args:
///     text: Sentence that may contain spoken-form spans.
///     lang: See `normalize`.
///     max_span_tokens: Sliding-window cap in tokens; `None` uses the library
///         default (16). Has no effect for `"zh"`, `"hi"`, and `"ja"`, whose
///         taggers scan the whole sentence in place.
///     concat_compound_numbers: See `normalize`. English only.
///     disable_bare_second: See `normalize`. English only.
#[pyfunction]
#[pyo3(signature = (
    text,
    lang="en",
    *,
    max_span_tokens=None,
    concat_compound_numbers=false,
    disable_bare_second=false,
))]
fn normalize_sentence(
    text: &str,
    lang: &str,
    max_span_tokens: Option<usize>,
    concat_compound_numbers: bool,
    disable_bare_second: bool,
) -> PyResult<String> {
    check_english_only(
        lang,
        &[
            ("concat_compound_numbers", concat_compound_numbers),
            ("disable_bare_second", disable_bare_second),
        ],
    )?;
    if lang == "en" {
        Ok(tp::normalize_sentence_with_options(
            text,
            build_options(
                concat_compound_numbers,
                max_span_tokens,
                disable_bare_second,
            ),
        ))
    } else {
        Ok(tp::normalize_sentence_with_max_span_lang(
            text,
            lang,
            max_span_tokens.unwrap_or(tp::DEFAULT_MAX_SPAN_TOKENS),
        ))
    }
}

// ── TN: written → spoken ───────────────────────────────────────────────

/// Normalize a single written-form expression to spoken form.
///
/// Args:
///     text: Written-form input, e.g. `"$5.50"`.
///     lang: See `normalize`.
#[pyfunction]
#[pyo3(signature = (text, lang="en"))]
fn tn_normalize(text: &str, lang: &str) -> String {
    tp::tn_normalize_lang(text, lang)
}

/// Normalize a full sentence, replacing written-form spans with spoken form.
///
/// Args:
///     text: Sentence that may contain written-form spans.
///     lang: See `normalize`.
///     max_span_tokens: Sliding-window cap in tokens; `None` uses the library
///         default (16).
#[pyfunction]
#[pyo3(signature = (text, lang="en", *, max_span_tokens=None))]
fn tn_normalize_sentence(text: &str, lang: &str, max_span_tokens: Option<usize>) -> String {
    tp::tn_normalize_sentence_with_max_span_lang(
        text,
        lang,
        max_span_tokens.unwrap_or(tp::DEFAULT_MAX_SPAN_TOKENS),
    )
}

/// Byte-exact NeMo TN through the compiled-FST engine.
///
/// Returns `None` when this build has no FST engine (see `has_fst_engine`) or
/// `lang` is outside `{en, zh, ja, fr, es, de, hi}`, so callers can fall back
/// to `tn_normalize`.
#[pyfunction]
#[pyo3(signature = (text, lang="en"))]
fn tn_fst(text: &str, lang: &str) -> Option<String> {
    tp::tn_fst(text, lang)
}

// ── Custom rules ───────────────────────────────────────────────────────

/// Register a spoken→written mapping that outranks every built-in tagger.
///
/// Re-adding the same spoken form replaces the previous mapping. The store is
/// process-global and shared by every function in this module.
#[pyfunction]
fn add_rule(spoken: &str, written: &str) {
    tp::custom_rules::add_rule(spoken, written);
}

/// Remove a custom rule by its spoken form; `True` if one was removed.
#[pyfunction]
fn remove_rule(spoken: &str) -> bool {
    tp::custom_rules::remove_rule(spoken)
}

/// Remove every custom rule.
#[pyfunction]
fn clear_rules() {
    tp::custom_rules::clear_rules();
}

/// Number of custom rules currently registered.
#[pyfunction]
fn rule_count() -> usize {
    tp::custom_rules::rule_count()
}

/// Python module entry point.
///
/// The Rust function is *not* named `text_processing_rs`: `#[pymodule]` would
/// then define a module by that name in this crate's root, shadowing the core
/// crate of the same name. `#[pyo3(name)]` sets the importable name (and the
/// `PyInit_` symbol) without the shadowing.
#[pymodule]
#[pyo3(name = "text_processing_rs")]
fn text_processing_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add("LANGUAGES", LANGS.to_vec())?;
    m.add_function(wrap_pyfunction!(version, m)?)?;
    m.add_function(wrap_pyfunction!(has_fst_engine, m)?)?;
    m.add_function(wrap_pyfunction!(fst_languages, m)?)?;
    m.add_function(wrap_pyfunction!(normalize, m)?)?;
    m.add_function(wrap_pyfunction!(normalize_sentence, m)?)?;
    m.add_function(wrap_pyfunction!(tn_normalize, m)?)?;
    m.add_function(wrap_pyfunction!(tn_normalize_sentence, m)?)?;
    m.add_function(wrap_pyfunction!(tn_fst, m)?)?;
    m.add_function(wrap_pyfunction!(add_rule, m)?)?;
    m.add_function(wrap_pyfunction!(remove_rule, m)?)?;
    m.add_function(wrap_pyfunction!(clear_rules, m)?)?;
    m.add_function(wrap_pyfunction!(rule_count, m)?)?;
    Ok(())
}
