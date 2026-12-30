use std::sync::Arc;

use askama::Template;
use axum::extract::{Form, Query, State};
use axum::http::{header, HeaderValue};
use axum::response::{Html, IntoResponse, Redirect};
use axum::routing::{get, post};
use axum::Router;
use serde::Deserialize;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::kernel::categories as kernel_categories;
use crate::kernel::money;
use crate::kernel::transactions::{self, CartItem};
use crate::kernel::Kernel;
use rust_decimal::Decimal;

use super::state::{AppState, Session};
use super::templates::{
    build_admin_categories_view, build_admin_storage_view, build_admin_users_view,
    build_cart_views, build_favorites, build_product_views, build_recent_sales,
    calculate_cart_total, AdminCategoryEditView, AdminLoginView, AdminProductEditView,
    AdminProductNewView, AdminUserEditView, AdminUserNewView, CartView,
    CategoryOptionsView, LoginView, LotView, PurchaseView, SuggestionsView,
};

/// Build the router with all routes + static file serving.
pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        // Kiosk flow
        .route("/", get(login_page))
        .route("/login", post(login))
        .route("/purchase", get(purchase_page))
        .route("/cart/add", post(add_to_cart))
        .route("/purchase/confirm", post(confirm_purchase))
        .route("/logout", post(logout))
        .route("/search/users", get(search_users))
        // Admin flow
        .route("/admin", get(admin_login_page))
        .route("/admin/login", post(admin_login))
        .route("/admin/storage", get(admin_storage_page))
        .route("/admin/storage/new", get(new_product_page).post(new_product))
        .route("/admin/storage/{id}/edit", get(edit_product_page).post(edit_product))
        .route("/admin/storage/{id}/lot", post(add_lot))
        .route("/admin/storage/{id}/archive", post(archive_product))
        .route("/admin/users", get(admin_users_page))
        .route("/admin/users/new", get(new_user_page).post(new_user))
        .route("/admin/users/{id}/edit", get(edit_user_page).post(edit_user))
        .route("/admin/users/{id}/balance", post(user_balance))
        .route("/admin/users/{id}/deactivate", post(deactivate_user))
        .route("/admin/users/{id}/activate", post(activate_user))
        .route("/admin/categories", get(admin_categories_page))
        .route("/admin/categories/new", post(create_category))
        .route("/admin/categories/{id}/edit", get(edit_category_page).post(edit_category))
        .route("/admin/categories/{id}/delete", post(delete_category))
        .route("/admin/categories/suggest", get(suggest_category))
        // Static files (Pico.css, htmx.js, kiosk.css)
        .nest_service("/static", ServeDir::new("static"))
        // Local kiosk app: never let the browser serve stale styles/scripts.
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .with_state(state)
}

// --- Form/query structs ---

#[derive(Deserialize)]
pub struct LoginForm {
    pub username: String,
}

#[derive(Deserialize)]
pub struct AddToCartForm {
    pub product_id: i64,
}

#[derive(Deserialize)]
pub struct AdminLoginForm {
    pub password: String,
}

#[derive(Deserialize)]
pub struct SearchQuery {
    // htmx sends the input's name=username; direct calls/tests use q.
    #[serde(alias = "username")]
    pub q: String,
}

#[derive(Deserialize, Default)]
pub struct StorageQuery {
    pub q: Option<String>,
    pub cat: Option<String>, // "all" | "none" | category id
}

#[derive(Deserialize)]
pub struct NewProductForm {
    pub name: String,
    pub category: String, // "" = no category, else category id
    pub buy_price: String,
    pub sell_price: String,
    pub pant: String,
    pub count: String,
}

#[derive(Deserialize)]
pub struct EditProductForm {
    pub name: String,
    pub category: String,
    pub pant: String,
}

#[derive(Deserialize)]
pub struct AddLotForm {
    pub buy_price: String,
    pub sell_price: String,
    pub count: String,
}

#[derive(Deserialize)]
pub struct NewUserForm {
    pub username: String,
    pub email: String,
}

#[derive(Deserialize)]
pub struct EditUserForm {
    pub username: String,
    pub email: String,
}

#[derive(Deserialize)]
pub struct BalanceForm {
    pub amount: String,
    pub reason: String,
}

#[derive(Deserialize)]
pub struct CategoryForm {
    pub name: String,
    pub color: Option<String>,       // palette swatch radio
    pub color_custom: Option<String>, // free-text hex, overrides swatch
}

#[derive(Deserialize, Default)]
pub struct CategorySuggestQuery {
    pub name: Option<String>,
    pub category: Option<String>, // current select value, preserved when no match
}

// --- Kiosk routes ---

async fn login_page() -> impl IntoResponse {
    Html(LoginView { error: None }.render().unwrap())
}

async fn login(
    State(state): State<Arc<AppState>>,
    Form(form): Form<LoginForm>,
) -> impl IntoResponse {
    let kernel = state.kernel.lock().unwrap();

    // Check for glass user first.
    if form.username.trim() == kernel.glass_user_name {
        drop(kernel);
        *state.session.lock().unwrap() = Session::Glass;
        return Redirect::to("/purchase").into_response();
    }

    // Look up user by name (case-insensitive — v2 behavior).
    if let Some(user) = kernel.users.find_case_insensitive(form.username.trim()) {
        if !user.active {
            drop(kernel);
            let msg = "Brukeren er deaktivert".to_string();
            return Html(LoginView { error: Some(msg) }.render().unwrap()).into_response();
        }
        let uid = user.id;
        drop(kernel);
        *state.session.lock().unwrap() = Session::User(uid);
        return Redirect::to("/purchase").into_response();
    }

    let msg = format!("Finner ikke bruker '{}'", form.username.trim());
    drop(kernel);
    Html(LoginView { error: Some(msg) }.render().unwrap()).into_response()
}

async fn purchase_page(State(state): State<Arc<AppState>>) -> axum::response::Response {
    let session = state.session.lock().unwrap().clone();

    match session {
        Session::LoggedOut => Redirect::to("/").into_response(),
        Session::Glass => {
            let kernel = state.kernel.lock().unwrap();
            let cart = state.cart.lock().unwrap().clone();
            let view = build_purchase_view(
                &kernel, &cart, "Glass".to_string(), "—".to_string(),
                Vec::new(), Vec::new(), None, None,
            );
            Html(view.render().unwrap()).into_response()
        }
        Session::User(uid) => {
            let kernel = state.kernel.lock().unwrap();
            let user = match kernel.users.find_by_id(uid) {
                Some(u) => u.clone(),
                None => {
                    drop(kernel);
                    *state.session.lock().unwrap() = Session::LoggedOut;
                    return Redirect::to("/").into_response();
                }
            };
            let cart = state.cart.lock().unwrap().clone();
            let balance = money::format_currency(user.balance);
            let favorites = build_favorites(&kernel, uid, 6);
            let recent_sales = build_recent_sales(&kernel, uid, 5);
            let view = build_purchase_view(
                &kernel, &cart, user.username, balance,
                favorites, recent_sales, None, None,
            );
            Html(view.render().unwrap()).into_response()
        }
    }
}

async fn search_users(
    State(state): State<Arc<AppState>>,
    Query(q): Query<SearchQuery>,
) -> impl IntoResponse {
    let kernel = state.kernel.lock().unwrap();
    let matches = kernel.users.search_prefix(&q.q, 8);
    let names: Vec<String> = matches.iter().map(|u| u.username.clone()).collect();
    Html(SuggestionsView { names }.render().unwrap())
}

async fn add_to_cart(
    State(state): State<Arc<AppState>>,
    Form(form): Form<AddToCartForm>,
) -> impl IntoResponse {
    let mut cart = state.cart.lock().unwrap();
    if let Some(existing) = cart.iter_mut().find(|c| c.product_id == form.product_id) {
        existing.quantity += 1;
    } else {
        cart.push(CartItem { product_id: form.product_id, quantity: 1 });
    }

    let kernel = state.kernel.lock().unwrap();
    let cart_clone = cart.clone();
    drop(cart);
    let view = CartView {
        cart_items: build_cart_views(&kernel, &cart_clone),
        cart_total: calculate_cart_total(&kernel, &cart_clone),
    };
    Html(view.render().unwrap())
}

async fn confirm_purchase(State(state): State<Arc<AppState>>) -> axum::response::Response {
    let session = state.session.lock().unwrap().clone();
    let cart = state.cart.lock().unwrap().clone();

    let user_id = match session {
        Session::LoggedOut => return Redirect::to("/").into_response(),
        Session::Glass => None,
        Session::User(uid) => Some(uid),
    };

    let mut kernel = state.kernel.lock().unwrap();
    let mut errors = Vec::new();
    let mut total_price = rust_decimal::Decimal::ZERO;
    let mut all_results = Vec::new();

    // Split borrows: borrow storage and users separately to satisfy borrow checker.
    let Kernel { storage, users, .. } = &mut *kernel;
    for item in &cart {
        match transactions::new_purchase(storage, users, user_id, item.product_id, item.quantity) {
            Ok(result) => {
                total_price = result.transactions.iter().map(|t| t.amount).sum();
                all_results.push(result);
            }
            Err(e) => {
                errors.push(format!("{e:?}"));
            }
        }
    }

    if errors.is_empty() && !cart.is_empty() {
        // Record all sales into kernel history.
        for result in all_results {
            kernel.record_purchase(result);
        }
        drop(kernel);
        state.cart.lock().unwrap().clear();

        // Rebuild purchase page with success message.
        let kernel = state.kernel.lock().unwrap();
        let cart = state.cart.lock().unwrap().clone();
        let (name, balance, favorites, recent) = match user_id {
            Some(uid) => {
                let user = kernel.users.find_by_id(uid);
                let n = user.map(|u| u.username.clone()).unwrap_or_default();
                let b = user.map(|u| money::format_currency(u.balance)).unwrap_or_default();
                (n, b, build_favorites(&kernel, uid, 6), build_recent_sales(&kernel, uid, 5))
            }
            None => ("Glass".to_string(), "—".to_string(), Vec::new(), Vec::new()),
        };
        let msg = format!("Kjøpt for {}", money::format_currency(total_price));
        let view = build_purchase_view(&kernel, &cart, name, balance, favorites, recent, None, Some(msg));
        Html(view.render().unwrap()).into_response()
    } else {
        let cart = state.cart.lock().unwrap().clone();
        let (name, balance, favorites, recent) = match user_id {
            Some(uid) => {
                let user = kernel.users.find_by_id(uid);
                let n = user.map(|u| u.username.clone()).unwrap_or_default();
                let b = user.map(|u| money::format_currency(u.balance)).unwrap_or_default();
                (n, b, build_favorites(&kernel, uid, 6), build_recent_sales(&kernel, uid, 5))
            }
            None => ("Glass".to_string(), "—".to_string(), Vec::new(), Vec::new()),
        };
        let error_msg = errors.join(", ");
        let view = build_purchase_view(&kernel, &cart, name, balance, favorites, recent, Some(error_msg), None);
        drop(kernel);
        Html(view.render().unwrap()).into_response()
    }
}

async fn logout(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    *state.session.lock().unwrap() = Session::LoggedOut;
    state.cart.lock().unwrap().clear();
    *state.is_admin.lock().unwrap() = false;
    Redirect::to("/")
}

// --- Admin routes ---

async fn admin_login_page() -> impl IntoResponse {
    Html(AdminLoginView { error: None }.render().unwrap())
}

async fn admin_login(
    State(state): State<Arc<AppState>>,
    Form(form): Form<AdminLoginForm>,
) -> impl IntoResponse {
    let kernel = state.kernel.lock().unwrap();
    if form.password == kernel.admin_password {
        drop(kernel);
        *state.is_admin.lock().unwrap() = true;
        Redirect::to("/admin/storage").into_response()
    } else {
        drop(kernel);
        Html(AdminLoginView { error: Some("Feil passord".to_string()) }.render().unwrap()).into_response()
    }
}

async fn admin_storage_page(State(state): State<Arc<AppState>>, Query(query): Query<StorageQuery>) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }
    let kernel = state.kernel.lock().unwrap();
    let view = build_admin_storage_view(
        &kernel,
        query.q.as_deref().unwrap_or(""),
        query.cat.as_deref().unwrap_or("all"),
    );
    Html(view.render().unwrap()).into_response()
}

async fn new_product_page(State(state): State<Arc<AppState>>) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }
    let kernel = state.kernel.lock().unwrap();
    let view = AdminProductNewView {
        active_page: "storage",
        error: None,
        name: String::new(),
        buy_price: String::new(),
        sell_price: String::new(),
        pant: String::new(),
        count: String::new(),
        categories: kernel.categories.list_all().to_vec(),
        selected_category: 0,
    };
    Html(view.render().unwrap()).into_response()
}

async fn new_product(
    State(state): State<Arc<AppState>>,
    Form(form): Form<NewProductForm>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }

    let render_error = |kernel: &Kernel, error: String| {
        let view = AdminProductNewView {
            active_page: "storage",
            error: Some(error),
            name: form.name.clone(),
            buy_price: form.buy_price.clone(),
            sell_price: form.sell_price.clone(),
            pant: form.pant.clone(),
            count: form.count.clone(),
            categories: kernel.categories.list_all().to_vec(),
            selected_category: form.category.trim().parse().unwrap_or(0),
        };
        Html(view.render().unwrap()).into_response()
    };

    let mut kernel = state.kernel.lock().unwrap();
    let name = form.name.trim().to_string();
    if name.is_empty() {
        return render_error(&kernel, "Varen må ha et navn".to_string());
    }
    if kernel.storage.find_product(&name).is_some() {
        return render_error(&kernel, format!("Varen «{name}» finnes allerede"));
    }
    let buy = match parse_price(&form.buy_price) {
        Ok(d) => d,
        Err(e) => return render_error(&kernel, e),
    };
    let sell = match parse_price(&form.sell_price) {
        Ok(d) => d,
        Err(e) => return render_error(&kernel, e),
    };
    let pant = match parse_price(&form.pant) {
        Ok(d) => d,
        Err(e) => return render_error(&kernel, e),
    };
    let count = match form.count.trim().parse::<i32>() {
        Ok(c) if c >= 0 => c,
        _ => return render_error(&kernel, "Ugyldig antall".to_string()),
    };
    let category_id = form.category.trim().parse::<i64>().ok();
    if let Some(cid) = category_id {
        if !kernel.categories.list_all().iter().any(|c| c.id == cid) {
            return render_error(&kernel, "Ukjent kategori".to_string());
        }
    }

    let product = kernel.storage.add_product(&name, buy, sell, pant);
    kernel.storage.add_lot(product.id, buy, sell, count);
    if let Some(cid) = category_id {
        kernel.assign_product_category(product.id, Some(cid));
    }
    drop(kernel);
    Redirect::to("/admin/storage").into_response()
}

async fn edit_product_page(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }
    let kernel = state.kernel.lock().unwrap();
    let Some(product) = kernel.storage.find_product_by_id(id) else {
        return Redirect::to("/admin/storage").into_response();
    };
    let view = AdminProductEditView {
        active_page: "storage",
        error: None,
        id: product.id,
        name: product.name.clone(),
        pant: money::format_currency(product.pant),
        archived: product.archived,
        categories: kernel.categories.list_all().to_vec(),
        selected_category: product.category_id.unwrap_or(0),
        lots: kernel
            .storage
            .lots_for_product(id)
            .iter()
            .map(|l| LotView {
                buy_price: money::format_currency(l.buy_price),
                sell_price: money::format_currency(l.sell_price),
                count: l.count,
            })
            .collect(),
    };
    Html(view.render().unwrap()).into_response()
}

async fn edit_product(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i64>,
    Form(form): Form<EditProductForm>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }

    let render_error = |kernel: &Kernel, error: String| {
        let Some(product) = kernel.storage.find_product_by_id(id) else {
            return Redirect::to("/admin/storage").into_response();
        };
        let view = AdminProductEditView {
            active_page: "storage",
            error: Some(error),
            id: product.id,
            name: form.name.clone(),
            pant: form.pant.clone(),
            archived: product.archived,
            categories: kernel.categories.list_all().to_vec(),
            selected_category: form.category.trim().parse().unwrap_or(0),
            lots: kernel
                .storage
                .lots_for_product(id)
                .iter()
                .map(|l| LotView {
                    buy_price: money::format_currency(l.buy_price),
                    sell_price: money::format_currency(l.sell_price),
                    count: l.count,
                })
                .collect(),
        };
        Html(view.render().unwrap()).into_response()
    };

    let mut kernel = state.kernel.lock().unwrap();
    let name = form.name.trim().to_string();
    if name.is_empty() {
        return render_error(&kernel, "Varen må ha et navn".to_string());
    }
    // Duplicate name guard: another product (different id) may not take this name.
    if let Some(other) = kernel.storage.find_product(&name) {
        if other.id != id {
            return render_error(&kernel, format!("Varen «{name}» finnes allerede"));
        }
    }
    let pant = match parse_price(&form.pant) {
        Ok(d) => d,
        Err(e) => return render_error(&kernel, e),
    };
    let category_id = form.category.trim().parse::<i64>().ok();
    if let Some(cid) = category_id {
        if !kernel.categories.list_all().iter().any(|c| c.id == cid) {
            return render_error(&kernel, "Ukjent kategori".to_string());
        }
    }

    kernel.update_product(id, &name, pant);
    kernel.assign_product_category(id, category_id);
    drop(kernel);
    Redirect::to("/admin/storage").into_response()
}

async fn add_lot(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i64>,
    Form(form): Form<AddLotForm>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }

    let render_error = |kernel: &Kernel, error: String| {
        let Some(product) = kernel.storage.find_product_by_id(id) else {
            return Redirect::to("/admin/storage").into_response();
        };
        let view = AdminProductEditView {
            active_page: "storage",
            error: Some(error),
            id: product.id,
            name: product.name.clone(),
            pant: money::format_currency(product.pant),
            archived: product.archived,
            categories: kernel.categories.list_all().to_vec(),
            selected_category: product.category_id.unwrap_or(0),
            lots: kernel
                .storage
                .lots_for_product(id)
                .iter()
                .map(|l| LotView {
                    buy_price: money::format_currency(l.buy_price),
                    sell_price: money::format_currency(l.sell_price),
                    count: l.count,
                })
                .collect(),
        };
        Html(view.render().unwrap()).into_response()
    };

    let mut kernel = state.kernel.lock().unwrap();
    if kernel.storage.find_product_by_id(id).is_none() {
        return Redirect::to("/admin/storage").into_response();
    }
    let buy = match parse_price(&form.buy_price) {
        Ok(d) => d,
        Err(e) => return render_error(&kernel, e),
    };
    let sell = match parse_price(&form.sell_price) {
        Ok(d) => d,
        Err(e) => return render_error(&kernel, e),
    };
    let count = match form.count.trim().parse::<i32>() {
        Ok(c) if c >= 0 => c,
        _ => return render_error(&kernel, "Ugyldig antall".to_string()),
    };

    kernel.storage.add_lot(id, buy, sell, count);
    drop(kernel);
    Redirect::to(&format!("/admin/storage/{id}/edit")).into_response()
}

async fn archive_product(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }
    let mut kernel = state.kernel.lock().unwrap();
    kernel.storage.archive_product(id);
    drop(kernel);
    Redirect::to("/admin/storage").into_response()
}

// --- Admin: users ---

async fn admin_users_page(State(state): State<Arc<AppState>>) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }
    let kernel = state.kernel.lock().unwrap();
    let view = build_admin_users_view(&kernel);
    Html(view.render().unwrap()).into_response()
}

async fn new_user_page(State(state): State<Arc<AppState>>) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }
    let view = AdminUserNewView {
        active_page: "users",
        error: None,
        username: String::new(),
        email: String::new(),
    };
    Html(view.render().unwrap()).into_response()
}

async fn new_user(
    State(state): State<Arc<AppState>>,
    Form(form): Form<NewUserForm>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }

    let render_error = |error: String| {
        let view = AdminUserNewView {
            active_page: "users",
            error: Some(error),
            username: form.username.clone(),
            email: form.email.clone(),
        };
        Html(view.render().unwrap()).into_response()
    };

    let mut kernel = state.kernel.lock().unwrap();
    let name = form.username.trim();
    if name.is_empty() {
        return render_error("Brukeren må ha et brukernavn".to_string());
    }
    if kernel.users.find_case_insensitive(name).is_some() {
        return render_error(format!("Brukernavnet «{name}» er allerede i bruk"));
    }
    kernel.users.add(name, form.email.trim());
    drop(kernel);
    Redirect::to("/admin/users").into_response()
}

async fn edit_user_page(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }
    let kernel = state.kernel.lock().unwrap();
    let Some(user) = kernel.users.find_by_id(id) else {
        return Redirect::to("/admin/users").into_response();
    };
    let view = AdminUserEditView {
        active_page: "users",
        error: None,
        id: user.id,
        username: user.username.clone(),
        email: user.email.clone(),
        balance: money::format_currency(user.balance),
        negative: user.balance < Decimal::ZERO,
        active: user.active,
    };
    Html(view.render().unwrap()).into_response()
}

async fn edit_user(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i64>,
    Form(form): Form<EditUserForm>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }

    let render_error = |kernel: &Kernel, error: String| {
        let Some(user) = kernel.users.find_by_id(id) else {
            return Redirect::to("/admin/users").into_response();
        };
        let view = AdminUserEditView {
            active_page: "users",
            error: Some(error),
            id: user.id,
            username: form.username.clone(),
            email: form.email.clone(),
            balance: money::format_currency(user.balance),
            negative: user.balance < Decimal::ZERO,
            active: user.active,
        };
        Html(view.render().unwrap()).into_response()
    };

    let mut kernel = state.kernel.lock().unwrap();
    if kernel.users.find_by_id(id).is_none() {
        return Redirect::to("/admin/users").into_response();
    }
    let name = form.username.trim();
    if name.is_empty() {
        return render_error(&kernel, "Brukeren må ha et brukernavn".to_string());
    }
    // update() returns false when the username is taken by another user.
    if !kernel.users.update(id, name, form.email.trim()) {
        return render_error(&kernel, format!("Brukernavnet «{name}» er allerede i bruk"));
    }
    drop(kernel);
    Redirect::to("/admin/users").into_response()
}

async fn user_balance(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i64>,
    Form(form): Form<BalanceForm>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }

    let render_error = |kernel: &Kernel, error: String| {
        let Some(user) = kernel.users.find_by_id(id) else {
            return Redirect::to("/admin/users").into_response();
        };
        let view = AdminUserEditView {
            active_page: "users",
            error: Some(error),
            id: user.id,
            username: user.username.clone(),
            email: user.email.clone(),
            balance: money::format_currency(user.balance),
            negative: user.balance < Decimal::ZERO,
            active: user.active,
        };
        Html(view.render().unwrap()).into_response()
    };

    let mut kernel = state.kernel.lock().unwrap();
    if kernel.users.find_by_id(id).is_none() {
        return Redirect::to("/admin/users").into_response();
    }
    let delta = match money::parse_currency(&form.amount) {
        Ok(d) if d != Decimal::ZERO => d,
        Ok(_) => return render_error(&kernel, "Beløpet kan ikke være null".to_string()),
        Err(_) => {
            return render_error(&kernel, format!("Ugyldig beløp: «{}»", form.amount.trim()));
        }
    };
    let reason = form.reason.trim();
    if reason.is_empty() {
        return render_error(&kernel, "Fyll inn årsak til justeringen".to_string());
    }

    kernel.adjust_user_balance(id, delta, reason);
    drop(kernel);
    Redirect::to(&format!("/admin/users/{id}/edit")).into_response()
}

async fn deactivate_user(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }
    state.kernel.lock().unwrap().users.deactivate(id);
    Redirect::to("/admin/users").into_response()
}

async fn activate_user(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }
    state.kernel.lock().unwrap().users.activate(id);
    Redirect::to("/admin/users").into_response()
}

// --- Admin: categories ---

async fn admin_categories_page(State(state): State<Arc<AppState>>) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }
    let kernel = state.kernel.lock().unwrap();
    let view = build_admin_categories_view(&kernel, None, String::new());
    Html(view.render().unwrap()).into_response()
}

/// Resolve the chosen color: custom hex wins over the palette swatch.
fn resolve_category_color(form: &CategoryForm) -> Result<String, String> {
    let custom = form.color_custom.as_deref().unwrap_or("").trim();
    if !custom.is_empty() {
        let normalized = if custom.starts_with('#') {
            custom.to_string()
        } else {
            format!("#{custom}")
        };
        if !kernel_categories::is_valid_color(&normalized) {
            return Err(format!("Ugyldig fargekode: «{custom}» — bruk #RRGGBB"));
        }
        return Ok(normalized.to_uppercase());
    }
    let swatch = form.color.as_deref().unwrap_or("").trim();
    if swatch.is_empty() {
        return Err("Velg en farge".to_string());
    }
    Ok(swatch.to_string())
}

async fn create_category(
    State(state): State<Arc<AppState>>,
    Form(form): Form<CategoryForm>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }

    let render_error = |kernel: &Kernel, error: String| {
        let view = build_admin_categories_view(kernel, Some(error), form.name.trim().to_string());
        Html(view.render().unwrap()).into_response()
    };

    let mut kernel = state.kernel.lock().unwrap();
    let name = form.name.trim();
    if name.is_empty() {
        return render_error(&kernel, "Kategorien må ha et navn".to_string());
    }
    if kernel
        .categories
        .list_all()
        .iter()
        .any(|c| c.name.eq_ignore_ascii_case(name))
    {
        return render_error(&kernel, format!("Kategorien «{name}» finnes allerede"));
    }
    let color = match resolve_category_color(&form) {
        Ok(c) => c,
        Err(e) => return render_error(&kernel, e),
    };
    kernel.categories.create_category(name, &color);
    drop(kernel);
    Redirect::to("/admin/categories").into_response()
}

async fn edit_category_page(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }
    let kernel = state.kernel.lock().unwrap();
    let Some(cat) = kernel.categories.list_all().iter().find(|c| c.id == id) else {
        return Redirect::to("/admin/categories").into_response();
    };
    let view = build_category_edit_view(
        &kernel, cat.id, &cat.name, &cat.color, None,
    );
    Html(view.render().unwrap()).into_response()
}

fn build_category_edit_view(
    kernel: &Kernel,
    id: i64,
    name: &str,
    color: &str,
    error: Option<String>,
) -> AdminCategoryEditView {
    // Include the current color in the palette if it's not one of the swatches.
    let mut palette: Vec<String> = crate::http::templates::COLOR_PALETTE
        .iter()
        .map(|s| s.to_string())
        .collect();
    if !palette.iter().any(|c| c.eq_ignore_ascii_case(color)) {
        palette.insert(0, color.to_uppercase());
    }
    AdminCategoryEditView {
        active_page: "categories",
        error,
        id,
        name: name.to_string(),
        color: color.to_uppercase(),
        palette,
        product_count: kernel
            .storage
            .get_products()
            .iter()
            .filter(|p| !p.archived && p.category_id == Some(id))
            .count(),
    }
}

async fn edit_category(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i64>,
    Form(form): Form<CategoryForm>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }

    let render_error = |kernel: &Kernel, error: String| {
        let Some(cat) = kernel.categories.list_all().iter().find(|c| c.id == id) else {
            return Redirect::to("/admin/categories").into_response();
        };
        let view = build_category_edit_view(kernel, cat.id, &form.name, &cat.color, Some(error));
        Html(view.render().unwrap()).into_response()
    };

    let mut kernel = state.kernel.lock().unwrap();
    if !kernel.categories.list_all().iter().any(|c| c.id == id) {
        return Redirect::to("/admin/categories").into_response();
    }
    let name = form.name.trim();
    if name.is_empty() {
        return render_error(&kernel, "Kategorien må ha et navn".to_string());
    }
    if kernel
        .categories
        .list_all()
        .iter()
        .any(|c| c.id != id && c.name.eq_ignore_ascii_case(name))
    {
        return render_error(&kernel, format!("Kategorien «{name}» finnes allerede"));
    }
    let color = match resolve_category_color(&form) {
        Ok(c) => c,
        Err(e) => return render_error(&kernel, e),
    };
    kernel.categories.rename_category(id, name);
    kernel.categories.set_color(id, &color);
    drop(kernel);
    Redirect::to("/admin/categories").into_response()
}

async fn delete_category(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> axum::response::Response {
    if let Err(resp) = require_admin(&state) {
        return resp;
    }
    let mut kernel = state.kernel.lock().unwrap();
    kernel.delete_category(id);
    drop(kernel);
    Redirect::to("/admin/categories").into_response()
}

/// htmx fragment: category `<option>` list for the new-product form.
/// Selects the fuzzy-matched category for the typed product name, else
/// keeps the user's current selection.
async fn suggest_category(
    State(state): State<Arc<AppState>>,
    Query(query): Query<CategorySuggestQuery>,
) -> axum::response::Response {
    let kernel = state.kernel.lock().unwrap();
    let mut selected = query
        .category
        .as_deref()
        .and_then(|c| c.trim().parse::<i64>().ok())
        .unwrap_or(0);

    let name = query.name.as_deref().unwrap_or("").trim();
    if !name.is_empty() {
        if let Some(product_name) = kernel.categories.fuzzy_find(name).first() {
            if let Some(cat) = kernel.categories.get_product_category(product_name) {
                selected = cat.id;
            }
        }
    }

    let view = CategoryOptionsView {
        categories: kernel.categories.list_all().to_vec(),
        selected_category: selected,
    };
    Html(view.render().unwrap()).into_response()
}

// --- Helpers ---

/// Guard for /admin/* handlers: redirect to admin login if not authenticated.
fn require_admin(state: &AppState) -> Result<(), axum::response::Response> {
    if *state.is_admin.lock().unwrap() {
        Ok(())
    } else {
        Err(Redirect::to("/admin").into_response())
    }
}

/// Parse a user-typed price: valid currency, not negative.
fn parse_price(input: &str) -> Result<Decimal, String> {
    let value = money::parse_currency(input)
        .map_err(|_| format!("Ugyldig pris: «{}»", input.trim()))?;
    if value < Decimal::ZERO {
        return Err(format!("Prisen kan ikke være negativ: «{}»", input.trim()));
    }
    Ok(value)
}

fn build_purchase_view(
    kernel: &Kernel,
    cart: &[CartItem],
    user_name: String,
    balance: String,
    favorites: Vec<super::templates::ProductView>,
    recent_sales: Vec<super::templates::SaleView>,
    error: Option<String>,
    success: Option<String>,
) -> PurchaseView {
    PurchaseView {
        user_name,
        balance,
        products: build_product_views(kernel),
        favorites,
        cart_items: build_cart_views(kernel, cart),
        cart_total: calculate_cart_total(kernel, cart),
        recent_sales,
        error,
        success,
    }
}
