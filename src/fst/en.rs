//! English (en) text normalization via NeMo's compiled grammars.
//!
//! Byte-exact with NeMo's `Normalizer(lang="en", deterministic=True)`:
//! 506/506 on NeMo's own deterministic TN output. English is space-delimited (join `" "`) and applies a post-processing FST.
//!
//! Grammars in `grammars/en/` are exported from NeMo-text-processing
//! (Apache-2.0, pinned commit `1f1263579fe57ba7ed783cad3dddee710fcc5064`).

use super::{driver, load_gz};
use crate::tn::en::money;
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
    let input = join_spaced_money_rate(&input);
    let input = join_spaced_money_range(&input);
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

        if !is_currency_symbol(ch) {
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

/// Compact whitespace around the slash in a recognized money rate. NeMo
/// accepts `$20/mo` and `$20 / mo`, but not the otherwise equivalent
/// `$20/ mo`.
fn join_spaced_money_rate(input: &str) -> String {
    rewrite_spaced_separator(input, '/', |before, after| {
        trailing_money(before) && starts_period(after)
    })
}

/// Compact whitespace around a hyphen whose two operands are money amounts so
/// `$5 - $10` receives the same range reading as `$5-$10`.
fn join_spaced_money_range(input: &str) -> String {
    rewrite_spaced_separator(input, '-', |before, after| {
        trailing_money(before) && starts_money(after)
    })
}

fn rewrite_spaced_separator(
    input: &str,
    separator: char,
    is_target: impl Fn(&str, &str) -> bool,
) -> String {
    let mut output = String::with_capacity(input.len());
    let mut index = 0;

    while index < input.len() {
        let Some(ch) = input[index..].chars().next() else {
            break;
        };
        let next_index = index + ch.len_utf8();
        if ch != separator {
            output.push(ch);
            index = next_index;
            continue;
        }

        let mut after_start = next_index;
        while let Some(next) = input[after_start..].chars().next() {
            if !next.is_whitespace() {
                break;
            }
            after_start += next.len_utf8();
        }

        let had_space_before = output.chars().last().is_some_and(char::is_whitespace);
        let had_space_after = after_start > next_index;
        if (had_space_before || had_space_after)
            && is_target(output.trim_end(), &input[after_start..])
        {
            while output.chars().last().is_some_and(char::is_whitespace) {
                output.pop();
            }
            output.push(separator);
            index = after_start;
        } else {
            output.push(separator);
            index = next_index;
        }
    }

    output
}

fn trailing_money(input: &str) -> bool {
    let Some(start) = input.rfind(is_currency_symbol) else {
        return false;
    };
    money::parse(&input[start..]).is_some()
}

fn starts_money(input: &str) -> bool {
    let currency_len = if input.starts_with("US$") {
        3
    } else {
        let Some(symbol) = input.chars().next().filter(|ch| is_currency_symbol(*ch)) else {
            return false;
        };
        symbol.len_utf8()
    };
    let rest = &input[currency_len..];
    let amount_len = rest
        .find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == ','))
        .unwrap_or(rest.len());
    if amount_len == 0
        || rest[amount_len..]
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic())
    {
        return false;
    }
    money::parse(&input[..currency_len + amount_len]).is_some()
}

fn starts_period(input: &str) -> bool {
    ["mo", "yr", "wk", "d", "hr", "sec", "min"]
        .iter()
        .any(|period| {
            input.strip_prefix(period).is_some_and(|rest| {
                rest.chars()
                    .next()
                    .is_none_or(|ch| !ch.is_ascii_alphanumeric())
            })
        })
}

fn is_currency_symbol(ch: char) -> bool {
    matches!(ch, '$' | '€' | '£' | '¥' | '₩')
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
        assert_eq!(normalize("$\u{00a0}5"), "five dollars");
    }

    #[test]
    fn test_spaces_in_money_rate_and_range() {
        assert_eq!(normalize("$ 20/ mo"), "twenty dollars per month");
        assert_eq!(normalize("$ 5 - $ 10"), "five dollars to ten dollars");
        assert_eq!(
            normalize("US$ 5 - US$ 10"),
            "five us dollars to ten us dollars"
        );
    }
}
