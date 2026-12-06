use askama::Template;

use crate::kernel::money;

/// Login page — text input for username.
#[derive(Template)]
#[template(path = "login.html")]
pub struct LoginView {
    pub error: Option<String>,
}

/// Purchase page — product buttons + cart.
#[derive(Template)]
#[template(path = "purchase.html")]
pub struct PurchaseView {
    pub user_name: String,
    pub balance: String,
    pub products: Vec<ProductView>,
    pub cart_items: Vec<CartItemView>,
    pub cart_total: String,
    pub error: Option<String>,
    pub success: Option<String>,
}

/// Cart fragment — returned by htmx requests to /cart/add.
#[derive(Template)]
#[template(path = "partials/cart.html")]
pub struct CartView {
    pub cart_items: Vec<CartItemView>,
    pub cart_total: String,
}

/// Admin login page — password input.
#[derive(Template)]
#[template(path = "admin_login.html")]
pub struct AdminLoginView {
    pub error: Option<String>,
}

/// Admin storage management page.
#[derive(Template)]
#[template(path = "admin_storage.html")]
pub struct AdminStorageView {
    pub products: Vec<ProductView>,
}

// --- View helper structs ---

pub struct ProductView {
    pub id: i64,
    pub name: String,
    pub sell_price: String,
    pub count: i32,
    pub disabled: bool,
}

pub struct CartItemView {
    pub name: String,
    pub quantity: i32,
    pub line_total: String,
}

/// Build product views from kernel state.
pub fn build_product_views(kernel: &crate::kernel::Kernel) -> Vec<ProductView> {
    kernel
        .storage
        .get_products()
        .iter()
        .filter(|p| !p.archived)
        .map(|p| {
            let count = kernel.storage.get_count(p.id);
            let sell_price = kernel
                .storage
                .first_lot_for_product(p.id)
                .map(|l| money::format_currency(l.sell_price))
                .unwrap_or_else(|| "—".to_string());
            ProductView {
                id: p.id,
                name: p.name.clone(),
                sell_price,
                count,
                disabled: count == 0,
            }
        })
        .collect()
}

/// Build cart item views from cart + kernel state.
pub fn build_cart_views(
    kernel: &crate::kernel::Kernel,
    cart: &[crate::kernel::transactions::CartItem],
) -> Vec<CartItemView> {
    cart.iter()
        .map(|item| {
            let product = kernel.storage.find_product_by_id(item.product_id);
            let lot = kernel.storage.first_lot_for_product(item.product_id);
            let name = product.map(|p| p.name.clone()).unwrap_or_else(|| "Ukjent".to_string());
            let price = lot.map(|l| l.sell_price).unwrap_or_default();
            let line_total = price * rust_decimal::Decimal::from(item.quantity);
            CartItemView {
                name,
                quantity: item.quantity,
                line_total: money::format_currency(line_total),
            }
        })
        .collect()
}

/// Calculate cart total from kernel + cart.
pub fn calculate_cart_total(
    kernel: &crate::kernel::Kernel,
    cart: &[crate::kernel::transactions::CartItem],
) -> String {
    let total: rust_decimal::Decimal = cart
        .iter()
        .map(|item| {
            let price = kernel
                .storage
                .first_lot_for_product(item.product_id)
                .map(|l| l.sell_price)
                .unwrap_or_default();
            price * rust_decimal::Decimal::from(item.quantity)
        })
        .sum();
    money::format_currency(total)
}
