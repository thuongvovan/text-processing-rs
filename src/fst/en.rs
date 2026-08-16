//! English (en) text normalization via NeMo's compiled grammars.
//!
//! Byte-exact with NeMo's `Normalizer(lang="en", deterministic=True)`:
//! 506/506 on NeMo's own deterministic TN output. English is space-delimited (join `" "`) and applies a post-processing FST.
//!
//! Grammars in `grammars/en/` are exported from NeMo-text-processing
//! (Apache-2.0, pinned commit `1f1263579fe57ba7ed783cad3dddee710fcc5064`).

use super::{driver, load_gz};
use lazy_static::lazy_static;
use rustfst::prelude::*;

lazy_static! {
    static ref CLASSIFY: VectorFst<TropicalWeight> =
        load_gz(include_bytes!("../../grammars/en/classify.fst.gz"));
    static ref VERBALIZE: VectorFst<TropicalWeight> =
        load_gz(include_bytes!("../../grammars/en/verbalize.fst.gz"));
    static ref POST: VectorFst<TropicalWeight> =
        load_gz(include_bytes!("../../grammars/en/postprocess.fst.gz"));
}

/// Normalize written-form English (en) to spoken form.
///
/// ```
/// # #[cfg(feature = "fst-en")]
/// # {
/// use text_processing_rs::fst::en;
/// assert_eq!(en::normalize("1"), "one");
/// assert_eq!(en::normalize("$2"), "two dollars");
/// # }
/// ```
pub fn normalize(input: &str) -> String {
    let input = join_spaced_currency_amounts(input);
    driver::normalize(&CLASSIFY, &VERBALIZE, Some(&POST), &input, " ")
}

/// Join a currency symbol to the numeric amount that follows it so the NeMo
/// grammar classifies `$ 5` the same way as `$5` instead of verbalizing the
/// two tokens independently as "dollar five".
fn join_spaced_currency_amounts(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut index = 0;

    while index < input.len() {
        let Some(ch) = input[index..].chars().next() else {
            break;
        };
        output.push(ch);
        index += ch.len_utf8();

        if !matches!(ch, '$' | '€' | '£' | '¥' | '₩') {
            continue;
        }

        let mut amount_start = index;
        while let Some(next) = input[amount_start..].chars().next() {
            if !next.is_whitespace() {
                break;
            }
            amount_start += next.len_utf8();
        }

        if amount_start > index && starts_numeric_amount(&input[amount_start..]) {
            index = amount_start;
        }
    }

    output
}

fn starts_numeric_amount(input: &str) -> bool {
    let mut chars = input.chars();
    match chars.next() {
        Some(ch) if ch.is_ascii_digit() => true,
        Some('.') => chars.next().is_some_and(|ch| ch.is_ascii_digit()),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_space_between_currency_and_amount() {
        assert_eq!(
            normalize("It’s going to be $ 5"),
            "It’s going to be five dollars"
        );
        assert_eq!(normalize("US$ 1"), "one us dollar");
        assert_eq!(normalize("€ 100"), "one hundred euros");
        assert_eq!(normalize("£ 1"), "one pound");
        assert_eq!(normalize("¥ 500"), "five hundred yen");
        assert_eq!(normalize("₩ 2"), "two won");
    }
}
