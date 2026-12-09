//! Application-level aggregation.

use serde::{Deserialize, Serialize};

use crate::ValidationError;

/// Processes grouped into a logical application.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppGroup {
    /// Stable identifier derived from the executable or process name.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Executable path, when available.
    #[serde(default)]
    pub executable: Option<String>,
    /// Process identifiers that belong to the group.
    pub pids: Vec<u32>,
    /// Number of processes in the group.
    pub process_count: usize,
    /// Aggregate CPU usage, in percent.
    pub cpu_percent: f32,
    /// Aggregate resident memory, in bytes.
    pub memory_bytes: u64,
    /// Aggregate GPU usage, in percent.
    #[serde(default)]
    pub gpu_percent: Option<f32>,
}

impl AppGroup {
    /// Validates the invariants that the API relies on.
    pub fn validate(&self) -> Result<(), ValidationError> {
        if !self.cpu_percent.is_finite() || self.cpu_percent < 0.0 {
            return Err(ValidationError::InvalidNonNegative {
                field: "app.cpu_percent",
                value: self.cpu_percent,
            });
        }
        if let Some(gpu) = self.gpu_percent
            && (!gpu.is_finite() || !(0.0..=100.0).contains(&gpu))
        {
            return Err(ValidationError::InvalidPercentage {
                field: "app.gpu_percent",
                value: gpu,
            });
        }
        Ok(())
    }
}
