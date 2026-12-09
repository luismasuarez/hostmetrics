//! Memory metrics.

use serde::{Deserialize, Serialize};

/// RAM and swap usage.
#[cfg_attr(feature = "schema", derive(utoipa::ToSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemorySnapshot {
    /// Total physical memory, in bytes.
    pub total_bytes: u64,
    /// Used memory, in bytes.
    pub used_bytes: u64,
    /// Memory available for new allocations, in bytes.
    pub available_bytes: u64,
    /// Completely free memory, in bytes.
    pub free_bytes: u64,
    /// Page cache, in bytes, when the platform exposes it.
    #[serde(default)]
    pub cached_bytes: Option<u64>,
    /// Buffers, in bytes, when the platform exposes them.
    #[serde(default)]
    pub buffers_bytes: Option<u64>,
    /// Total swap, in bytes.
    pub swap_total_bytes: u64,
    /// Used swap, in bytes.
    pub swap_used_bytes: u64,
}
