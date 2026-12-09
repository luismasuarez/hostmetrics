//! Hardware component metrics, usually temperatures.

use serde::{Deserialize, Serialize};

/// Metrics for a hardware component.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComponentSnapshot {
    /// Platform identifier, when available.
    #[serde(default)]
    pub id: Option<String>,
    /// Human-readable label.
    pub label: String,
    /// Current temperature in Celsius.
    #[serde(default)]
    pub temperature_celsius: Option<f32>,
    /// Maximum recorded temperature in Celsius.
    #[serde(default)]
    pub max_celsius: Option<f32>,
    /// Critical temperature in Celsius.
    #[serde(default)]
    pub critical_celsius: Option<f32>,
}
