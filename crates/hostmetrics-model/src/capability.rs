//! Capabilities exposed by collectors and the API.

use std::fmt;

use serde::{Deserialize, Serialize};

/// A capability that a collector or the API can provide.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    /// Host identity and uptime.
    HostInfo,
    /// CPU usage and frequency.
    Cpu,
    /// RAM and swap usage.
    Memory,
    /// GPU usage and VRAM.
    Gpu,
    /// Network interfaces.
    Network,
    /// Disks and filesystems.
    Disk,
    /// Batteries and UPS devices.
    Battery,
    /// Hardware components and temperatures.
    Component,
    /// Process list and details.
    Process,
    /// Application aggregation.
    App,
    /// Process control, reserved for a future version.
    Control,
}

impl Capability {
    /// Returns the stable wire name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HostInfo => "host_info",
            Self::Cpu => "cpu",
            Self::Memory => "memory",
            Self::Gpu => "gpu",
            Self::Network => "network",
            Self::Disk => "disk",
            Self::Battery => "battery",
            Self::Component => "component",
            Self::Process => "process",
            Self::App => "app",
            Self::Control => "control",
        }
    }
}

impl fmt::Display for Capability {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}
