pub mod money;
pub mod users;
pub mod categories;
pub mod inventory;
pub mod transactions;
pub mod losses;
pub mod ledger;
pub mod migration;

use rust_decimal::Decimal;

/// Top-level state container — holds all kernel components.
pub struct Kernel {
    pub storage: inventory::Storage,
    pub users: users::UserList,
    pub categories: categories::CategoryDict,
    pub losses: losses::Losses,
    pub ledger: ledger::Ledger,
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
            admin_password: "admin".to_string(),
            glass_user_name: "glass".to_string(),
            glass_round_to: Decimal::from(5),
            backup_dir: None,
        }
    }

    /// Create a kernel pre-populated with test data.
    pub fn new_with_test_data() -> Self {
        let mut k = Self::new();
        k.users.add("ola", "ola@test.com");
        k.users.add("kari", "kari@test.com");

        let cola = k.storage.add_product("Cola", Decimal::from(10), Decimal::from(15), Decimal::ZERO);
        k.storage.add_lot(cola.id, Decimal::from(10), Decimal::from(15), 5);

        let snickers = k.storage.add_product("Snickers", Decimal::from(5), Decimal::from(10), Decimal::ZERO);
        k.storage.add_lot(snickers.id, Decimal::from(5), Decimal::from(10), 3);

        // Zero-stock product — should show as disabled "tom" button.
        let fanta = k.storage.add_product("Fanta", Decimal::from(10), Decimal::from(15), Decimal::ZERO);
        k.storage.add_lot(fanta.id, Decimal::from(10), Decimal::from(15), 0);

        k
    }
}
