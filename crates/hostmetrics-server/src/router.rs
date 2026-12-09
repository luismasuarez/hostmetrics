//! Axum router for the version 1 API.

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware;

use crate::handlers;
use crate::openapi;
use crate::request::assign_request_id;
use crate::state::AppState;

/// Maximum accepted request body size.
pub const MAX_BODY_BYTES: usize = 16 * 1024;

/// Builds the API router.
pub fn router(state: AppState) -> Router {
    let (router, document) = openapi::build();
    let document = document.to_pretty_json().unwrap_or_else(|error| {
        tracing::error!(error = %error, "failed to generate the OpenAPI document");
        "{}".to_owned()
    });

    router
        .fallback(handlers::not_found)
        .method_not_allowed_fallback(handlers::method_not_allowed)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(middleware::from_fn(assign_request_id))
        .with_state(state.with_openapi(document))
}
