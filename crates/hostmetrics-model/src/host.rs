//! Host identity.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// Basic identity of the monitored host.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostInfo {
    /// Hostname reported by the operating system.
    pub hostname: String,
    /// Operating system name, for example `Linux`.
    pub os_name: String,
    /// Operating system version.
    pub os_version: String,
    /// Kernel version.
    pub kernel_version: String,
    /// CPU architecture.
    pub arch: String,
    /// Uptime in seconds.
    pub uptime_secs: u64,
    /// Boot time in UTC, when the platform exposes it.
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub boot_time: Option<OffsetDateTime>,
}
