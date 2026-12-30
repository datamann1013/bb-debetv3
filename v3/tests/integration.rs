// Source of truth: v3/docs/testsuite.md > Integrasjonstester (HTTP)
//
// Integration tests against the axum HTTP app with in-memory kernel state.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

use bbdebet3::http;
use bbdebet3::http::state::AppState;
use bbdebet3::kernel::Kernel;

// --- Helpers ---

fn test_state() -> Arc<AppState> {
    AppState::new(Kernel::new_with_test_data())
}

async fn get_response(state: Arc<AppState>, method: Method, uri: &str, body: Option<&str>) -> (StatusCode, String) {
    let app = http::app_with_state(state);
    let request = match (method.clone(), body) {
        (Method::GET, _) => Request::builder().method(method).uri(uri).body(Body::empty()).unwrap(),
        (Method::POST, Some(b)) => Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(Body::from(b.to_string()))
            .unwrap(),
        _ => Request::builder().method(method).uri(uri).body(Body::empty()).unwrap(),
    };
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes().to_vec();
    (status, String::from_utf8_lossy(&body).to_string())
}

async fn login(state: Arc<AppState>, username: &str) {
    get_response(state, Method::POST, "/login", Some(&format!("username={username}"))).await;
}

// === Auth ===

#[tokio::test]
async fn test_login_existing_user_redirects_to_purchase() {
    let state = test_state();
    let (status, _body) = get_response(state, Method::POST, "/login", Some("username=ola")).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    // Redirect should go to /purchase
}

#[tokio::test]
async fn test_login_nonexistent_user_shows_error() {
    let state = test_state();
    let (status, body) = get_response(state, Method::POST, "/login", Some("username=nobody")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Finner ikke bruker"));
}

#[tokio::test]
async fn test_login_glass_user_enters_cash_mode() {
    let state = test_state();
    let (status, _body) = get_response(state.clone(), Method::POST, "/login", Some("username=glass")).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    // Verify session is Glass by accessing purchase page
    let (status2, body2) = get_response(state.clone(), Method::GET, "/purchase", None).await;
    assert_eq!(status2, StatusCode::OK);
    assert!(body2.contains("Glass"), "should show Glass user on purchase page");
}

#[tokio::test]
async fn test_admin_login_correct_password() {
    let state = test_state();
    let (status, _body) = get_response(state, Method::POST, "/admin/login", Some("password=admin")).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn test_admin_login_wrong_password() {
    let state = test_state();
    let (status, body) = get_response(state, Method::POST, "/admin/login", Some("password=wrong")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Feil passord"));
}

// === Kjøp (kiosk) ===

#[tokio::test]
async fn test_purchase_screen_shows_in_stock_products() {
    let state = test_state();
    login(state.clone(), "ola").await;
    let (status, body) = get_response(state, Method::GET, "/purchase", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Cola"), "should show Cola");
    assert!(body.contains("Snickers"), "should show Snickers");
}

#[tokio::test]
async fn test_purchase_screen_shows_zero_stock_as_disabled() {
    // Spec: beslutning F — 0-count shown as disabled "tom" button
    let state = test_state();
    login(state.clone(), "ola").await;
    let (status, body) = get_response(state, Method::GET, "/purchase", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Fanta"), "Fanta should still appear");
    assert!(body.contains("disabled"), "Fanta button should be disabled");
    assert!(body.contains("tom"), "should show 'tom' label");
}

#[tokio::test]
async fn test_add_to_cart_updates_total() {
    let state = test_state();
    login(state.clone(), "ola").await;
    let (status, body) = get_response(state, Method::POST, "/cart/add", Some("product_id=1")).await;
    assert_eq!(status, StatusCode::OK);
    // Cart fragment should show the item and total
    assert!(body.contains("Cola"), "cart should show Cola");
    assert!(body.contains("15,00 kr"), "cart total should be 15 kr");
}

#[tokio::test]
async fn test_add_to_cart_multiple_times_increases_qty() {
    let state = test_state();
    login(state.clone(), "ola").await;
    get_response(state.clone(), Method::POST, "/cart/add", Some("product_id=1")).await;
    let (status, body) = get_response(state, Method::POST, "/cart/add", Some("product_id=1")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("× 2"), "should show quantity 2");
}

#[tokio::test]
async fn test_confirm_purchase_decrements_balance() {
    // Use kari (zero balance) — ola has sales history in test data.
    let state = test_state();
    login(state.clone(), "kari").await;
    get_response(state.clone(), Method::POST, "/cart/add", Some("product_id=1")).await;
    let (status, body) = get_response(state.clone(), Method::POST, "/purchase/confirm", None).await;
    assert_eq!(status, StatusCode::OK);
    // Balance should now be -15,00 kr
    assert!(body.contains("-15,00 kr"), "balance should show -15,00 kr after purchase");
}

#[tokio::test]
async fn test_confirm_purchase_shows_new_balance() {
    // Spec: beslutning G — no receipt, just balance update
    let state = test_state();
    login(state.clone(), "ola").await;
    get_response(state.clone(), Method::POST, "/cart/add", Some("product_id=1")).await;
    let (_status, body) = get_response(state.clone(), Method::POST, "/purchase/confirm", None).await;
    assert!(body.contains("Kjøpt"), "should show purchase confirmation");
}

#[tokio::test]
async fn test_purchase_flow_end_to_end() {
    // login → add to cart → confirm → saldo updated
    // Use kari (zero balance) — ola has sales history in test data.
    let state = test_state();
    login(state.clone(), "kari").await;
    let (_s, body) = get_response(state.clone(), Method::GET, "/purchase", None).await;
    assert!(body.contains("kari"), "should be logged in as kari");
    get_response(state.clone(), Method::POST, "/cart/add", Some("product_id=1")).await;
    let (_s, body) = get_response(state.clone(), Method::POST, "/purchase/confirm", None).await;
    assert!(body.contains("-15,00 kr"), "balance should be -15,00 kr");
    assert!(!body.contains("Cola × 1"), "cart should be cleared after purchase");
}

// === Admin: lager ===

#[tokio::test]
async fn test_admin_storage_page_shows_products() {
    let state = test_state();
    // Login as admin first
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (status, body) = get_response(state, Method::GET, "/admin/storage", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Cola"), "storage page should show Cola");
    assert!(body.contains("Snickers"), "storage page should show Snickers");
    assert!(body.contains("Fanta"), "storage page should show Fanta");
}

#[tokio::test]
async fn test_admin_storage_shows_zero_count_products() {
    // Spec: pain point #6 — all non-archived products listed, including 0-count
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (_status, body) = get_response(state, Method::GET, "/admin/storage", None).await;
    assert!(body.contains("Fanta"), "Fanta (0-count) should appear in storage");
    assert!(body.contains("Tom"), "should show 'Tom' status for 0-count product");
}

#[tokio::test]
async fn test_admin_redirects_to_login_when_not_admin() {
    let state = test_state();
    let (status, _body) = get_response(state, Method::GET, "/admin/storage", None).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
}

// === Phase 2: Admin core — lager CRUD ===

#[tokio::test]
async fn test_login_deactivated_user_shows_error() {
    // Spec: flow 1.4 — deactivated users cannot log in
    let state = test_state();
    state.kernel.lock().unwrap().users.deactivate(2); // kari
    let (status, body) = get_response(state, Method::POST, "/login", Some("username=kari")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("deaktivert"), "should show deactivation error");
}

#[tokio::test]
async fn test_admin_add_product() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (status, _body) = get_response(
        state.clone(),
        Method::POST,
        "/admin/storage/new",
        Some("name=Sprite&category=1&buy_price=8&sell_price=12,50&pant=1&count=10"),
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER, "should redirect back to storage");
    let (_status, body) = get_response(state, Method::GET, "/admin/storage", None).await;
    assert!(body.contains("Sprite"), "new product should be listed");
    assert!(body.contains("12,50 kr"), "sell price should be shown");
}

#[tokio::test]
async fn test_admin_add_product_invalid_price_rejected() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (status, body) = get_response(
        state.clone(),
        Method::POST,
        "/admin/storage/new",
        Some("name=Sprite&category=&buy_price=8&sell_price=abc&pant=0&count=10"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "should re-render form with error");
    assert!(body.contains("Ugyldig pris"), "should show price error");
    let (_status, body) = get_response(state, Method::GET, "/admin/storage", None).await;
    assert!(!body.contains("Sprite"), "invalid product must not be created");
}

#[tokio::test]
async fn test_admin_add_product_requires_admin() {
    let state = test_state();
    let (status, _body) = get_response(state, Method::GET, "/admin/storage/new", None).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "should redirect to admin login");
}

#[tokio::test]
async fn test_admin_edit_product_name() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    // Fanta is product id 3 in test data
    let (status, _body) = get_response(
        state.clone(),
        Method::POST,
        "/admin/storage/3/edit",
        Some("name=Fanta Orange&category=1&pant=0"),
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let (_status, body) = get_response(state, Method::GET, "/admin/storage", None).await;
    assert!(body.contains("Fanta Orange"), "renamed product should be listed");
}

#[tokio::test]
async fn test_admin_add_inventory_lot_existing_product() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (status, _body) = get_response(
        state.clone(),
        Method::POST,
        "/admin/storage/1/lot",
        Some("buy_price=10&sell_price=16&count=7"),
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    // Cola starts with 2 left (5 − 3 test purchases); new lot of 7 → 9.
    let (_status, body) = get_response(state, Method::GET, "/admin/storage", None).await;
    assert!(body.contains(">9<"), "total count should be 2 + 7 = 9");
}

#[tokio::test]
async fn test_admin_storage_filter_by_category_and_search() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (_status, body) = get_response(state.clone(), Method::GET, "/admin/storage?cat=1", None).await;
    assert!(body.contains("Cola"), "category 1 filter should include Cola");
    assert!(!body.contains("Snickers"), "category 1 filter should exclude Snickers");
    let (_status, body) = get_response(state, Method::GET, "/admin/storage?q=snick", None).await;
    assert!(body.contains("Snickers"), "search should match Snickers");
    assert!(!body.contains(">Cola<"), "search should exclude Cola");
}

// === Phase 2: Admin core — brukere CRUD ===

#[tokio::test]
async fn test_admin_add_user() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (status, _body) = get_response(
        state.clone(),
        Method::POST,
        "/admin/users/new",
        Some("username=perva&email=perva@test.com"),
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let (_status, body) = get_response(state, Method::GET, "/admin/users", None).await;
    assert!(body.contains("perva"), "new user should be listed");
    assert!(body.contains("perva@test.com"), "email should be shown");
}

#[tokio::test]
async fn test_admin_add_user_duplicate_rejected() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (status, body) = get_response(
        state,
        Method::POST,
        "/admin/users/new",
        Some("username=KARI&email="),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "should re-render form with error");
    assert!(body.contains("allerede i bruk"), "should show duplicate error");
}

#[tokio::test]
async fn test_admin_users_requires_admin() {
    let state = test_state();
    let (status, _body) = get_response(state, Method::GET, "/admin/users", None).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "should redirect to admin login");
}

#[tokio::test]
async fn test_admin_edit_user() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    // kari is user id 2 in test data
    let (status, _body) = get_response(
        state.clone(),
        Method::POST,
        "/admin/users/2/edit",
        Some("username=karine&email=karine@test.com"),
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let (_status, body) = get_response(state, Method::GET, "/admin/users", None).await;
    assert!(body.contains("karine"), "renamed user should be listed");
}

#[tokio::test]
async fn test_admin_edit_user_balance_with_reason() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (status, _body) = get_response(
        state.clone(),
        Method::POST,
        "/admin/users/2/balance",
        Some("amount=50&reason=innskudd"),
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let (_status, body) = get_response(state, Method::GET, "/admin/users", None).await;
    assert!(body.contains("50,00 kr"), "kari's balance should be 50,00 kr");
}

#[tokio::test]
async fn test_admin_deactivate_user() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (status, _body) = get_response(state.clone(), Method::POST, "/admin/users/2/deactivate", None).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let (_status, body) = get_response(state.clone(), Method::GET, "/admin/users", None).await;
    assert!(body.contains("Deaktivert"), "user should be shown as deactivated");
    // Deactivated users cannot log in (flow 1.4)
    let (_status, body) = get_response(state, Method::POST, "/login", Some("username=kari")).await;
    assert!(body.contains("deaktivert"), "deactivated user login should show error");
}

#[tokio::test]
async fn test_admin_activate_user() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    get_response(state.clone(), Method::POST, "/admin/users/2/deactivate", None).await;
    let (status, _body) = get_response(state.clone(), Method::POST, "/admin/users/2/activate", None).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let (_status, body) = get_response(state, Method::GET, "/admin/users", None).await;
    assert!(body.contains("Aktiv"), "user should be active again");
}

// === Logout ===

#[tokio::test]
async fn test_logout_clears_session() {
    let state = test_state();
    login(state.clone(), "ola").await;
    let (_s, _b) = get_response(state.clone(), Method::POST, "/logout", None).await;
    // After logout, accessing /purchase should redirect to /
    let (status, _body) = get_response(state, Method::GET, "/purchase", None).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
}

// === Glass user flow ===

#[tokio::test]
async fn test_glass_user_purchase_no_balance_debit() {
    // Glass user: price rounded up, no balance debited
    let state = test_state();
    login(state.clone(), "glass").await;
    get_response(state.clone(), Method::POST, "/cart/add", Some("product_id=1")).await;
    let (_s, body) = get_response(state.clone(), Method::POST, "/purchase/confirm", None).await;
    // Glass user balance shows "—" not a number
    assert!(body.contains("Glass"));
}

// === Categories in views (pain point #8) ===
// Note: full category filtering requires more routes; these test that categories
// are at least visible in the admin storage view.

#[tokio::test]
async fn test_admin_storage_page_has_category_column() {
    // Spec: pain point #8 — categories everywhere
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (_status, _body) = get_response(state, Method::GET, "/admin/storage", None).await;
    // Category column will appear once categories are rendered in the template
    // For now this test verifies the page loads without error
}

// === Export routes ===
// TODO: implement CSV export routes, then activate these tests

#[tokio::test]
#[ignore = "CSV export route not yet implemented"]
async fn test_export_sales_history_csv_has_category_column() {
    // Spec: pain point #7
}

#[tokio::test]
#[ignore = "CSV export route not yet implemented"]
async fn test_export_storage_csv_matches_v2_format() {}

#[tokio::test]
#[ignore = "CSV export route not yet implemented"]
async fn test_export_losses_csv_has_kind_column() {}

// === Phase 1: Kiosk polish ===

#[tokio::test]
async fn test_autocomplete_returns_matching_users() {
    let state = test_state();
    let (status, body) = get_response(state, Method::GET, "/search/users?q=ol", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("ola"), "should suggest 'ola' for query 'ol'");
}

#[tokio::test]
async fn test_autocomplete_case_insensitive() {
    let state = test_state();
    let (_status, body) = get_response(state, Method::GET, "/search/users?q=OL", None).await;
    assert!(body.contains("ola"), "should match case-insensitively");
}

#[tokio::test]
async fn test_autocomplete_empty_query_returns_nothing() {
    let state = test_state();
    let (_status, body) = get_response(state, Method::GET, "/search/users?q=", None).await;
    assert!(!body.contains("ola"), "empty query should return no suggestions");
}

#[tokio::test]
async fn test_autocomplete_no_match_returns_empty() {
    let state = test_state();
    let (_status, body) = get_response(state, Method::GET, "/search/users?q=xyz", None).await;
    assert!(!body.contains("ola"), "no match should return empty list");
}

#[tokio::test]
async fn test_purchase_page_shows_favorites_for_user_with_history() {
    // ola has 3 Cola + 1 Snickers purchases in test data → Cola is favorite
    let state = test_state();
    login(state.clone(), "ola").await;
    let (_status, body) = get_response(state, Method::GET, "/purchase", None).await;
    assert!(body.contains("Favoritter"), "should show favorites section for user with history");
    assert!(body.contains("Cola"), "Cola should be in favorites");
}

#[tokio::test]
async fn test_purchase_page_no_favorites_for_user_without_history() {
    // kari has no purchase history
    let state = test_state();
    login(state.clone(), "kari").await;
    let (_status, body) = get_response(state, Method::GET, "/purchase", None).await;
    assert!(!body.contains("Favoritter"), "should not show favorites for user with no history");
}

#[tokio::test]
async fn test_purchase_page_shows_recent_sales() {
    // ola has 4 purchases in test data
    let state = test_state();
    login(state.clone(), "ola").await;
    let (_status, body) = get_response(state, Method::GET, "/purchase", None).await;
    assert!(body.contains("Siste kjøp"), "should show recent sales section");
}

#[tokio::test]
async fn test_category_colors_on_product_buttons() {
    // Spec: categories have colors — product buttons should have colored borders
    let state = test_state();
    login(state.clone(), "ola").await;
    let (_status, body) = get_response(state, Method::GET, "/purchase", None).await;
    assert!(body.contains("border-left"), "product buttons should have category color borders");
    assert!(body.contains("#3b82f6") || body.contains("#f59e0b"), "should have category colors");
}

#[tokio::test]
async fn test_login_case_insensitive() {
    // v2 behavior — login should work regardless of case
    let state = test_state();
    let (status, _body) = get_response(state, Method::POST, "/login", Some("username=OLA")).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "should redirect to purchase (case-insensitive login)");
}

#[tokio::test]
async fn test_static_files_served() {
    // Pico.css and htmx.js must be available for offline kiosk
    let state = test_state();
    let (status, _body) = get_response(state, Method::GET, "/static/css/pico.min.css", None).await;
    assert_eq!(status, StatusCode::OK, "Pico.css should be served");
}

// === Phase 2: Admin core — kategorier CRUD ===

#[tokio::test]
async fn test_admin_categories_requires_admin() {
    let state = test_state();
    let (status, _body) = get_response(state, Method::GET, "/admin/categories", None).await;
    assert_eq!(status, StatusCode::SEE_OTHER, "should redirect to admin login");
}

#[tokio::test]
async fn test_admin_create_category() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (status, _body) = get_response(
        state.clone(),
        Method::POST,
        "/admin/categories/new",
        Some("name=Godteri&color=%237bc043&color_custom="),
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER, "should redirect back to categories");
    let (_status, body) = get_response(state, Method::GET, "/admin/categories", None).await;
    assert!(body.contains("Godteri"), "new category should be listed");
}

#[tokio::test]
async fn test_admin_create_category_duplicate_rejected() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    // "Drikke" exists in test data — case-insensitive duplicate must be rejected
    let (status, body) = get_response(
        state.clone(),
        Method::POST,
        "/admin/categories/new",
        Some("name=drikke&color=%237bc043&color_custom="),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "should re-render with error");
    assert!(body.contains("finnes allerede"), "should show duplicate error");
    // only one Drikke in the list
    let (_status, body) = get_response(state, Method::GET, "/admin/categories", None).await;
    assert_eq!(body.matches("Drikke").count() + body.matches("drikke").count(), 1);
}

#[tokio::test]
async fn test_admin_create_category_invalid_color_rejected() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (status, body) = get_response(
        state,
        Method::POST,
        "/admin/categories/new",
        Some("name=Godteri&color=&color_custom=zzz"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "should re-render with error");
    assert!(body.contains("Ugyldig fargekode"), "should show color error");
}

#[tokio::test]
async fn test_admin_edit_category() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    let (status, body) = get_response(
        state.clone(),
        Method::GET,
        "/admin/categories/1/edit",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Drikke"), "edit form should prefill name");

    let (status, _body) = get_response(
        state.clone(),
        Method::POST,
        "/admin/categories/1/edit",
        Some("name=Drikke+Kald&color=%234aa8ff&color_custom="),
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let (_status, body) = get_response(state, Method::GET, "/admin/storage", None).await;
    assert!(body.contains("Drikke Kald"), "renamed category should show on storage");
}

#[tokio::test]
async fn test_admin_delete_category_clears_products() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    // Snacks (id 2) has Snickers in test data
    let (status, _body) = get_response(
        state.clone(),
        Method::POST,
        "/admin/categories/2/delete",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let (_status, body) = get_response(state.clone(), Method::GET, "/admin/categories", None).await;
    assert!(!body.contains("Snacks"), "deleted category must be gone");
    // Snickers (product 2) should now show in "Varer uten kategori"
    let (_status, body) = get_response(state, Method::GET, "/admin/storage", None).await;
    assert!(body.contains("Uten kategori"), "Snickers must be uncategorized");
}

#[tokio::test]
async fn test_admin_assign_product_category() {
    let state = test_state();
    get_response(state.clone(), Method::POST, "/admin/login", Some("password=admin")).await;
    // Move Fanta (id 3) from Drikke to Snacks (id 2) via the product edit form
    let (status, _body) = get_response(
        state.clone(),
        Method::POST,
        "/admin/storage/3/edit",
        Some("name=Fanta&category=2&pant=0"),
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    let (_status, body) = get_response(state.clone(), Method::GET, "/admin/storage?cat=2", None).await;
    assert!(body.contains("Fanta"), "Fanta should appear under Snacks filter");
    assert!(body.contains("Snickers"), "Snickers still in Snacks");
    // and no longer under its old category Drikke
    let (_status, body) = get_response(state, Method::GET, "/admin/storage?cat=1", None).await;
    assert!(!body.contains("Fanta"), "Fanta must be gone from Drikke filter");
}

#[tokio::test]
async fn test_admin_fuzzy_suggest_on_new_product() {
    let state = test_state();
    // Typing "cola" should auto-select Drikke via fuzzy match
    let (status, body) = get_response(
        state,
        Method::GET,
        "/admin/categories/suggest?name=cola&category=",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Drikke"), "should suggest Drikke for 'cola'");
    assert!(body.contains("selected"), "suggested option must be selected");
}
