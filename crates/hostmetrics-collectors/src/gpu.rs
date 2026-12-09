//! GPU collector built on `sysinfo`.
//!
//! `sysinfo::Gpus` is not `Send`, so the collector enumerates GPUs on every
//! tick instead of storing the handle. A host without a supported driver
//! produces an empty list, never an error.

use std::time::Duration;

use hostmetrics_model::{Capability, GpuSnapshot};
use hostmetrics_plugin_api::{
    CollectContext, CollectError, Collector, CollectorId, CollectorMetadata, SnapshotBuilder,
};
use sysinfo::Gpus;

use crate::util::percentage;

/// Stable identifier of the GPU collector.
pub const COLLECTOR_ID: &str = "gpus";

/// Samples GPU utilization and VRAM.
pub struct GpuCollector;

impl GpuCollector {
    /// Creates the collector.
    pub fn new() -> Self {
        Self
    }
}

impl Default for GpuCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl Collector for GpuCollector {
    fn metadata(&self) -> CollectorMetadata {
        CollectorMetadata::new(
            CollectorId::new(COLLECTOR_ID),
            env!("CARGO_PKG_VERSION"),
            Duration::from_secs(2),
            &[Capability::Gpu],
        )
    }

    fn collect(
        &mut self,
        _ctx: &CollectContext<'_>,
        out: &mut SnapshotBuilder,
    ) -> Result<(), CollectError> {
        let mut gpus: Vec<GpuSnapshot> = match Gpus::new_with_refreshed_list() {
            Ok(gpus) => gpus
                .iter()
                .map(|gpu| {
                    let pci_id = gpu.pci().to_string();
                    GpuSnapshot {
                        id: pci_id.clone(),
                        vendor: gpu.vendor().map(str::to_owned),
                        model: gpu.model().map(str::to_owned),
                        pci_id: Some(pci_id),
                        usage_percent: gpu.usage().map(percentage),
                        memory_used_bytes: gpu.used_memory(),
                        memory_total_bytes: gpu.total_memory(),
                        temperature_celsius: None,
                        power_watts: None,
                    }
                })
                .collect(),
            Err(_) => Vec::new(),
        };
        gpus.sort_by(|left, right| left.id.cmp(&right.id));
        out.set_gpus(gpus);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use time::OffsetDateTime;

    use super::*;

    #[test]
    fn returns_a_valid_list_even_without_a_supported_gpu() {
        let host = crate::host::detect_host_info();
        let mut builder = SnapshotBuilder::new(1, OffsetDateTime::now_utc(), host.clone());
        let mut collector = GpuCollector::new();

        collector
            .collect(
                &CollectContext {
                    now: OffsetDateTime::now_utc(),
                    host: &host,
                },
                &mut builder,
            )
            .unwrap();

        let snapshot = builder.build();
        assert!(
            snapshot
                .gpus
                .windows(2)
                .all(|pair| pair[0].id <= pair[1].id)
        );
        assert!(snapshot.validate().is_ok());
    }
}
