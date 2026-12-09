//! GPU metrics.

use serde::{Deserialize, Serialize};

/// Metrics for a single GPU.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GpuSnapshot {
    /// Stable identifier, usually the PCI address.
    pub id: String,
    /// GPU vendor, when reported by the driver.
    #[serde(default)]
    pub vendor: Option<String>,
    /// GPU model, when reported by the driver.
    #[serde(default)]
    pub model: Option<String>,
    /// PCI address, when available.
    #[serde(default)]
    pub pci_id: Option<String>,
    /// GPU utilization, in percent.
    #[serde(default)]
    pub usage_percent: Option<f32>,
    /// Used VRAM, in bytes.
    #[serde(default)]
    pub memory_used_bytes: Option<u64>,
    /// Total VRAM, in bytes.
    #[serde(default)]
    pub memory_total_bytes: Option<u64>,
    /// Temperature in Celsius.
    #[serde(default)]
    pub temperature_celsius: Option<f32>,
    /// Power draw in watts.
    #[serde(default)]
    pub power_watts: Option<f32>,
}
