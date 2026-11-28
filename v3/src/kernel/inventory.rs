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
        buy_price: Decimal,
        sell_price: Decimal,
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

    /// Decrement inventory using FIFO (oldest lot first).
    /// Returns the lot IDs that were used.
    pub fn decrement_fifo(&mut self, product_id: i64, quantity: i32) -> Vec<i64> {
        todo!()
    }

    pub fn get_total_sell_value(&self) -> Decimal {
        todo!()
    }

    pub fn get_total_buy_value(&self) -> Decimal {
        todo!()
    }

    pub fn get_total_markup(&self) -> Decimal {
        todo!()
    }

    pub fn archive_product(&mut self, product_id: i64) {
        todo!()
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
}
