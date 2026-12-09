//! Collector identity and metadata.

use std::fmt;
use std::time::Duration;

use hostmetrics_model::Capability;

/// Stable identifier of a collector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CollectorId(&'static str);

impl CollectorId {
    /// Creates a collector identifier from a static string.
    pub const fn new(value: &'static str) -> Self {
        Self(value)
    }

    /// Returns the identifier as a string slice.
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for CollectorId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

/// Metadata every collector must expose.
#[derive(Debug, Clone)]
pub struct CollectorMetadata {
    /// Stable collector identifier.
    pub id: CollectorId,
    /// Collector implementation version.
    pub version: &'static str,
    /// Recommended sampling interval.
    pub cadence: Duration,
    /// Data sections this collector can provide.
    pub capabilities: &'static [Capability],
}

impl CollectorMetadata {
    /// Creates collector metadata.
    pub const fn new(
        id: CollectorId,
        version: &'static str,
        cadence: Duration,
        capabilities: &'static [Capability],
    ) -> Self {
        Self {
            id,
            version,
            cadence,
            capabilities,
        }
    }
}
