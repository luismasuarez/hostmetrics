//! Axum router for the version 1 API.

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{get, post};

use crate::handlers;
use crate::request::assign_request_id;
use crate::state::AppState;

/// Maximum accepted request body size.
pub const MAX_BODY_BYTES: usize = 16 * 1024;

/// Builds the API router.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(handlers::health))
        .route("/api/v1/pair", post(handlers::pair))
        .route("/api/v1/info", get(handlers::info))
        .route("/api/v1/snapshot", get(handlers::snapshot))
        .route("/api/v1/processes", get(handlers::processes))
        .fallback(handlers::not_found)
        .method_not_allowed_fallback(handlers::method_not_allowed)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(middleware::from_fn(assign_request_id))
        .with_state(state)
}
