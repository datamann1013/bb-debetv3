pub mod state;
pub mod templates;
pub mod routes;

use std::sync::Arc;
use axum::Router;

use crate::kernel::Kernel;
use state::AppState;

/// Build the axum router with all routes.
pub fn app(kernel: Kernel) -> Router {
    let state = AppState::new(kernel);
    routes::router(state)
}

/// Build the axum router with shared state (for testing).
pub fn app_with_state(state: Arc<AppState>) -> Router {
    routes::router(state)
}
