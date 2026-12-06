use std::sync::{Arc, Mutex};
use crate::kernel::Kernel;
use crate::kernel::transactions::CartItem;

/// Who is currently using the kiosk.
#[derive(Debug, Clone, PartialEq)]
pub enum Session {
    LoggedOut,
    User(i64),
    Glass,
}

/// Shared application state — one kiosk, one user, one cart.
pub struct AppState {
    pub kernel: Mutex<Kernel>,
    pub cart: Mutex<Vec<CartItem>>,
    pub session: Mutex<Session>,
    pub is_admin: Mutex<bool>,
}

impl AppState {
    pub fn new(kernel: Kernel) -> Arc<Self> {
        Arc::new(Self {
            kernel: Mutex::new(kernel),
            cart: Mutex::new(Vec::new()),
            session: Mutex::new(Session::LoggedOut),
            is_admin: Mutex::new(false),
        })
    }
}
