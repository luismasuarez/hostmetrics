//! Errors reported by collectors.

/// Error returned by a collector invocation.
#[derive(Debug, thiserror::Error)]
pub enum CollectError {
    /// The collector cannot run on this host.
    #[error("collector unavailable: {reason}")]
    Unavailable {
        /// Human-readable reason.
        reason: String,
    },
    /// The agent lacks permission to read the required source.
    #[error("permission denied: {reason}")]
    PermissionDenied {
        /// Human-readable reason.
        reason: String,
    },
    /// A platform file or command output could not be parsed.
    #[error("failed to parse {source_name}: {reason}")]
    Parse {
        /// Source that could not be parsed.
        source_name: &'static str,
        /// Human-readable reason.
        reason: String,
    },
    /// A plugin supplied an empty extension identifier.
    #[error("extension id must not be empty")]
    InvalidExtensionId,
    /// A plugin extension exceeded the configured size limit.
    #[error("extension `{id}` exceeds {max_bytes} bytes")]
    ExtensionTooLarge {
        /// Extension identifier.
        id: String,
        /// Maximum accepted size.
        max_bytes: usize,
    },
    /// Unexpected internal failure.
    #[error("internal collector error: {reason}")]
    Internal {
        /// Human-readable reason.
        reason: String,
    },
}

impl CollectError {
    /// Creates an `Unavailable` error.
    pub fn unavailable(reason: impl Into<String>) -> Self {
        Self::Unavailable {
            reason: reason.into(),
        }
    }

    /// Creates a `PermissionDenied` error.
    pub fn permission_denied(reason: impl Into<String>) -> Self {
        Self::PermissionDenied {
            reason: reason.into(),
        }
    }

    /// Creates a `Parse` error.
    pub fn parse(source_name: &'static str, reason: impl Into<String>) -> Self {
        Self::Parse {
            source_name,
            reason: reason.into(),
        }
    }

    /// Creates an `Internal` error.
    pub fn internal(reason: impl Into<String>) -> Self {
        Self::Internal {
            reason: reason.into(),
        }
    }
}
