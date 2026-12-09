//! The complete snapshot assembled from all collectors.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::{
    AppGroup, BatterySnapshot, ComponentSnapshot, CpuSnapshot, DiskSnapshot, GpuSnapshot, HostInfo,
    MemorySnapshot, NetworkSnapshot, ProcessSnapshot, ValidationError,
};

/// Schema version emitted by this crate.
pub const SCHEMA_VERSION: u16 = 1;

/// Complete host snapshot produced by the sampler.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    /// Schema version of this payload.
    pub schema_version: u16,
    /// Monotonic snapshot identifier.
    pub snapshot_id: u64,
    /// Capture time in UTC.
    #[serde(with = "time::serde::rfc3339")]
    pub captured_at: OffsetDateTime,
    /// Host identity.
    pub host: HostInfo,
    /// CPU metrics, when a CPU collector is available.
    #[serde(default)]
    pub cpu: Option<CpuSnapshot>,
    /// Memory metrics, when a memory collector is available.
    #[serde(default)]
    pub memory: Option<MemorySnapshot>,
    /// GPUs found on the host.
    #[serde(default)]
    pub gpus: Vec<GpuSnapshot>,
    /// Network interfaces.
    #[serde(default)]
    pub networks: Vec<NetworkSnapshot>,
    /// Disks and mounted filesystems.
    #[serde(default)]
    pub disks: Vec<DiskSnapshot>,
    /// Batteries and UPS devices.
    #[serde(default)]
    pub batteries: Vec<BatterySnapshot>,
    /// Hardware components.
    #[serde(default)]
    pub components: Vec<ComponentSnapshot>,
    /// Process list, when process collection is enabled.
    #[serde(default)]
    pub processes: Option<ProcessSnapshot>,
    /// Processes grouped into applications.
    ///
    /// Additive field: it was introduced in schema version 1 and clients that
    /// do not understand it can ignore it.
    #[serde(default)]
    pub apps: Vec<AppGroup>,
    /// Plugin-specific sections. Clients must ignore unknown keys.
    #[cfg_attr(feature = "schema", schema(value_type = Object))]
    #[serde(default)]
    pub extensions: BTreeMap<String, serde_json::Value>,
}

impl Snapshot {
    /// Creates an empty snapshot with only host identity.
    pub fn empty(snapshot_id: u64, captured_at: OffsetDateTime, host: HostInfo) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            snapshot_id,
            captured_at,
            host,
            cpu: None,
            memory: None,
            gpus: Vec::new(),
            networks: Vec::new(),
            disks: Vec::new(),
            batteries: Vec::new(),
            components: Vec::new(),
            processes: None,
            apps: Vec::new(),
            extensions: BTreeMap::new(),
        }
    }

    /// Validates the invariants that the API and plugins rely on.
    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(ValidationError::UnsupportedSchemaVersion {
                found: self.schema_version,
                expected: SCHEMA_VERSION,
            });
        }

        if let Some(cpu) = &self.cpu {
            validate_percentage("cpu.overall_usage_percent", cpu.overall_usage_percent)?;
            for core in &cpu.per_core {
                validate_percentage("cpu.per_core.usage_percent", core.usage_percent)?;
            }
            if let Some(load) = &cpu.load_average {
                validate_non_negative("cpu.load_average.one", load.one)?;
                validate_non_negative("cpu.load_average.five", load.five)?;
                validate_non_negative("cpu.load_average.fifteen", load.fifteen)?;
            }
        }

        if let Some(memory) = &self.memory
            && memory.used_bytes > memory.total_bytes
        {
            return Err(ValidationError::MemoryExceedsTotal {
                field: "memory.used_bytes",
                used: memory.used_bytes,
                total: memory.total_bytes,
            });
        }

        for gpu in &self.gpus {
            if let Some(usage) = gpu.usage_percent {
                validate_percentage("gpu.usage_percent", usage)?;
            }
            if let (Some(used), Some(total)) = (gpu.memory_used_bytes, gpu.memory_total_bytes)
                && used > total
            {
                return Err(ValidationError::MemoryExceedsTotal {
                    field: "gpu.memory_used_bytes",
                    used,
                    total,
                });
            }
            if let Some(temperature) = gpu.temperature_celsius {
                validate_finite("gpu.temperature_celsius", temperature)?;
            }
            if let Some(power) = gpu.power_watts {
                validate_non_negative("gpu.power_watts", power)?;
            }
        }

        for network in &self.networks {
            validate_non_negative(
                "network.received_bytes_per_sec",
                network.received_bytes_per_sec as f32,
            )?;
            validate_non_negative(
                "network.transmitted_bytes_per_sec",
                network.transmitted_bytes_per_sec as f32,
            )?;
        }

        for disk in &self.disks {
            if disk.available_bytes > disk.total_bytes {
                return Err(ValidationError::AvailableExceedsTotal {
                    field: "disk.available_bytes",
                    available: disk.available_bytes,
                    total: disk.total_bytes,
                });
            }
            if disk.used_bytes > disk.total_bytes {
                return Err(ValidationError::UsedExceedsTotal {
                    field: "disk.used_bytes",
                    used: disk.used_bytes,
                    total: disk.total_bytes,
                });
            }
            if let Some(rate) = disk.read_bytes_per_sec {
                validate_non_negative("disk.read_bytes_per_sec", rate as f32)?;
            }
            if let Some(rate) = disk.written_bytes_per_sec {
                validate_non_negative("disk.written_bytes_per_sec", rate as f32)?;
            }
        }

        for battery in &self.batteries {
            if let Some(percentage) = battery.percentage {
                validate_percentage("battery.percentage", percentage)?;
            }
        }

        for component in &self.components {
            if let Some(temperature) = component.temperature_celsius {
                validate_finite("component.temperature_celsius", temperature)?;
            }
            if let Some(temperature) = component.max_celsius {
                validate_finite("component.max_celsius", temperature)?;
            }
            if let Some(temperature) = component.critical_celsius {
                validate_finite("component.critical_celsius", temperature)?;
            }
        }

        if let Some(processes) = &self.processes {
            if processes.total != processes.items.len() {
                return Err(ValidationError::ProcessCountMismatch {
                    declared: processes.total,
                    actual: processes.items.len(),
                });
            }
            for process in &processes.items {
                validate_non_negative("process.cpu_percent", process.cpu_percent)?;
                if let Some(gpu) = process.gpu_percent {
                    validate_percentage("process.gpu_percent", gpu)?;
                }
            }
        }

        for app in &self.apps {
            app.validate()?;
        }

        for key in self.extensions.keys() {
            if key.is_empty() {
                return Err(ValidationError::EmptyExtensionId);
            }
        }

        Ok(())
    }
}

fn validate_percentage(field: &'static str, value: f32) -> Result<(), ValidationError> {
    if !value.is_finite() || !(0.0..=100.0).contains(&value) {
        return Err(ValidationError::InvalidPercentage { field, value });
    }
    Ok(())
}

fn validate_non_negative(field: &'static str, value: f32) -> Result<(), ValidationError> {
    if !value.is_finite() || value < 0.0 {
        return Err(ValidationError::InvalidNonNegative { field, value });
    }
    Ok(())
}

fn validate_finite(field: &'static str, value: f32) -> Result<(), ValidationError> {
    if !value.is_finite() {
        return Err(ValidationError::InvalidFinite { field, value });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::{CpuCore, LoadAverage, MemorySnapshot, ProcessInfo, ProcessStatus};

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

    fn valid_snapshot() -> Snapshot {
        let mut snapshot = Snapshot::empty(
            1,
            OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap(),
            host(),
        );
        snapshot.cpu = Some(CpuSnapshot {
            overall_usage_percent: 12.5,
            per_core: vec![CpuCore {
                id: 0,
                usage_percent: 12.5,
                frequency_mhz: 3200,
            }],
            load_average: Some(LoadAverage {
                one: 0.5,
                five: 0.4,
                fifteen: 0.3,
            }),
            frequency_mhz: Some(3200),
        });
        snapshot.memory = Some(MemorySnapshot {
            total_bytes: 16 * 1024 * 1024 * 1024,
            used_bytes: 4 * 1024 * 1024 * 1024,
            available_bytes: 12 * 1024 * 1024 * 1024,
            free_bytes: 8 * 1024 * 1024 * 1024,
            cached_bytes: Some(2 * 1024 * 1024 * 1024),
            buffers_bytes: Some(128 * 1024 * 1024),
            swap_total_bytes: 0,
            swap_used_bytes: 0,
        });
        snapshot.processes = Some(ProcessSnapshot::new(vec![ProcessInfo {
            pid: 42,
            parent_pid: Some(1),
            name: "demo".to_owned(),
            user: None,
            status: ProcessStatus::Running,
            cpu_percent: 3.5,
            memory_bytes: 1024,
            virtual_memory_bytes: 4096,
            start_time: None,
            run_time_secs: 60,
            cmdline: None,
            executable: None,
            gpu_percent: None,
            gpu_memory_bytes: None,
        }]));
        snapshot
    }

    #[test]
    fn accepts_a_valid_snapshot() {
        let snapshot = valid_snapshot();
        assert!(snapshot.validate().is_ok());
    }

    #[test]
    fn rejects_invalid_cpu_percentage() {
        let mut snapshot = valid_snapshot();
        snapshot.cpu.as_mut().unwrap().overall_usage_percent = 101.0;
        assert!(matches!(
            snapshot.validate(),
            Err(ValidationError::InvalidPercentage { .. })
        ));
    }

    #[test]
    fn rejects_process_count_mismatch() {
        let mut snapshot = valid_snapshot();
        snapshot.processes.as_mut().unwrap().total = 2;
        assert!(matches!(
            snapshot.validate(),
            Err(ValidationError::ProcessCountMismatch { .. })
        ));
    }

    #[test]
    fn serializes_timestamps_as_rfc3339() {
        let snapshot = valid_snapshot();
        let value = serde_json::to_value(snapshot).unwrap();
        assert_eq!(value["captured_at"], "2023-11-14T22:13:20Z");
        assert_eq!(value["schema_version"], SCHEMA_VERSION);
    }

    #[test]
    fn apps_are_additive_and_validated() {
        let mut snapshot = valid_snapshot();
        assert_eq!(
            serde_json::to_value(&snapshot).unwrap()["apps"],
            serde_json::json!([])
        );

        snapshot.apps.push(crate::AppGroup {
            id: "demo".to_owned(),
            name: "demo".to_owned(),
            executable: None,
            pids: vec![42],
            process_count: 1,
            cpu_percent: 3.5,
            memory_bytes: 1024,
            gpu_percent: Some(1.0),
        });
        snapshot.validate().unwrap();

        snapshot.apps[0].gpu_percent = Some(101.0);
        assert!(matches!(
            snapshot.validate(),
            Err(ValidationError::InvalidPercentage { .. })
        ));
    }
}
