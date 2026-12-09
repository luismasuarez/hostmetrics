//! Network interface metrics.

use serde::{Deserialize, Serialize};

/// Metrics for a single network interface.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetworkSnapshot {
    /// Interface name, for example `eth0`.
    pub interface: String,
    /// MAC address, when available.
    #[serde(default)]
    pub mac_address: Option<String>,
    /// Operational state reported by the OS.
    #[serde(default)]
    pub state: Option<String>,
    /// Total received bytes since boot.
    pub received_bytes_total: u64,
    /// Total transmitted bytes since boot.
    pub transmitted_bytes_total: u64,
    /// Received bytes per second since the previous sample.
    pub received_bytes_per_sec: f64,
    /// Transmitted bytes per second since the previous sample.
    pub transmitted_bytes_per_sec: f64,
    /// Link speed in bits per second, when available.
    #[serde(default)]
    pub link_speed_bps: Option<u64>,
    /// IP addresses assigned to the interface.
    #[serde(default)]
    pub ip_addresses: Vec<String>,
}
