use crate::{
    handlers::health::check_health, middlewares::request_logger::log_request, state::AppState,
};
use axum::{Router, middleware, routing::get};

/// Setups the [`axum::Router`] instance with routing and middlewares and returns it.
pub fn setup_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(check_health))
        .layer(middleware::from_fn(log_request))
        .with_state(state)
}
