//! Validation errors for domain snapshots.

/// Error returned when a [`Snapshot`](crate::Snapshot) violates a domain invariant.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ValidationError {
    /// The snapshot was produced by an unsupported schema version.
    #[error("unsupported schema version {found}, expected {expected}")]
    UnsupportedSchemaVersion {
        /// Version found in the snapshot.
        found: u16,
        /// Version supported by this crate.
        expected: u16,
    },
    /// A percentage was NaN, infinite or outside `0.0..=100.0`.
    #[error("{field} must be finite and between 0 and 100, got {value}")]
    InvalidPercentage {
        /// Field that failed validation.
        field: &'static str,
        /// Invalid value.
        value: f32,
    },
    /// A value that must be non-negative was negative, NaN or infinite.
    #[error("{field} must be finite and non-negative, got {value}")]
    InvalidNonNegative {
        /// Field that failed validation.
        field: &'static str,
        /// Invalid value.
        value: f32,
    },
    /// A value that must be finite was NaN or infinite.
    #[error("{field} must be finite, got {value}")]
    InvalidFinite {
        /// Field that failed validation.
        field: &'static str,
        /// Invalid value.
        value: f32,
    },
    /// Used memory is larger than total memory.
    #[error("{field}: used memory {used} exceeds total {total}")]
    MemoryExceedsTotal {
        /// Field that failed validation.
        field: &'static str,
        /// Used bytes.
        used: u64,
        /// Total bytes.
        total: u64,
    },
    /// Available space is larger than total space.
    #[error("{field}: available space {available} exceeds total {total}")]
    AvailableExceedsTotal {
        /// Field that failed validation.
        field: &'static str,
        /// Available bytes.
        available: u64,
        /// Total bytes.
        total: u64,
    },
    /// Used space is larger than total space.
    #[error("{field}: used space {used} exceeds total {total}")]
    UsedExceedsTotal {
        /// Field that failed validation.
        field: &'static str,
        /// Used bytes.
        used: u64,
        /// Total bytes.
        total: u64,
    },
    /// The process snapshot declared a total that does not match its items.
    #[error("process snapshot total {declared} does not match item count {actual}")]
    ProcessCountMismatch {
        /// Total declared by the snapshot.
        declared: usize,
        /// Number of process items.
        actual: usize,
    },
    /// An extension key was empty.
    #[error("extension id must not be empty")]
    EmptyExtensionId,
}
