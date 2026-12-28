// Source of truth: v3/docs/testsuite.md > kernel::inventory
use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub category_id: Option<i64>,
    pub pant: Decimal,
    pub archived: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InventoryLot {
    pub id: i64,
    pub product_id: i64,
    pub buy_price: Decimal,
    pub sell_price: Decimal,
    pub count: i32,
    pub created_at: i64,
}

#[derive(Debug, Clone, Default)]
pub struct Storage {
    products: Vec<Product>,
    lots: Vec<InventoryLot>,
    next_product_id: i64,
    next_lot_id: i64,
}

impl Storage {
    pub fn new() -> Self {
        Self {
            products: Vec::new(),
            lots: Vec::new(),
            next_product_id: 1,
            next_lot_id: 1,
        }
    }

    pub fn add_product(
        &mut self,
        name: &str,
        _buy_price: Decimal,
        _sell_price: Decimal,
        pant: Decimal,
    ) -> Product {
        let product = Product {
            id: self.next_product_id,
            name: name.to_string(),
            category_id: None,
            pant,
            archived: false,
        };
        self.next_product_id += 1;
        self.products.push(product.clone());
        product
    }

    pub fn add_lot(
        &mut self,
        product_id: i64,
        buy_price: Decimal,
        sell_price: Decimal,
        count: i32,
    ) -> InventoryLot {
        let lot = InventoryLot {
            id: self.next_lot_id,
            product_id,
            buy_price,
            sell_price,
            count,
            created_at: 0,
        };
        self.next_lot_id += 1;
        self.lots.push(lot.clone());
        lot
    }

    pub fn get_count(&self, product_id: i64) -> i32 {
        self.lots
            .iter()
            .filter(|l| l.product_id == product_id)
            .map(|l| l.count)
            .sum()
    }

    pub fn get_products(&self) -> &[Product] {
        &self.products
    }

    pub fn find_product(&self, name: &str) -> Option<&Product> {
        self.products.iter().find(|p| p.name == name)
    }

    /// Find a product by id.
    pub fn find_product_by_id(&self, product_id: i64) -> Option<&Product> {
        self.products.iter().find(|p| p.id == product_id)
    }

    /// Find the oldest non-empty lot for a product (for reading its prices).
    pub fn first_lot_for_product(&self, product_id: i64) -> Option<&InventoryLot> {
        self.lots
            .iter()
            .filter(|l| l.product_id == product_id && l.count > 0)
            .min_by(|a, b| a.created_at.cmp(&b.created_at).then(a.id.cmp(&b.id)))
    }

    /// Find the newest lot for a product regardless of remaining count (for display after sellout).
    pub fn latest_lot_for_product(&self, product_id: i64) -> Option<&InventoryLot> {
        self.lots
            .iter()
            .filter(|l| l.product_id == product_id)
            .max_by(|a, b| a.created_at.cmp(&b.created_at).then(a.id.cmp(&b.id)))
    }

    /// Add count back to a product's newest lot (for cart return).
    pub fn add_to_newest_lot(&mut self, product_id: i64, count: i32) {
        if let Some(lot) = self.lots.iter_mut()
            .filter(|l| l.product_id == product_id)
            .max_by(|a, b| a.created_at.cmp(&b.created_at).then(a.id.cmp(&b.id)))
        {
            lot.count += count;
        }
    }

    /// All lots for a product, sorted oldest-first (FIFO order).
    /// Includes empty lots — admin views show the full lot history.
    pub fn lots_for_product(&self, product_id: i64) -> Vec<&InventoryLot> {
        let mut lots: Vec<&InventoryLot> = self
            .lots
            .iter()
            .filter(|l| l.product_id == product_id)
            .collect();
        lots.sort_by(|a, b| {
            a.created_at
                .cmp(&b.created_at)
                .then(a.id.cmp(&b.id))
        });
        lots
    }

    /// Rename a product and/or change its pant. Returns false if not found.
    /// Category mapping (keyed by name) is kept in sync by `Kernel::update_product`.
    pub fn update_product(&mut self, product_id: i64, name: &str, pant: Decimal) -> bool {
        if let Some(product) = self.products.iter_mut().find(|p| p.id == product_id) {
            product.name = name.to_string();
            product.pant = pant;
            true
        } else {
            false
        }
    }

    /// Set a product's category id (kept in sync with CategoryDict by Kernel).
    pub fn set_product_category(&mut self, product_id: i64, category_id: Option<i64>) -> bool {
        if let Some(product) = self.products.iter_mut().find(|p| p.id == product_id) {
            product.category_id = category_id;
            true
        } else {
            false
        }
    }

    /// Decrement inventory using FIFO (oldest lot first).
    /// Returns the lot IDs that were used. Panics if insufficient stock —
    /// the caller must check stock before calling.
    pub fn decrement_fifo(&mut self, product_id: i64, quantity: i32) -> Vec<i64> {
        let available = self.get_count(product_id);
        if available < quantity {
            panic!("insufficient stock for product {product_id}: have {available}, need {quantity}");
        }

        let mut remaining = quantity;
        let mut used = Vec::new();

        // Walk lots oldest-first, draining each until demand is met.
        for lot in self.lots.iter_mut().filter(|l| l.product_id == product_id && l.count > 0) {
            if remaining == 0 {
                break;
            }
            let take = remaining.min(lot.count);
            lot.count -= take;
            remaining -= take;
            used.push(lot.id);
        }

        used
    }

    /// Total sell value of all stock on hand (count × sell_price per lot).
    pub fn get_total_sell_value(&self) -> Decimal {
        self.lots
            .iter()
            .map(|l| l.sell_price * Decimal::from(l.count))
            .sum()
    }

    /// Total buy value of all stock on hand (count × buy_price per lot).
    pub fn get_total_buy_value(&self) -> Decimal {
        self.lots
            .iter()
            .map(|l| l.buy_price * Decimal::from(l.count))
            .sum()
    }

    /// Total potential markup of all stock on hand.
    pub fn get_total_markup(&self) -> Decimal {
        self.lots
            .iter()
            .map(|l| (l.sell_price - l.buy_price) * Decimal::from(l.count))
            .sum()
    }

    /// Archive a product — hides it from kiosk view but keeps it in history.
    pub fn archive_product(&mut self, product_id: i64) {
        if let Some(product) = self.products.iter_mut().find(|p| p.id == product_id) {
            product.archived = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn setup_cola(storage: &mut Storage, count: i32) -> i64 {
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let pid = p.id;
        storage.add_lot(pid, dec!(10.00), dec!(15.00), count);
        pid
    }

    #[test]
    fn test_fifo_decrement_single_lot() {
        let mut storage = Storage::new();
        let pid = setup_cola(&mut storage, 5);
        let used = storage.decrement_fifo(pid, 2);
        assert_eq!(storage.get_count(pid), 3);
        assert_eq!(used.len(), 1);
    }

    #[test]
    fn test_fifo_decrement_across_lots() {
        // Spec: oldest lot emptied first, then moves to next
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let pid = p.id;
        storage.add_lot(pid, dec!(10.00), dec!(15.00), 3); // oldest
        storage.add_lot(pid, dec!(12.00), dec!(17.00), 3); // newer
        let used = storage.decrement_fifo(pid, 5);
        // Should empty first lot (3), take 2 from second
        assert_eq!(storage.get_count(pid), 1);
        assert!(used.len() >= 2, "should span both lots");
    }

    #[test]
    fn test_fifo_decrement_partial_lot() {
        let mut storage = Storage::new();
        let pid = setup_cola(&mut storage, 5);
        storage.decrement_fifo(pid, 2);
        assert_eq!(storage.get_count(pid), 3);
    }

    #[test]
    fn test_fifo_lot_exactly_emptied() {
        let mut storage = Storage::new();
        let pid = setup_cola(&mut storage, 3);
        storage.decrement_fifo(pid, 3);
        assert_eq!(storage.get_count(pid), 0);
    }

    #[test]
    fn test_add_lot_increases_count() {
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let pid = p.id;
        storage.add_lot(pid, dec!(10.00), dec!(15.00), 3);
        assert_eq!(storage.get_count(pid), 3);
        storage.add_lot(pid, dec!(12.00), dec!(17.00), 2);
        assert_eq!(storage.get_count(pid), 5);
    }

    #[test]
    fn test_add_lot_same_product_different_price() {
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let pid = p.id;
        let lot1 = storage.add_lot(pid, dec!(10.00), dec!(15.00), 3);
        let lot2 = storage.add_lot(pid, dec!(12.00), dec!(17.00), 3);
        assert_ne!(lot1.buy_price, lot2.buy_price);
        assert_ne!(lot1.sell_price, lot2.sell_price);
    }

    #[test]
    fn test_get_total_sell_value_multiple_lots() {
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let pid = p.id;
        storage.add_lot(pid, dec!(10.00), dec!(15.00), 3); // 3 × 15 = 45
        storage.add_lot(pid, dec!(12.00), dec!(17.00), 2); // 2 × 17 = 34
        assert_eq!(storage.get_total_sell_value(), dec!(79.00));
    }

    #[test]
    fn test_get_total_buy_value_multiple_lots() {
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let pid = p.id;
        storage.add_lot(pid, dec!(10.00), dec!(15.00), 3); // 3 × 10 = 30
        storage.add_lot(pid, dec!(12.00), dec!(17.00), 2); // 2 × 12 = 24
        assert_eq!(storage.get_total_buy_value(), dec!(54.00));
    }

    #[test]
    fn test_zero_count_product_not_removed() {
        // Spec: pain point #6 — product at 0 count must persist
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let pid = p.id;
        storage.add_lot(pid, dec!(10.00), dec!(15.00), 3);
        storage.decrement_fifo(pid, 3);
        assert_eq!(storage.get_count(pid), 0);
        // Product must still exist in the product list
        assert!(storage.get_products().iter().any(|p| p.id == pid));
    }

    #[test]
    fn test_archived_product_excluded_from_kiosk_view() {
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let pid = p.id;
        storage.archive_product(pid);
        let active: Vec<_> = storage.get_products().iter().filter(|p| !p.archived).collect();
        assert!(active.iter().all(|p| p.id != pid));
    }

    #[test]
    fn test_latest_lot_survives_sellout() {
        let mut storage = Storage::new();
        let pid = setup_cola(&mut storage, 2);
        storage.decrement_fifo(pid, 2);
        assert!(storage.first_lot_for_product(pid).is_none());
        assert!(storage.latest_lot_for_product(pid).is_some());
    }

    #[test]
    fn test_lots_for_product_oldest_first_includes_empty() {
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let pid = p.id;
        storage.add_lot(pid, dec!(10.00), dec!(15.00), 3);
        storage.add_lot(pid, dec!(12.00), dec!(17.00), 2);
        storage.decrement_fifo(pid, 3); // empties the first lot
        let lots = storage.lots_for_product(pid);
        assert_eq!(lots.len(), 2, "empty lots must still be listed");
        assert_eq!(lots[0].buy_price, dec!(10.00), "oldest lot first");
        assert_eq!(lots[0].count, 0);
    }

    #[test]
    fn test_update_product_renames_and_sets_pant() {
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let pid = p.id;
        assert!(storage.update_product(pid, "Cola Zero", dec!(2.50)));
        let updated = storage.find_product_by_id(pid).unwrap();
        assert_eq!(updated.name, "Cola Zero");
        assert_eq!(updated.pant, dec!(2.50));
        assert!(!storage.update_product(999, "X", Decimal::ZERO));
    }

    #[test]
    fn test_set_product_category() {
        let mut storage = Storage::new();
        let p = storage.add_product("Cola", dec!(10.00), dec!(15.00), Decimal::ZERO);
        let pid = p.id;
        assert!(storage.set_product_category(pid, Some(7)));
        assert_eq!(storage.find_product_by_id(pid).unwrap().category_id, Some(7));
        assert!(storage.set_product_category(pid, None));
        assert_eq!(storage.find_product_by_id(pid).unwrap().category_id, None);
    }
}
