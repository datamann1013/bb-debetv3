# BBdebet v3 — Testplan

> **Dette dokumentet er source of truth for test-suite.**
> Hvis tester legges til, endres eller fjernes i koden, oppdater dette dokumentet.

Refererer til `logic.md` for spesifikasjon. Hver test knyttes til en flow eller beslutning.

## Rammeverk

| Kategori | Verktøy | Notater |
|---|---|---|
| **Enhetstester** | Rust innebygd `#[test]` + `cargo test` | Ingen ekstra avhengighet. `pretty_assertions` i `[dev-dependencies]` for bedre diff-output |
| **Integrasjonstester (HTTP)** | `reqwest` + `tower::ServiceExt::oneshot` | Kjører axum-appen med temp SQLite-fil. Ingen ekte nettverk. Raskt |
| **E2E (browser)** | `headless_chrome` crate | Krever ekte nettleser: `CHROME_PATH` eller Playwright-cache (`~/.cache/ms-playwright/chromium-*/chrome-linux64/chrome`). Testene serialiseres med `BROWSER_LOCK` — parallelle Chromium-instanser er ustabilt |

### Playwright-oppsett

Playwright Rust bindings krever at Node/Playwright-driveren er installert på maskinen som kjører E2E-tester:

```bash
npm install -g playwright
npx playwright install chromium
```

Appen selv er ren Rust — Node er kun en test-avhengighet, ikke en kjøre-avhengighet.

## Dekningsregler

1. **Enhver funksjon som rører `Decimal`** har enhetstester for: null, negativ, maks presisjon, avrunding.
2. **Hver HTTP-route** har minst én integrasjonstest (happy path) og én for åpenbar feil (ugyldig input, manglende ressurs).
3. **Hver bugfiks** kommer med en regresjonstest.
4. **Migrering** har en test som kjører mot en fixture-kopi av `~/.bbdebet2/` og verifierer resultatende SQLite rad-for-rad.
5. **E2E-tester** dekker nøyaktig 3 kritiske flyter: login+kjøp (kiosk), varetelling+avvik (admin), regnskapseksport (admin).
6. **CI feiler** hvis noen av overnevnte ikke passerer.

### Dekning som tall

- `cargo-llvm-cov` for kildebasert dekningsmåling (mer nøyaktig enn tarpaulin).
- **Mål**: 80% gulv på `kernel`-modulen (domene-logikk).
- **Ikke håndhev** på templates eller HTTP-handlers — kost/verdi dårligere, feil vises umiddelbart ved manuell testing.

## Enhets­tester per modul

### `kernel::money` (penger, avrunding)

Alle `rust_decimal::Decimal`-operasjoner.

```
test_decimal_add_zero
test_decimal_add_negative
test_decimal_subtract_negative
test_decimal_max_precision
test_round_up_to_nearest_5          # glass user avrunding
test_round_up_zero_stays_zero
test_round_up_already_rounded
test_markup_calculation              # sell - buy = markup
test_markup_zero_prices
test_markup_negative_buy_price_rejected
```

### `kernel::inventory` (lager, FIFO)

```
test_fifo_decrement_single_lot
test_fifo_decrement_across_lots      # eldste lot tømmes først
test_fifo_decrement_partial_lot      # deler av lot, resten beholdes
test_fifo_lot_exactly_emptied
test_add_lot_increases_count
test_add_lot_same_product_different_price
test_get_total_sell_value_multiple_lots
test_get_total_buy_value_multiple_lots
test_zero_count_product_not_removed  # pain point #6
test_archived_product_excluded_from_kiosk_view
test_lots_for_product_oldest_first_includes_empty   # fase 2
test_update_product_renames_and_sets_pant           # fase 2
test_set_product_category                           # fase 2
```

### `kernel::transactions` (kjøp, debiter, krediter)

```
test_new_purchase_decrements_inventory
test_new_purchase_debits_user_balance
test_new_purchase_logs_sale_with_category_snapshot
test_new_purchase_logs_transaction
test_new_purchase_balance_goes_negative_allowed   # beslutning B
test_new_purchase_multiple_items_in_cart
test_glass_user_purchase_rounds_prices
test_glass_user_purchase_no_user_id
test_return_cart_to_inventory_on_shutdown          # beslutning C
test_purchase_nonexistent_product_fails
test_purchase_zero_stock_fails
test_new_adjustment_logs_transaction               # fase 2: admin saldojustering
```

### `kernel::users`

```
test_add_user
test_find_user_by_name
test_find_user_case_insensitive
test_find_nonexistent_user_returns_none
test_deactivate_user_preserves_sales_history       # ikke slett
test_deactivated_user_cannot_login
test_adjust_balance_positive
test_adjust_balance_negative
test_get_total_balance
test_get_total_debt
test_list_all_returns_all_users                    # fase 2
test_update_user_changes_username_and_email        # fase 2
test_update_user_duplicate_username_rejected       # fase 2
test_activate_user_reactivates                     # fase 2
```

### `kernel` (tverrgående — mod.rs)

```
test_assign_product_category_syncs_storage_and_dict   # fase 2
test_assign_to_missing_category_rejected              # fase 2: ugyldig kategori-id
test_update_product_renames_and_remaps_category       # fase 2
test_purchase_records_category_snapshot               # regresjon: Sale.category_id_at_sale
test_adjust_user_balance_adjusts_and_logs             # fase 2: justering + Adjustment-transaksjon
test_delete_category_clears_product_category_id       # fase 2: varer blir ukategorisert
```

### `kernel::categories`

```
test_create_category
test_create_duplicate_category_returns_existing
test_assign_product_to_category
test_get_product_category
test_get_products_in_category
test_delete_category_removes_mappings
test_rename_category
test_fuzzy_find_product_matches
test_fuzzy_find_no_match_returns_empty
test_list_all_returns_all_categories               # fase 2
test_set_color_changes_color                       # fase 2
test_rename_product_moves_mapping                  # fase 2
test_unassign_product_removes_mapping              # fase 2
test_is_valid_color_accepts_hex                    # fase 2
test_is_valid_color_rejects_invalid                # fase 2
```

### `kernel::losses` (svinn, avskritning, surplus)

```
test_add_svinn_entry
test_add_avskrivning_entry
test_add_surplus_entry
test_svinn_value_equals_buy_price_times_qty
test_surplus_value_equals_buy_price_times_qty
test_loss_kind_validation_rejects_unknown
test_stocktaking_produces_deviations
test_stocktaking_zero_diff_no_loss
test_stocktaking_negative_diff_becomes_svinn
test_stocktaking_positive_diff_becomes_surplus
test_deviation_classified_as_avskrivning
```

### `kernel::ledger`

```
test_add_ledger_entry_utlegg
test_add_ledger_entry_innskudd
test_add_ledger_entry_vareinnskudd
test_add_ledger_entry_svinn
test_add_ledger_entry_avskrivning
test_add_ledger_entry_kontanttelling
test_ledger_balances_zero_after_double_entry   # from_account sum == to_account sum
test_cash_count_diff_positive
test_cash_count_diff_negative
test_cash_count_diff_zero
```

### `kernel::migration`

Kjører mot fixture-filer i `tests/fixtures/v2_data/`.

```
test_migrate_users_usl
test_migrate_inactive_usl_merges_with_active_flag
test_migrate_storage_csv_creates_products_and_lots
test_migrate_categories_csv
test_migrate_saleshistory_csv_adds_category_snapshot
test_migrate_transactionhistory_csv
test_migrate_ledger_and_accounts_csv
test_migrate_losses_csv_adds_kind_column
test_migrate_settings_properties
test_migration_idempotent                        # kjør to ganger, samme resultat
test_migration_preserves_all_user_balances
```

## Integrasjonstester (HTTP)

Én happy-path + én feil-path per route. Kjører mot axum-app med temp SQLite.

### Auth

```
test_login_existing_user_redirects_to_purchase
test_login_nonexistent_user_shows_error           # flow 1.5
test_login_deactivated_user_shows_error
test_login_glass_user_enters_cash_mode            # flow 1.6
test_admin_login_correct_password
test_admin_login_wrong_password
test_auto_logout_after_inactivity                 # vanskelig, kan skipes i CI
```

### Kjøp (kiosk)

```
test_purchase_screen_shows_in_stock_products
test_purchase_screen_shows_zero_stock_as_disabled # beslutning F
test_purchase_screen_shows_favorites
test_add_to_cart_updates_total
test_add_to_cart_multiple_times_increases_qty
test_confirm_purchase_decrements_balance
test_confirm_purchase_shows_new_balance           # beslutning G (ingen kvittering)
test_purchase_flow_end_to_end                     # login → add → confirm → saldo oppdatert
```

### Admin: lager

```
test_admin_add_product
test_admin_add_product_invalid_price_rejected
test_admin_add_product_requires_admin              # fase 2: guard
test_admin_edit_product_name
test_admin_add_inventory_lot_existing_product
test_admin_storage_filter_by_category_and_search   # fase 2: chips + søk
test_admin_stocktaking_lists_all_products_including_zero    # pain point #6
test_admin_stocktiming_submits_counts
test_admin_deviation_view_shows_diffs
test_admin_classify_deviation_as_svinn
test_admin_classify_deviation_as_surplus
test_admin_classify_deviation_as_avskrivning
test_admin_direct_svinn_entry                     # flow 5.5, ikke via varetelling
test_admin_direct_avskrivning_entry               # flow 5.6
```

### Admin: brukere

```
test_admin_add_user
test_admin_add_user_duplicate_rejected             # fase 2
test_admin_edit_user                               # fase 2
test_admin_edit_user_balance_with_reason
test_admin_activate_user                           # fase 2
test_admin_deactivate_user
test_admin_users_requires_admin                    # fase 2: guard
```

### Admin: kategorier

```
test_admin_create_category                          # fase 2
test_admin_create_category_duplicate_rejected       # fase 2
test_admin_create_category_invalid_color_rejected   # fase 2
test_admin_edit_category                            # fase 2
test_admin_delete_category_clears_products          # fase 2: varer blir "Uten kategori"
test_admin_categories_requires_admin                # fase 2: guard
test_admin_assign_product_category                  # fase 2: via vare-skjema
test_admin_filter_storage_by_category             # pain point #8 (implementert som test_admin_storage_filter_by_category_and_search)
test_admin_sort_sales_history_by_category         # pain point #8 (fase 2: salgshistorikk)
test_admin_fuzzy_suggest_on_new_product             # fase 2: htmx autospørring
```

Merk: kernel `delete_category` nullstiller `Product.category_id` på alle varer i kategorien; salgshistorikk beholder kategori-snapshot (vises som "(slettet)" senere). Farge valideres som `#RRGGBB` (`categories::is_valid_color`).

### Admin: regnskap

```
test_admin_record_utlegg
test_admin_record_innskudd
test_admin_record_vareinnskudd
test_admin_cash_count_with_diff
test_admin_export_ledger_xlsx
```

### Eksport

```
test_export_sales_history_csv_has_category_column # pain point #7
test_export_sales_history_csv_matches_v2_columns_plus_category
test_export_storage_csv_matches_v2_format
test_export_losses_csv_has_kind_column
test_export_ledger_xlsx_contains_all_entries
```

### Nytt semester

```
test_new_semester_archives_sales_history
test_new_semester_preserves_users_and_balances     # beslutning D
test_new_semester_preserves_storage
```

### Backup

```
test_backup_writes_db_to_configured_folder        # flow 9
test_backup_folder_set_in_settings
```

## E2E-tester (Playwright, browser)

Få, kritiske flyter. Trenger ekte nettleser.

```
e2e_login_autocomplete_and_buy                    # flow 1 + 2 — pain points #1, #2
e2e_admin_storage_shows_zero_count                # flow 3 (delvis) — pain point #6
e2e_glass_user_login                              # flow 1.6
e2e_admin_stocktaking_and_deviation_classification # flow 3
e2e_admin_accounting_export                       # flow 5 + 7
```

### `e2e_login_autocomplete_and_buy`

1. Åpne kiosk-side i nettleser.
2. Tast brukernavn, verifier autocomplete vises.
3. Submit, verifier kjøpsskjerm laster.
4. Klikk vare, verifier handlekurv oppdateres.
5. Bekreft kjøp, verifier saldo oppdateres.
6. Verifiser at 0-count vare vises som deaktivert knapp.

### `e2e_admin_stocktaking_and_deviation_classification`

1. Logg inn som admin.
2. Åpne varetelling.
3. Verifiser alle varer listet (inkludert 0-count).
4. Tast antall, submit.
5. Verifiser avviksvisning viser differanser.
6. Klassifiser et avvik som svinn, verifier Loss-entry opprettes.

### `e2e_admin_accounting_export`

1. Logg inn som admin.
2. Åpne regnskap.
3. Registrer et utlegg.
4. Eksporter XLSX.
5. Verifiser fil lastes ned og inneholder utlegget.

## Test-struktur (forslag)

```
v3/
├── src/
│   ├── kernel/
│   │   ├── money.rs        # modul + #[cfg(test)] mod tests { ... }
│   │   ├── inventory.rs
│   │   ├── transactions.rs
│   │   ├── users.rs
│   │   ├── categories.rs
│   │   ├── losses.rs
│   │   ├── ledger.rs
│   │   └── migration.rs
│   ├── http/               # routes — enhetstester her er marginal verdi
│   └── templates/          # askama templates — ingen tester
├── tests/
│   ├── integration/        # HTTP-integrasjon (reqwest + temp SQLite)
│   │   ├── auth.rs
│   │   ├── purchase.rs
│   │   ├── admin_storage.rs
│   │   ├── admin_users.rs
│   │   ├── admin_categories.rs
│   │   ├── admin_accounting.rs
│   │   ├── export.rs
│   │   ├── new_semester.rs
│   │   └── backup.rs
│   ├── e2e/                # Playwright browser-tester
│   │   ├── login_buy.rs
│   │   ├── stocktaking.rs
│   │   └── accounting_export.rs
│   └── fixtures/
│       └── v2_data/        # kopi av ~/.bbdebet2/ for migreringstester
└── Cargo.toml
```

Rust-konvensjon: enhetstester lever i samme fil som koden (`#[cfg(test)] mod tests`), integrasjonstester i `tests/`. E2E i `tests/e2e/` bak feature-flag eller `#[ignore]` slik at `cargo test` ikke krever nettleser.
