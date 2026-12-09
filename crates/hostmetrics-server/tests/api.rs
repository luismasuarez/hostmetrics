//! HTTP contract tests for the version 1 API.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, Response, StatusCode, header};
use hostmetrics_auth::{AuthService, Scope};
use hostmetrics_core::{CollectorHealth, CollectorStatus, SamplerClient, SamplerView};
use hostmetrics_model::{
    AppGroup, BatterySnapshot, Capability, ComponentSnapshot, CpuCore, CpuSnapshot, DiskSnapshot,
    GpuSnapshot, HostInfo, MemorySnapshot, NetworkSnapshot, ProcessInfo, ProcessSnapshot,
    ProcessStatus, Snapshot,
};
use hostmetrics_server::{AppState, router};
use hostmetrics_storage::{AuditLog, RedbStore};
use serde_json::{Value, json};
use time::OffsetDateTime;
use tokio::sync::watch;
use tokio_stream::StreamExt;
use tower::ServiceExt;

struct TestApp {
    app: Router,
    auth: Arc<AuthService>,
    audit_path: std::path::PathBuf,
    view: watch::Sender<Arc<SamplerView>>,
    _directory: tempfile::TempDir,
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
    snapshot.gpus = vec![GpuSnapshot {
        id: "0000:01:00.0".to_owned(),
        vendor: Some("Example".to_owned()),
        model: Some("GPU".to_owned()),
        pci_id: Some("0000:01:00.0".to_owned()),
        usage_percent: Some(10.0),
        memory_used_bytes: Some(1024),
        memory_total_bytes: Some(2048),
        temperature_celsius: None,
        power_watts: None,
    }];
    snapshot.networks = vec![
        NetworkSnapshot {
            interface: "eth0".to_owned(),
            mac_address: Some("02:00:00:00:00:01".to_owned()),
            state: Some("up".to_owned()),
            received_bytes_total: 1000,
            transmitted_bytes_total: 2000,
            received_bytes_per_sec: 10.0,
            transmitted_bytes_per_sec: 20.0,
            link_speed_bps: Some(1_000_000_000),
            ip_addresses: vec!["192.0.2.10".to_owned()],
        },
        NetworkSnapshot {
            interface: "lo".to_owned(),
            mac_address: None,
            state: Some("unknown".to_owned()),
            received_bytes_total: 1,
            transmitted_bytes_total: 1,
            received_bytes_per_sec: 0.0,
            transmitted_bytes_per_sec: 0.0,
            link_speed_bps: None,
            ip_addresses: vec!["127.0.0.1".to_owned()],
        },
    ];
    snapshot.disks = vec![DiskSnapshot {
        id: Some("1".to_owned()),
        name: "/dev/sda1".to_owned(),
        mount_point: "/".to_owned(),
        file_system: Some("ext4".to_owned()),
        total_bytes: 1000,
        available_bytes: 400,
        used_bytes: 600,
        removable: false,
        read_only: false,
        kind: Some("ssd".to_owned()),
        read_bytes_total: Some(10),
        written_bytes_total: Some(20),
        read_bytes_per_sec: Some(1.0),
        written_bytes_per_sec: Some(2.0),
    }];
    snapshot.batteries = vec![BatterySnapshot {
        id: "BAT0".to_owned(),
        state: Some("discharging".to_owned()),
        percentage: Some(73.0),
        energy_now_wh: Some(45.0),
        energy_full_wh: Some(60.0),
        power_watts: Some(8.0),
        voltage_volts: Some(12.0),
        time_to_empty_secs: Some(20_250),
        time_to_full_secs: None,
    }];
    snapshot.components = vec![ComponentSnapshot {
        id: Some("0".to_owned()),
        label: "Package".to_owned(),
        temperature_celsius: Some(50.0),
        max_celsius: Some(80.0),
        critical_celsius: Some(100.0),
    }];
    snapshot.apps = vec![
        AppGroup {
            id: "/usr/bin/sh".to_owned(),
            name: "sh".to_owned(),
            executable: Some("/usr/bin/sh".to_owned()),
            pids: vec![30],
            process_count: 1,
            cpu_percent: 1.0,
            memory_bytes: 50,
            gpu_percent: None,
        },
        AppGroup {
            id: "/opt/worker".to_owned(),
            name: "worker".to_owned(),
            executable: Some("/opt/worker".to_owned()),
            pids: vec![10, 20],
            process_count: 2,
            cpu_percent: 15.0,
            memory_bytes: 400,
            gpu_percent: None,
        },
    ];
    snapshot.extensions = BTreeMap::new();
    snapshot.validate().unwrap();
    snapshot
}

fn test_view() -> SamplerView {
    let now = OffsetDateTime::now_utc();
    SamplerView {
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
            Capability::App,
            Capability::Gpu,
            Capability::Network,
            Capability::Disk,
            Capability::Battery,
            Capability::Component,
        ],
        started_at: now,
        generated_at: Some(now),
    }
}

fn test_app() -> TestApp {
    test_app_with_view(test_view())
}

fn test_app_with_view(view: SamplerView) -> TestApp {
    let directory = tempfile::tempdir().unwrap();
    let store = Arc::new(RedbStore::open(directory.path().join("state.redb")).unwrap());
    let auth = Arc::new(AuthService::new(store).unwrap());
    let audit_path = directory.path().join("audit.jsonl");
    let audit = Arc::new(AuditLog::open(&audit_path).unwrap());

    let (sender, receiver) = watch::channel(Arc::new(view));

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
        view: sender,
        _directory: directory,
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
        json!([
            "host_info",
            "cpu",
            "memory",
            "process",
            "app",
            "gpu",
            "network",
            "disk",
            "battery",
            "component"
        ])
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

fn post_with_token(path: &str, token: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(path)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn section_endpoints_match_the_snapshot() {
    let app = test_app();
    let grant = app.auth.create_pairing().unwrap();
    let token = pair(&app, &grant.code, "Pixel").await;

    let cases: Vec<(&str, Value)> = vec![
        (
            "/api/v1/cpu",
            json!({
                "overall_usage_percent": 12.5,
                "per_core": [{"id": 0, "usage_percent": 12.5, "frequency_mhz": 3200}],
                "load_average": null,
                "frequency_mhz": 3200
            }),
        ),
        (
            "/api/v1/networks",
            json!([{
                "interface": "eth0",
                "mac_address": "02:00:00:00:00:01",
                "state": "up",
                "received_bytes_total": 1000,
                "transmitted_bytes_total": 2000,
                "received_bytes_per_sec": 10.0,
                "transmitted_bytes_per_sec": 20.0,
                "link_speed_bps": 1_000_000_000,
                "ip_addresses": ["192.0.2.10"]
            }, {
                "interface": "lo",
                "mac_address": null,
                "state": "unknown",
                "received_bytes_total": 1,
                "transmitted_bytes_total": 1,
                "received_bytes_per_sec": 0.0,
                "transmitted_bytes_per_sec": 0.0,
                "link_speed_bps": null,
                "ip_addresses": ["127.0.0.1"]
            }]),
        ),
        (
            "/api/v1/disks",
            json!([{
                "id": "1",
                "name": "/dev/sda1",
                "mount_point": "/",
                "file_system": "ext4",
                "total_bytes": 1000,
                "available_bytes": 400,
                "used_bytes": 600,
                "removable": false,
                "read_only": false,
                "kind": "ssd",
                "read_bytes_total": 10,
                "written_bytes_total": 20,
                "read_bytes_per_sec": 1.0,
                "written_bytes_per_sec": 2.0
            }]),
        ),
        (
            "/api/v1/batteries",
            json!([{
                "id": "BAT0",
                "state": "discharging",
                "percentage": 73.0,
                "energy_now_wh": 45.0,
                "energy_full_wh": 60.0,
                "power_watts": 8.0,
                "voltage_volts": 12.0,
                "time_to_empty_secs": 20250,
                "time_to_full_secs": null
            }]),
        ),
        (
            "/api/v1/components",
            json!([{
                "id": "0",
                "label": "Package",
                "temperature_celsius": 50.0,
                "max_celsius": 80.0,
                "critical_celsius": 100.0
            }]),
        ),
        (
            "/api/v1/gpus",
            json!([{
                "id": "0000:01:00.0",
                "vendor": "Example",
                "model": "GPU",
                "pci_id": "0000:01:00.0",
                "usage_percent": 10.0,
                "memory_used_bytes": 1024,
                "memory_total_bytes": 2048,
                "temperature_celsius": null,
                "power_watts": null
            }]),
        ),
    ];

    for (path, expected) in cases {
        let response = send(&app.app, get_with_token(path, &token)).await;
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        assert_eq!(
            response
                .headers()
                .get(header::CACHE_CONTROL)
                .and_then(|value| value.to_str().ok()),
            Some("no-store"),
            "{path}"
        );
        assert_eq!(body_json(response).await, expected, "{path}");
    }
}

#[tokio::test]
async fn apps_are_sorted_by_cpu_memory_and_id() {
    let app = test_app();
    let grant = app.auth.create_pairing().unwrap();
    let token = pair(&app, &grant.code, "Pixel").await;

    let response = send(&app.app, get_with_token("/api/v1/apps", &token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = body_json(response).await;
    let items = body.as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["id"], "/opt/worker");
    assert_eq!(items[1]["id"], "/usr/bin/sh");
    assert_eq!(items[0]["process_count"], 2);
    assert_eq!(items[0]["pids"], json!([10, 20]));
}

#[tokio::test]
async fn process_detail_returns_the_process_or_a_problem() {
    let app = test_app();
    let grant = app.auth.create_pairing().unwrap();
    let token = pair(&app, &grant.code, "Pixel").await;

    let response = send(&app.app, get_with_token("/api/v1/processes/20", &token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = body_json(response).await;
    assert_eq!(body["pid"], 20);

    let response = send(&app.app, get_with_token("/api/v1/processes/999", &token)).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(content_type(&response), "application/problem+json");
}

#[tokio::test]
async fn ready_is_public_and_detects_stale_snapshots() {
    let app = test_app();
    let response = send(&app.app, get("/ready")).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = body_json(response).await;
    assert_eq!(body["status"], "ready");

    let mut missing = test_view();
    missing.generated_at = None;
    let app = test_app_with_view(missing);
    let response = send(&app.app, get("/ready")).await;
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(content_type(&response), "application/problem+json");

    let mut stale = test_view();
    stale.generated_at = Some(OffsetDateTime::now_utc() - time::Duration::hours(1));
    let app = test_app_with_view(stale);
    let response = send(&app.app, get("/ready")).await;
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn openapi_is_public_deterministic_and_has_no_runtime_data() {
    let app = test_app();
    let first = send(&app.app, get("/openapi.json")).await;
    assert_eq!(first.status(), StatusCode::OK);
    assert_eq!(content_type(&first), "application/json; charset=utf-8");
    let first = to_bytes(first.into_body(), 4 * 1024 * 1024).await.unwrap();

    let second = send(&app.app, get("/openapi.json")).await;
    let second = to_bytes(second.into_body(), 4 * 1024 * 1024).await.unwrap();
    assert_eq!(first, second);

    let document: Value = serde_json::from_slice(&first).unwrap();
    assert_eq!(document["openapi"], "3.1.0");
    assert!(document["paths"]["/api/v1/events"]["get"].is_object());
    assert_eq!(
        document["components"]["securitySchemes"]["bearer_auth"]["scheme"],
        "bearer"
    );
    let text = String::from_utf8_lossy(&first);
    assert!(!text.contains("host-test"));
}

#[tokio::test]
async fn every_new_data_endpoint_requires_a_token() {
    let app = test_app();
    for path in [
        "/api/v1/cpu",
        "/api/v1/memory",
        "/api/v1/gpus",
        "/api/v1/networks",
        "/api/v1/disks",
        "/api/v1/batteries",
        "/api/v1/components",
        "/api/v1/apps",
        "/api/v1/processes/10",
        "/api/v1/events",
    ] {
        let response = send(&app.app, get(path)).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{path}");
        assert_eq!(
            content_type(&response),
            "application/problem+json",
            "{path}"
        );
    }

    let response = send(&app.app, post_with_token("/api/v1/devices/rotate", "nope")).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn rotating_a_token_revokes_the_previous_one() {
    let app = test_app();
    let grant = app.auth.create_pairing().unwrap();
    let token = pair(&app, &grant.code, "Pixel").await;

    let response = send(&app.app, post_with_token("/api/v1/devices/rotate", &token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
    let body = body_json(response).await;
    let rotated = body["token"].as_str().unwrap().to_owned();
    assert_ne!(rotated, token);
    assert_eq!(body["device"]["name"], "Pixel");

    let response = send(&app.app, get_with_token("/api/v1/snapshot", &token)).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let response = send(&app.app, get_with_token("/api/v1/snapshot", &rotated)).await;
    assert_eq!(response.status(), StatusCode::OK);

    let audit = std::fs::read_to_string(&app.audit_path).unwrap();
    assert!(audit.contains("token_rotated"));
    assert!(!audit.contains(&rotated));
    assert!(!audit.contains(&token));
}

#[tokio::test]
async fn rotating_a_token_of_a_revoked_device_is_forbidden() {
    let app = test_app();
    let grant = app.auth.create_pairing().unwrap();
    let response = send(&app.app, pair_request(&grant.code, "Pixel")).await;
    let body = body_json(response).await;
    let token = body["token"].as_str().unwrap().to_owned();
    let device_id = body["device"]["id"].as_str().unwrap().to_owned();

    app.auth.revoke_device(device_id.parse().unwrap()).unwrap();

    let response = send(&app.app, post_with_token("/api/v1/devices/rotate", &token)).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn events_stream_the_current_and_later_snapshots() {
    let app = test_app();
    let grant = app.auth.create_pairing().unwrap();
    let token = pair(&app, &grant.code, "Pixel").await;

    let response = send(&app.app, get_with_token("/api/v1/events", &token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(content_type(&response), "text/event-stream");
    assert_eq!(
        response
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );

    let mut stream = response.into_body().into_data_stream();
    let first = tokio::time::timeout(Duration::from_secs(2), stream.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let first = String::from_utf8_lossy(&first);
    assert!(first.contains("event: snapshot"));
    assert!(first.contains("\"snapshot_id\":7"));

    let current = (*app.view.borrow()).clone();
    let mut next = (*current).clone();
    let mut next_snapshot = (*next.snapshot).clone();
    next_snapshot.snapshot_id = 8;
    next.snapshot = Arc::new(next_snapshot);
    next.generated_at = Some(OffsetDateTime::now_utc());
    app.view.send_replace(Arc::new(next));

    let second = tokio::time::timeout(Duration::from_secs(2), stream.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let second = String::from_utf8_lossy(&second);
    assert!(second.contains("event: snapshot"));
    assert!(second.contains("\"snapshot_id\":8"));
}
