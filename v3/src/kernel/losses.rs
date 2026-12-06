// Source of truth: v3/docs/testsuite.md > kernel::losses
use rust_decimal::Decimal;
use std::str::FromStr;

/// Type of loss: svinn (theft/damage), avskrivning (depreciation), surplus (extra found).
#[derive(Debug, Clone, PartialEq)]
pub enum LossKind {
    Svinn,
    Avskrivning,
    Surplus,
}

impl LossKind {
    /// Parse a loss kind from a string (for CSV/DB loading).
    pub fn from_str_or_panic(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "svinn" => LossKind::Svinn,
            "avskrivning" => LossKind::Avskrivning,
            "surplus" => LossKind::Surplus,
            other => panic!("unknown loss kind: {other}"),
        }
    }
}

impl FromStr for LossKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "svinn" => Ok(LossKind::Svinn),
            "avskrivning" => Ok(LossKind::Avskrivning),
            "surplus" => Ok(LossKind::Surplus),
            other => Err(format!("unknown loss kind: {other}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LossEntry {
    pub id: i64,
    pub timestamp: i64,
    pub product_id: i64,
    pub quantity: i32,
    pub value: Decimal, // buy_price × quantity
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

    /// Add a loss entry directly (used by direct svinn/avskrivning registration,
    /// not via stocktaking).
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
    /// Matches counted values against expected by product_id.
    /// Products in expected but not in counted are assumed counted as 0.
    pub fn produce_deviations(
        expected: &[(i64, i32)],
        counted: &[(i64, i32)],
    ) -> Vec<Deviation> {
        expected
            .iter()
            .map(|&(pid, exp)| {
                // Look up counted value; missing = 0 (product wasn't counted).
                let cnt = counted
                    .iter()
                    .find(|(c_pid, _)| *c_pid == pid)
                    .map(|(_, c)| *c)
                    .unwrap_or(0);
                Deviation {
                    product_id: pid,
                    expected: exp,
                    counted: cnt,
                    diff: cnt - exp,
                }
            })
            .collect()
    }

    /// Classify a deviation as svinn, surplus, or avskrivning.
    /// Value is computed as buy_price × |diff|.
    pub fn classify_deviation(
        &mut self,
        deviation: &Deviation,
        kind: LossKind,
        buy_price: Decimal,
    ) -> &LossEntry {
        let quantity = deviation.diff.abs();
        let value = buy_price * Decimal::from(quantity);
        self.add(deviation.product_id, quantity, value, kind)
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
        // String parsing must reject unknown loss kinds.
        LossKind::from_str_or_panic("tyveri");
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
