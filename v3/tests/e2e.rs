// Source of truth: v3/docs/testsuite.md > E2E-tester (Playwright, browser)
//
// Requires Playwright driver + Chromium installed:
//   npm install -g playwright
//   npx playwright install chromium
//
// All tests ignored by default. Run with: cargo test -- --ignored

#![allow(dead_code)]

/// E2E: login with autocomplete, purchase a product, verify saldo.
/// Covers pain points #1 (menu popup) and #2 (popups unreliable).
#[test]
#[ignore = "requires browser and Playwright driver"]
fn e2e_login_autocomplete_and_buy() {
    // 1. Open kiosk page in browser
    // 2. Type username, verify autocomplete appears
    // 3. Submit, verify purchase screen loads
    // 4. Click product, verify cart updates
    // 5. Confirm purchase, verify saldo updates
    // 6. Verify 0-count product shown as disabled button
    todo!()
}

/// E2E: admin stocktaking flow with deviation classification.
/// Covers flow 3 (stocktaking + deviation separation).
#[test]
#[ignore = "requires browser and Playwright driver"]
fn e2e_admin_stocktaking_and_deviation_classification() {
    // 1. Login as admin
    // 2. Open stocktaking
    // 3. Verify all products listed (including 0-count)
    // 4. Enter counts, submit
    // 5. Verify deviation view shows diffs
    // 6. Classify a deviation as svinn, verify Loss entry created
    todo!()
}

/// E2E: admin accounting export.
/// Covers flow 5 + 7 (accounting + export).
#[test]
#[ignore = "requires browser and Playwright driver"]
fn e2e_admin_accounting_export() {
    // 1. Login as admin
    // 2. Open accounting
    // 3. Record an utlegg
    // 4. Export XLSX
    // 5. Verify file downloads and contains the utlegg
    todo!()
}
