//! Battery metrics.

use serde::{Deserialize, Serialize};

/// Metrics for a battery or UPS.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BatterySnapshot {
    /// Stable identifier, for example `BAT0`.
    pub id: String,
    /// Charging state reported by the platform.
    #[serde(default)]
    pub state: Option<String>,
    /// Charge percentage, from 0 to 100.
    #[serde(default)]
    pub percentage: Option<f32>,
    /// Current energy, in watt-hours.
    #[serde(default)]
    pub energy_now_wh: Option<f32>,
    /// Full energy capacity, in watt-hours.
    #[serde(default)]
    pub energy_full_wh: Option<f32>,
    /// Current power draw or charge rate, in watts.
    #[serde(default)]
    pub power_watts: Option<f32>,
    /// Voltage, in volts.
    #[serde(default)]
    pub voltage_volts: Option<f32>,
    /// Estimated seconds until empty.
    #[serde(default)]
    pub time_to_empty_secs: Option<u64>,
    /// Estimated seconds until full.
    #[serde(default)]
    pub time_to_full_secs: Option<u64>,
}
