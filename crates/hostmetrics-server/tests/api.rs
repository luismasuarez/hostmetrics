//! HTTP contract tests for the version 1 API.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, Response, StatusCode, header};
use hostmetrics_auth::{AuthService, Scope};
use hostmetrics_core::{CollectorHealth, CollectorStatus, SamplerClient, SamplerView};
use hostmetrics_model::{
    Capability, CpuCore, CpuSnapshot, HostInfo, MemorySnapshot, ProcessInfo, ProcessSnapshot,
    ProcessStatus, Snapshot,
};
use hostmetrics_server::{AppState, router};
use hostmetrics_storage::{AuditLog, RedbStore};
use serde_json::{Value, json};
use time::OffsetDateTime;
use tokio::sync::watch;
use tower::ServiceExt;

struct TestApp {
    app: Router,
    auth: Arc<AuthService>,
    audit_path: std::path::PathBuf,
    _directory: tempfile::TempDir,
    _view: watch::Sender<Arc<SamplerView>>,
}

fn host() -> HostInfo {
    HostInfo {
        hostname: "test-host".to_owned(),
        os_name: "Linux".to_owned(),
        os_version: "7.0".to_owned(),
        kernel_version: "7.0.0".to_owned(),
        arch: "x86_64".to_owned(),
        uptime_secs: 3600,
        boot_time: None,
    }
}

fn process(pid: u32, name: &str, memory: u64) -> ProcessInfo {
    ProcessInfo {
        pid,
        parent_pid: Some(1),
        name: name.to_owned(),
        user: None,
        status: ProcessStatus::Sleeping,
        cpu_percent: 1.5,
        memory_bytes: memory,
        virtual_memory_bytes: memory * 2,
        start_time: None,
        run_time_secs: 60,
        cmdline: None,
        executable: None,
        gpu_percent: None,
        gpu_memory_bytes: None,
    }
}

fn snapshot() -> Snapshot {
    let now = OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap();
    let mut snapshot = Snapshot::empty(7, now, host());
    snapshot.cpu = Some(CpuSnapshot {
        overall_usage_percent: 12.5,
        per_core: vec![CpuCore {
            id: 0,
            usage_percent: 12.5,
            frequency_mhz: 3200,
        }],
        load_average: None,
        frequency_mhz: Some(3200),
    });
    snapshot.memory = Some(MemorySnapshot {
        total_bytes: 8 * 1024 * 1024 * 1024,
        used_bytes: 2 * 1024 * 1024 * 1024,
        available_bytes: 6 * 1024 * 1024 * 1024,
        free_bytes: 4 * 1024 * 1024 * 1024,
        cached_bytes: None,
        buffers_bytes: None,
        swap_total_bytes: 0,
        swap_used_bytes: 0,
    });
    snapshot.processes = Some(ProcessSnapshot::new(vec![
        process(10, "alpha", 100),
        process(20, "beta", 300),
        process(30, "gamma", 200),
    ]));
    snapshot.extensions = BTreeMap::new();
    snapshot.validate().unwrap();
    snapshot
}

fn test_app() -> TestApp {
    let directory = tempfile::tempdir().unwrap();
    let store = Arc::new(RedbStore::open(directory.path().join("state.redb")).unwrap());
    let auth = Arc::new(AuthService::new(store).unwrap());
    let audit_path = directory.path().join("audit.jsonl");
    let audit = Arc::new(AuditLog::open(&audit_path).unwrap());

    let now = OffsetDateTime::now_utc();
    let view = Arc::new(SamplerView {
        snapshot: Arc::new(snapshot()),
        collectors: vec![CollectorStatus {
            id: "cpu".to_owned(),
            version: "0.1.0".to_owned(),
            interval_ms: 1000,
            status: CollectorHealth::Ok,
            consecutive_failures: 0,
            last_error: None,
            last_success: Some(now),
        }],
        capabilities: vec![
            Capability::HostInfo,
            Capability::Cpu,
            Capability::Memory,
            Capability::Process,
        ],
        started_at: now,
        generated_at: Some(now),
    });
    let (sender, receiver) = watch::channel(view);

    let state = AppState::new(
        SamplerClient::from_receiver(receiver),
        Arc::clone(&auth),
        audit,
        "host-test",
    );

    TestApp {
        app: router(state),
        auth,
        audit_path,
        _directory: directory,
        _view: sender,
    }
}

async fn send(app: &Router, request: Request<Body>) -> Response<Body> {
    app.clone().oneshot(request).await.unwrap()
}

async fn body_json(response: Response<Body>) -> Value {
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

fn get(path: &str) -> Request<Body> {
    Request::builder().uri(path).body(Body::empty()).unwrap()
}

fn get_with_token(path: &str, token: &str) -> Request<Body> {
    Request::builder()
        .uri(path)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap()
}

fn pair_request(code: &str, name: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/api/v1/pair")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"code": code, "device_name": name}).to_string(),
        ))
        .unwrap()
}

fn content_type(response: &Response<Body>) -> String {
    response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned()
}

#[tokio::test]
async fn health_is_public_and_echoes_request_id() {
    let app = test_app();
    let request = Request::builder()
        .uri("/health")
        .header("x-request-id", "req-123")
        .body(Body::empty())
        .unwrap();

    let response = send(&app.app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("x-request-id")
            .and_then(|value| value.to_str().ok()),
        Some("req-123")
    );
    let body = body_json(response).await;
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn snapshot_requires_a_bearer_token() {
    let app = test_app();
    let response = send(&app.app, get("/api/v1/snapshot")).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(content_type(&response), "application/problem+json");
    assert!(response.headers().contains_key(header::WWW_AUTHENTICATE));
    let request_id = response
        .headers()
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);

    let body = body_json(response).await;
    assert_eq!(body["status"], 401);
    assert!(
        body["type"]
            .as_str()
            .unwrap()
            .starts_with("urn:hostmetrics:")
    );
    assert_eq!(body["request_id"], json!(request_id));
}

#[tokio::test]
async fn pairing_unlocks_snapshot_info_and_processes() {
    let app = test_app();
    let grant = app.auth.create_pairing().unwrap();

    let response = send(&app.app, pair_request(&grant.code, "Pixel")).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
    let body = body_json(response).await;
    let token = body["token"].as_str().unwrap().to_owned();
    assert_eq!(body["token_type"], "Bearer");
    assert_eq!(body["device"]["name"], "Pixel");
    assert_eq!(body["scopes"], json!(["read"]));

    let response = send(&app.app, get_with_token("/api/v1/snapshot", &token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("x-snapshot-id")
            .and_then(|value| value.to_str().ok()),
        Some("7")
    );
    let body = body_json(response).await;
    assert_eq!(body["snapshot_id"], 7);
    assert_eq!(body["host"]["hostname"], "test-host");

    let response = send(
        &app.app,
        get_with_token("/api/v1/processes?sort=memory&limit=1", &token),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = body_json(response).await;
    assert_eq!(body["total"], 3);
    assert_eq!(body["limit"], 1);
    assert_eq!(body["items"].as_array().unwrap().len(), 1);
    assert_eq!(body["items"][0]["pid"], 20);

    let response = send(&app.app, get_with_token("/api/v1/info", &token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = body_json(response).await;
    assert_eq!(body["host_id"], "host-test");
    assert_eq!(body["api_version"], "v1");
    assert_eq!(body["schema_version"], 1);
    assert_eq!(body["collectors"][0]["status"], "ok");
    assert_eq!(
        body["capabilities"],
        json!(["host_info", "cpu", "memory", "process"])
    );

    let audit = std::fs::read_to_string(&app.audit_path).unwrap();
    assert!(audit.contains("pairing_succeeded"));
}

#[tokio::test]
async fn bearer_scheme_is_case_insensitive() {
    let app = test_app();
    let grant = app.auth.create_pairing().unwrap();
    let token = pair(&app, &grant.code, "Pixel").await;

    let request = Request::builder()
        .uri("/api/v1/snapshot")
        .header(header::AUTHORIZATION, format!("bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let response = send(&app.app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
}

async fn pair(app: &TestApp, code: &str, name: &str) -> String {
    let response = send(&app.app, pair_request(code, name)).await;
    assert_eq!(response.status(), StatusCode::OK);
    body_json(response).await["token"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn rejects_invalid_pairing_codes() {
    let app = test_app();
    let _grant = app.auth.create_pairing().unwrap();
    let response = send(&app.app, pair_request("0000-0000-0000", "Pixel")).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(content_type(&response), "application/problem+json");
}

#[tokio::test]
async fn rejects_malformed_bodies_with_problem_details() {
    let app = test_app();
    let request = Request::builder()
        .method("POST")
        .uri("/api/v1/pair")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{not json"))
        .unwrap();
    let response = send(&app.app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(content_type(&response), "application/problem+json");
}

#[tokio::test]
async fn validates_process_query_parameters() {
    let app = test_app();
    let grant = app.auth.create_pairing().unwrap();
    let token = pair(&app, &grant.code, "Pixel").await;

    for path in [
        "/api/v1/processes?limit=201",
        "/api/v1/processes?limit=0",
        "/api/v1/processes?sort=bogus",
        "/api/v1/processes?offset=abc",
    ] {
        let response = send(&app.app, get_with_token(path, &token)).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{path}");
        assert_eq!(content_type(&response), "application/problem+json");
    }
}

#[tokio::test]
async fn unknown_routes_return_problem_details() {
    let app = test_app();
    let response = send(&app.app, get("/api/v1/nope")).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(content_type(&response), "application/problem+json");
    let body = body_json(response).await;
    assert_eq!(body["title"], "Not Found");
}

#[tokio::test]
async fn rate_limits_pairing_per_address() {
    let app = test_app();
    let grant = app.auth.create_pairing().unwrap();

    let mut statuses = Vec::new();
    for _ in 0..6 {
        let response = send(&app.app, pair_request(&grant.code, "Pixel")).await;
        statuses.push(response.status());
    }

    assert_eq!(statuses[0], StatusCode::OK);
    assert_eq!(statuses[5], StatusCode::TOO_MANY_REQUESTS);
    let audit = std::fs::read_to_string(&app.audit_path).unwrap();
    assert!(audit.contains("pairing_rate_limited"));
}

#[tokio::test]
async fn revoked_devices_lose_access() {
    let app = test_app();
    let grant = app.auth.create_pairing().unwrap();
    let response = send(&app.app, pair_request(&grant.code, "Pixel")).await;
    let body = body_json(response).await;
    let token = body["token"].as_str().unwrap().to_owned();
    let device_id = body["device"]["id"].as_str().unwrap().to_owned();

    app.auth.revoke_device(device_id.parse().unwrap()).unwrap();

    let response = send(&app.app, get_with_token("/api/v1/snapshot", &token)).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn scoped_tokens_expose_read_scope() {
    let app = test_app();
    let grant = app.auth.create_pairing().unwrap();
    let response = send(&app.app, pair_request(&grant.code, "Pixel")).await;
    let body = body_json(response).await;
    let scopes: Vec<String> = body["scopes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(scopes, vec![Scope::Read.as_str()]);
}

#[tokio::test]
async fn oversized_bodies_return_payload_too_large() {
    let app = test_app();
    let huge = "a".repeat(17 * 1024);
    let request = Request::builder()
        .method("POST")
        .uri("/api/v1/pair")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"code": huge, "device_name": "Pixel"}).to_string(),
        ))
        .unwrap();
    let response = send(&app.app, request).await;
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(content_type(&response), "application/problem+json");
}

#[tokio::test]
async fn unsupported_methods_return_problem_details() {
    let app = test_app();
    let request = Request::builder()
        .method("POST")
        .uri("/health")
        .body(Body::empty())
        .unwrap();
    let response = send(&app.app, request).await;
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(content_type(&response), "application/problem+json");
}
