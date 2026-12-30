pub mod money;
pub mod users;
pub mod categories;
pub mod inventory;
pub mod transactions;
pub mod losses;
pub mod ledger;
pub mod migration;

use rust_decimal::Decimal;

use transactions::{Sale, Transaction};

/// Top-level state container — holds all kernel components.
pub struct Kernel {
    pub storage: inventory::Storage,
    pub users: users::UserList,
    pub categories: categories::CategoryDict,
    pub losses: losses::Losses,
    pub ledger: ledger::Ledger,
    pub sales: Vec<Sale>,
    pub transactions_log: Vec<Transaction>,
    pub admin_password: String,
    pub glass_user_name: String,
    pub glass_round_to: Decimal,
    pub backup_dir: Option<String>,
}

impl Kernel {
    pub fn new() -> Self {
        Self {
            storage: inventory::Storage::new(),
            users: users::UserList::new(),
            categories: categories::CategoryDict::new(),
            losses: losses::Losses::new(),
            ledger: ledger::Ledger::new(),
            sales: Vec::new(),
            transactions_log: Vec::new(),
            admin_password: "admin".to_string(),
            glass_user_name: "glass".to_string(),
            glass_round_to: Decimal::from(5),
            backup_dir: None,
        }
    }

    /// Record a completed purchase — append sales + transactions to history.
    pub fn record_purchase(&mut self, result: transactions::PurchaseResult) {
        self.sales.extend(result.sales);
        self.transactions_log.extend(result.transactions);
    }

    /// Assign a product to a category (or None), keeping Product.category_id
    /// and the CategoryDict name-mapping in sync. The product id is what the
    /// purchase snapshot reads — both must be updated together.
    /// Rejects category ids that don't exist (returns false, no partial state).
    pub fn assign_product_category(&mut self, product_id: i64, category_id: Option<i64>) -> bool {
        if let Some(cid) = category_id {
            if !self.categories.list_all().iter().any(|c| c.id == cid) {
                return false;
            }
        }
        let Some(product) = self.storage.find_product_by_id(product_id) else {
            return false;
        };
        let name = product.name.clone();
        if !self.storage.set_product_category(product_id, category_id) {
            return false;
        }
        match category_id {
            Some(cid) => self.categories.assign_product_to_category(&name, cid),
            None => self.categories.unassign_product(&name),
        }
        true
    }

    /// Delete a category and clear the category id on all products that use
    /// it — products become uncategorized. Sales history keeps its snapshots.
    pub fn delete_category(&mut self, category_id: i64) -> bool {
        let Some(cat) = self
            .categories
            .list_all()
            .iter()
            .find(|c| c.id == category_id)
            .cloned()
        else {
            return false;
        };
        self.categories.delete_category(&cat);
        let affected: Vec<i64> = self
            .storage
            .get_products()
            .iter()
            .filter(|p| p.category_id == Some(category_id))
            .map(|p| p.id)
            .collect();
        for pid in affected {
            self.storage.set_product_category(pid, None);
        }
        true
    }

    /// Adjust a user's balance and log an Adjustment transaction so the change
    /// is recorded in the transaction log (for history/export). Returns false
    /// if the user doesn't exist.
    pub fn adjust_user_balance(&mut self, user_id: i64, delta: Decimal, reason: &str) -> bool {
        if self.users.find_by_id(user_id).is_none() {
            return false;
        }
        self.users.adjust_balance(user_id, delta, reason);
        self.transactions_log.push(transactions::new_adjustment(user_id, delta));
        true
    }

    /// Rename a product / change pant, remapping the CategoryDict (keyed by
    /// product name) when the name changes. Returns false if not found.
    pub fn update_product(&mut self, product_id: i64, name: &str, pant: Decimal) -> bool {
        let Some(product) = self.storage.find_product_by_id(product_id) else {
            return false;
        };
        let old_name = product.name.clone();
        if !self.storage.update_product(product_id, name, pant) {
            return false;
        }
        if old_name != name {
            self.categories.rename_product(&old_name, name);
        }
        true
    }

    /// Recent sales for a user, newest first.
    pub fn recent_sales_for_user(&self, uid: i64, limit: usize) -> Vec<&Sale> {
        self.sales
            .iter()
            .rev()
            .filter(|s| s.user_id == Some(uid))
            .take(limit)
            .collect()
    }

    /// Top N most-bought product IDs for a user (favorites).
    pub fn favorite_product_ids_for_user(&self, uid: i64, limit: usize) -> Vec<i64> {
        use std::collections::HashMap;
        let mut counts: HashMap<i64, usize> = HashMap::new();
        for sale in &self.sales {
            if sale.user_id == Some(uid) {
                *counts.entry(sale.product_id).or_default() += 1;
            }
        }
        let mut sorted: Vec<_> = counts.into_iter().collect();
        sorted.sort_by(|a, b| b.1.cmp(&a.1));
        sorted.into_iter().take(limit).map(|(pid, _)| pid).collect()
    }

    /// Create a kernel pre-populated with test data.
    pub fn new_with_test_data() -> Self {
        let mut k = Self::new();
        k.users.add("ola", "ola@test.com");
        k.users.add("kari", "kari@test.com");

        // Categories with colors.
        let drikke = k.categories.create_category("Drikke", "#3b82f6");
        let snacks = k.categories.create_category("Snacks", "#f59e0b");

        let cola = k.storage.add_product("Cola", Decimal::from(10), Decimal::from(15), Decimal::ZERO);
        k.storage.add_lot(cola.id, Decimal::from(10), Decimal::from(15), 5);
        k.assign_product_category(cola.id, Some(drikke.id));

        let snickers = k.storage.add_product("Snickers", Decimal::from(5), Decimal::from(10), Decimal::ZERO);
        k.storage.add_lot(snickers.id, Decimal::from(5), Decimal::from(10), 3);
        k.assign_product_category(snickers.id, Some(snacks.id));

        // Zero-stock product — should show as disabled "tom" button.
        let fanta = k.storage.add_product("Fanta", Decimal::from(10), Decimal::from(15), Decimal::ZERO);
        k.storage.add_lot(fanta.id, Decimal::from(10), Decimal::from(15), 0);
        k.assign_product_category(fanta.id, Some(drikke.id));

        // Sales history for ola — Cola ×3, Snickers ×1 — so Cola is a favorite.
        let uid = k.users.find("ola").unwrap().id;
        let cola_id = k.storage.find_product("Cola").unwrap().id;
        let snickers_id = k.storage.find_product("Snickers").unwrap().id;
        let Kernel { storage, users, sales, transactions_log, .. } = &mut k;
        for _ in 0..3 {
            let r = transactions::new_purchase(storage, users, Some(uid), cola_id, 1).unwrap();
            sales.extend(r.sales);
            transactions_log.extend(r.transactions);
        }
        let r = transactions::new_purchase(storage, users, Some(uid), snickers_id, 1).unwrap();
        sales.extend(r.sales);
        transactions_log.extend(r.transactions);

        k
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    #[test]
    fn test_assign_product_category_syncs_storage_and_dict() {
        let mut k = Kernel::new();
        let cat = k.categories.create_category("Drikke", "#3b82f6");
        let p = k.storage.add_product("Cola", dec!(10), dec!(15), Decimal::ZERO);
        let pid = p.id;

        assert!(k.assign_product_category(pid, Some(cat.id)));
        assert_eq!(k.storage.find_product_by_id(pid).unwrap().category_id, Some(cat.id));
        assert!(k.categories.get_product_category("Cola").is_some());

        // Unassign clears both.
        assert!(k.assign_product_category(pid, None));
        assert_eq!(k.storage.find_product_by_id(pid).unwrap().category_id, None);
        assert!(k.categories.get_product_category("Cola").is_none());
    }

    #[test]
    fn test_update_product_renames_and_remaps_category() {
        let mut k = Kernel::new();
        let cat = k.categories.create_category("Drikke", "#3b82f6");
        let p = k.storage.add_product("Cola", dec!(10), dec!(15), Decimal::ZERO);
        let pid = p.id;
        k.assign_product_category(pid, Some(cat.id));

        assert!(k.update_product(pid, "Cola Zero", dec!(2.50)));
        let updated = k.storage.find_product_by_id(pid).unwrap();
        assert_eq!(updated.name, "Cola Zero");
        assert_eq!(updated.pant, dec!(2.50));
        // The dict is keyed by product name — mapping must follow the rename.
        assert!(k.categories.get_product_category("Cola").is_none());
        assert_eq!(k.categories.get_product_category("Cola Zero").unwrap().id, cat.id);
    }

    #[test]
    fn test_purchase_records_category_snapshot() {
        // Regression: Sale.category_id_at_sale must come from Product.category_id.
        let mut k = Kernel::new_with_test_data();
        let uid = k.users.find("kari").unwrap().id;
        let cola_id = k.storage.find_product("Cola").unwrap().id;
        let expected_cat = k.storage.find_product("Cola").unwrap().category_id;

        let Kernel { storage, users, .. } = &mut k;
        let result = transactions::new_purchase(storage, users, Some(uid), cola_id, 1).unwrap();
        assert_eq!(result.sales[0].category_id_at_sale, expected_cat);
        assert!(result.sales[0].category_id_at_sale.is_some(), "test data product must have a category");
    }

    #[test]
    fn test_adjust_user_balance_adjusts_and_logs() {
        let mut k = Kernel::new_with_test_data();
        let uid = k.users.find("kari").unwrap().id;

        assert!(k.adjust_user_balance(uid, dec!(50.00), "innskudd"));
        assert_eq!(k.users.find_by_id(uid).unwrap().balance, dec!(50.00));
        let tx = k.transactions_log.last().unwrap();
        assert_eq!(tx.kind, transactions::TransactionKind::Adjustment);
        assert_eq!(tx.to_user_id, Some(uid));
        assert_eq!(tx.amount, dec!(50.00));

        assert!(!k.adjust_user_balance(999, dec!(10.00), "x"), "unknown user must fail");
    }

    #[test]
    fn test_assign_to_missing_category_rejected() {
        let mut k = Kernel::new_with_test_data();
        let cola_id = k.storage.find_product("Cola").unwrap().id;
        let before = k.storage.find_product("Cola").unwrap().category_id;

        assert!(!k.assign_product_category(cola_id, Some(999)), "bogus category id must be rejected");
        assert_eq!(k.storage.find_product("Cola").unwrap().category_id, before, "state must be untouched");
    }

    #[test]
    fn test_delete_category_clears_product_category_id() {
        // Snickers (id 2) uses category Snacks (id 2) in test data.
        let mut k = Kernel::new_with_test_data();
        let snacks_id = k.categories.list_all().iter().find(|c| c.name == "Snacks").unwrap().id;

        assert!(k.delete_category(snacks_id));
        let snickers = k.storage.find_product("Snickers").unwrap();
        assert_eq!(snickers.category_id, None, "product must become uncategorized");
        assert!(k.categories.get_product_category("Snickers").is_none(), "dict mapping must be gone");
        assert!(!k.categories.list_all().iter().any(|c| c.id == snacks_id));
        assert!(!k.delete_category(999), "unknown category must fail");
    }
}
