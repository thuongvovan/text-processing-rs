//! Money tagger for German.
//!
//! Converts spoken German currency expressions to written form:
//! - "zwei dollar" → "$2"
//! - "zwei euro und zwanzig cent" → "€2,20"
//! - "zwei pfund und ein penny" → "£2,01"
//! - "zwei millionen euro" → "€2 millionen"

use super::cardinal;

/// German ITN always prefixes the symbol (see `format_with_symbol`), so there
/// is no per-currency placement flag.
struct Currency {
    names: &'static [&'static str],
    symbol: &'static str,
    cent_names: &'static [&'static str],
}

const CURRENCIES: &[Currency] = &[
    Currency {
        names: &["dollar", "dollars"],
        symbol: "$",
        cent_names: &["cent", "cents"],
    },
    Currency {
        names: &["euro", "euros"],
        symbol: "€",
        cent_names: &["cent", "cents"],
    },
    Currency {
        names: &["pfund"],
        symbol: "£",
        cent_names: &["pence", "penny"],
    },
];

/// Parse spoken German money expression to written form.
pub fn parse(input: &str) -> Option<String> {
    let input_lower = input.to_lowercase();
    let input_trim = input_lower.trim();

    // Reject compound words without spaces (e.g., "zweidollarzwanzig")
    if !input_trim.contains(' ') {
        // Allow single-word currency amounts that are just "X dollar" etc.
        // Actually for no-space cases like "zweidollarzwanzig", reject
        for cur in CURRENCIES {
            for &name in cur.names {
                if input_trim.contains(name) && input_trim != name {
                    return None;
                }
            }
        }
        return None;
    }

    // Try scale patterns first: "zwei millionen euro" → "€2 millionen"
    if let Some(result) = parse_scale_money(input_trim) {
        return Some(result);
    }

    // Try decimal money: "zwei komma null null dollar" → "$2,00"
    if let Some(result) = parse_decimal_money(input_trim) {
        return Some(result);
    }

    // Try "X CURRENCY und Y SUBCURRENCY" pattern
    if let Some(result) = parse_with_subcurrency(input_trim) {
        return Some(result);
    }

    // Try "X CURRENCY Y" (implied cents)
    if let Some(result) = parse_implied_cents(input_trim) {
        return Some(result);
    }

    // Try simple "X CURRENCY"
    if let Some(result) = parse_simple_money(input_trim) {
        return Some(result);
    }

    // Try cent-only: "ein cent" → "€0,01"
    if let Some(result) = parse_cents_only(input_trim) {
        return Some(result);
    }

    None
}

/// Parse scale money: "zwei millionen euro" → "€2 millionen"
fn parse_scale_money(input: &str) -> Option<String> {
    let scale_words = [
        "millionen",
        "million",
        "milliarden",
        "milliarde",
        "billionen",
        "billion",
    ];

    for cur in CURRENCIES {
        for &cur_name in cur.names {
            if let Some(before_currency) = input.strip_suffix(cur_name) {
                let before = before_currency.trim();
                // Check if before contains a scale word
                for &sw in &scale_words {
                    if let Some(before_scale) = before.strip_suffix(sw) {
                        let num_part = before_scale.trim();

                        // Check for "komma" (decimal scale money)
                        if num_part.contains("komma") {
                            let parts: Vec<&str> = num_part.splitn(2, "komma").collect();
                            if parts.len() == 2 {
                                let int_part = parts[0].trim();
                                let dec_part = parts[1].trim();
                                let int_val = cardinal::words_to_number(int_part)?;
                                let dec_digits = parse_decimal_digits(dec_part)?;
                                return Some(format!(
                                    "{}{}",
                                    format_with_symbol(
                                        cur,
                                        &format!("{},{} {}", int_val, dec_digits, sw)
                                    ),
                                    ""
                                ));
                            }
                        }

                        let num = cardinal::words_to_number(num_part)?;
                        return Some(format_with_symbol(cur, &format!("{} {}", num, sw)));
                    }
                }
            }
        }
    }

    None
}

/// Parse decimal money: "zwei komma null null dollar" → "$2,00"
fn parse_decimal_money(input: &str) -> Option<String> {
    if !input.contains("komma") {
        return None;
    }

    for cur in CURRENCIES {
        for &cur_name in cur.names {
            if let Some(before_currency) = input.strip_suffix(cur_name) {
                let before = before_currency.trim();
                let parts: Vec<&str> = before.splitn(2, "komma").collect();
                if parts.len() != 2 {
                    continue;
                }
                let int_part = parts[0].trim();
                let dec_part = parts[1].trim();

                let int_val = cardinal::words_to_number(int_part)?;
                let dec_digits = parse_decimal_digits(dec_part)?;

                return Some(format_with_symbol(
                    cur,
                    &format!("{},{}", int_val, dec_digits),
                ));
            }
        }
    }

    None
}

/// Parse with subcurrency: "zwei euro und zwanzig cent" → "€2,20"
fn parse_with_subcurrency(input: &str) -> Option<String> {
    for cur in CURRENCIES {
        for &cent_name in cur.cent_names {
            // "X CURRENCY und Y SUBCURRENCY"
            if let Some(before_subcurrency) = input.strip_suffix(cent_name) {
                let before_cent = before_subcurrency.trim();
                // Check for "und" separator
                if let Some(und_pos) = before_cent.rfind(" und ") {
                    let cent_part = before_cent[und_pos + 5..].trim();
                    let main_part = before_cent[..und_pos].trim();

                    // Parse cent amount
                    let cent_val = cardinal::words_to_number(cent_part)?;

                    // Check if cents >= 100 (special case)
                    if cent_val >= 100 {
                        // "zwei pfund und ein hundert penny" → "£2 und 100 penny"
                        for &cur_name in cur.names {
                            if let Some(before_currency) = main_part.strip_suffix(cur_name) {
                                let num_part = before_currency.trim();
                                let main_val = cardinal::words_to_number(num_part)?;
                                return Some(format_with_symbol(
                                    cur,
                                    &format!("{} und {} {}", main_val, cent_val, cent_name),
                                ));
                            }
                        }
                        continue;
                    }

                    // Find main currency
                    for &cur_name in cur.names {
                        if let Some(before_currency) = main_part.strip_suffix(cur_name) {
                            let num_part = before_currency.trim();
                            let main_val = cardinal::words_to_number(num_part)?;
                            return Some(format_with_symbol(
                                cur,
                                &format!("{},{:02}", main_val, cent_val),
                            ));
                        }
                    }
                }

                // "X CURRENCY Y SUBCURRENCY" (without "und")
                for &cur_name in cur.names {
                    let pattern = format!("{} ", cur_name);
                    if let Some(pos) = before_cent.find(&pattern) {
                        let num_part = before_cent[..pos].trim();
                        let cent_str = before_cent[pos + pattern.len()..].trim();

                        let main_val = cardinal::words_to_number(num_part)?;
                        let cent_val = cardinal::words_to_number(cent_str)?;

                        return Some(format_with_symbol(
                            cur,
                            &format!("{},{:02}", main_val, cent_val),
                        ));
                    }
                }
            }
        }
    }

    None
}

/// Parse implied cents: "zwei dollar zwanzig" → "$2,20"
fn parse_implied_cents(input: &str) -> Option<String> {
    for cur in CURRENCIES {
        for &cur_name in cur.names {
            let pattern = format!(" {} ", cur_name);
            if let Some(pos) = input.find(&pattern) {
                let num_part = &input[..pos];
                let cent_part = &input[pos + pattern.len()..];

                let main_val = cardinal::words_to_number(num_part)?;
                let cent_val = cardinal::words_to_number(cent_part)?;

                return Some(format_with_symbol(
                    cur,
                    &format!("{},{:02}", main_val, cent_val),
                ));
            }
        }
    }

    None
}

/// Parse simple money: "zwei dollar" → "$2"
fn parse_simple_money(input: &str) -> Option<String> {
    for cur in CURRENCIES {
        for &cur_name in cur.names {
            if let Some(before_currency) = input.strip_suffix(cur_name) {
                let num_part = before_currency.trim();
                if num_part.is_empty() {
                    continue;
                }
                let num = cardinal::words_to_number(num_part)?;
                return Some(format_with_symbol(cur, &num.to_string()));
            }
        }
    }

    None
}

/// Parse cents-only: "ein cent" → "€0,01"
/// Note: bare "cent" defaults to euro (€)
fn parse_cents_only(input: &str) -> Option<String> {
    // Check each currency's cent names
    // But bare "cent" (without matching a specific currency) defaults to euro
    for &cent_name in &["cent", "cents"] {
        if let Some(before_subcurrency) = input.strip_suffix(cent_name) {
            let num_part = before_subcurrency.trim();
            if num_part.is_empty() {
                continue;
            }
            let num = cardinal::words_to_number(num_part)?;

            if num >= 100 {
                // "einhundert cent" → "100 cent"
                return Some(format!("{} {}", num, cent_name));
            }

            // Default to euro for bare cent
            return Some(format!("€0,{:02}", num));
        }
    }

    // Check for pence/penny → £
    for &cent_name in &["pence", "penny"] {
        if let Some(before_subcurrency) = input.strip_suffix(cent_name) {
            let num_part = before_subcurrency.trim();
            if num_part.is_empty() {
                continue;
            }
            let num = cardinal::words_to_number(num_part)?;

            if num >= 100 {
                return Some(format!("{} {}", num, cent_name));
            }

            return Some(format!("£0,{:02}", num));
        }
    }

    None
}

/// Format amount with currency symbol
fn format_with_symbol(cur: &Currency, amount: &str) -> String {
    // German ITN convention: symbol always prefixes the amount
    format!("{}{}", cur.symbol, amount)
}

/// Parse decimal digit words: "null null" → "00", "null eins" → "01"
fn parse_decimal_digits(input: &str) -> Option<String> {
    let digit_map = [
        ("null", "0"),
        ("eins", "1"),
        ("ein", "1"),
        ("zwei", "2"),
        ("drei", "3"),
        ("vier", "4"),
        ("fünf", "5"),
        ("sechs", "6"),
        ("sieben", "7"),
        ("acht", "8"),
        ("neun", "9"),
    ];

    let tokens: Vec<&str> = input.split_whitespace().collect();
    if tokens.is_empty() {
        return None;
    }

    let mut result = String::new();
    for token in &tokens {
        let mut found = false;
        for &(word, digit) in &digit_map {
            if token == &word {
                result.push_str(digit);
                found = true;
                break;
            }
        }
        if !found {
            return None;
        }
    }

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple() {
        assert_eq!(parse("zwei dollar"), Some("$2".to_string()));
        assert_eq!(parse("ein dollar"), Some("$1".to_string()));
    }

    #[test]
    fn test_with_cents() {
        assert_eq!(
            parse("zwei euro und zwanzig cent"),
            Some("€2,20".to_string())
        );
        assert_eq!(
            parse("zwei dollar und zwanzig cent"),
            Some("$2,20".to_string())
        );
    }

    #[test]
    fn test_cents_only() {
        assert_eq!(parse("ein cent"), Some("€0,01".to_string()));
        assert_eq!(parse("zwanzig cent"), Some("€0,20".to_string()));
    }

    #[test]
    fn test_scale() {
        assert_eq!(parse("eine million dollar"), Some("$1 million".to_string()));
        assert_eq!(
            parse("zwei millionen euro"),
            Some("€2 millionen".to_string())
        );
    }
}
