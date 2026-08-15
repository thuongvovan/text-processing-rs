//! UniFFI binding surface for text-processing-rs (Swift / Kotlin), proc-macro mode.
//!
//! Thin, idiomatic wrappers around the pure-Rust [`text_processing_rs`] API.
//! Two directions are exposed, mirroring the core:
//!
//! * **ITN** (`normalize*`) — spoken → written (`"two hundred"` → `"200"`).
//! * **TN** (`tn_normalize*`) — written → spoken (`"$5.50"` → `"five dollars
//!   fifty cents"`).
//!
//! Each direction has a *single-expression* form (the whole input is one
//! semiotic token) and a *sentence* form (normalizable spans are located
//! inside running text). Language-aware variants take an ISO code from
//! `{en, fr, es, de, zh, hi, ja}` and fall back to English for anything else.
//!
//! Bindings are generated in library mode from the compiled artifact (see
//! `src/bin/uniffi-bindgen.rs`); no UDL file or build script is required.

use text_processing_rs as tp;

uniffi::setup_scaffolding!();

/// Version of the underlying text-processing-rs core.
#[uniffi::export]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Whether this build bundles the byte-exact NeMo parity engine at all.
///
/// True does not mean every language is available — grammars are selected per
/// language at build time. Use [`fst_languages`] to see which.
#[uniffi::export]
pub fn has_fst_engine() -> bool {
    !tp::FST_LANGUAGES.is_empty()
}

/// Language codes whose NeMo parity grammars this build embeds, i.e. exactly
/// the codes for which [`tn_fst`] can return a value. Empty when the engine is
/// absent.
#[uniffi::export]
pub fn fst_languages() -> Vec<String> {
    tp::FST_LANGUAGES.iter().map(|s| s.to_string()).collect()
}

/// Caller-tunable normalization behavior. Every field has a default, so
/// Swift/Kotlin callers can construct it with only the fields they care about.
#[derive(Debug, Clone, Copy, uniffi::Record)]
pub struct NormalizeOptions {
    /// Read consecutive number words as concatenation rather than addition —
    /// `"seven eighty eight"` → `"788"` instead of `"868"`. Useful for flight
    /// numbers, room numbers, and other aviation-style readings.
    #[uniffi(default = false)]
    pub concat_compound_numbers: bool,

    /// Sentence-mode sliding-window cap, in tokens. `null` uses the library
    /// default (16). Ignored by the single-expression entry points.
    #[uniffi(default = None)]
    pub max_span_tokens: Option<u32>,

    /// Keep the bare word `"second"` literal instead of rewriting it to
    /// `"2nd"`, so `"give me a second"` survives. Compound ordinals
    /// (`"twenty second"` → `"22nd"`) still convert.
    #[uniffi(default = false)]
    pub disable_bare_second: bool,
}

impl From<NormalizeOptions> for tp::NormalizeOptions {
    fn from(o: NormalizeOptions) -> Self {
        tp::NormalizeOptions {
            concat_compound_numbers: o.concat_compound_numbers,
            max_span_tokens: o.max_span_tokens.map(|n| n as usize),
            disable_bare_second: o.disable_bare_second,
        }
    }
}

// ── ITN: spoken → written ──────────────────────────────────────────────

/// Normalize a single spoken-form expression to written form.
///
/// The whole input is treated as one expression; use [`normalize_sentence`]
/// for spans inside running text. Returns the input unchanged when no tagger
/// matches.
#[uniffi::export]
pub fn normalize(input: String) -> String {
    tp::normalize(&input)
}

/// [`normalize`] with caller-specified [`NormalizeOptions`].
#[uniffi::export]
pub fn normalize_with_options(input: String, options: NormalizeOptions) -> String {
    tp::normalize_with_options(&input, options.into())
}

/// [`normalize`] for a specific language (`en`, `fr`, `es`, `de`, `zh`, `hi`,
/// `ja`); unrecognized codes fall back to English.
#[uniffi::export]
pub fn normalize_with_lang(input: String, lang: String) -> String {
    tp::normalize_with_lang(&input, &lang)
}

/// Normalize a full sentence, replacing spoken-form spans with written form.
#[uniffi::export]
pub fn normalize_sentence(input: String) -> String {
    tp::normalize_sentence(&input)
}

/// [`normalize_sentence`] with caller-specified [`NormalizeOptions`].
#[uniffi::export]
pub fn normalize_sentence_with_options(input: String, options: NormalizeOptions) -> String {
    tp::normalize_sentence_with_options(&input, options.into())
}

/// [`normalize_sentence`] for a specific language.
#[uniffi::export]
pub fn normalize_sentence_lang(input: String, lang: String) -> String {
    tp::normalize_sentence_lang(&input, &lang)
}

/// [`normalize_sentence_lang`] with an explicit sliding-window cap.
#[uniffi::export]
pub fn normalize_sentence_with_max_span_lang(
    input: String,
    lang: String,
    max_span_tokens: u32,
) -> String {
    tp::normalize_sentence_with_max_span_lang(&input, &lang, max_span_tokens as usize)
}

// ── TN: written → spoken ───────────────────────────────────────────────

/// Normalize a single written-form expression to spoken form.
#[uniffi::export]
pub fn tn_normalize(input: String) -> String {
    tp::tn_normalize(&input)
}

/// [`tn_normalize`] for a specific language.
#[uniffi::export]
pub fn tn_normalize_lang(input: String, lang: String) -> String {
    tp::tn_normalize_lang(&input, &lang)
}

/// Normalize a full sentence, replacing written-form spans with spoken form.
#[uniffi::export]
pub fn tn_normalize_sentence(input: String) -> String {
    tp::tn_normalize_sentence(&input)
}

/// [`tn_normalize_sentence`] with an explicit sliding-window cap.
#[uniffi::export]
pub fn tn_normalize_sentence_with_max_span(input: String, max_span_tokens: u32) -> String {
    tp::tn_normalize_sentence_with_max_span(&input, max_span_tokens as usize)
}

/// [`tn_normalize_sentence`] for a specific language.
#[uniffi::export]
pub fn tn_normalize_sentence_lang(input: String, lang: String) -> String {
    tp::tn_normalize_sentence_lang(&input, &lang)
}

/// [`tn_normalize_sentence_lang`] with an explicit sliding-window cap.
#[uniffi::export]
pub fn tn_normalize_sentence_with_max_span_lang(
    input: String,
    lang: String,
    max_span_tokens: u32,
) -> String {
    tp::tn_normalize_sentence_with_max_span_lang(&input, &lang, max_span_tokens as usize)
}

/// Byte-exact NeMo TN through the compiled-FST engine.
///
/// Returns `null` when this build has no FST engine (see [`has_fst_engine`])
/// or `lang` is outside `{en, zh, ja, fr, es, de, hi}`, so callers can fall
/// back to [`tn_normalize_lang`].
#[uniffi::export]
pub fn tn_fst(input: String, lang: String) -> Option<String> {
    tp::tn_fst(&input, &lang)
}

// ── Custom rules ───────────────────────────────────────────────────────

/// Register a spoken→written mapping that outranks every built-in tagger.
/// Re-adding the same spoken form replaces the previous mapping. The store is
/// process-global and shared by every entry point above.
#[uniffi::export]
pub fn add_rule(spoken: String, written: String) {
    tp::custom_rules::add_rule(&spoken, &written);
}

/// Remove a custom rule by its spoken form; `true` if one was removed.
#[uniffi::export]
pub fn remove_rule(spoken: String) -> bool {
    tp::custom_rules::remove_rule(&spoken)
}

/// Remove every custom rule.
#[uniffi::export]
pub fn clear_rules() {
    tp::custom_rules::clear_rules();
}

/// Number of custom rules currently registered.
#[uniffi::export]
pub fn rule_count() -> u32 {
    tp::custom_rules::rule_count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULTS: NormalizeOptions = NormalizeOptions {
        concat_compound_numbers: false,
        max_span_tokens: None,
        disable_bare_second: false,
    };

    #[test]
    fn wrappers_delegate_to_core() {
        assert_eq!(normalize("two hundred".into()), "200");
        assert_eq!(
            normalize_sentence("I have twenty one apples".into()),
            "I have 21 apples"
        );
        // Only when the French pack is in this build; otherwise the core
        // falls back to English, which is the documented behavior.
        if tp::normalize_with_lang("vingt et un", "fr") != "vingt et un" {
            assert_eq!(normalize_with_lang("vingt et un".into(), "fr".into()), "21");
            assert_eq!(
                normalize_sentence_lang("j'ai vingt et un ans".into(), "fr".into()),
                "j'ai 21 ans"
            );
            assert_eq!(
                tn_normalize_lang("123".into(), "fr".into()),
                "cent vingt-trois"
            );
        }

        assert_eq!(tn_normalize("$5.50".into()), "five dollars fifty cents");
        assert_eq!(
            tn_normalize_sentence("I paid $5 for 23 items".into()),
            "I paid five dollars for twenty three items"
        );
        assert_eq!(version(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn options_record_maps_onto_core_options() {
        let concat = NormalizeOptions {
            concat_compound_numbers: true,
            ..DEFAULTS
        };
        assert_eq!(
            normalize_with_options("seven eighty eight".into(), concat),
            "788"
        );
        assert_eq!(
            normalize_sentence_with_options("United seven eighty eight".into(), concat),
            "United 788"
        );

        let literal_second = NormalizeOptions {
            disable_bare_second: true,
            ..DEFAULTS
        };
        assert_eq!(
            normalize_sentence_with_options("Give me a second to check.".into(), literal_second),
            "Give me a second to check."
        );
        assert_eq!(
            normalize_sentence_with_options("Give me a second to check.".into(), DEFAULTS),
            "Give me a 2nd to check."
        );
    }

    #[test]
    fn fst_engine_reports_its_own_availability() {
        assert_eq!(has_fst_engine(), !fst_languages().is_empty());
        let en = tn_fst("$2".into(), "en".into());
        if fst_languages().iter().any(|l| l == "en") {
            assert_eq!(en.as_deref(), Some("two dollars"));
            // Unsupported language → null, whatever the build.
            assert_eq!(tn_fst("$2".into(), "xx".into()), None);
        } else {
            assert_eq!(en, None);
        }
    }

    /// Single test for the global rule store to avoid racing sibling tests.
    #[test]
    fn custom_rules_round_trip() {
        clear_rules();
        add_rule("gee pee tee".into(), "GPT".into());
        assert_eq!(rule_count(), 1);
        assert_eq!(normalize("gee pee tee".into()), "GPT");
        assert!(remove_rule("gee pee tee".into()));
        assert!(!remove_rule("gee pee tee".into()));
        assert_eq!(rule_count(), 0);
    }
}
