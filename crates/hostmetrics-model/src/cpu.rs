//! CPU metrics.

use serde::{Deserialize, Serialize};

/// CPU snapshot for the whole host.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CpuSnapshot {
    /// Aggregate CPU usage, in percent.
    pub overall_usage_percent: f32,
    /// Per-core metrics.
    pub per_core: Vec<CpuCore>,
    /// Load average, when available.
    #[serde(default)]
    pub load_average: Option<LoadAverage>,
    /// Aggregate current frequency in MHz, when available.
    #[serde(default)]
    pub frequency_mhz: Option<u64>,
}

/// Metrics for a single logical CPU.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CpuCore {
    /// Zero-based logical CPU index.
    pub id: u32,
    /// CPU usage, in percent.
    pub usage_percent: f32,
    /// Current frequency in MHz.
    pub frequency_mhz: u64,
}

/// One, five and fifteen minute load averages.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoadAverage {
    /// One-minute load average.
    pub one: f32,
    /// Five-minute load average.
    pub five: f32,
    /// Fifteen-minute load average.
    pub fifteen: f32,
}
