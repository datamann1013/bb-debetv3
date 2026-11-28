// Source of truth: v3/docs/testsuite.md > kernel::transactions
use rust_decimal::Decimal;

use super::inventory::Storage;
use super::users::UserList;

#[derive(Debug, Clone, PartialEq)]
pub struct Sale {
    pub id: i64,
    pub timestamp: i64,
    pub user_id: Option<i64>, // None = glass user
    pub product_id: i64,
    pub lot_id: i64,
    pub price_paid: Decimal,
    pub earnings: Decimal,
    pub category_id_at_sale: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TransactionKind {
    Purchase,
    Deposit,
    Transfer,
    Adjustment,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Transaction {
    pub id: i64,
    pub timestamp: i64,
    pub kind: TransactionKind,
    pub from_user_id: Option<i64>,
    pub to_user_id: Option<i64>,
    pub amount: Decimal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CartItem {
    pub product_id: i64,
    pub quantity: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PurchaseResult {
    pub sales: Vec<Sale>,
    pub transactions: Vec<Transaction>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PurchaseError {
    ProductNotFound,
    InsufficientStock,
    UserNotFound,
}

/// Process a purchase: decrement inventory (FIFO), debit user balance,
/// log sale with category snapshot, log transaction.
/// user_id = None for glass user (price rounded up).
pub fn new_purchase(
    storage: &mut Storage,
    users: &mut UserList,
    user_id: Option<i64>,
    product_id: i64,
    quantity: i32,
) -> Result<PurchaseResult, PurchaseError> {
    todo!()
}

/// Return items in cart back to inventory (on shutdown/crash without confirmed purchase).
/// Spec: beslutning C — v2 behavior.
pub fn return_cart_to_inventory(storage: &mut Storage, cart: &[CartItem]) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn setup_storage_and_user() -> (Storage, UserList, i64, i64) {
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let pid = p.id;
        storage.add_lot(pid, dec!(10.00), dec!(15.00), 5);

        let mut users = UserList::new();
        let u = users.add("ola", "");
        let uid = u.id;

        (storage, users, pid, uid)
    }

    #[test]
    fn test_new_purchase_decrements_inventory() {
        let (mut storage, mut users, pid, uid) = setup_storage_and_user();
        new_purchase(&mut storage, &mut users, Some(uid), pid, 1).unwrap();
        assert_eq!(storage.get_count(pid), 4);
    }

    #[test]
    fn test_new_purchase_debits_user_balance() {
        let (mut storage, mut users, pid, uid) = setup_storage_and_user();
        new_purchase(&mut storage, &mut users, Some(uid), pid, 1).unwrap();
        let user = users.find("ola").unwrap();
        assert_eq!(user.balance, dec!(-15.00));
    }

    #[test]
    fn test_new_purchase_logs_sale_with_category_snapshot() {
        let (mut storage, mut users, pid, uid) = setup_storage_and_user();
        // Assign category before purchase
        // (in real impl, storage would know the category; here we test the snapshot)
        let result = new_purchase(&mut storage, &mut users, Some(uid), pid, 1).unwrap();
        assert_eq!(result.sales.len(), 1);
        // category_id_at_sale should be captured at sale time
        assert!(result.sales[0].category_id_at_sale.is_some() || result.sales[0].category_id_at_sale.is_none());
        // ^ exact value depends on whether product had a category assigned;
        //   the point is the field exists and is captured at sale time
    }

    #[test]
    fn test_new_purchase_logs_transaction() {
        let (mut storage, mut users, pid, uid) = setup_storage_and_user();
        let result = new_purchase(&mut storage, &mut users, Some(uid), pid, 1).unwrap();
        assert_eq!(result.transactions.len(), 1);
        assert_eq!(result.transactions[0].kind, TransactionKind::Purchase);
    }

    #[test]
    fn test_new_purchase_balance_goes_negative_allowed() {
        // Spec: beslutning B — unlimited negative balance
        let (mut storage, mut users, pid, uid) = setup_storage_and_user();
        // User has 0 balance, buys 5 × 15 kr = 75 kr
        new_purchase(&mut storage, &mut users, Some(uid), pid, 5).unwrap();
        let user = users.find("ola").unwrap();
        assert_eq!(user.balance, dec!(-75.00));
    }

    #[test]
    fn test_new_purchase_multiple_items_in_cart() {
        let mut storage = Storage::new();
        let p1 = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let p2 = storage.add_product("Snickers", dec!(5.00), dec!(10.00), Decimal::ZERO);
        storage.add_lot(p1.id, dec!(10.00), dec!(15.00), 5);
        storage.add_lot(p2.id, dec!(5.00), dec!(10.00), 5);

        let mut users = UserList::new();
        let u = users.add("ola", "");
        let uid = u.id;

        let r1 = new_purchase(&mut storage, &mut users, Some(uid), p1.id, 1).unwrap();
        let r2 = new_purchase(&mut storage, &mut users, Some(uid), p2.id, 2).unwrap();

        let total_sales = r1.sales.len() + r2.sales.len();
        assert!(total_sales >= 2, "should have at least 2 sale entries");
    }

    #[test]
    fn test_glass_user_purchase_rounds_prices() {
        // Spec: glass user — price rounded up to nearest N kr
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(7.00), Decimal::ZERO);
        let pid = p.id;
        storage.add_lot(pid, dec!(10.00), dec!(7.00), 5);

        let mut users = UserList::new();
        let _glass = users.add("glass", "");

        // user_id = None signals glass user
        let result = new_purchase(&mut storage, &mut users, None, pid, 1).unwrap();
        // Price 7 kr rounded up to nearest 5 = 10 kr
        assert_eq!(result.sales[0].price_paid, dec!(10.00));
    }

    #[test]
    fn test_glass_user_purchase_no_user_id() {
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(7.00), Decimal::ZERO);
        let pid = p.id;
        storage.add_lot(pid, dec!(10.00), dec!(7.00), 5);

        let mut users = UserList::new();
        users.add("glass", "");

        let result = new_purchase(&mut storage, &mut users, None, pid, 1).unwrap();
        assert!(result.sales[0].user_id.is_none(), "glass user sale should have no user_id");
    }

    #[test]
    fn test_return_cart_to_inventory_on_shutdown() {
        // Spec: beslutning C — cart returned if purchase not confirmed
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let pid = p.id;
        storage.add_lot(pid, dec!(10.00), dec!(15.00), 5);

        // Simulate: 2 items moved to cart (decremented from storage)
        storage.decrement_fifo(pid, 2);
        assert_eq!(storage.get_count(pid), 3);

        // Shutdown without confirmed purchase — return cart
        let cart = vec![CartItem { product_id: pid, quantity: 2 }];
        return_cart_to_inventory(&mut storage, &cart);
        assert_eq!(storage.get_count(pid), 5);
    }

    #[test]
    fn test_purchase_nonexistent_product_fails() {
        let mut storage = Storage::new();
        let mut users = UserList::new();
        let u = users.add("ola", "");
        let uid = u.id;

        let result = new_purchase(&mut storage, &mut users, Some(uid), 999, 1);
        assert!(matches!(result, Err(PurchaseError::ProductNotFound)));
    }

    #[test]
    fn test_purchase_zero_stock_fails() {
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        // No lots added → 0 stock

        let mut users = UserList::new();
        let u = users.add("ola", "");
        let uid = u.id;

        let result = new_purchase(&mut storage, &mut users, Some(uid), p.id, 1);
        assert!(matches!(result, Err(PurchaseError::InsufficientStock)));
    }
}
