//! HTTP handlers for the version 1 API.

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Query, State};
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::response::{IntoResponse, Response};
use hostmetrics_model::{Capability, HostInfo, ProcessInfo, SCHEMA_VERSION};
use hostmetrics_storage::AuditEvent;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::auth::AuthenticatedDevice;
use crate::error::ApiError;
use crate::request::{ClientIp, RequestId};
use crate::state::AppState;

const DEFAULT_PROCESS_LIMIT: usize = 50;
const MAX_PROCESS_LIMIT: usize = 200;
const API_VERSION: &str = "v1";

/// Response of `GET /health`.
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    /// Always `ok` when the process is serving requests.
    pub status: &'static str,
    /// Agent version.
    pub version: &'static str,
    /// Whole seconds since the server started.
    pub uptime_secs: u64,
}

/// Liveness endpoint. It does not touch the sampler or the database.
pub async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
        uptime_secs: state.uptime_secs(),
    })
}

/// Service identity inside [`InfoResponse`].
#[derive(Debug, Serialize)]
pub struct ServiceInfo {
    /// Service name.
    pub name: &'static str,
    /// Service version.
    pub version: &'static str,
}

/// Response of `GET /api/v1/info`.
#[derive(Debug, Serialize)]
pub struct InfoResponse {
    /// API version.
    pub api_version: &'static str,
    /// Service identity.
    pub service: ServiceInfo,
    /// Stable host identifier.
    pub host_id: String,
    /// Snapshot schema version.
    pub schema_version: u16,
    /// Current snapshot identifier.
    pub snapshot_id: u64,
    /// Seconds since the last successful collection.
    pub snapshot_age_secs: Option<u64>,
    /// Server start time.
    #[serde(with = "time::serde::rfc3339")]
    pub started_at: OffsetDateTime,
    /// Last successful collection time.
    #[serde(with = "time::serde::rfc3339::option")]
    pub generated_at: Option<OffsetDateTime>,
    /// Host identity.
    pub host: HostInfo,
    /// Collector health.
    pub collectors: Vec<hostmetrics_core::CollectorStatus>,
    /// Capabilities provided by the registered collectors.
    pub capabilities: Vec<Capability>,
}

/// Returns version, host identity, collector health and capabilities.
pub async fn info(
    State(state): State<AppState>,
    _principal: AuthenticatedDevice,
) -> Json<InfoResponse> {
    let view = state.sampler.current();
    let snapshot_age_secs = view.generated_at.map(|generated_at| {
        let age = (OffsetDateTime::now_utc() - generated_at).whole_seconds();
        u64::try_from(age.max(0)).unwrap_or(0)
    });

    Json(InfoResponse {
        api_version: API_VERSION,
        service: ServiceInfo {
            name: "hostmetrics",
            version: env!("CARGO_PKG_VERSION"),
        },
        host_id: state.host_id.clone(),
        schema_version: SCHEMA_VERSION,
        snapshot_id: view.snapshot.snapshot_id,
        snapshot_age_secs,
        started_at: view.started_at,
        generated_at: view.generated_at,
        host: view.snapshot.host.clone(),
        collectors: view.collectors.clone(),
        capabilities: view.capabilities.clone(),
    })
}

/// Returns the latest merged snapshot.
pub async fn snapshot(State(state): State<AppState>, _principal: AuthenticatedDevice) -> Response {
    let view = state.sampler.current();
    let snapshot = view.snapshot.as_ref().clone();
    let mut response = Json(snapshot).into_response();
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    if let Ok(value) = HeaderValue::from_str(&view.snapshot.snapshot_id.to_string()) {
        response.headers_mut().insert("x-snapshot-id", value);
    }
    response
}

/// Query parameters of `GET /api/v1/processes`.
#[derive(Debug, Default, Deserialize)]
pub struct ProcessesQuery {
    /// `cpu`, `memory`, `pid` or `name`.
    pub sort: Option<String>,
    /// Page size, at most 200.
    pub limit: Option<String>,
    /// Offset into the sorted list.
    pub offset: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortBy {
    Cpu,
    Memory,
    Pid,
    Name,
}

/// One page of the process list.
#[derive(Debug, Serialize)]
pub struct ProcessPage {
    /// Total processes in the snapshot.
    pub total: usize,
    /// Requested offset.
    pub offset: usize,
    /// Effective page size.
    pub limit: usize,
    /// Processes in this page.
    pub items: Vec<ProcessInfo>,
}

/// Returns a paginated, sorted process list.
pub async fn processes(
    State(state): State<AppState>,
    _principal: AuthenticatedDevice,
    Query(query): Query<ProcessesQuery>,
    request_id: RequestId,
) -> Result<Json<ProcessPage>, ApiError> {
    let request_id = request_id.into_option();
    let sort = parse_sort(query.sort.as_deref())
        .map_err(|error| error.with_request_id(request_id.clone()))?;
    let limit = match parse_usize(query.limit.as_deref(), "limit")
        .map_err(|error| error.with_request_id(request_id.clone()))?
    {
        Some(limit) if limit == 0 || limit > MAX_PROCESS_LIMIT => {
            return Err(ApiError::bad_request(format!(
                "limit must be between 1 and {MAX_PROCESS_LIMIT}"
            ))
            .with_request_id(request_id));
        }
        Some(limit) => limit,
        None => DEFAULT_PROCESS_LIMIT,
    };
    let offset = parse_usize(query.offset.as_deref(), "offset")
        .map_err(|error| error.with_request_id(request_id.clone()))?
        .unwrap_or(0);

    let view = state.sampler.current();
    let mut items: Vec<&ProcessInfo> = view
        .snapshot
        .processes
        .as_ref()
        .map(|processes| processes.items.iter().collect())
        .unwrap_or_default();
    let total = items.len();

    match sort {
        SortBy::Cpu => items.sort_by(|left, right| {
            right
                .cpu_percent
                .total_cmp(&left.cpu_percent)
                .then_with(|| left.pid.cmp(&right.pid))
        }),
        SortBy::Memory => items.sort_by(|left, right| {
            right
                .memory_bytes
                .cmp(&left.memory_bytes)
                .then_with(|| left.pid.cmp(&right.pid))
        }),
        SortBy::Pid => items.sort_by_key(|process| process.pid),
        SortBy::Name => items.sort_by(|left, right| {
            left.name
                .cmp(&right.name)
                .then_with(|| left.pid.cmp(&right.pid))
        }),
    }

    let page = items
        .into_iter()
        .skip(offset)
        .take(limit)
        .cloned()
        .collect();

    Ok(Json(ProcessPage {
        total,
        offset,
        limit,
        items: page,
    }))
}

/// Pairing request body.
#[derive(Debug, Deserialize)]
pub struct PairRequest {
    /// `XXXX-XXXX-XXXX` code.
    pub code: String,
    /// Human-readable device name.
    pub device_name: String,
}

/// Pairing response. The token is returned exactly once.
#[derive(Debug, Serialize)]
pub struct PairResponse {
    /// Always `Bearer`.
    pub token_type: &'static str,
    /// Opaque bearer token.
    pub token: String,
    /// Paired device.
    pub device: hostmetrics_auth::Device,
    /// Granted scopes.
    pub scopes: Vec<&'static str>,
    /// Token expiry.
    #[serde(with = "time::serde::rfc3339::option")]
    pub expires_at: Option<OffsetDateTime>,
}

/// Exchanges a pairing code for a device token.
pub async fn pair(
    State(state): State<AppState>,
    ip: ClientIp,
    request_id: RequestId,
    payload: Result<Json<PairRequest>, JsonRejection>,
) -> Result<Response, ApiError> {
    let request_id = request_id.into_option();

    if !state.pair_limiter.check(ip.0) {
        record_audit(
            &state,
            AuditEvent::new("pairing_rate_limited", "failure")
                .with_remote_ip(Some(ip.0))
                .with_detail("per-IP pairing rate limit"),
        );
        return Err(
            ApiError::too_many_requests("too many pairing attempts from this address")
                .with_request_id(request_id),
        );
    }

    let Json(request) = payload.map_err(|rejection| {
        let status = rejection.status();
        ApiError::from_body_rejection(
            status,
            format!("invalid request body: {}", rejection.body_text()),
        )
        .with_request_id(request_id.clone())
    })?;

    match state.auth.pair(&request.code, &request.device_name) {
        Ok(paired) => {
            record_audit(
                &state,
                AuditEvent::new("pairing_succeeded", "success")
                    .with_device(paired.device.id)
                    .with_remote_ip(Some(ip.0))
                    .with_detail(format!("device: {}", paired.device.name)),
            );
            let scopes = paired
                .device
                .scopes
                .iter()
                .map(|scope| scope.as_str())
                .collect();
            let response = PairResponse {
                token_type: "Bearer",
                token: paired.token,
                device: paired.device,
                scopes,
                expires_at: paired.expires_at,
            };
            let mut response = Json(response).into_response();
            response
                .headers_mut()
                .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
            Ok(response)
        }
        Err(error) => {
            record_audit(
                &state,
                AuditEvent::new("pairing_failed", "failure")
                    .with_remote_ip(Some(ip.0))
                    .with_detail(error.to_string()),
            );
            Err(ApiError::from_auth(error).with_request_id(request_id))
        }
    }
}

/// Fallback for unknown routes.
pub async fn not_found(request_id: RequestId) -> ApiError {
    ApiError::not_found("the requested route does not exist")
        .with_request_id(request_id.into_option())
}

/// Fallback for known routes called with an unsupported method.
pub async fn method_not_allowed(request_id: RequestId) -> ApiError {
    ApiError::method_not_allowed("the requested method is not supported for this route")
        .with_request_id(request_id.into_option())
}

fn parse_sort(value: Option<&str>) -> Result<SortBy, ApiError> {
    match value.unwrap_or("cpu") {
        "cpu" => Ok(SortBy::Cpu),
        "memory" => Ok(SortBy::Memory),
        "pid" => Ok(SortBy::Pid),
        "name" => Ok(SortBy::Name),
        other => Err(ApiError::bad_request(format!(
            "unknown sort value `{other}`; expected cpu, memory, pid or name"
        ))),
    }
}

fn parse_usize(value: Option<&str>, field: &str) -> Result<Option<usize>, ApiError> {
    match value {
        Some(raw) => raw.parse::<usize>().map(Some).map_err(|_| {
            ApiError::bad_request(format!("`{field}` must be a non-negative integer"))
        }),
        None => Ok(None),
    }
}

fn record_audit(state: &AppState, event: AuditEvent) {
    if let Err(error) = state.audit.record(&event) {
        tracing::warn!(error = %error, "failed to write audit event");
    }
}
