//! Shared router state.

use std::sync::Arc;

use hostmetrics_auth::{AuthService, PairRateLimiter};
use hostmetrics_core::SamplerClient;
use hostmetrics_storage::AuditLog;
use time::OffsetDateTime;

/// State cloned into every request.
#[derive(Clone)]
pub struct AppState {
    /// Read side of the sampler.
    pub sampler: SamplerClient,
    /// Pairing and token service.
    pub auth: Arc<AuthService>,
    /// Audit log writer.
    pub audit: Arc<AuditLog>,
    /// Stable host identifier.
    pub host_id: String,
    /// Server start time.
    pub started_at: OffsetDateTime,
    /// Per-IP pairing limiter.
    pub pair_limiter: Arc<PairRateLimiter>,
    /// Serialized OpenAPI document served by `/openapi.json`.
    pub openapi: Arc<String>,
}

impl AppState {
    /// Builds the state with a fresh pairing rate limiter.
    pub fn new(
        sampler: SamplerClient,
        auth: Arc<AuthService>,
        audit: Arc<AuditLog>,
        host_id: impl Into<String>,
    ) -> Self {
        Self {
            sampler,
            auth,
            audit,
            host_id: host_id.into(),
            started_at: OffsetDateTime::now_utc(),
            pair_limiter: Arc::new(PairRateLimiter::new()),
            openapi: Arc::new(String::new()),
        }
    }

    /// Attaches the serialized OpenAPI document served by the router.
    pub fn with_openapi(mut self, document: impl Into<String>) -> Self {
        self.openapi = Arc::new(document.into());
        self
    }

    /// Whole seconds since the server started.
    pub fn uptime_secs(&self) -> u64 {
        let elapsed = (OffsetDateTime::now_utc() - self.started_at).whole_seconds();
        u64::try_from(elapsed.max(0)).unwrap_or(0)
    }
}
