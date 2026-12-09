//! HTTP handlers for the version 1 API.

use std::convert::Infallible;
use std::time::Duration;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use hostmetrics_auth::Device;
use hostmetrics_model::{
    AppGroup, BatterySnapshot, Capability, ComponentSnapshot, CpuSnapshot, DiskSnapshot,
    GpuSnapshot, HostInfo, MemorySnapshot, NetworkSnapshot, ProcessInfo, SCHEMA_VERSION,
};
use hostmetrics_storage::AuditEvent;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::WatchStream;
use utoipa::ToSchema;

use crate::auth::AuthenticatedDevice;
use crate::error::{ApiError, ProblemDetails};
use crate::request::{ClientIp, RequestId};
use crate::state::AppState;

const DEFAULT_PROCESS_LIMIT: usize = 50;
const MAX_PROCESS_LIMIT: usize = 200;
const API_VERSION: &str = "v1";

/// Response of `GET /health`.
#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    /// Always `ok` when the process is serving requests.
    pub status: &'static str,
    /// Agent version.
    pub version: &'static str,
    /// Whole seconds since the server started.
    pub uptime_secs: u64,
}

/// Liveness endpoint. It does not touch the sampler or the database.
#[utoipa::path(
    get,
    path = "/health",
    security(()),
    responses((status = 200, description = "The agent is serving requests", body = HealthResponse))
)]
pub async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
        uptime_secs: state.uptime_secs(),
    })
}

/// Response of `GET /ready`.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReadyResponse {
    /// Always `ready` on a 200 response.
    pub status: &'static str,
    /// Seconds since the last successful collection.
    pub snapshot_age_secs: u64,
}

/// Readiness endpoint. Returns 503 when the snapshot is missing or stale.
#[utoipa::path(
    get,
    path = "/ready",
    security(()),
    responses(
        (status = 200, description = "The sampler has a fresh snapshot", body = ReadyResponse),
        (status = 503, description = "No snapshot yet or the snapshot is stale", body = ProblemDetails, content_type = "application/problem+json"),
    )
)]
pub async fn ready(
    State(state): State<AppState>,
    request_id: RequestId,
) -> Result<Json<ReadyResponse>, ApiError> {
    let request_id = request_id.into_option();
    let view = state.sampler.current();
    let Some(generated_at) = view.generated_at else {
        return Err(
            ApiError::service_unavailable("the sampler has not produced a snapshot yet")
                .with_request_id(request_id),
        );
    };

    let age = (OffsetDateTime::now_utc() - generated_at).whole_seconds();
    let snapshot_age_secs = u64::try_from(age.max(0)).unwrap_or(0);
    let max_interval_ms = view
        .collectors
        .iter()
        .map(|collector| collector.interval_ms)
        .max()
        .unwrap_or(1000);
    let threshold_secs = max_interval_ms.saturating_mul(3).max(10_000).div_ceil(1000);

    if snapshot_age_secs > threshold_secs {
        return Err(ApiError::service_unavailable(format!(
            "the last snapshot is {snapshot_age_secs}s old (limit {threshold_secs}s)"
        ))
        .with_request_id(request_id));
    }

    Ok(Json(ReadyResponse {
        status: "ready",
        snapshot_age_secs,
    }))
}

/// Serves the generated OpenAPI document.
#[utoipa::path(
    get,
    path = "/openapi.json",
    security(()),
    responses((status = 200, description = "OpenAPI 3.1 document", content_type = "application/json"))
)]
pub async fn openapi(State(state): State<AppState>) -> Response {
    let mut response = Response::new(axum::body::Body::from(state.openapi.as_ref().clone()));
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=utf-8"),
    );
    response
}

/// Service identity inside [`InfoResponse`].
#[derive(Debug, Serialize, ToSchema)]
pub struct ServiceInfo {
    /// Service name.
    pub name: &'static str,
    /// Service version.
    pub version: &'static str,
}

/// Collector health as exposed over HTTP.
#[derive(Debug, Serialize, ToSchema)]
pub struct CollectorStatusResponse {
    /// Collector identifier.
    pub id: String,
    /// Collector implementation version.
    pub version: String,
    /// Effective interval in milliseconds.
    pub interval_ms: u64,
    /// `starting`, `ok`, `degraded` or `disabled`.
    pub status: String,
    /// Consecutive failures.
    pub consecutive_failures: u32,
    /// Last error, when the collector is not healthy.
    pub last_error: Option<String>,
    /// Last successful collection time in UTC.
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_success: Option<OffsetDateTime>,
}

/// Response of `GET /api/v1/info`.
#[derive(Debug, Serialize, ToSchema)]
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
    pub collectors: Vec<CollectorStatusResponse>,
    /// Capabilities provided by the registered collectors.
    pub capabilities: Vec<Capability>,
}

/// Returns version, host identity, collector health and capabilities.
#[utoipa::path(
    get,
    path = "/api/v1/info",
    responses(
        (status = 200, description = "Agent identity, collector health and capabilities", body = InfoResponse),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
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
        collectors: view
            .collectors
            .iter()
            .map(|collector| CollectorStatusResponse {
                id: collector.id.clone(),
                version: collector.version.clone(),
                interval_ms: collector.interval_ms,
                status: collector.status.as_str().to_owned(),
                consecutive_failures: collector.consecutive_failures,
                last_error: collector.last_error.clone(),
                last_success: collector.last_success,
            })
            .collect(),
        capabilities: view.capabilities.clone(),
    })
}

/// Returns the latest merged snapshot.
#[utoipa::path(
    get,
    path = "/api/v1/snapshot",
    responses(
        (status = 200, description = "Latest merged snapshot", body = hostmetrics_model::Snapshot),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn snapshot(State(state): State<AppState>, _principal: AuthenticatedDevice) -> Response {
    let view = state.sampler.current();
    let snapshot = view.snapshot.as_ref().clone();
    let mut response = Json(snapshot).into_response();
    no_store(&mut response);
    if let Ok(value) = HeaderValue::from_str(&view.snapshot.snapshot_id.to_string()) {
        response.headers_mut().insert("x-snapshot-id", value);
    }
    response
}

/// Returns the latest CPU section.
#[utoipa::path(
    get,
    path = "/api/v1/cpu",
    responses(
        (status = 200, description = "CPU usage and frequency, or null when disabled", body = CpuSnapshot),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn cpu(State(state): State<AppState>, _principal: AuthenticatedDevice) -> Response {
    no_store_json(state.sampler.current().snapshot.cpu.clone())
}

/// Returns the latest memory section.
#[utoipa::path(
    get,
    path = "/api/v1/memory",
    responses(
        (status = 200, description = "RAM and swap usage, or null when disabled", body = MemorySnapshot),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn memory(State(state): State<AppState>, _principal: AuthenticatedDevice) -> Response {
    no_store_json(state.sampler.current().snapshot.memory.clone())
}

/// Returns the latest GPUs.
#[utoipa::path(
    get,
    path = "/api/v1/gpus",
    responses(
        (status = 200, description = "GPU list, possibly empty", body = Vec<GpuSnapshot>),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn gpus(State(state): State<AppState>, _principal: AuthenticatedDevice) -> Response {
    no_store_json(state.sampler.current().snapshot.gpus.clone())
}

/// Returns the latest network interfaces.
#[utoipa::path(
    get,
    path = "/api/v1/networks",
    responses(
        (status = 200, description = "Network interfaces with totals, rates and addresses", body = Vec<NetworkSnapshot>),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn networks(State(state): State<AppState>, _principal: AuthenticatedDevice) -> Response {
    no_store_json(state.sampler.current().snapshot.networks.clone())
}

/// Returns the latest disks and filesystems.
#[utoipa::path(
    get,
    path = "/api/v1/disks",
    responses(
        (status = 200, description = "Disks and filesystems with usage and I/O", body = Vec<DiskSnapshot>),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn disks(State(state): State<AppState>, _principal: AuthenticatedDevice) -> Response {
    no_store_json(state.sampler.current().snapshot.disks.clone())
}

/// Returns the latest batteries.
#[utoipa::path(
    get,
    path = "/api/v1/batteries",
    responses(
        (status = 200, description = "Batteries and UPS devices, possibly empty", body = Vec<BatterySnapshot>),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn batteries(State(state): State<AppState>, _principal: AuthenticatedDevice) -> Response {
    no_store_json(state.sampler.current().snapshot.batteries.clone())
}

/// Returns the latest hardware components.
#[utoipa::path(
    get,
    path = "/api/v1/components",
    responses(
        (status = 200, description = "Temperature sensors, possibly empty", body = Vec<ComponentSnapshot>),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn components(
    State(state): State<AppState>,
    _principal: AuthenticatedDevice,
) -> Response {
    no_store_json(state.sampler.current().snapshot.components.clone())
}

/// Returns the application groups.
#[utoipa::path(
    get,
    path = "/api/v1/apps",
    responses(
        (status = 200, description = "Applications ordered by CPU, memory and id", body = Vec<AppGroup>),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn apps(State(state): State<AppState>, _principal: AuthenticatedDevice) -> Response {
    let mut apps = state.sampler.current().snapshot.apps.clone();
    apps.sort_by(|left, right| {
        right
            .cpu_percent
            .total_cmp(&left.cpu_percent)
            .then_with(|| right.memory_bytes.cmp(&left.memory_bytes))
            .then_with(|| left.id.cmp(&right.id))
    });
    no_store_json(apps)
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
#[derive(Debug, Serialize, ToSchema)]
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
#[utoipa::path(
    get,
    path = "/api/v1/processes",
    params(
        ("sort" = Option<String>, Query, description = "cpu, memory, pid or name"),
        ("limit" = Option<String>, Query, description = "Page size between 1 and 200"),
        ("offset" = Option<String>, Query, description = "Non-negative offset"),
    ),
    responses(
        (status = 200, description = "One page of the process list", body = ProcessPage),
        (status = 400, description = "Invalid query parameters", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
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

/// Returns a single process by PID.
#[utoipa::path(
    get,
    path = "/api/v1/processes/{pid}",
    params(("pid" = u32, Path, description = "Process identifier")),
    responses(
        (status = 200, description = "Process detail", body = ProcessInfo),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 404, description = "Process not found in the current snapshot", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn process_detail(
    State(state): State<AppState>,
    _principal: AuthenticatedDevice,
    Path(pid): Path<u32>,
    request_id: RequestId,
) -> Result<Response, ApiError> {
    let view = state.sampler.current();
    let process = view
        .snapshot
        .processes
        .as_ref()
        .and_then(|processes| processes.items.iter().find(|process| process.pid == pid))
        .cloned();

    match process {
        Some(process) => Ok(no_store_json(process)),
        None => Err(
            ApiError::not_found(format!("process {pid} is not in the current snapshot"))
                .with_request_id(request_id.into_option()),
        ),
    }
}

/// Streams snapshots as server-sent events.
#[utoipa::path(
    get,
    path = "/api/v1/events",
    responses(
        (status = 200, description = "SSE stream with the current snapshot and later updates", content_type = "text/event-stream"),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn events(State(state): State<AppState>, _principal: AuthenticatedDevice) -> Response {
    let current = state.sampler.current();
    let mut receiver = state.sampler.subscribe();
    // Mark the initial value as seen so it is not repeated by WatchStream.
    let _ = receiver.borrow_and_update();

    let updates = WatchStream::new(receiver)
        .map(|view| Ok::<Event, Infallible>(snapshot_event(view.snapshot.as_ref())));
    let stream = tokio_stream::once(Ok::<Event, Infallible>(snapshot_event(
        current.snapshot.as_ref(),
    )))
    .chain(updates);

    let mut response = Sse::new(stream)
        .keep_alive(
            KeepAlive::new()
                .interval(Duration::from_secs(15))
                .text("keep-alive"),
        )
        .into_response();
    no_store(&mut response);
    response
}

fn snapshot_event(snapshot: &hostmetrics_model::Snapshot) -> Event {
    match Event::default().event("snapshot").json_data(snapshot) {
        Ok(event) => event,
        Err(_) => Event::default()
            .event("error")
            .data("failed to encode snapshot"),
    }
}

/// Pairing request body.
#[derive(Debug, Deserialize, ToSchema)]
pub struct PairRequest {
    /// `XXXX-XXXX-XXXX` code.
    pub code: String,
    /// Human-readable device name.
    pub device_name: String,
}

/// Paired device as exposed over HTTP.
#[derive(Debug, Serialize, ToSchema)]
pub struct DeviceDto {
    /// Stable device identifier.
    pub id: String,
    /// Display name chosen during pairing.
    pub name: String,
    /// Granted scopes.
    pub scopes: Vec<String>,
    /// Pairing time in UTC.
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// Last authentication time in UTC.
    #[serde(with = "time::serde::rfc3339")]
    pub last_seen_at: OffsetDateTime,
    /// Revocation time, when the device was revoked.
    #[serde(with = "time::serde::rfc3339::option")]
    pub revoked_at: Option<OffsetDateTime>,
}

fn device_dto(device: &Device) -> DeviceDto {
    DeviceDto {
        id: device.id.to_string(),
        name: device.name.clone(),
        scopes: device
            .scopes
            .iter()
            .map(|scope| scope.as_str().to_owned())
            .collect(),
        created_at: device.created_at,
        last_seen_at: device.last_seen_at,
        revoked_at: device.revoked_at,
    }
}

/// Pairing response. The token is returned exactly once.
#[derive(Debug, Serialize, ToSchema)]
pub struct PairResponse {
    /// Always `Bearer`.
    pub token_type: &'static str,
    /// Opaque bearer token.
    pub token: String,
    /// Paired device.
    pub device: DeviceDto,
    /// Granted scopes.
    pub scopes: Vec<String>,
    /// Token expiry.
    #[serde(with = "time::serde::rfc3339::option")]
    pub expires_at: Option<OffsetDateTime>,
}

/// Exchanges a pairing code for a device token.
#[utoipa::path(
    post,
    path = "/api/v1/pair",
    security(()),
    request_body = PairRequest,
    responses(
        (status = 200, description = "Pairing succeeded and the token is returned once", body = PairResponse),
        (status = 400, description = "Invalid JSON or device name", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 401, description = "Invalid or expired pairing code", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 413, description = "Request body exceeds 16 KiB", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 415, description = "Content type is not application/json", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 429, description = "Pairing rate limit or attempts exhausted", body = ProblemDetails, content_type = "application/problem+json"),
    )
)]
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
            let response = PairResponse {
                token_type: "Bearer",
                token: paired.token,
                scopes: paired
                    .device
                    .scopes
                    .iter()
                    .map(|scope| scope.as_str().to_owned())
                    .collect(),
                device: device_dto(&paired.device),
                expires_at: paired.expires_at,
            };
            Ok(no_store_json(response))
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

/// Issues a new token for the authenticated device and revokes the old one.
#[utoipa::path(
    post,
    path = "/api/v1/devices/rotate",
    responses(
        (status = 200, description = "A new token; the previous one is revoked", body = PairResponse),
        (status = 401, description = "Missing or invalid bearer token", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 403, description = "The device was revoked", body = ProblemDetails, content_type = "application/problem+json"),
        (status = 500, description = "The token store failed", body = ProblemDetails, content_type = "application/problem+json"),
    ),
    security(("bearer_auth" = []))
)]
pub async fn rotate_token(
    State(state): State<AppState>,
    principal: AuthenticatedDevice,
    request_id: RequestId,
) -> Result<Response, ApiError> {
    let request_id = request_id.into_option();
    match state.auth.rotate_token(principal.0.device_id) {
        Ok(rotated) => {
            record_audit(
                &state,
                AuditEvent::new("token_rotated", "success").with_device(rotated.device.id),
            );
            let response = PairResponse {
                token_type: "Bearer",
                token: rotated.token,
                scopes: rotated
                    .device
                    .scopes
                    .iter()
                    .map(|scope| scope.as_str().to_owned())
                    .collect(),
                device: device_dto(&rotated.device),
                expires_at: rotated.expires_at,
            };
            Ok(no_store_json(response))
        }
        Err(error) => {
            record_audit(
                &state,
                AuditEvent::new("token_rotation_failed", "failure")
                    .with_device(principal.0.device_id)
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

fn no_store_json<T: Serialize>(value: T) -> Response {
    let mut response = Json(value).into_response();
    no_store(&mut response);
    response
}

fn no_store(response: &mut Response) {
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
}

fn record_audit(state: &AppState, event: AuditEvent) {
    if let Err(error) = state.audit.record(&event) {
        tracing::warn!(error = %error, "failed to write audit event");
    }
}
