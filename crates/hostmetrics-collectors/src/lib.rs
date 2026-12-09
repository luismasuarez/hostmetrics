//! Built-in Linux collectors.
//!
//! Version 1 ships host identity, CPU, memory and process collectors. Each
//! collector owns its `sysinfo::System` instance because sysinfo keeps
//! diff-based state per subsystem; sharing one instance between collectors
//! with different cadences would mix refresh timestamps.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod cpu;
pub mod host;
pub mod memory;
pub mod process;

mod meminfo_linux;
mod util;

pub use cpu::CpuCollector;
pub use host::{HostCollector, detect_host_info, local_ip_addresses};
pub use memory::MemoryCollector;
pub use process::ProcessCollector;
