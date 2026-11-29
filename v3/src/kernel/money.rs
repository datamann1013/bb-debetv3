// Source of truth: v3/docs/testsuite.md > kernel::money
use rust_decimal::prelude::*;
use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    EmptyInput,
    InvalidFormat(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::EmptyInput => write!(f, "empty input"),
            ParseError::InvalidFormat(s) => write!(f, "invalid currency format: {s}"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Round value **up** to the next multiple of `nearest`.
/// Used for glass user pricing (e.g. 7 kr with nearest=5 → 10 kr).
///
/// Panics if `nearest <= 0` (invalid config — would loop or divide by zero).
pub fn round_up_to_nearest(value: Decimal, nearest: Decimal) -> Decimal {
    if nearest <= Decimal::ZERO {
        panic!("nearest must be positive, got {nearest}");
    }
    if value <= Decimal::ZERO {
        return Decimal::ZERO;
    }
    // (value / nearest).ceil() * nearest — but do it without losing precision
    let multiples = (value / nearest).ceil();
    multiples * nearest
}

/// Calculate markup: sell_price - buy_price.
///
/// Returns negative when sell < buy (valid — loss leader, clearance).
/// Panics if either price is negative (input error, not a business case).
pub fn calculate_markup(sell_price: Decimal, buy_price: Decimal) -> Decimal {
    if buy_price < Decimal::ZERO {
        panic!("negative buy price: {buy_price}");
    }
    if sell_price < Decimal::ZERO {
        panic!("negative sell price: {sell_price}");
    }
    sell_price - buy_price
}

/// Round to nearest whole krone (Norwegian retail: half away from zero).
///
/// Returns `(rounded, diff)` where `diff = rounded - amount`.
/// diff > 0 means we rounded up (customer pays more).
pub fn round_to_krone(amount: Decimal) -> (Decimal, Decimal) {
    let sign = if amount < Decimal::ZERO {
        Decimal::NEGATIVE_ONE
    } else {
        Decimal::ONE
    };
    let abs = amount.abs();
    let integer = abs.trunc();
    let frac = abs.fract();
    let rounded_abs = if frac >= Decimal::from_str_exact("0.50").unwrap() {
        integer + Decimal::ONE
    } else {
        integer
    };
    let rounded = rounded_abs * sign;
    let diff = rounded - amount;
    (rounded, diff)
}

/// Format a Decimal as a Norwegian currency string.
///
/// Examples: `15.50` → `"15,50 kr"`, `0` → `"0,00 kr"`,
/// `-5.50` → `"-5,50 kr"`, `12345.67` → `"12 345,67 kr"`.
pub fn format_currency(amount: Decimal) -> String {
    // Round to 2 decimals, then split into integer and fractional parts
    let rounded = amount.round_dp(2);
    let negative = rounded < Decimal::ZERO;
    let abs = rounded.abs();

    let integer = abs.trunc();
    let frac = (abs - integer).round_dp(2);

    // Format integer part with space as thousands separator
    let int_str = format!("{}", integer.normalize());
    let int_with_sep = insert_thousands_separator(&int_str);

    // Format fractional part as 2 digits
    let frac_val = frac.mantissa();
    let frac_str = format!("{:02}", frac_val);

    let body = if negative {
        format!("-{int_with_sep},{frac_str}")
    } else {
        format!("{int_with_sep},{frac_str}")
    };
    format!("{body} kr")
}

/// Insert space as thousands separator in a digit string.
/// e.g. "12345" → "12 345", "999" → "999".
fn insert_thousands_separator(digits: &str) -> String {
    let chars: Vec<char> = digits.chars().collect();
    let len = chars.len();
    let mut out = String::with_capacity(len + len / 3);
    for (i, c) in chars.iter().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(*c);
    }
    out
}

/// Parse a user-typed currency string into a Decimal.
///
/// Accepts:
/// - `"15,50"` or `"15.50"` (comma or period as decimal separator)
/// - `"15 kr"` or `"15,50 kr"` (optional ` kr` suffix)
/// - `"-5,50"` (negative)
/// - `"  10  "` (whitespace trimmed)
///
/// Rejects: `"abc"`, `""`, `"15,5,0"`.
pub fn parse_currency(input: &str) -> Result<Decimal, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::EmptyInput);
    }

    // Strip optional " kr" suffix (case-insensitive)
    let without_suffix = trimmed
        .strip_suffix(" kr")
        .or_else(|| trimmed.strip_suffix(" KR"))
        .or_else(|| trimmed.strip_suffix(" Kr"))
        .unwrap_or(trimmed)
        .trim();

    if without_suffix.is_empty() {
        return Err(ParseError::EmptyInput);
    }

    // Normalize comma → period for rust_decimal
    let normalized = without_suffix.replace(',', ".");

    // Reject multiple separators (e.g. "15,5,0" → "15.5.0")
    let period_count = normalized.matches('.').count();
    if period_count > 1 {
        return Err(ParseError::InvalidFormat(input.to_string()));
    }

    // Strip thousands separators (spaces)
    let cleaned = normalized.replace(' ', "");

    Decimal::from_str(&cleaned).map_err(|_| ParseError::InvalidFormat(input.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    // === round_up_to_nearest ===

    #[test]
    fn test_round_up_7_to_nearest_5_is_10() {
        assert_eq!(round_up_to_nearest(dec!(7.00), dec!(5.00)), dec!(10.00));
    }

    #[test]
    fn test_round_up_zero_stays_zero() {
        assert_eq!(round_up_to_nearest(Decimal::ZERO, dec!(5.00)), Decimal::ZERO);
    }

    #[test]
    fn test_round_up_already_on_multiple_stays() {
        assert_eq!(round_up_to_nearest(dec!(10.00), dec!(5.00)), dec!(10.00));
    }

    #[test]
    fn test_round_up_just_above_multiple_jumps_up() {
        // 5.01 is just above 5.00 — must round up to 10.00, not stay at 5.00
        assert_eq!(round_up_to_nearest(dec!(5.01), dec!(5.00)), dec!(10.00));
    }

    #[test]
    fn test_round_up_nearest_1_rounds_up_to_integer() {
        // nearest=1 means "round up to next whole krone"
        assert_eq!(round_up_to_nearest(dec!(7.50), dec!(1.00)), dec!(8.00));
    }

    #[test]
    #[should_panic(expected = "nearest must be positive")]
    fn test_round_up_nearest_zero_panics() {
        round_up_to_nearest(dec!(7.00), Decimal::ZERO);
    }

    // === calculate_markup ===

    #[test]
    fn test_markup_simple() {
        assert_eq!(calculate_markup(dec!(15.00), dec!(10.00)), dec!(5.00));
    }

    #[test]
    fn test_markup_zero_prices() {
        assert_eq!(calculate_markup(Decimal::ZERO, Decimal::ZERO), Decimal::ZERO);
    }

    #[test]
    fn test_markup_sell_below_buy_is_negative() {
        // Spec: negative markup is valid (loss leader, clearance)
        assert_eq!(calculate_markup(dec!(5.00), dec!(10.00)), dec!(-5.00));
    }

    #[test]
    #[should_panic(expected = "negative buy price")]
    fn test_markup_negative_buy_panics() {
        calculate_markup(dec!(15.00), dec!(-10.00));
    }

    #[test]
    #[should_panic(expected = "negative sell price")]
    fn test_markup_negative_sell_panics() {
        calculate_markup(dec!(-15.00), dec!(10.00));
    }

    // === round_to_krone ===

    #[test]
    fn test_round_to_krone_rounds_down() {
        // 15.49 → 15.00, diff = -0.49
        let (rounded, diff) = round_to_krone(dec!(15.49));
        assert_eq!(rounded, dec!(15.00));
        assert_eq!(diff, dec!(-0.49));
    }

    #[test]
    fn test_round_to_krone_rounds_up() {
        // 15.50 → 16.00 (half away from zero), diff = 0.50
        let (rounded, diff) = round_to_krone(dec!(15.50));
        assert_eq!(rounded, dec!(16.00));
        assert_eq!(diff, dec!(0.50));
    }

    #[test]
    fn test_round_to_krone_already_whole() {
        let (rounded, diff) = round_to_krone(dec!(15.00));
        assert_eq!(rounded, dec!(15.00));
        assert_eq!(diff, Decimal::ZERO);
    }

    #[test]
    fn test_round_to_krone_negative_rounds_away() {
        // -15.50 → -16.00 (half away from zero), diff = -0.50
        let (rounded, diff) = round_to_krone(dec!(-15.50));
        assert_eq!(rounded, dec!(-16.00));
        assert_eq!(diff, dec!(-0.50));
    }

    #[test]
    fn test_round_to_krone_returns_diff() {
        // Explicit diff check: 7.30 → 7.00, diff = -0.30
        let (rounded, diff) = round_to_krone(dec!(7.30));
        assert_eq!(rounded, dec!(7.00));
        assert_eq!(diff, dec!(-0.30));
    }

    // === format_currency ===

    #[test]
    fn test_format_currency_norwegian_comma() {
        assert_eq!(format_currency(dec!(15.50)), "15,50 kr");
    }

    #[test]
    fn test_format_currency_zero() {
        assert_eq!(format_currency(Decimal::ZERO), "0,00 kr");
    }

    #[test]
    fn test_format_currency_negative() {
        assert_eq!(format_currency(dec!(-5.50)), "-5,50 kr");
    }

    #[test]
    fn test_format_currency_large_with_thousands_sep() {
        assert_eq!(format_currency(dec!(12345.67)), "12 345,67 kr");
    }

    // === parse_currency ===

    #[test]
    fn test_parse_currency_accepts_comma() {
        assert_eq!(parse_currency("15,50").unwrap(), dec!(15.50));
    }

    #[test]
    fn test_parse_currency_accepts_period() {
        assert_eq!(parse_currency("15.50").unwrap(), dec!(15.50));
    }

    #[test]
    fn test_parse_currency_accepts_kr_suffix() {
        assert_eq!(parse_currency("15,50 kr").unwrap(), dec!(15.50));
    }

    #[test]
    fn test_parse_currency_rejects_garbage() {
        assert!(parse_currency("abc").is_err());
    }
}
