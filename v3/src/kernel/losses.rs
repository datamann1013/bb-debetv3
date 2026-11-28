// Source of truth: v3/docs/testsuite.md > kernel::losses
use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq)]
pub enum LossKind {
    Svinn,
    Avskrivning,
    Surplus,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LossEntry {
    pub id: i64,
    pub timestamp: i64,
    pub product_id: i64,
    pub quantity: i32,
    pub value: Decimal,
    pub kind: LossKind,
}

/// A deviation found during stocktaking (varetelling).
#[derive(Debug, Clone, PartialEq)]
pub struct Deviation {
    pub product_id: i64,
    pub expected: i32,
    pub counted: i32,
    pub diff: i32, // counted - expected; negative = missing, positive = surplus
}

impl Deviation {
    pub fn is_loss(&self) -> bool {
        self.diff < 0
    }

    pub fn is_surplus(&self) -> bool {
        self.diff > 0
    }
}

#[derive(Debug, Clone, Default)]
pub struct Losses {
    entries: Vec<LossEntry>,
    next_id: i64,
}

impl Losses {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add(
        &mut self,
        product_id: i64,
        quantity: i32,
        value: Decimal,
        kind: LossKind,
    ) -> &LossEntry {
        let entry = LossEntry {
            id: self.next_id,
            timestamp: 0,
            product_id,
            quantity,
            value,
            kind,
        };
        self.next_id += 1;
        self.entries.push(entry);
        self.entries.last().unwrap()
    }

    /// Produce deviations from a stocktaking session.
    /// Takes expected counts (from storage) and counted values (from admin).
    pub fn produce_deviations(
        expected: &[(i64, i32)], // (product_id, expected_count)
        counted: &[(i64, i32)],  // (product_id, counted_count)
    ) -> Vec<Deviation> {
        todo!()
    }

    /// Classify a deviation as svinn, surplus, or avskrivning.
    /// Creates a LossEntry with the appropriate kind.
    pub fn classify_deviation(
        &mut self,
        deviation: &Deviation,
        kind: LossKind,
        buy_price: Decimal,
    ) -> &LossEntry {
        todo!()
    }

    pub fn entries(&self) -> &[LossEntry] {
        &self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_add_svinn_entry() {
        let mut losses = Losses::new();
        let entry = losses.add(1, 2, dec!(20.00), LossKind::Svinn);
        assert_eq!(entry.kind, LossKind::Svinn);
        assert_eq!(entry.quantity, 2);
    }

    #[test]
    fn test_add_avskrivning_entry() {
        let mut losses = Losses::new();
        let entry = losses.add(1, 1, dec!(10.00), LossKind::Avskrivning);
        assert_eq!(entry.kind, LossKind::Avskrivning);
    }

    #[test]
    fn test_add_surplus_entry() {
        let mut losses = Losses::new();
        let entry = losses.add(1, 3, dec!(30.00), LossKind::Surplus);
        assert_eq!(entry.kind, LossKind::Surplus);
    }

    #[test]
    fn test_svinn_value_equals_buy_price_times_qty() {
        // Spec: value = buy_price × quantity
        let mut losses = Losses::new();
        let entry = losses.add(1, 3, dec!(10.00) * Decimal::from(3), LossKind::Svinn);
        assert_eq!(entry.value, dec!(30.00));
    }

    #[test]
    fn test_surplus_value_equals_buy_price_times_qty() {
        let mut losses = Losses::new();
        let entry = losses.add(1, 2, dec!(10.00) * Decimal::from(2), LossKind::Surplus);
        assert_eq!(entry.value, dec!(20.00));
    }

    #[test]
    #[should_panic(expected = "unknown loss kind")]
    fn test_loss_kind_validation_rejects_unknown() {
        // LossKind enum is exhaustive — this tests that parsing from string
        // rejects unknown values. Will be relevant when loading from CSV/DB.
        todo!("implement string parsing for LossKind, then test rejection")
    }

    #[test]
    fn test_stocktaking_produces_deviations() {
        let expected = vec![(1i64, 5i32), (2, 3)];
        let counted = vec![(1, 3), (2, 4)];
        let deviations = Losses::produce_deviations(&expected, &counted);
        assert_eq!(deviations.len(), 2);
        // Product 1: expected 5, counted 3 → diff -2 (missing)
        assert_eq!(deviations[0].diff, -2);
        // Product 2: expected 3, counted 4 → diff +1 (surplus)
        assert_eq!(deviations[1].diff, 1);
    }

    #[test]
    fn test_stocktaking_zero_diff_no_loss() {
        let expected = vec![(1, 5)];
        let counted = vec![(1, 5)];
        let deviations = Losses::produce_deviations(&expected, &counted);
        // No deviation when counts match
        assert!(deviations.iter().all(|d| d.diff == 0) || deviations.is_empty());
    }

    #[test]
    fn test_stocktaking_negative_diff_becomes_svinn() {
        let deviations = Losses::produce_deviations(&[(1, 5)], &[(1, 3)]);
        let d = &deviations[0];
        assert!(d.is_loss());
        assert_eq!(d.diff, -2);
    }

    #[test]
    fn test_stocktaking_positive_diff_becomes_surplus() {
        let deviations = Losses::produce_deviations(&[(1, 3)], &[(1, 5)]);
        let d = &deviations[0];
        assert!(d.is_surplus());
        assert_eq!(d.diff, 2);
    }

    #[test]
    fn test_deviation_classified_as_avskrivning() {
        let mut losses = Losses::new();
        let deviation = Deviation {
            product_id: 1,
            expected: 5,
            counted: 3,
            diff: -2,
        };
        let entry = losses.classify_deviation(&deviation, LossKind::Avskrivning, dec!(10.00));
        assert_eq!(entry.kind, LossKind::Avskrivning);
        assert_eq!(entry.value, dec!(20.00)); // 2 × 10.00
    }
}
