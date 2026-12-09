//! Memory collector with a Linux `/proc/meminfo` fast path.

use std::path::PathBuf;
use std::time::Duration;

use hostmetrics_model::{Capability, MemorySnapshot};
use hostmetrics_plugin_api::{
    CollectContext, CollectError, Collector, CollectorId, CollectorMetadata, SnapshotBuilder,
};
use sysinfo::{MemoryRefreshKind, RefreshKind, System};

use crate::meminfo_linux::MemInfo;

/// Stable identifier of the memory collector.
pub const COLLECTOR_ID: &str = "memory";

/// Samples RAM and swap usage.
pub struct MemoryCollector {
    system: System,
    meminfo_path: PathBuf,
}

impl MemoryCollector {
    /// Creates the collector.
    pub fn new() -> Result<Self, CollectError> {
        let system = System::new_with_specifics(
            RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()),
        )
        .map_err(|error| CollectError::unavailable(format!("memory information: {error}")))?;
        Ok(Self {
            system,
            meminfo_path: PathBuf::from("/proc/meminfo"),
        })
    }

    /// Overrides the `/proc/meminfo` path, used by tests.
    pub fn with_meminfo_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.meminfo_path = path.into();
        self
    }
}

impl Collector for MemoryCollector {
    fn metadata(&self) -> CollectorMetadata {
        CollectorMetadata::new(
            CollectorId::new(COLLECTOR_ID),
            env!("CARGO_PKG_VERSION"),
            Duration::from_secs(1),
            &[Capability::Memory],
        )
    }

    fn collect(
        &mut self,
        _ctx: &CollectContext<'_>,
        out: &mut SnapshotBuilder,
    ) -> Result<(), CollectError> {
        if let Ok(contents) = std::fs::read_to_string(&self.meminfo_path)
            && let Some(info) = MemInfo::parse(&contents)
        {
            out.set_memory(info.to_snapshot());
            return Ok(());
        }

        self.system.refresh_memory();
        out.set_memory(snapshot_from_sysinfo(&self.system));
        Ok(())
    }
}

fn snapshot_from_sysinfo(system: &System) -> MemorySnapshot {
    let total = system.total_memory();
    let available = system.available_memory().min(total);
    let free = system.free_memory().min(total);
    let used = system.used_memory().min(total);

    MemorySnapshot {
        total_bytes: total,
        used_bytes: used,
        available_bytes: available,
        free_bytes: free,
        cached_bytes: None,
        buffers_bytes: None,
        swap_total_bytes: system.total_swap(),
        swap_used_bytes: system.used_swap().min(system.total_swap()),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use hostmetrics_model::HostInfo;
    use time::OffsetDateTime;

    use super::*;

    fn context(host: &HostInfo) -> CollectContext<'_> {
        CollectContext {
            now: OffsetDateTime::now_utc(),
            host,
        }
    }

    #[test]
    fn collects_memory_on_linux() {
        let host = crate::host::detect_host_info();
        let now = OffsetDateTime::now_utc();
        let mut builder = SnapshotBuilder::new(1, now, host.clone());
        let mut collector = MemoryCollector::new().unwrap();

        collector.collect(&context(&host), &mut builder).unwrap();

        let snapshot = builder.build();
        let memory = snapshot.memory.as_ref().unwrap();
        assert!(memory.total_bytes > 0);
        assert!(memory.used_bytes <= memory.total_bytes);
        assert!(memory.available_bytes <= memory.total_bytes);
        assert!(snapshot.validate().is_ok());
    }

    #[test]
    fn falls_back_to_sysinfo_without_meminfo() {
        let host = crate::host::detect_host_info();
        let now = OffsetDateTime::now_utc();
        let mut builder = SnapshotBuilder::new(1, now, host.clone());
        let mut collector = MemoryCollector::new()
            .unwrap()
            .with_meminfo_path("/nonexistent/hostmetrics/meminfo");

        collector.collect(&context(&host), &mut builder).unwrap();

        let snapshot = builder.build();
        let memory = snapshot.memory.as_ref().unwrap();
        assert!(memory.total_bytes > 0);
        assert!(memory.cached_bytes.is_none());
        assert!(snapshot.validate().is_ok());
    }
}
