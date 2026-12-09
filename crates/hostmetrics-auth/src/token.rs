//! Opaque bearer tokens.

use std::collections::BTreeSet;
use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::AuthError;
use crate::scope::Scope;

/// Number of random bytes in a bearer token.
pub const TOKEN_BYTES: usize = 32;

/// SHA-256 digest of a bearer token.
///
/// Only the digest is persisted, so a database leak does not expose usable
/// credentials. The digest is not secret and is safe to log.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TokenDigest([u8; 32]);

impl TokenDigest {
    /// Hashes a raw bearer token.
    pub fn digest(token: &str) -> Self {
        let hash = Sha256::digest(token.as_bytes());
        Self(hash.into())
    }

    /// Returns the digest bytes.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Debug for TokenDigest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "TokenDigest({})", hex::encode(self.0))
    }
}

/// Persisted metadata for an issued token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenRecord {
    /// Token identifier, stable across rotations only for the new token.
    pub id: Uuid,
    /// Device that owns the token.
    pub device_id: Uuid,
    /// Scopes carried by the token.
    pub scopes: BTreeSet<Scope>,
    /// Issue time in UTC.
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// Expiry time in UTC, when the token expires.
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub expires_at: Option<OffsetDateTime>,
    /// Revocation time, when the token was revoked.
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub revoked_at: Option<OffsetDateTime>,
    /// Last time the token authenticated a request.
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub last_used_at: Option<OffsetDateTime>,
}

impl TokenRecord {
    /// Returns whether the token is currently usable at `now`.
    pub fn is_active_at(&self, now: OffsetDateTime) -> bool {
        if self.revoked_at.is_some() {
            return false;
        }
        match self.expires_at {
            Some(expires_at) => now < expires_at,
            None => true,
        }
    }
}

/// Generates a new opaque token.
///
/// The token is 32 random bytes encoded as lowercase hexadecimal. It is
/// returned to the client exactly once.
pub fn generate() -> Result<String, AuthError> {
    let mut bytes = [0_u8; TOKEN_BYTES];
    crate::fill_random(&mut bytes)?;
    Ok(hex::encode(bytes))
}
