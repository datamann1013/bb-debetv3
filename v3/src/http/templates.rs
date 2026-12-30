use askama::Template;

use crate::kernel::inventory::{InventoryLot, Product};
use crate::kernel::money;
use crate::kernel::transactions::CartItem;

/// Login page — text input with autocomplete.
#[derive(Template)]
#[template(path = "login.html")]
pub struct LoginView {
    pub error: Option<String>,
}

/// Purchase page — favorites + products + cart + recent sales.
#[derive(Template)]
#[template(path = "purchase.html")]
pub struct PurchaseView {
    pub user_name: String,
    pub balance: String,
    pub products: Vec<ProductView>,
    pub favorites: Vec<ProductView>,
    pub cart_items: Vec<CartItemView>,
    pub cart_total: String,
    pub recent_sales: Vec<SaleView>,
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

/// Autocomplete suggestions fragment.
#[derive(Template)]
#[template(path = "partials/suggestions.html")]
pub struct SuggestionsView {
    pub names: Vec<String>,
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
    pub active_page: &'static str,
    pub products: Vec<ProductView>,
    pub total_products: usize,
    pub uncategorized: usize,
    pub total_units: i64,
    pub tom_count: usize,
    pub buy_value: String,
    pub sell_value: String,
    pub markup_value: String,
    pub chips: Vec<CategoryChipView>,
    pub q: String,
    pub active_cat: String,
}

/// Admin "new product" form page.
#[derive(Template)]
#[template(path = "admin_product_new.html")]
pub struct AdminProductNewView {
    pub active_page: &'static str,
    pub error: Option<String>,
    pub name: String,
    pub buy_price: String,
    pub sell_price: String,
    pub pant: String,
    pub count: String,
    pub categories: Vec<crate::kernel::categories::Category>,
    pub selected_category: i64, // 0 = none
}

/// Admin "edit product" page: rename/pant/category + add lot + archive.
#[derive(Template)]
#[template(path = "admin_product_edit.html")]
pub struct AdminProductEditView {
    pub active_page: &'static str,
    pub error: Option<String>,
    pub id: i64,
    pub name: String,
    pub pant: String,
    pub archived: bool,
    pub categories: Vec<crate::kernel::categories::Category>,
    pub selected_category: i64, // 0 = none
    pub lots: Vec<LotView>,
}

pub struct LotView {
    pub buy_price: String,
    pub sell_price: String,
    pub count: i32,
}

/// Admin users list page.
#[derive(Template)]
#[template(path = "admin_users.html")]
pub struct AdminUsersView {
    pub active_page: &'static str,
    pub users: Vec<UserView>,
    pub active_count: usize,
    pub credit_total: String, // sum of positive balances
    pub debt_total: String,   // sum of negative balances
    pub net_total: String,    // all balances
}

pub struct UserView {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub initial: char,
    pub balance: String,
    pub negative: bool,
    pub active: bool,
    pub last_purchase: String,
}

/// Admin "new user" form page.
#[derive(Template)]
#[template(path = "admin_user_new.html")]
pub struct AdminUserNewView {
    pub active_page: &'static str,
    pub error: Option<String>,
    pub username: String,
    pub email: String,
}

/// Admin "edit user" page: rename/email + saldojustering + deactivate.
#[derive(Template)]
#[template(path = "admin_user_edit.html")]
pub struct AdminUserEditView {
    pub active_page: &'static str,
    pub error: Option<String>,
    pub id: i64,
    pub username: String,
    pub email: String,
    pub balance: String,
    pub negative: bool,
    pub active: bool,
}

/// Palette shown as swatches in category forms (matches --cat-* CSS vars).
pub const COLOR_PALETTE: [&str; 8] = [
    "#4aa8ff", "#f2b01e", "#7bc043", "#b06cf0", "#f062a4", "#2fc4c4", "#ff7a2f", "#8f98a0",
];

/// Admin categories page: list + "ny kategori" form + uncategorized products.
#[derive(Template)]
#[template(path = "admin_categories.html")]
pub struct AdminCategoriesView {
    pub active_page: &'static str,
    pub error: Option<String>,
    pub new_name: String,
    pub palette: Vec<String>,
    pub categories: Vec<CategoryRowView>,
    pub uncategorized: Vec<SimpleProductRef>,
}

pub struct CategoryRowView {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub product_count: usize,
}

pub struct SimpleProductRef {
    pub id: i64,
    pub name: String,
}

/// Admin "edit category" page: rename + recolor.
#[derive(Template)]
#[template(path = "admin_category_edit.html")]
pub struct AdminCategoryEditView {
    pub active_page: &'static str,
    pub error: Option<String>,
    pub id: i64,
    pub name: String,
    pub color: String,
    pub palette: Vec<String>, // palette + current color if not in palette
    pub product_count: usize,
}

/// Options fragment for the category `<select>` (htmx fuzzy suggestion).
#[derive(Template)]
#[template(path = "partials/category_options.html")]
pub struct CategoryOptionsView {
    pub categories: Vec<crate::kernel::categories::Category>,
    pub selected_category: i64, // 0 = none
}

// --- View helper structs ---

pub struct ProductView {
    pub id: i64,
    pub name: String,
    pub buy_price: String,
    pub sell_price: String,
    pub margin: String,
    pub count: i32,
    pub disabled: bool,
    pub color: Option<String>,
    pub category_name: Option<String>,
    pub category_id: Option<i64>,
    pub archived: bool,
}

pub struct CategoryChipView {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub count: usize,
}

pub struct CartItemView {
    pub name: String,
    pub quantity: i32,
    pub unit_price: String,
    pub line_total: String,
}

pub struct SaleView {
    pub product_name: String,
    pub price: String,
}

/// Prefer an in-stock lot for prices, falling back to the newest lot after sellout.
fn display_lot<'a>(kernel: &'a crate::kernel::Kernel, product_id: i64) -> Option<&'a InventoryLot> {
    kernel
        .storage
        .first_lot_for_product(product_id)
        .or_else(|| kernel.storage.latest_lot_for_product(product_id))
}

fn build_product_view(kernel: &crate::kernel::Kernel, p: &Product) -> ProductView {
    let count = kernel.storage.get_count(p.id);
    let lot = display_lot(kernel, p.id);
    let category = kernel.categories.get_product_category(&p.name);
    ProductView {
        id: p.id,
        name: p.name.clone(),
        buy_price: lot
            .map(|l| money::format_currency(l.buy_price))
            .unwrap_or_else(|| "—".to_string()),
        sell_price: lot
            .map(|l| money::format_currency(l.sell_price))
            .unwrap_or_else(|| "—".to_string()),
        margin: lot
            .map(|l| money::format_currency(l.sell_price - l.buy_price))
            .unwrap_or_else(|| "—".to_string()),
        count,
        disabled: count == 0,
        color: category.map(|c| c.color.clone()),
        category_name: category.map(|c| c.name.clone()),
        category_id: p.category_id,
        archived: p.archived,
    }
}

/// Build product views from kernel state, with category colors.
pub fn build_product_views(kernel: &crate::kernel::Kernel) -> Vec<ProductView> {
    kernel
        .storage
        .get_products()
        .iter()
        .filter(|p| !p.archived)
        .map(|p| build_product_view(kernel, p))
        .collect()
}

/// Build favorite product views for a user.
pub fn build_favorites(kernel: &crate::kernel::Kernel, uid: i64, limit: usize) -> Vec<ProductView> {
    let fav_ids = kernel.favorite_product_ids_for_user(uid, limit);
    fav_ids
        .into_iter()
        .filter_map(|pid| {
            kernel
                .storage
                .find_product_by_id(pid)
                .map(|p| build_product_view(kernel, p))
        })
        .collect()
}

/// Build admin storage page view with totals, category chips and filtering.
/// `cat` is "all" (default), "none", or a category id as string.
/// Admin sees archived products too — the kiosk list (build_product_views) does not.
pub fn build_admin_storage_view(kernel: &crate::kernel::Kernel, q: &str, cat: &str) -> AdminStorageView {
    let all: Vec<ProductView> = kernel
        .storage
        .get_products()
        .iter()
        .map(|p| build_product_view(kernel, p))
        .collect();

    let total_products = all.iter().filter(|p| !p.archived).count();
    let uncategorized = all.iter().filter(|p| !p.archived && p.category_id.is_none()).count();
    let total_units: i64 = all.iter().map(|p| p.count as i64).sum();
    let tom_count = all.iter().filter(|p| !p.archived && p.disabled).count();

    let mut chips: Vec<CategoryChipView> = Vec::new();
    for p in &all {
        let (Some(cid), Some(name), Some(color)) = (p.category_id, &p.category_name, &p.color) else {
            continue;
        };
        if let Some(chip) = chips.iter_mut().find(|c| c.id == cid) {
            chip.count += 1;
        } else {
            chips.push(CategoryChipView {
                id: cid,
                name: name.clone(),
                color: color.clone(),
                count: 1,
            });
        }
    }

    // Apply filters: text search + category chip.
    let q_lower = q.trim().to_lowercase();
    let cat_id = cat.parse::<i64>().ok();
    let products: Vec<ProductView> = all
        .into_iter()
        .filter(|p| q_lower.is_empty() || p.name.to_lowercase().contains(&q_lower))
        .filter(|p| match (cat, cat_id) {
            ("all", _) | ("", _) => true,
            ("none", _) => p.category_id.is_none(),
            (_, Some(id)) => p.category_id == Some(id),
            _ => true,
        })
        .collect();

    AdminStorageView {
        active_page: "storage",
        total_products,
        uncategorized,
        total_units,
        tom_count,
        buy_value: money::format_currency(kernel.storage.get_total_buy_value()),
        sell_value: money::format_currency(kernel.storage.get_total_sell_value()),
        markup_value: money::format_currency(kernel.storage.get_total_markup()),
        chips,
        q: q.to_string(),
        active_cat: if cat.is_empty() { "all".to_string() } else { cat.to_string() },
        products,
    }
}

/// Build admin users page view: stats + all users (including deactivated).
pub fn build_admin_users_view(kernel: &crate::kernel::Kernel) -> AdminUsersView {
    use rust_decimal::Decimal;

    let users: Vec<UserView> = kernel
        .users
        .list_all()
        .iter()
        .map(|u| {
            let last_purchase = kernel
                .recent_sales_for_user(u.id, 1)
                .first()
                .and_then(|s| kernel.storage.find_product_by_id(s.product_id))
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "—".to_string());
            UserView {
                id: u.id,
                username: u.username.clone(),
                email: u.email.clone(),
                initial: u.username.chars().next().unwrap_or('?'),
                balance: money::format_currency(u.balance),
                negative: u.balance < Decimal::ZERO,
                active: u.active,
                last_purchase,
            }
        })
        .collect();

    AdminUsersView {
        active_page: "users",
        active_count: kernel.users.list_all().iter().filter(|u| u.active).count(),
        credit_total: money::format_currency(
            kernel
                .users
                .list_all()
                .iter()
                .map(|u| u.balance)
                .filter(|b| *b > Decimal::ZERO)
                .sum(),
        ),
        debt_total: money::format_currency(kernel.users.get_total_debt()),
        net_total: money::format_currency(kernel.users.get_total_balance()),
        users,
    }
}

/// Build admin categories page view.
pub fn build_admin_categories_view(
    kernel: &crate::kernel::Kernel,
    error: Option<String>,
    new_name: String,
) -> AdminCategoriesView {
    let products: Vec<&Product> = kernel
        .storage
        .get_products()
        .iter()
        .filter(|p| !p.archived)
        .collect();

    let categories = kernel
        .categories
        .list_all()
        .iter()
        .map(|c| CategoryRowView {
            id: c.id,
            name: c.name.clone(),
            color: c.color.clone(),
            product_count: products.iter().filter(|p| p.category_id == Some(c.id)).count(),
        })
        .collect();

    let uncategorized = products
        .iter()
        .filter(|p| p.category_id.is_none())
        .map(|p| SimpleProductRef { id: p.id, name: p.name.clone() })
        .collect();

    AdminCategoriesView {
        active_page: "categories",
        error,
        new_name,
        palette: COLOR_PALETTE.iter().map(|s| s.to_string()).collect(),
        categories,
        uncategorized,
    }
}

/// Build cart item views from cart + kernel state.
pub fn build_cart_views(
    kernel: &crate::kernel::Kernel,
    cart: &[CartItem],
) -> Vec<CartItemView> {
    cart.iter()
        .map(|item| {
            let product = kernel.storage.find_product_by_id(item.product_id);
            let lot = display_lot(kernel, item.product_id);
            let name = product.map(|p| p.name.clone()).unwrap_or_else(|| "Ukjent".to_string());
            let price = lot.map(|l| l.sell_price).unwrap_or_default();
            let line_total = price * rust_decimal::Decimal::from(item.quantity);
            CartItemView {
                name,
                quantity: item.quantity,
                unit_price: money::format_currency(price),
                line_total: money::format_currency(line_total),
            }
        })
        .collect()
}

/// Calculate cart total from kernel + cart.
pub fn calculate_cart_total(
    kernel: &crate::kernel::Kernel,
    cart: &[CartItem],
) -> String {
    let total: rust_decimal::Decimal = cart
        .iter()
        .map(|item| {
            let price = display_lot(kernel, item.product_id)
                .map(|l| l.sell_price)
                .unwrap_or_default();
            price * rust_decimal::Decimal::from(item.quantity)
        })
        .sum();
    money::format_currency(total)
}

/// Build recent sales views for a user.
pub fn build_recent_sales(kernel: &crate::kernel::Kernel, uid: i64, limit: usize) -> Vec<SaleView> {
    kernel
        .recent_sales_for_user(uid, limit)
        .into_iter()
        .map(|sale| {
            let product_name = kernel
                .storage
                .find_product_by_id(sale.product_id)
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "Ukjent".to_string());
            SaleView {
                product_name,
                price: money::format_currency(sale.price_paid),
            }
        })
        .collect()
}
