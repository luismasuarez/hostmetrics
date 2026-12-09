//! OpenAPI 3.1 document shared by the runtime endpoint and `xtask openapi`.
//!
//! The document is derived from the same `#[utoipa::path]` attributes that
//! register the axum handlers, so the contract cannot drift from the router.

use axum::Router;
use utoipa::openapi::security::{Http, HttpAuthScheme, SecurityScheme};
use utoipa::openapi::{Components, Info, License, OpenApi, Server};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::handlers;
use crate::state::AppState;

/// Builds the axum routes and the matching OpenAPI document.
pub(crate) fn build() -> (Router<AppState>, OpenApi) {
    let (router, mut api) = OpenApiRouter::<AppState>::new()
        .routes(routes!(handlers::health))
        .routes(routes!(handlers::ready))
        .routes(routes!(handlers::openapi))
        .routes(routes!(handlers::pair))
        .routes(routes!(handlers::info))
        .routes(routes!(handlers::snapshot))
        .routes(routes!(handlers::cpu))
        .routes(routes!(handlers::memory))
        .routes(routes!(handlers::gpus))
        .routes(routes!(handlers::networks))
        .routes(routes!(handlers::disks))
        .routes(routes!(handlers::batteries))
        .routes(routes!(handlers::components))
        .routes(routes!(handlers::apps))
        .routes(routes!(handlers::processes))
        .routes(routes!(handlers::process_detail))
        .routes(routes!(handlers::events))
        .routes(routes!(handlers::rotate_token))
        .split_for_parts();

    let mut info = Info::new("Hostmetrics API", env!("CARGO_PKG_VERSION"));
    info.description = Some(
        "Read-only host metrics for paired Android clients. All data endpoints \
         require a bearer token; timestamps use RFC 3339 UTC."
            .to_owned(),
    );
    let mut license = License::new("MIT OR Apache-2.0");
    license.identifier = Some("MIT OR Apache-2.0".to_owned());
    info.license = Some(license);
    api.info = info;
    api.servers = Some(vec![Server::new("/")]);

    let components = api.components.get_or_insert_with(Components::new);
    components.add_security_scheme(
        "bearer_auth",
        SecurityScheme::Http(Http::new(HttpAuthScheme::Bearer)),
    );

    (router, api)
}

/// Returns the OpenAPI document.
pub fn document() -> OpenApi {
    build().1
}

/// Serializes the document as deterministic pretty JSON.
pub fn document_json() -> Result<String, String> {
    document()
        .to_pretty_json()
        .map_err(|error| format!("serialize OpenAPI document: {error}"))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn document_is_deterministic_and_lists_the_contract() {
        let first = document_json().unwrap();
        let second = document_json().unwrap();
        assert_eq!(first, second);

        let value: serde_json::Value = serde_json::from_str(&first).unwrap();
        assert_eq!(value["openapi"], "3.1.0");
        assert_eq!(value["info"]["version"], env!("CARGO_PKG_VERSION"));
        assert!(value["paths"]["/api/v1/events"].get("get").is_some());
        assert!(
            value["paths"]["/api/v1/devices/rotate"]
                .get("post")
                .is_some()
        );
        assert_eq!(
            value["components"]["securitySchemes"]["bearer_auth"]["scheme"],
            "bearer"
        );
        assert!(value["components"]["schemas"].get("Snapshot").is_some());
    }
}
