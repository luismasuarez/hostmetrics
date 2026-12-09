//! Builder used by collectors to assemble a snapshot incrementally.

use std::collections::BTreeMap;

use hostmetrics_model::{
    AppGroup, BatterySnapshot, ComponentSnapshot, CpuSnapshot, DiskSnapshot, GpuSnapshot, HostInfo,
    MemorySnapshot, NetworkSnapshot, ProcessInfo, ProcessSnapshot, Snapshot,
};
use serde_json::Value;
use time::OffsetDateTime;

use crate::CollectError;

const DEFAULT_MAX_EXTENSION_BYTES: usize = 16 * 1024;

/// Accumulates sections from multiple collectors into one [`Snapshot`].
#[derive(Debug, Clone)]
pub struct SnapshotBuilder {
    snapshot: Snapshot,
    max_extension_bytes: usize,
}

impl SnapshotBuilder {
    /// Creates a builder for a new snapshot.
    pub fn new(snapshot_id: u64, captured_at: OffsetDateTime, host: HostInfo) -> Self {
        Self {
            snapshot: Snapshot::empty(snapshot_id, captured_at, host),
            max_extension_bytes: DEFAULT_MAX_EXTENSION_BYTES,
        }
    }

    /// Overrides the maximum size of a single plugin extension.
    pub fn with_max_extension_bytes(mut self, max_bytes: usize) -> Self {
        self.max_extension_bytes = max_bytes;
        self
    }

    /// Sets CPU metrics.
    pub fn set_cpu(&mut self, value: CpuSnapshot) {
        self.snapshot.cpu = Some(value);
    }

    /// Sets memory metrics.
    pub fn set_memory(&mut self, value: MemorySnapshot) {
        self.snapshot.memory = Some(value);
    }

    /// Replaces the GPU list.
    pub fn set_gpus(&mut self, value: Vec<GpuSnapshot>) {
        self.snapshot.gpus = value;
    }

    /// Appends one GPU.
    pub fn push_gpu(&mut self, value: GpuSnapshot) {
        self.snapshot.gpus.push(value);
    }

    /// Replaces the network interface list.
    pub fn set_networks(&mut self, value: Vec<NetworkSnapshot>) {
        self.snapshot.networks = value;
    }

    /// Appends one network interface.
    pub fn push_network(&mut self, value: NetworkSnapshot) {
        self.snapshot.networks.push(value);
    }

    /// Replaces the disk list.
    pub fn set_disks(&mut self, value: Vec<DiskSnapshot>) {
        self.snapshot.disks = value;
    }

    /// Appends one disk.
    pub fn push_disk(&mut self, value: DiskSnapshot) {
        self.snapshot.disks.push(value);
    }

    /// Replaces the battery list.
    pub fn set_batteries(&mut self, value: Vec<BatterySnapshot>) {
        self.snapshot.batteries = value;
    }

    /// Appends one battery.
    pub fn push_battery(&mut self, value: BatterySnapshot) {
        self.snapshot.batteries.push(value);
    }

    /// Replaces the component list.
    pub fn set_components(&mut self, value: Vec<ComponentSnapshot>) {
        self.snapshot.components = value;
    }

    /// Appends one component.
    pub fn push_component(&mut self, value: ComponentSnapshot) {
        self.snapshot.components.push(value);
    }

    /// Sets the process list and derives its total.
    pub fn set_processes(&mut self, value: Vec<ProcessInfo>) {
        self.snapshot.processes = Some(ProcessSnapshot::new(value));
    }

    /// Replaces the application groups.
    pub fn set_apps(&mut self, value: Vec<AppGroup>) {
        self.snapshot.apps = value;
    }

    /// Appends one application group.
    pub fn push_app(&mut self, value: AppGroup) {
        self.snapshot.apps.push(value);
    }

    /// Replaces the host identity.
    ///
    /// Collectors that run less often than the CPU or memory collectors can
    /// use this to refresh uptime and boot time.
    pub fn set_host(&mut self, value: HostInfo) {
        self.snapshot.host = value;
    }

    /// Adds a plugin-specific section.
    ///
    /// The encoded value must fit in the configured extension limit. Clients
    /// must ignore extension keys they do not understand.
    pub fn set_extension(&mut self, id: &str, value: Value) -> Result<(), CollectError> {
        if id.is_empty() {
            return Err(CollectError::InvalidExtensionId);
        }

        let encoded = serde_json::to_vec(&value)
            .map_err(|error| CollectError::internal(format!("serialize extension: {error}")))?;
        if encoded.len() > self.max_extension_bytes {
            return Err(CollectError::ExtensionTooLarge {
                id: id.to_owned(),
                max_bytes: self.max_extension_bytes,
            });
        }

        let mut extensions: BTreeMap<String, Value> = std::mem::take(&mut self.snapshot.extensions);
        extensions.insert(id.to_owned(), value);
        self.snapshot.extensions = extensions;
        Ok(())
    }

    /// Returns the snapshot assembled so far.
    pub fn build(self) -> Snapshot {
        self.snapshot
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use hostmetrics_model::{CpuCore, ProcessStatus};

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
    fn assembles_a_valid_snapshot() {
        let now = OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap();
        let mut builder = SnapshotBuilder::new(7, now, host());
        builder.set_cpu(CpuSnapshot {
            overall_usage_percent: 10.0,
            per_core: vec![CpuCore {
                id: 0,
                usage_percent: 10.0,
                frequency_mhz: 3000,
            }],
            load_average: None,
            frequency_mhz: Some(3000),
        });
        builder.set_memory(MemorySnapshot {
            total_bytes: 8 * 1024 * 1024 * 1024,
            used_bytes: 2 * 1024 * 1024 * 1024,
            available_bytes: 6 * 1024 * 1024 * 1024,
            free_bytes: 4 * 1024 * 1024 * 1024,
            cached_bytes: None,
            buffers_bytes: None,
            swap_total_bytes: 0,
            swap_used_bytes: 0,
        });
        builder.set_processes(vec![ProcessInfo {
            pid: 1,
            parent_pid: None,
            name: "init".to_owned(),
            user: None,
            status: ProcessStatus::Sleeping,
            cpu_percent: 0.0,
            memory_bytes: 1024,
            virtual_memory_bytes: 4096,
            start_time: None,
            run_time_secs: 10,
            cmdline: None,
            executable: None,
            gpu_percent: None,
            gpu_memory_bytes: None,
        }]);

        let snapshot = builder.build();
        assert_eq!(snapshot.snapshot_id, 7);
        assert_eq!(snapshot.processes.as_ref().unwrap().total, 1);
        assert!(snapshot.validate().is_ok());
    }

    #[test]
    fn rejects_oversized_extensions() {
        let now = OffsetDateTime::from_unix_timestamp(0).unwrap();
        let mut builder = SnapshotBuilder::new(1, now, host()).with_max_extension_bytes(8);
        let result = builder.set_extension("demo", serde_json::json!({"value": "too large"}));
        assert!(matches!(
            result,
            Err(CollectError::ExtensionTooLarge { .. })
        ));
    }

    #[test]
    fn rejects_empty_extension_ids() {
        let now = OffsetDateTime::from_unix_timestamp(0).unwrap();
        let mut builder = SnapshotBuilder::new(1, now, host());
        let result = builder.set_extension("", serde_json::json!({}));
        assert!(matches!(result, Err(CollectError::InvalidExtensionId)));
    }
}
