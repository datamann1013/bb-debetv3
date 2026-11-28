// Source of truth: v3/docs/testsuite.md > Integrasjonstester (HTTP)
//
// These tests run against the axum HTTP app with a temp SQLite file.
// All ignored until the HTTP layer is implemented.

#![allow(dead_code)]

// === Auth ===

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_login_existing_user_redirects_to_purchase() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_login_nonexistent_user_shows_error() {
    // Spec: flow 1.5 — "Finner ikke bruker"
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_login_deactivated_user_shows_error() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_login_glass_user_enters_cash_mode() {
    // Spec: flow 1.6 — anonymous cash mode with price rounding
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_login_correct_password() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_login_wrong_password() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_auto_logout_after_inactivity() {
    // Spec: flow 1.7 — auto-logout after X minutes (configurable)
    todo!()
}

// === Kjøp (kiosk) ===

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_purchase_screen_shows_in_stock_products() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_purchase_screen_shows_zero_stock_as_disabled() {
    // Spec: beslutning F — 0-count shown as disabled "tom" button
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_purchase_screen_shows_favorites() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_add_to_cart_updates_total() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_add_to_cart_multiple_times_increases_qty() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_confirm_purchase_decrements_balance() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_confirm_purchase_shows_new_balance() {
    // Spec: beslutning G — no receipt, just balance update
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_purchase_flow_end_to_end() {
    // login → add to cart → confirm → saldo updated
    todo!()
}

// === Admin: lager ===

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_add_product() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_add_product_invalid_price_rejected() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_edit_product_name() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_add_inventory_lot_existing_product() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_stocktaking_lists_all_products_including_zero() {
    // Spec: pain point #6 — all non-archived products listed, including 0-count
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_stocktaking_submits_counts() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_deviation_view_shows_diffs() {
    // Spec: flow 3 — deviations shown in separate view after stocktaking
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_classify_deviation_as_svinn() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_classify_deviation_as_surplus() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_classify_deviation_as_avskrivning() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_direct_svinn_entry() {
    // Spec: flow 5.5 — svinn registered directly, not via stocktaking
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_direct_avskrivning_entry() {
    // Spec: flow 5.6 — avskrivning as separate flow
    todo!()
}

// === Admin: brukere ===

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_add_user() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_edit_user_balance_with_reason() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_deactivate_user() {
    todo!()
}

// === Admin: kategorier ===

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_create_category() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_assign_product_category() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_filter_storage_by_category() {
    // Spec: pain point #8 — categories everywhere for filtering/sorting
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_sort_sales_history_by_category() {
    // Spec: pain point #8
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_fuzzy_suggest_on_new_product() {
    todo!()
}

// === Admin: regnskap ===

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_record_utlegg() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_record_innskudd() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_record_vareinnskudd() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_cash_count_with_diff() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_admin_export_ledger_xlsx() {
    todo!()
}

// === Eksport ===

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_export_sales_history_csv_has_category_column() {
    // Spec: pain point #7 — category column in sales history CSV
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_export_sales_history_csv_matches_v2_columns_plus_category() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_export_storage_csv_matches_v2_format() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_export_losses_csv_has_kind_column() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_export_ledger_xlsx_contains_all_entries() {
    todo!()
}

// === Nytt semester ===

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_new_semester_archives_sales_history() {
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_new_semester_preserves_users_and_balances() {
    // Spec: beslutning D — users+balances kept, sales archived
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_new_semester_preserves_storage() {
    todo!()
}

// === Backup ===

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_backup_writes_db_to_configured_folder() {
    // Spec: flow 9 — backup to configured folder (separate disk / remote share)
    todo!()
}

#[test]
#[ignore = "awaiting HTTP layer"]
fn test_backup_folder_set_in_settings() {
    todo!()
}
