//! Plugin API version.

/// Version of the collector SPI.
///
/// Bump this only for incompatible changes to [`crate::Collector`] or
/// [`crate::SnapshotBuilder`]. Additive changes keep the same version.
pub const PLUGIN_API_VERSION: u16 = 1;
