//! Bearer token extractor.

use std::net::SocketAddr;

use axum::extract::FromRequestParts;
use axum::extract::connect_info::ConnectInfo;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use hostmetrics_auth::{Principal, Scope};
use hostmetrics_storage::AuditEvent;

use crate::error::ApiError;
use crate::request::RequestId;
use crate::state::AppState;

/// A request authenticated as a paired device.
pub struct AuthenticatedDevice(pub Principal);

impl FromRequestParts<AppState> for AuthenticatedDevice {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let request_id = parts
            .extensions
            .get::<RequestId>()
            .and_then(RequestId::as_deref)
            .map(str::to_owned);
        let remote_ip = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0.ip());

        let Some(token) = bearer_token(parts) else {
            audit_failure(
                state,
                remote_ip,
                "missing or malformed authorization header",
            );
            return Err(ApiError::unauthorized("missing or invalid bearer token")
                .with_request_id(request_id));
        };

        match state.auth.authenticate(token) {
            Ok(principal) => {
                if principal.has_scope(Scope::Read) {
                    Ok(Self(principal))
                } else {
                    audit_failure(state, remote_ip, "token lacks the read scope");
                    Err(ApiError::forbidden("the token lacks the required scope")
                        .with_request_id(request_id))
                }
            }
            Err(error) => {
                audit_failure(state, remote_ip, &error.to_string());
                Err(ApiError::from_auth(error).with_request_id(request_id))
            }
        }
    }
}

fn bearer_token(parts: &Parts) -> Option<&str> {
    let value = parts.headers.get(AUTHORIZATION)?.to_str().ok()?;
    let mut fields = value.splitn(2, ' ');
    let scheme = fields.next()?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    fields
        .next()
        .map(str::trim)
        .filter(|token| !token.is_empty())
}

fn audit_failure(state: &AppState, remote_ip: Option<std::net::IpAddr>, detail: &str) {
    let event = AuditEvent::new("auth_failed", "failure")
        .with_remote_ip(remote_ip)
        .with_detail(detail);
    if let Err(error) = state.audit.record(&event) {
        tracing::warn!(error = %error, "failed to write auth audit event");
    }
}
