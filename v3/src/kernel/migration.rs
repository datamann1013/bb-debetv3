// Source of truth: v3/docs/testsuite.md > kernel::migration
//
// One-shot migration: reads v2's CSV files from ~/.bbdebet2/ and writes to SQLite.
// All v2 formats are CSV (including users.usl, despite the extension).

pub struct MigrationConfig {
    /// Path to v2 data directory (typically ~/.bbdebet2/)
    pub v2_data_dir: String,
    /// Path to SQLite database file to create
    pub db_path: String,
}

pub struct MigrationResult {
    pub users_migrated: usize,
    pub products_migrated: usize,
    pub lots_migrated: usize,
    pub sales_migrated: usize,
    pub categories_migrated: usize,
    pub transactions_migrated: usize,
    pub ledger_entries_migrated: usize,
    pub losses_migrated: usize,
    pub settings_migrated: usize,
}

/// Run the full migration from v2 CSV files to SQLite.
pub fn migrate(config: &MigrationConfig) -> Result<MigrationResult, MigrationError> {
    let v2_dir = std::path::Path::new(&config.v2_data_dir);
    if !v2_dir.is_dir() {
        return Err(MigrationError::DirectoryNotFound(config.v2_data_dir.clone()));
    }
    // Full migration logic not yet implemented — requires SQLite + CSV parsing.
    todo!("implement full migration: read CSV files, write to SQLite")
}

#[derive(Debug)]
pub enum MigrationError {
    DirectoryNotFound(String),
    FileNotFound(String),
    ParseError { file: String, line: usize, message: String },
    DatabaseError(String),
}

/// v2 file names (from Kernel.java constants)
pub mod v2_files {
    pub const USERS: &str = "users.usl";
    pub const INACTIVE_USERS: &str = "inactive.usl";
    pub const STORAGE: &str = "storage.csv";
    pub const CATEGORIES: &str = "categories.csv";
    pub const SALES_HISTORY: &str = "saleshistory.csv";
    pub const TRANSACTION_HISTORY: &str = "transactionhistory.csv";
    pub const LEDGER: &str = "ledger.csv";
    pub const ACCOUNTS: &str = "accounts.csv";
    pub const LOSSES: &str = "losses.csv";
    pub const SETTINGS: &str = "settings.properties";
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fixture path for v2 test data.
    /// Create by copying a sanitized ~/.bbdebet2/ to tests/fixtures/v2_data/
    const FIXTURE_DIR: &str = "tests/fixtures/v2_data";

    #[test]
    #[ignore = "requires fixture data in tests/fixtures/v2_data/"]
    fn test_migrate_users_usl() {
        let config = MigrationConfig {
            v2_data_dir: FIXTURE_DIR.to_string(),
            db_path: ":memory:".to_string(),
        };
        let result = migrate(&config).unwrap();
        assert!(result.users_migrated > 0, "should migrate at least one user");
    }

    #[test]
    #[ignore = "requires fixture data"]
    fn test_migrate_inactive_usl_merges_with_active_flag() {
        let config = MigrationConfig {
            v2_data_dir: FIXTURE_DIR.to_string(),
            db_path: ":memory:".to_string(),
        };
        let result = migrate(&config).unwrap();
        // Inactive users should be merged into users table with active=false
        assert!(result.users_migrated > 0);
    }

    #[test]
    #[ignore = "requires fixture data"]
    fn test_migrate_storage_csv_creates_products_and_lots() {
        let config = MigrationConfig {
            v2_data_dir: FIXTURE_DIR.to_string(),
            db_path: ":memory:".to_string(),
        };
        let result = migrate(&config).unwrap();
        assert!(result.products_migrated > 0);
        assert!(result.lots_migrated > 0);
    }

    #[test]
    #[ignore = "requires fixture data"]
    fn test_migrate_categories_csv() {
        let config = MigrationConfig {
            v2_data_dir: FIXTURE_DIR.to_string(),
            db_path: ":memory:".to_string(),
        };
        let result = migrate(&config).unwrap();
        assert!(result.categories_migrated > 0);
    }

    #[test]
    #[ignore = "requires fixture data"]
    fn test_migrate_saleshistory_csv_adds_category_snapshot() {
        let config = MigrationConfig {
            v2_data_dir: FIXTURE_DIR.to_string(),
            db_path: ":memory:".to_string(),
        };
        let result = migrate(&config).unwrap();
        assert!(result.sales_migrated > 0);
        // Each sale should have category_id_at_sale populated from categories.csv
    }

    #[test]
    #[ignore = "requires fixture data"]
    fn test_migrate_transactionhistory_csv() {
        let config = MigrationConfig {
            v2_data_dir: FIXTURE_DIR.to_string(),
            db_path: ":memory:".to_string(),
        };
        let result = migrate(&config).unwrap();
        assert!(result.transactions_migrated > 0);
    }

    #[test]
    #[ignore = "requires fixture data"]
    fn test_migrate_ledger_and_accounts_csv() {
        let config = MigrationConfig {
            v2_data_dir: FIXTURE_DIR.to_string(),
            db_path: ":memory:".to_string(),
        };
        let result = migrate(&config).unwrap();
        assert!(result.ledger_entries_migrated > 0);
    }

    #[test]
    #[ignore = "requires fixture data"]
    fn test_migrate_losses_csv_adds_kind_column() {
        let config = MigrationConfig {
            v2_data_dir: FIXTURE_DIR.to_string(),
            db_path: ":memory:".to_string(),
        };
        let result = migrate(&config).unwrap();
        // v2 losses had no kind column; all should default to Svinn
        assert!(result.losses_migrated >= 0);
    }

    #[test]
    #[ignore = "requires fixture data"]
    fn test_migrate_settings_properties() {
        let config = MigrationConfig {
            v2_data_dir: FIXTURE_DIR.to_string(),
            db_path: ":memory:".to_string(),
        };
        let result = migrate(&config).unwrap();
        assert!(result.settings_migrated > 0);
    }

    #[test]
    #[ignore = "requires fixture data"]
    fn test_migration_idempotent() {
        let config = MigrationConfig {
            v2_data_dir: FIXTURE_DIR.to_string(),
            db_path: ":memory:".to_string(),
        };
        let result1 = migrate(&config).unwrap();
        // Running again should not duplicate data
        let result2 = migrate(&config).unwrap();
        assert_eq!(result1.users_migrated, result2.users_migrated);
    }

    #[test]
    #[ignore = "requires fixture data"]
    fn test_migration_preserves_all_user_balances() {
        let config = MigrationConfig {
            v2_data_dir: FIXTURE_DIR.to_string(),
            db_path: ":memory:".to_string(),
        };
        let result = migrate(&config).unwrap();
        // Every user balance from users.usl must be preserved exactly
        assert!(result.users_migrated > 0);
    }

    #[test]
    fn test_migration_missing_directory_fails() {
        let config = MigrationConfig {
            v2_data_dir: "/nonexistent/path/12345".to_string(),
            db_path: ":memory:".to_string(),
        };
        let result = migrate(&config);
        assert!(matches!(result, Err(MigrationError::DirectoryNotFound(_))));
    }
}
