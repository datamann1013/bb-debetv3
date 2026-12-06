use std::sync::Arc;

use askama::Template;
use axum::extract::{Form, State};
use axum::response::{Html, IntoResponse, Redirect};
use axum::routing::{get, post};
use axum::Router;
use serde::Deserialize;

use crate::kernel::transactions::{self, CartItem, PurchaseError};
use crate::kernel::money;
use crate::kernel::Kernel;

use super::state::{AppState, Session};
use super::templates::{
    self, build_cart_views, build_product_views, calculate_cart_total, AdminLoginView,
    AdminStorageView, CartView, LoginView, PurchaseView,
};

/// Build the router with all routes.
pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        // Kiosk flow
        .route("/", get(login_page))
        .route("/login", post(login))
        .route("/purchase", get(purchase_page))
        .route("/cart/add", post(add_to_cart))
        .route("/purchase/confirm", post(confirm_purchase))
        .route("/logout", post(logout))
        // Admin flow
        .route("/admin", get(admin_login_page))
        .route("/admin/login", post(admin_login))
        .route("/admin/storage", get(admin_storage_page))
        .with_state(state)
}

// --- Form structs ---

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

    // Look up user by name.
    if let Some(user) = kernel.users.find(form.username.trim()) {
        let uid = user.id;
        drop(kernel);
        *state.session.lock().unwrap() = Session::User(uid);
        return Redirect::to("/purchase").into_response();
    }

    // Not found — show error on login page.
    let msg = format!("Finner ikke bruker '{}'", form.username.trim());
    drop(kernel);
    Html(LoginView { error: Some(msg) }.render().unwrap()).into_response()
}

async fn purchase_page(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let session = state.session.lock().unwrap().clone();

    match session {
        Session::LoggedOut => Redirect::to("/").into_response(),
        Session::Glass => {
            let kernel = state.kernel.lock().unwrap();
            let cart = state.cart.lock().unwrap().clone();
            let view = build_purchase_view(&kernel, &cart, "Glass".to_string(), "—".to_string(), None, None);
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
            let view = build_purchase_view(&kernel, &cart, user.username, balance, None, None);
            Html(view.render().unwrap()).into_response()
        }
    }
}

async fn add_to_cart(
    State(state): State<Arc<AppState>>,
    Form(form): Form<AddToCartForm>,
) -> impl IntoResponse {
    // Add item to cart (or increment if already there).
    let mut cart = state.cart.lock().unwrap();
    if let Some(existing) = cart.iter_mut().find(|c| c.product_id == form.product_id) {
        existing.quantity += 1;
    } else {
        cart.push(CartItem { product_id: form.product_id, quantity: 1 });
    }

    // Build cart fragment for htmx response.
    let kernel = state.kernel.lock().unwrap();
    let cart_clone = cart.clone();
    drop(cart);
    let view = CartView {
        cart_items: build_cart_views(&kernel, &cart_clone),
        cart_total: calculate_cart_total(&kernel, &cart_clone),
    };
    Html(view.render().unwrap())
}

async fn confirm_purchase(State(state): State<Arc<AppState>>) -> impl IntoResponse {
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

    // Split borrows: borrow storage and users separately to satisfy borrow checker.
    let Kernel { storage, users, .. } = &mut *kernel;
    for item in &cart {
        match transactions::new_purchase(
            storage,
            users,
            user_id,
            item.product_id,
            item.quantity,
        ) {
            Ok(result) => {
                total_price = result.transactions.iter()
                    .map(|t| t.amount)
                    .sum();
            }
            Err(e) => {
                errors.push(format!("{:?}", e));
            }
        }
    }

    // Clear cart only if all purchases succeeded.
    if errors.is_empty() && !cart.is_empty() {
        drop(kernel);
        state.cart.lock().unwrap().clear();

        // Rebuild purchase page with success message.
        let kernel = state.kernel.lock().unwrap();
        let cart = state.cart.lock().unwrap().clone();
        let (name, balance) = user_display(&kernel, &session);
        let msg = format!("Kjøpt for {}", money::format_currency(total_price));
        let view = build_purchase_view(&kernel, &cart, name, balance, None, Some(msg));
        Html(view.render().unwrap()).into_response()
    } else {
        // Show errors, keep cart.
        let cart = state.cart.lock().unwrap().clone();
        let (name, balance) = user_display(&kernel, &session);
        let error_msg = errors.join(", ");
        let view = build_purchase_view(&kernel, &cart, name, balance, Some(error_msg), None);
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
        Html(
            AdminLoginView { error: Some("Feil passord".to_string()) }
                .render()
                .unwrap(),
        )
        .into_response()
    }
}

async fn admin_storage_page(State(state): State<Arc<AppState>>) -> axum::response::Response {
    let is_admin = *state.is_admin.lock().unwrap();
    if !is_admin {
        return Redirect::to("/admin").into_response();
    }
    let kernel = state.kernel.lock().unwrap();
    let view = AdminStorageView {
        products: build_product_views(&kernel),
    };
    Html(view.render().unwrap()).into_response()
}

// --- Helpers ---

fn build_purchase_view(
    kernel: &Kernel,
    cart: &[CartItem],
    user_name: String,
    balance: String,
    error: Option<String>,
    success: Option<String>,
) -> PurchaseView {
    PurchaseView {
        user_name,
        balance,
        products: build_product_views(kernel),
        cart_items: build_cart_views(kernel, cart),
        cart_total: calculate_cart_total(kernel, cart),
        error,
        success,
    }
}

fn user_display(kernel: &Kernel, session: &Session) -> (String, String) {
    match session {
        Session::Glass => ("Glass".to_string(), "—".to_string()),
        Session::User(uid) => {
            let user = kernel.users.find_by_id(*uid);
            let name = user.map(|u| u.username.clone()).unwrap_or_default();
            let balance = user.map(|u| money::format_currency(u.balance)).unwrap_or_default();
            (name, balance)
        }
        Session::LoggedOut => ("?".to_string(), "?".to_string()),
    }
}
