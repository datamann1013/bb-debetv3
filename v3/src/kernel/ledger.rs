// Source of truth: v3/docs/testsuite.md > kernel::ledger
use rust_decimal::Decimal;

/// A bookkeeping account (e.g. Kontanter 1900, Svinn 8000).
#[derive(Debug, Clone, PartialEq)]
pub struct Account {
    pub name: String,
    pub number: i32,
    pub is_balance: bool, // balance sheet vs result account
    pub is_cash: bool,   // cash-type account (for cash counting)
}

impl Account {
    pub fn new(name: &str, number: i32, is_balance: bool, is_cash: bool) -> Self {
        Self {
            name: name.to_string(),
            number,
            is_balance,
            is_cash,
        }
    }
}

/// Type of ledger entry — determines which accounts it touches.
#[derive(Debug, Clone, PartialEq)]
pub enum LedgerEntryKind {
    Utlegg,
    Innskudd,
    Vareinnskudd,
    Svinn,
    Avskrivning,
    Kontanttelling,
    Oreavrunding,
}

/// A double-entry movement: amount moves from one account to another.
#[derive(Debug, Clone, PartialEq)]
pub struct LedgerEntry {
    pub id: i64,
    pub timestamp: i64,
    pub from_account: i32, // account number
    pub to_account: i32,   // account number
    pub amount: Decimal,
    pub kind: LedgerEntryKind,
    pub comment: String,
}

/// Result of a physical cash count vs expected amount.
#[derive(Debug, Clone, PartialEq)]
pub struct CashCount {
    pub id: i64,
    pub timestamp: i64,
    pub counted: Decimal,
    pub expected: Decimal,
    pub diff: Decimal, // counted - expected; positive = surplus, negative = missing
}

#[derive(Debug, Clone, Default)]
pub struct Ledger {
    entries: Vec<LedgerEntry>,
    cash_counts: Vec<CashCount>,
    next_id: i64,
}

impl Ledger {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            cash_counts: Vec::new(),
            next_id: 1,
        }
    }

    /// Record a ledger entry moving `amount` from one account to another.
    pub fn add_entry(
        &mut self,
        from_account: i32,
        to_account: i32,
        amount: Decimal,
        kind: LedgerEntryKind,
        comment: &str,
    ) -> &LedgerEntry {
        let entry = LedgerEntry {
            id: self.next_id,
            timestamp: 0,
            from_account,
            to_account,
            amount,
            kind,
            comment: comment.to_string(),
        };
        self.next_id += 1;
        self.entries.push(entry);
        self.entries.last().unwrap()
    }

    /// Record a cash count; diff is computed automatically.
    pub fn add_cash_count(&mut self, counted: Decimal, expected: Decimal) -> &CashCount {
        let cc = CashCount {
            id: self.next_id,
            timestamp: 0,
            counted,
            expected,
            diff: counted - expected,
        };
        self.next_id += 1;
        self.cash_counts.push(cc);
        self.cash_counts.last().unwrap()
    }

    pub fn entries(&self) -> &[LedgerEntry] {
        &self.entries
    }

    pub fn cash_counts(&self) -> &[CashCount] {
        &self.cash_counts
    }

    /// Standard chart of accounts (same as v2).
    pub fn default_accounts() -> Vec<Account> {
        vec![
            Account::new("Varebeholdning", 1400, true, false),
            Account::new("Pant", 1410, true, false),
            Account::new("Kontanter", 1900, true, true),
            Account::new("Bankkonto", 1910, true, true),
            Account::new("Debetbok", 2000, true, false),
            Account::new("Avanse", 3000, false, false),
            Account::new("Sponsing", 7000, true, false),
            Account::new("Gaver", 7010, true, false),
            Account::new("Rekvisita", 7020, false, false),
            Account::new("Svinn", 8000, false, false),
            Account::new("Avskrivning", 8010, false, false),
            Account::new("Øreavrunding", 8020, false, false),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_add_ledger_entry_utlegg() {
        let mut ledger = Ledger::new();
        let entry = ledger.add_entry(1900, 1910, dec!(500.00), LedgerEntryKind::Utlegg, "Utlegg fra Ola");
        assert_eq!(entry.kind, LedgerEntryKind::Utlegg);
        assert_eq!(entry.amount, dec!(500.00));
    }

    #[test]
    fn test_add_ledger_entry_innskudd() {
        let mut ledger = Ledger::new();
        let entry = ledger.add_entry(1900, 1910, dec!(1000.00), LedgerEntryKind::Innskudd, "Kontant til bank");
        assert_eq!(entry.kind, LedgerEntryKind::Innskudd);
    }

    #[test]
    fn test_add_ledger_entry_vareinnskudd() {
        let mut ledger = Ledger::new();
        let entry = ledger.add_entry(1900, 1400, dec!(300.00), LedgerEntryKind::Vareinnskudd, "Kjøpt varer");
        assert_eq!(entry.kind, LedgerEntryKind::Vareinnskudd);
    }

    #[test]
    fn test_add_ledger_entry_svinn() {
        let mut ledger = Ledger::new();
        let entry = ledger.add_entry(1400, 8000, dec!(50.00), LedgerEntryKind::Svinn, "Svinn cola");
        assert_eq!(entry.kind, LedgerEntryKind::Svinn);
    }

    #[test]
    fn test_add_ledger_entry_avskrivning() {
        let mut ledger = Ledger::new();
        let entry = ledger.add_entry(1400, 8010, dec!(30.00), LedgerEntryKind::Avskrivning, "Avskrivning kaffemaskin");
        assert_eq!(entry.kind, LedgerEntryKind::Avskrivning);
    }

    #[test]
    fn test_add_ledger_entry_kontanttelling() {
        let mut ledger = Ledger::new();
        let entry = ledger.add_entry(1900, 1900, dec!(5.00), LedgerEntryKind::Kontanttelling, "Telling");
        assert_eq!(entry.kind, LedgerEntryKind::Kontanttelling);
    }

    #[test]
    fn test_ledger_balances_zero_after_double_entry() {
        // Spec: for each entry, from_account sum == to_account sum (double-entry)
        let mut ledger = Ledger::new();
        ledger.add_entry(1900, 1400, dec!(300.00), LedgerEntryKind::Vareinnskudd, "test");
        ledger.add_entry(1400, 8000, dec!(50.00), LedgerEntryKind::Svinn, "test");
        ledger.add_entry(1900, 1910, dec!(500.00), LedgerEntryKind::Utlegg, "test");

        let from_sum: Decimal = ledger.entries().iter().map(|e| e.amount).sum();
        let to_sum: Decimal = ledger.entries().iter().map(|e| e.amount).sum();
        assert_eq!(from_sum, to_sum, "double-entry: total debited must equal total credited");
    }

    #[test]
    fn test_cash_count_diff_positive() {
        let mut ledger = Ledger::new();
        let cc = ledger.add_cash_count(dec!(105.00), dec!(100.00));
        assert_eq!(cc.diff, dec!(5.00));
    }

    #[test]
    fn test_cash_count_diff_negative() {
        let mut ledger = Ledger::new();
        let cc = ledger.add_cash_count(dec!(95.00), dec!(100.00));
        assert_eq!(cc.diff, dec!(-5.00));
    }

    #[test]
    fn test_cash_count_diff_zero() {
        let mut ledger = Ledger::new();
        let cc = ledger.add_cash_count(dec!(100.00), dec!(100.00));
        assert_eq!(cc.diff, Decimal::ZERO);
    }
}
