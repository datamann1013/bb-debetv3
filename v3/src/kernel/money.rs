// Source of truth: v3/docs/testsuite.md > kernel::money
use rust_decimal::Decimal;

/// Round value up to the nearest multiple of `nearest`.
/// Used for glass user pricing (e.g. round up to nearest 5 kr).
pub fn round_up_to_nearest(value: Decimal, nearest: Decimal) -> Decimal {
    todo!()
}

/// Calculate markup: sell_price - buy_price.
/// Panics if buy_price is negative.
pub fn calculate_markup(sell_price: Decimal, buy_price: Decimal) -> Decimal {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::prelude::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_decimal_add_zero() {
        assert_eq!(dec!(10.50) + Decimal::ZERO, dec!(10.50));
    }

    #[test]
    fn test_decimal_add_negative() {
        assert_eq!(dec!(10.50) + dec!(-5.00), dec!(5.50));
    }

    #[test]
    fn test_decimal_subtract_negative() {
        assert_eq!(dec!(10.50) - dec!(-5.00), dec!(15.50));
    }

    #[test]
    fn test_decimal_max_precision() {
        let a = Decimal::from_str("0.000001").unwrap();
        let b = Decimal::from_str("0.000002").unwrap();
        assert_eq!(a + b, Decimal::from_str("0.000003").unwrap());
    }

    #[test]
    fn test_round_up_to_nearest_5() {
        // Spec: glass user avrunding — 7 kr rounds up to 10 kr
        assert_eq!(round_up_to_nearest(dec!(7.00), dec!(5.00)), dec!(10.00));
    }

    #[test]
    fn test_round_up_zero_stays_zero() {
        assert_eq!(round_up_to_nearest(Decimal::ZERO, dec!(5.00)), Decimal::ZERO);
    }

    #[test]
    fn test_round_up_already_rounded() {
        assert_eq!(round_up_to_nearest(dec!(10.00), dec!(5.00)), dec!(10.00));
    }

    #[test]
    fn test_markup_calculation() {
        // Spec: sell - buy = markup. 15 - 10 = 5
        assert_eq!(calculate_markup(dec!(15.00), dec!(10.00)), dec!(5.00));
    }

    #[test]
    fn test_markup_zero_prices() {
        assert_eq!(calculate_markup(Decimal::ZERO, Decimal::ZERO), Decimal::ZERO);
    }

    #[test]
    #[should_panic(expected = "negative buy price")]
    fn test_markup_negative_buy_price_rejected() {
        calculate_markup(dec!(15.00), dec!(-10.00));
    }
}
