//! A configurable collector used by sampler and API tests.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use hostmetrics_model::{Capability, CpuCore, CpuSnapshot, MemorySnapshot};
use hostmetrics_plugin_api::{
    CollectContext, CollectError, Collector, CollectorId, CollectorMetadata, SnapshotBuilder,
};

/// Behavior of a [`FakeCollector`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FakeBehavior {
    /// Writes sample CPU and memory data.
    Ok,
    /// Returns [`CollectError::Unavailable`].
    Unavailable,
    /// Panics, to exercise the sampler's isolation.
    Panic,
}

/// Collector test double with call counting.
#[derive(Debug, Clone)]
pub struct FakeCollector {
    metadata: CollectorMetadata,
    behavior: FakeBehavior,
    calls: Arc<AtomicUsize>,
}

impl FakeCollector {
    /// Creates a collector that succeeds.
    pub fn new(id: &'static str, cadence: Duration, capabilities: &'static [Capability]) -> Self {
        Self {
            metadata: CollectorMetadata::new(
                CollectorId::new(id),
                env!("CARGO_PKG_VERSION"),
                cadence,
                capabilities,
            ),
            behavior: FakeBehavior::Ok,
            calls: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Changes the behavior returned by [`Collector::collect`].
    pub fn with_behavior(mut self, behavior: FakeBehavior) -> Self {
        self.behavior = behavior;
        self
    }

    /// Returns how many times the collector has been invoked.
    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl Collector for FakeCollector {
    fn metadata(&self) -> CollectorMetadata {
        self.metadata.clone()
    }

    fn collect(
        &mut self,
        _ctx: &CollectContext<'_>,
        out: &mut SnapshotBuilder,
    ) -> Result<(), CollectError> {
        self.calls.fetch_add(1, Ordering::SeqCst);

        match self.behavior {
            FakeBehavior::Ok => {
                out.set_cpu(CpuSnapshot {
                    overall_usage_percent: 12.5,
                    per_core: vec![CpuCore {
                        id: 0,
                        usage_percent: 12.5,
                        frequency_mhz: 3200,
                    }],
                    load_average: None,
                    frequency_mhz: Some(3200),
                });
                out.set_memory(MemorySnapshot {
                    total_bytes: 8 * 1024 * 1024 * 1024,
                    used_bytes: 2 * 1024 * 1024 * 1024,
                    available_bytes: 6 * 1024 * 1024 * 1024,
                    free_bytes: 4 * 1024 * 1024 * 1024,
                    cached_bytes: Some(1024 * 1024 * 1024),
                    buffers_bytes: Some(64 * 1024 * 1024),
                    swap_total_bytes: 0,
                    swap_used_bytes: 0,
                });
                Ok(())
            }
            FakeBehavior::Unavailable => Err(CollectError::unavailable("fake collector")),
            FakeBehavior::Panic => panic!("fake collector panic"),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::panic::{AssertUnwindSafe, catch_unwind};

    use hostmetrics_model::HostInfo;
    use time::OffsetDateTime;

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

    #[test]
    fn writes_metrics_and_counts_calls() {
        let mut collector = FakeCollector::new(
            "fake",
            Duration::from_secs(1),
            &[Capability::Cpu, Capability::Memory],
        );
        let host = host();
        let now = OffsetDateTime::from_unix_timestamp(0).unwrap();
        let mut builder = SnapshotBuilder::new(1, now, host.clone());
        let ctx = CollectContext { now, host: &host };

        collector.collect(&ctx, &mut builder).unwrap();

        assert_eq!(collector.calls(), 1);
        let snapshot = builder.build();
        assert!(snapshot.cpu.is_some());
        assert!(snapshot.memory.is_some());
    }

    #[test]
    fn can_return_unavailable() {
        let mut collector = FakeCollector::new("fake", Duration::from_secs(1), &[])
            .with_behavior(FakeBehavior::Unavailable);
        let host = host();
        let now = OffsetDateTime::from_unix_timestamp(0).unwrap();
        let mut builder = SnapshotBuilder::new(1, now, host.clone());
        let ctx = CollectContext { now, host: &host };

        assert!(matches!(
            collector.collect(&ctx, &mut builder),
            Err(CollectError::Unavailable { .. })
        ));
    }

    #[test]
    fn can_panic_for_isolation_tests() {
        let mut collector = FakeCollector::new("fake", Duration::from_secs(1), &[])
            .with_behavior(FakeBehavior::Panic);
        let host = host();
        let now = OffsetDateTime::from_unix_timestamp(0).unwrap();
        let mut builder = SnapshotBuilder::new(1, now, host.clone());
        let ctx = CollectContext { now, host: &host };

        let result = catch_unwind(AssertUnwindSafe(|| {
            let _ = collector.collect(&ctx, &mut builder);
        }));
        assert!(result.is_err());
    }
}
