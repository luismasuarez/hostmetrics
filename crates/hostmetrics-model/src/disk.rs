//! Disk and filesystem metrics.

use serde::{Deserialize, Serialize};

/// Metrics for a mounted filesystem or block device.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiskSnapshot {
    /// Platform identifier, when available.
    #[serde(default)]
    pub id: Option<String>,
    /// Device name, when available.
    pub name: String,
    /// Mount point.
    pub mount_point: String,
    /// Filesystem type, for example `ext4`.
    #[serde(default)]
    pub file_system: Option<String>,
    /// Total space, in bytes.
    pub total_bytes: u64,
    /// Available space, in bytes.
    pub available_bytes: u64,
    /// Used space, in bytes.
    pub used_bytes: u64,
    /// Whether the device is removable.
    pub removable: bool,
    /// Whether the filesystem is mounted read-only.
    pub read_only: bool,
    /// Device kind, for example `SSD` or `HDD`.
    #[serde(default)]
    pub kind: Option<String>,
    /// Total bytes read since boot.
    #[serde(default)]
    pub read_bytes_total: Option<u64>,
    /// Total bytes written since boot.
    #[serde(default)]
    pub written_bytes_total: Option<u64>,
    /// Read bytes per second since the previous sample.
    #[serde(default)]
    pub read_bytes_per_sec: Option<f64>,
    /// Written bytes per second since the previous sample.
    #[serde(default)]
    pub written_bytes_per_sec: Option<f64>,
}
