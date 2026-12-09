//! Pure domain types shared by the Hostmetrics agent and its plugins.
//!
//! This crate has no I/O and does not depend on the HTTP layer, `sysinfo` or
//! `redb`. It is the stable vocabulary used by collectors and API DTOs.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod app;
pub mod battery;
pub mod capability;
pub mod component;
pub mod cpu;
pub mod disk;
pub mod error;
pub mod gpu;
pub mod host;
pub mod memory;
pub mod network;
pub mod process;
pub mod snapshot;

pub use app::AppGroup;
pub use battery::BatterySnapshot;
pub use capability::Capability;
pub use component::ComponentSnapshot;
pub use cpu::{CpuCore, CpuSnapshot, LoadAverage};
pub use disk::DiskSnapshot;
pub use error::ValidationError;
pub use gpu::GpuSnapshot;
pub use host::HostInfo;
pub use memory::MemorySnapshot;
pub use network::NetworkSnapshot;
pub use process::{ProcessInfo, ProcessSnapshot, ProcessStatus, ProcessSummary};
pub use snapshot::{SCHEMA_VERSION, Snapshot};
