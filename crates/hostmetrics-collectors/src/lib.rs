//! Built-in Linux collectors.
//!
//! Version 1 ships host identity, CPU, memory and process collectors. Each
//! collector owns its `sysinfo::System` instance because sysinfo keeps
//! diff-based state per subsystem; sharing one instance between collectors
//! with different cadences would mix refresh timestamps.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod battery;
pub mod components;
pub mod cpu;
pub mod disks;
pub mod gpu;
pub mod host;
pub mod memory;
pub mod network;
pub mod privacy;
pub mod process;

mod battery_linux;
mod diskstats_linux;
mod meminfo_linux;
mod util;

/// Low-level parsers for Linux pseudo-files.
///
/// They are pure functions over file contents, so they can be benchmarked and
/// fuzzed without touching the host. Collectors wrap them with I/O.
pub mod parsers {
    pub use crate::battery_linux::BatteryUevent;
    pub use crate::diskstats_linux::{
        DiskStat, SECTOR_BYTES, parse as parse_diskstats, whole_device,
    };
    pub use crate::meminfo_linux::MemInfo;
}

pub use battery::BatteryCollector;
pub use components::ComponentCollector;
pub use cpu::CpuCollector;
pub use disks::DiskCollector;
pub use gpu::GpuCollector;
pub use host::{HostCollector, detect_host_info, local_ip_addresses};
pub use memory::MemoryCollector;
pub use network::NetworkCollector;
pub use privacy::Privacy;
pub use process::ProcessCollector;
