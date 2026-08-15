//! Text Normalization taggers.
//!
//! Converts written-form text to spoken form (the reverse of ITN):
//! - "200" → "two hundred" (English)
//! - "$5.50" → "five dollars and fifty cents" (English)
//! - "January 5, 2025" → "january fifth twenty twenty five" (English)
//!
//! Supports multiple languages via submodules.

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
