//! Process metrics.

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// A single process observed on the host.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProcessInfo {
    /// Process identifier.
    pub pid: u32,
    /// Parent process identifier.
    #[serde(default)]
    pub parent_pid: Option<u32>,
    /// Process name.
    pub name: String,
    /// Owning user, when the platform exposes it.
    #[serde(default)]
    pub user: Option<String>,
    /// Process state.
    pub status: ProcessStatus,
    /// CPU usage, in percent. It can exceed 100 on multi-core hosts.
    pub cpu_percent: f32,
    /// Resident memory, in bytes.
    pub memory_bytes: u64,
    /// Virtual memory, in bytes.
    pub virtual_memory_bytes: u64,
    /// Process start time in UTC, when available.
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub start_time: Option<OffsetDateTime>,
    /// Seconds since the process started.
    pub run_time_secs: u64,
    /// Command line, when enabled by policy.
    #[serde(default)]
    pub cmdline: Option<String>,
    /// Executable path, when available.
    #[serde(default)]
    pub executable: Option<String>,
    /// GPU usage attributed to the process, in percent.
    #[serde(default)]
    pub gpu_percent: Option<f32>,
    /// GPU memory attributed to the process, in bytes.
    #[serde(default)]
    pub gpu_memory_bytes: Option<u64>,
}

/// Normalized process status.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessStatus {
    /// Running or runnable.
    Running,
    /// Sleeping.
    Sleeping,
    /// Idle kernel task.
    Idle,
    /// Uninterruptible disk sleep.
    UninterruptibleDiskSleep,
    /// Stopped.
    Stopped,
    /// Being traced.
    Tracing,
    /// Zombie.
    Zombie,
    /// Dead.
    Dead,
    /// Parked.
    Parked,
    /// Blocked on a lock.
    LockBlocked,
    /// Unknown or unmapped state.
    Unknown,
}

/// A consistent process list captured at one point in time.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProcessSnapshot {
    /// Number of processes in `items`.
    pub total: usize,
    /// Process entries.
    pub items: Vec<ProcessInfo>,
}

impl ProcessSnapshot {
    /// Creates a snapshot and derives `total` from the item count.
    pub fn new(items: Vec<ProcessInfo>) -> Self {
        Self {
            total: items.len(),
            items,
        }
    }

    /// Summarizes process states for the overview endpoints.
    pub fn summary(&self) -> ProcessSummary {
        let running = self
            .items
            .iter()
            .filter(|process| process.status == ProcessStatus::Running)
            .count();
        let sleeping = self
            .items
            .iter()
            .filter(|process| process.status == ProcessStatus::Sleeping)
            .count();
        let zombie = self
            .items
            .iter()
            .filter(|process| process.status == ProcessStatus::Zombie)
            .count();

        ProcessSummary {
            total: self.total,
            running,
            sleeping,
            zombie,
        }
    }
}

/// Aggregated process counts for the overview.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessSummary {
    /// Total number of processes.
    pub total: usize,
    /// Running processes.
    pub running: usize,
    /// Sleeping processes.
    pub sleeping: usize,
    /// Zombie processes.
    pub zombie: usize,
}
