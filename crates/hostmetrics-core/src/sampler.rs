//! The sampler thread, its schedule and the watch channel consumers observe.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use hostmetrics_model::{Capability, HostInfo, Snapshot};
use hostmetrics_plugin_api::{CollectContext, Collector, CollectorMetadata, SnapshotBuilder};
use serde::Serialize;
use time::OffsetDateTime;
use tokio::sync::watch;
use tracing::{error, warn};

use crate::merge::merge;
use crate::schedule::Backoff;

/// Minimum interval accepted for a scheduled collector.
const MIN_INTERVAL: Duration = Duration::from_millis(100);

/// A collector plus the interval the sampler should honor.
pub struct ScheduledCollector {
    collector: Box<dyn Collector>,
    interval: Duration,
}

impl ScheduledCollector {
    /// Schedules a collector using its metadata cadence.
    pub fn new(collector: Box<dyn Collector>) -> Self {
        let interval = collector.metadata().cadence.max(MIN_INTERVAL);
        Self {
            collector,
            interval,
        }
    }

    /// Overrides the cadence. Values below 100 ms are raised to 100 ms.
    pub fn with_interval(mut self, interval: Duration) -> Self {
        self.interval = interval.max(MIN_INTERVAL);
        self
    }
}

/// Sampler configuration.
#[derive(Debug, Clone, Copy, Default)]
pub struct SamplerConfig {
    /// Backoff applied to failing collectors.
    pub backoff: Backoff,
}

/// Health of one collector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CollectorHealth {
    /// No attempt completed yet.
    Starting,
    /// The last attempt succeeded.
    Ok,
    /// The last attempt failed; the sampler is backing off.
    Degraded,
    /// Too many consecutive failures; disabled until restart.
    Disabled,
}

impl CollectorHealth {
    /// Returns the stable wire name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Starting => "starting",
            Self::Ok => "ok",
            Self::Degraded => "degraded",
            Self::Disabled => "disabled",
        }
    }
}

/// Observable state of one collector.
#[derive(Debug, Clone, Serialize)]
pub struct CollectorStatus {
    /// Collector identifier.
    pub id: String,
    /// Collector implementation version.
    pub version: String,
    /// Effective interval in milliseconds.
    pub interval_ms: u64,
    /// Current health.
    pub status: CollectorHealth,
    /// Consecutive failures.
    pub consecutive_failures: u32,
    /// Last error, when the collector is not healthy.
    pub last_error: Option<String>,
    /// Last successful collection time in UTC.
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub last_success: Option<OffsetDateTime>,
}

/// One immutable view published to consumers.
#[derive(Debug, Clone)]
pub struct SamplerView {
    /// Latest merged snapshot.
    pub snapshot: Arc<Snapshot>,
    /// Health of every registered collector.
    pub collectors: Vec<CollectorStatus>,
    /// Capabilities provided by the registered collectors.
    pub capabilities: Vec<Capability>,
    /// Sampler start time in UTC.
    pub started_at: OffsetDateTime,
    /// Time of the last successful collection.
    pub generated_at: Option<OffsetDateTime>,
}

/// Read side of the sampler.
#[derive(Clone)]
pub struct SamplerClient {
    receiver: watch::Receiver<Arc<SamplerView>>,
}

impl SamplerClient {
    /// Creates a client from an existing watch receiver.
    ///
    /// This is intended for tests and for embedding the HTTP layer in another
    /// process without starting a sampler.
    pub fn from_receiver(receiver: watch::Receiver<Arc<SamplerView>>) -> Self {
        Self { receiver }
    }

    /// Returns the latest published view.
    pub fn current(&self) -> Arc<SamplerView> {
        let view = self.receiver.borrow();
        Arc::clone(&view)
    }

    /// Subscribes to future views.
    pub fn subscribe(&self) -> watch::Receiver<Arc<SamplerView>> {
        self.receiver.clone()
    }
}

/// Errors returned while starting or stopping the sampler.
#[derive(Debug, thiserror::Error)]
pub enum SamplerError {
    /// The dedicated thread could not be spawned.
    #[error("failed to spawn sampler thread: {0}")]
    Spawn(#[from] std::io::Error),
    /// The sampler thread panicked.
    #[error("sampler thread panicked")]
    ThreadPanicked,
}

/// Owns the sampler thread.
pub struct SamplerHandle {
    client: SamplerClient,
    stop: Sender<()>,
    join: Option<JoinHandle<()>>,
}

impl SamplerHandle {
    /// Returns a client for reading snapshots.
    pub fn client(&self) -> SamplerClient {
        self.client.clone()
    }

    /// Stops the sampler and waits for the thread to exit.
    pub fn shutdown(mut self) -> Result<(), SamplerError> {
        let _ = self.stop.send(());
        match self.join.take() {
            Some(join) => join.join().map_err(|_| SamplerError::ThreadPanicked),
            None => Ok(()),
        }
    }
}

impl Drop for SamplerHandle {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

/// Starts samplers on a dedicated thread.
pub struct Sampler;

impl Sampler {
    /// Starts the sampler with the default configuration.
    pub fn spawn(
        host: HostInfo,
        collectors: Vec<ScheduledCollector>,
    ) -> Result<SamplerHandle, SamplerError> {
        Self::spawn_with_config(host, collectors, SamplerConfig::default())
    }

    /// Starts the sampler with an explicit configuration.
    pub fn spawn_with_config(
        host: HostInfo,
        collectors: Vec<ScheduledCollector>,
        config: SamplerConfig,
    ) -> Result<SamplerHandle, SamplerError> {
        let started_at = OffsetDateTime::now_utc();
        let runtimes: Vec<Runtime> = collectors.into_iter().map(Runtime::new).collect();
        let statuses: Vec<CollectorStatus> = runtimes.iter().map(Runtime::status).collect();
        let capabilities = collect_capabilities(&runtimes);
        let initial = Arc::new(SamplerView {
            snapshot: Arc::new(Snapshot::empty(0, started_at, host.clone())),
            collectors: statuses,
            capabilities: capabilities.clone(),
            started_at,
            generated_at: None,
        });

        let (sender, receiver) = watch::channel(initial);
        let (stop_sender, stop_receiver) = mpsc::channel();

        let join = thread::Builder::new()
            .name("hm-sampler".to_owned())
            .spawn(move || {
                run_loop(
                    host,
                    runtimes,
                    config.backoff,
                    capabilities,
                    started_at,
                    sender,
                    stop_receiver,
                );
            })?;

        Ok(SamplerHandle {
            client: SamplerClient::from_receiver(receiver),
            stop: stop_sender,
            join: Some(join),
        })
    }
}

fn run_loop(
    host: HostInfo,
    mut runtimes: Vec<Runtime>,
    backoff: Backoff,
    capabilities: Vec<Capability>,
    started_at: OffsetDateTime,
    sender: watch::Sender<Arc<SamplerView>>,
    stop: Receiver<()>,
) {
    let mut snapshot = Snapshot::empty(0, started_at, host.clone());
    let mut snapshot_id = 0_u64;
    let mut generated_at = None;

    loop {
        if stop.try_recv().is_ok() {
            break;
        }

        let next_due = runtimes
            .iter()
            .filter(|runtime| !runtime.disabled)
            .map(|runtime| runtime.next_due)
            .min();

        let Some(next_due) = next_due else {
            // Everything is disabled: wait for shutdown.
            let _ = stop.recv();
            break;
        };

        let now = Instant::now();
        if next_due > now {
            match stop.recv_timeout(next_due - now) {
                Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {}
            }
        }

        let tick = Instant::now();
        let captured_at = OffsetDateTime::now_utc();
        snapshot_id = snapshot_id.wrapping_add(1);
        let mut succeeded = false;

        for runtime in &mut runtimes {
            if runtime.disabled || runtime.next_due > tick {
                continue;
            }
            if runtime.run(&host, captured_at, snapshot_id, &mut snapshot, &backoff) {
                succeeded = true;
            }
        }

        if succeeded {
            generated_at = Some(captured_at);
        }

        let view = Arc::new(SamplerView {
            snapshot: Arc::new(snapshot.clone()),
            collectors: runtimes.iter().map(Runtime::status).collect(),
            capabilities: capabilities.clone(),
            started_at,
            generated_at,
        });
        sender.send_replace(view);
    }
}

struct Runtime {
    collector: Box<dyn Collector>,
    metadata: CollectorMetadata,
    interval: Duration,
    next_due: Instant,
    consecutive_failures: u32,
    disabled: bool,
    health: CollectorHealth,
    last_error: Option<String>,
    last_success: Option<OffsetDateTime>,
}

impl Runtime {
    fn new(scheduled: ScheduledCollector) -> Self {
        let metadata = scheduled.collector.metadata();
        Self {
            collector: scheduled.collector,
            metadata,
            interval: scheduled.interval,
            next_due: Instant::now(),
            consecutive_failures: 0,
            disabled: false,
            health: CollectorHealth::Starting,
            last_error: None,
            last_success: None,
        }
    }

    fn status(&self) -> CollectorStatus {
        CollectorStatus {
            id: self.metadata.id.as_str().to_owned(),
            version: self.metadata.version.to_owned(),
            interval_ms: u64::try_from(self.interval.as_millis()).unwrap_or(u64::MAX),
            status: self.health,
            consecutive_failures: self.consecutive_failures,
            last_error: self.last_error.clone(),
            last_success: self.last_success,
        }
    }

    fn run(
        &mut self,
        host: &HostInfo,
        captured_at: OffsetDateTime,
        snapshot_id: u64,
        snapshot: &mut Snapshot,
        backoff: &Backoff,
    ) -> bool {
        let mut builder = SnapshotBuilder::new(snapshot_id, captured_at, host.clone());
        let context = CollectContext {
            now: captured_at,
            host,
        };

        let outcome = catch_unwind(AssertUnwindSafe(|| {
            self.collector.collect(&context, &mut builder)
        }));

        match outcome {
            Ok(Ok(())) => {
                let partial = builder.build();
                if let Err(error) = partial.validate() {
                    self.record_failure(
                        format!("collector produced an invalid snapshot: {error}"),
                        backoff,
                    );
                    return false;
                }
                merge(snapshot, partial, self.metadata.capabilities);
                self.record_success(captured_at);
                true
            }
            Ok(Err(error)) => {
                self.record_failure(error.to_string(), backoff);
                false
            }
            Err(payload) => {
                self.record_failure(format!("panic: {}", panic_message(&payload)), backoff);
                false
            }
        }
    }

    fn record_success(&mut self, at: OffsetDateTime) {
        self.consecutive_failures = 0;
        self.health = CollectorHealth::Ok;
        self.last_error = None;
        self.last_success = Some(at);
        self.next_due = Instant::now() + self.interval;
    }

    fn record_failure(&mut self, message: String, backoff: &Backoff) {
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
        self.last_error = Some(message.clone());

        if backoff.is_disabled(self.consecutive_failures) {
            self.disabled = true;
            self.health = CollectorHealth::Disabled;
            self.next_due = Instant::now() + backoff.delay(self.consecutive_failures);
            error!(
                collector = self.metadata.id.as_str(),
                failures = self.consecutive_failures,
                error = %message,
                "collector disabled after consecutive failures"
            );
            return;
        }

        self.health = CollectorHealth::Degraded;
        let delay = backoff.delay(self.consecutive_failures).max(self.interval);
        self.next_due = Instant::now() + delay;
        warn!(
            collector = self.metadata.id.as_str(),
            failures = self.consecutive_failures,
            retry_in_ms = u64::try_from(delay.as_millis()).unwrap_or(u64::MAX),
            error = %message,
            "collector failed; backing off"
        );
    }
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_owned()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "non-string panic payload".to_owned()
    }
}

/// Returns the capabilities a set of collectors provides.
fn collect_capabilities(runtimes: &[Runtime]) -> Vec<Capability> {
    let mut capabilities = Vec::new();
    for runtime in runtimes {
        for capability in runtime.metadata.capabilities {
            if !capabilities.contains(capability) {
                capabilities.push(*capability);
            }
        }
    }
    capabilities
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::time::Duration;

    use hostmetrics_model::HostInfo;
    use hostmetrics_test_support::{FakeBehavior, FakeCollector};
    use tokio::time::timeout;

    use super::*;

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

    fn fake(id: &'static str, cadence: Duration, behavior: FakeBehavior) -> ScheduledCollector {
        ScheduledCollector::new(Box::new(
            FakeCollector::new(id, cadence, &[Capability::Cpu, Capability::Memory])
                .with_behavior(behavior),
        ))
    }

    #[tokio::test]
    async fn publishes_merged_snapshots() {
        let handle = Sampler::spawn(
            host(),
            vec![fake("fake", Duration::from_millis(20), FakeBehavior::Ok)],
        )
        .unwrap();
        let mut receiver = handle.client().subscribe();

        let view = timeout(Duration::from_secs(3), async {
            loop {
                let view = handle.client().current();
                if view.snapshot.cpu.is_some() && view.snapshot.memory.is_some() {
                    break view;
                }
                receiver.changed().await.unwrap();
            }
        })
        .await
        .unwrap();

        assert!(view.snapshot.snapshot_id > 0);
        assert_eq!(view.collectors.len(), 1);
        assert_eq!(view.collectors[0].status, CollectorHealth::Ok);
        assert_eq!(view.collectors[0].consecutive_failures, 0);
        assert!(view.generated_at.is_some());

        handle.shutdown().unwrap();
    }

    #[tokio::test]
    async fn isolates_panicking_collectors() {
        let handle = Sampler::spawn(
            host(),
            vec![
                fake("boom", Duration::from_millis(20), FakeBehavior::Panic),
                fake("good", Duration::from_millis(20), FakeBehavior::Ok),
            ],
        )
        .unwrap();
        let mut receiver = handle.client().subscribe();

        let view = timeout(Duration::from_secs(3), async {
            loop {
                let view = handle.client().current();
                let degraded = view
                    .collectors
                    .iter()
                    .any(|c| c.id == "boom" && c.status == CollectorHealth::Degraded);
                if degraded && view.snapshot.memory.is_some() {
                    break view;
                }
                receiver.changed().await.unwrap();
            }
        })
        .await
        .unwrap();

        let boom = view.collectors.iter().find(|c| c.id == "boom").unwrap();
        assert!(boom.last_error.as_deref().unwrap_or("").contains("panic"));
        let good = view.collectors.iter().find(|c| c.id == "good").unwrap();
        assert_eq!(good.status, CollectorHealth::Ok);

        handle.shutdown().unwrap();
    }

    #[tokio::test]
    async fn disables_collectors_after_the_threshold() {
        let config = SamplerConfig {
            backoff: Backoff::new(Duration::from_millis(1), Duration::from_millis(5), 2),
        };
        let handle = Sampler::spawn_with_config(
            host(),
            vec![fake(
                "failing",
                Duration::from_millis(10),
                FakeBehavior::Unavailable,
            )],
            config,
        )
        .unwrap();
        let mut receiver = handle.client().subscribe();

        let view = timeout(Duration::from_secs(3), async {
            loop {
                let view = handle.client().current();
                if view
                    .collectors
                    .iter()
                    .any(|c| c.status == CollectorHealth::Disabled)
                {
                    break view;
                }
                receiver.changed().await.unwrap();
            }
        })
        .await
        .unwrap();

        let status = &view.collectors[0];
        assert_eq!(status.status, CollectorHealth::Disabled);
        assert_eq!(status.consecutive_failures, 2);
        assert!(status.last_error.is_some());

        handle.shutdown().unwrap();
    }
}
