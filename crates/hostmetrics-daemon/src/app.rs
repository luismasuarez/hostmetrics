//! Daemon wiring: storage, authentication, sampler, admin socket and HTTP.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use hostmetrics_auth::AuthService;
use hostmetrics_collectors::{
    BatteryCollector, ComponentCollector, CpuCollector, DiskCollector, GpuCollector, HostCollector,
    MemoryCollector, NetworkCollector, Privacy, ProcessCollector, detect_host_info,
    local_ip_addresses,
};
use hostmetrics_core::{Sampler, ScheduledCollector};
use hostmetrics_plugin_api::Collector;
use hostmetrics_server::{AppState, TlsIdentity};
use hostmetrics_storage::{AuditEvent, AuditLog, RedbStore};
use tokio::sync::watch;

use crate::admin;
use crate::config::{CollectorConfig, CollectorsConfig, Config, PrivacyConfig};

/// Starts the agent and blocks until a signal or server error.
pub async fn run(config: Config) -> Result<()> {
    let address = config.bind_address().context("resolve bind address")?;

    let store =
        Arc::new(RedbStore::open(config.database_path()).context("open the redb database")?);
    let host_id = store.host_id().context("read the host identifier")?;
    let auth = Arc::new(AuthService::new(store).context("initialize authentication")?);
    let audit = Arc::new(AuditLog::open(config.audit_path()).context("open the audit log")?);

    let host = detect_host_info();
    let tls = TlsIdentity::load_or_generate(&config.tls_dir(), &host.hostname, &local_sans())
        .context("prepare TLS material")?;
    let tls_config = tls
        .rustls_config()
        .await
        .context("load the TLS configuration")?;

    let collectors = build_collectors(&config.collectors, &config.privacy)?;
    let sampler = Sampler::spawn(host, collectors).context("start the sampler")?;

    let state = AppState::new(
        sampler.client(),
        Arc::clone(&auth),
        Arc::clone(&audit),
        host_id.clone(),
    );
    let router = hostmetrics_server::router(state);

    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let listener = admin::bind(&config.socket_path())
        .await
        .context("bind the local admin socket")?;
    let admin_task = tokio::spawn(admin::serve(
        listener,
        config.socket_path(),
        Arc::clone(&auth),
        Arc::clone(&audit),
        shutdown_rx,
    ));

    record_audit(
        &audit,
        AuditEvent::new("server_started", "info").with_detail(format!("listening on {address}")),
    );
    tracing::info!(
        address = %address,
        host_id = %host_id,
        fingerprint = %tls.fingerprint_sha256,
        "hostmetrics listening"
    );

    let result = hostmetrics_server::tls::serve(
        address,
        tls_config,
        router,
        crate::telemetry::shutdown_signal(),
    )
    .await;

    let _ = shutdown_tx.send(true);
    match admin_task.await {
        Ok(Ok(())) => {}
        Ok(Err(error)) => tracing::warn!(error = %error, "admin socket stopped with an error"),
        Err(error) => tracing::warn!(error = %error, "admin socket task failed"),
    }
    if let Err(error) = sampler.shutdown() {
        tracing::warn!(error = %error, "sampler did not stop cleanly");
    }
    record_audit(&audit, AuditEvent::new("server_stopped", "info"));

    result.context("HTTP server failed")?;
    Ok(())
}

fn build_collectors(
    config: &CollectorsConfig,
    privacy: &PrivacyConfig,
) -> Result<Vec<ScheduledCollector>> {
    let privacy = privacy_from(privacy);
    let mut collectors: Vec<ScheduledCollector> = Vec::new();

    if config.host.enabled {
        collectors.push(schedule(Box::new(HostCollector::new()), &config.host));
    }
    if config.cpu.enabled {
        let collector = CpuCollector::new().context("create the CPU collector")?;
        collectors.push(schedule(Box::new(collector), &config.cpu));
    }
    if config.memory.enabled {
        let collector = MemoryCollector::new().context("create the memory collector")?;
        collectors.push(schedule(Box::new(collector), &config.memory));
    }
    if config.processes.enabled {
        let collector = ProcessCollector::new()
            .context("create the process collector")?
            .with_privacy(privacy)
            .with_apps(config.apps.enabled);
        collectors.push(schedule(Box::new(collector), &config.processes));
    }
    if config.network.enabled {
        let collector = NetworkCollector::new()
            .context("create the network collector")?
            .with_privacy(privacy);
        collectors.push(schedule(Box::new(collector), &config.network));
    }
    if config.disks.enabled {
        let collector = DiskCollector::new().context("create the disk collector")?;
        collectors.push(schedule(Box::new(collector), &config.disks));
    }
    if config.gpus.enabled {
        collectors.push(schedule(Box::new(GpuCollector::new()), &config.gpus));
    }
    if config.components.enabled {
        let collector = ComponentCollector::new().context("create the component collector")?;
        collectors.push(schedule(Box::new(collector), &config.components));
    }
    if config.batteries.enabled {
        collectors.push(schedule(
            Box::new(BatteryCollector::new()),
            &config.batteries,
        ));
    }

    Ok(collectors)
}

fn privacy_from(config: &PrivacyConfig) -> Privacy {
    Privacy {
        redact_cmdline: config.redact_cmdline,
        redact_users: config.redact_users,
        redact_ips: config.redact_ips,
        redact_macs: config.redact_macs,
    }
}

fn schedule(collector: Box<dyn Collector>, config: &CollectorConfig) -> ScheduledCollector {
    let scheduled = ScheduledCollector::new(collector);
    match config.interval_secs {
        Some(seconds) => scheduled.with_interval(Duration::from_secs(seconds)),
        None => scheduled,
    }
}

fn local_sans() -> Vec<String> {
    local_ip_addresses()
        .into_iter()
        .map(|address| address.to_string())
        .collect()
}

fn record_audit(audit: &AuditLog, event: AuditEvent) {
    if let Err(error) = audit.record(&event) {
        tracing::warn!(error = %error, "failed to write audit event");
    }
}
