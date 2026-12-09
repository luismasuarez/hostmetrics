//! Authentication errors and the storage port error.

/// Error returned by an [`AuthStore`](crate::AuthStore) implementation.
///
/// The port deliberately hides the concrete database error type: `auth` does
/// not depend on `redb`, and adapters translate their own failures into this
/// opaque backend error.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    /// The backing store failed.
    #[error("storage backend error: {reason}")]
    Backend {
        /// Human-readable reason.
        reason: String,
    },
}

impl StoreError {
    /// Creates a backend error from any displayable cause.
    pub fn backend(reason: impl std::fmt::Display) -> Self {
        Self::Backend {
            reason: reason.to_string(),
        }
    }
}

/// Error returned by the authentication service.
#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    /// No pairing code is currently active.
    #[error("no active pairing code")]
    NoActivePairing,
    /// The pairing code expired.
    #[error("pairing code expired")]
    PairingExpired,
    /// The pairing code ran out of attempts.
    #[error("too many pairing attempts")]
    TooManyAttempts,
    /// The supplied pairing code did not match.
    #[error("invalid pairing code")]
    InvalidPairingCode,
    /// The bearer token is unknown.
    #[error("invalid token")]
    InvalidToken,
    /// The bearer token expired.
    #[error("token expired")]
    TokenExpired,
    /// The bearer token was revoked.
    #[error("token revoked")]
    TokenRevoked,
    /// The token belongs to a revoked device.
    #[error("device revoked")]
    DeviceRevoked,
    /// The requested device does not exist.
    #[error("device not found")]
    DeviceNotFound,
    /// The token does not carry the required scope.
    #[error("insufficient scope")]
    InsufficientScope,
    /// The device name is empty, too long or contains control characters.
    #[error("invalid device name: {reason}")]
    InvalidDeviceName {
        /// Human-readable reason.
        reason: String,
    },
    /// The caller exceeded the pairing rate limit.
    #[error("rate limit exceeded")]
    RateLimited,
    /// The backing store failed.
    #[error(transparent)]
    Store(#[from] StoreError),
    /// Unexpected internal failure.
    #[error("internal auth error: {reason}")]
    Internal {
        /// Human-readable reason.
        reason: String,
    },
}
