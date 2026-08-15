//! Taggers for inverse text normalization.
//!
//! Each tagger handles a specific category of spoken text:
//! - cardinal: number words → digits
//! - money: currency expressions
//! - ordinal: ordinal numbers (first, second, etc.)
//! - date: date expressions
//! - time: time expressions
//! - decimal: decimal numbers
//! - measure: measurements with units
//! - telephone: phone numbers
//! - electronic: URLs and emails
//! - fraction: fractional numbers
//! - punctuation: spoken punctuation
//! - whitelist: pass-through words

// Languages. English is unconditional — it is the fallback for every
// unrecognized language code; the rest are opt-in `lang-*` features.
#[cfg(feature = "lang-de")]
pub mod de;
pub mod en;
#[cfg(feature = "lang-es")]
pub mod es;
#[cfg(feature = "lang-fr")]
pub mod fr;
#[cfg(feature = "lang-hi")]
pub mod hi;
#[cfg(feature = "lang-ja")]
pub mod ja;
#[cfg(feature = "lang-zh")]
pub mod zh;
