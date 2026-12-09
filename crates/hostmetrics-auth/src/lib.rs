//! Pairing, device tokens, scopes and rate limiting.
//!
//! The crate owns the authentication domain and defines the [`AuthStore`]
//! persistence port. `hostmetrics-storage` provides the redb implementation and
//! `hostmetrics-server` exposes the resulting principals over HTTP.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod device;
pub mod error;
pub mod pairing;
pub mod rate_limit;
pub mod scope;
pub mod service;
pub mod store;
pub mod token;

pub use device::Device;
pub use error::{AuthError, StoreError};
pub use pairing::{PAIRING_MAX_ATTEMPTS, PAIRING_TTL, PairingCode, PairingGrant, PairingRecord};
pub use rate_limit::PairRateLimiter;
pub use scope::Scope;
pub use service::{AuthService, PairedDevice, Principal};
pub use store::AuthStore;
pub use token::{TOKEN_BYTES, TokenDigest, TokenRecord};

/// Fills `bytes` with cryptographically secure random data.
pub fn fill_random(bytes: &mut [u8]) -> Result<(), AuthError> {
    getrandom::fill(bytes).map_err(|error| AuthError::Internal {
        reason: format!("random source failed: {error}"),
    })
}
