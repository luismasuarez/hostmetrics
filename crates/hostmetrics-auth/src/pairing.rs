//! Pairing codes and their HMAC representation.

use std::time::Duration;

use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use time::OffsetDateTime;

use crate::error::AuthError;

/// How long a pairing code stays valid.
pub const PAIRING_TTL: Duration = Duration::from_secs(5 * 60);

/// How many pairing attempts a code accepts.
pub const PAIRING_MAX_ATTEMPTS: u8 = 5;

const CODE_BYTES: usize = 6;

type HmacSha256 = Hmac<Sha256>;

/// A normalized pairing code.
///
/// Codes are 48 bits encoded as 12 uppercase hexadecimal characters and
/// displayed as `XXXX-XXXX-XXXX`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairingCode(String);

impl PairingCode {
    /// Generates a new random code.
    pub fn generate() -> Result<Self, AuthError> {
        let mut bytes = [0_u8; CODE_BYTES];
        crate::fill_random(&mut bytes)?;
        Ok(Self(hex::encode_upper(bytes)))
    }

    /// Parses user input, ignoring dashes and surrounding whitespace.
    pub fn parse(input: &str) -> Option<Self> {
        let normalized: String = input
            .chars()
            .filter(|character| *character != '-' && !character.is_whitespace())
            .map(|character| character.to_ascii_uppercase())
            .collect();

        if normalized.len() != CODE_BYTES * 2 {
            return None;
        }
        if !normalized
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'A'..=b'F').contains(&byte))
        {
            return None;
        }

        Some(Self(normalized))
    }

    /// Returns the normalized code without separators.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the user-facing `XXXX-XXXX-XXXX` form.
    pub fn formatted(&self) -> String {
        format!("{}-{}-{}", &self.0[0..4], &self.0[4..8], &self.0[8..12])
    }
}

/// A persisted pairing code.
///
/// At most one pairing record exists at a time; creating a new code replaces
/// the previous one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingRecord {
    /// HMAC-SHA256 of the normalized code.
    pub code_hmac: Vec<u8>,
    /// Creation time in UTC.
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// Expiry time in UTC.
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
    /// Remaining attempts.
    pub attempts_left: u8,
}

/// The code and expiry returned to the operator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingGrant {
    /// Formatted pairing code.
    pub code: String,
    /// Expiry time in UTC.
    #[serde(with = "time::serde::rfc3339")]
    pub expires_at: OffsetDateTime,
}

/// Computes the keyed HMAC-SHA256 of a normalized pairing code.
///
/// The agent stores only this digest, never the code itself. The function is
/// public so fuzz targets and external verifiers can exercise the exact
/// primitive used at runtime.
pub fn compute_hmac(key: &[u8], code: &PairingCode) -> Result<Vec<u8>, AuthError> {
    let mut mac = HmacSha256::new_from_slice(key).map_err(|error| AuthError::Internal {
        reason: format!("invalid pairing key: {error}"),
    })?;
    mac.update(code.as_str().as_bytes());
    Ok(mac.finalize().into_bytes().to_vec())
}

/// Verifies a pairing code against an HMAC in constant time.
pub fn verify_hmac(key: &[u8], code: &PairingCode, expected: &[u8]) -> Result<bool, AuthError> {
    let mut mac = HmacSha256::new_from_slice(key).map_err(|error| AuthError::Internal {
        reason: format!("invalid pairing key: {error}"),
    })?;
    mac.update(code.as_str().as_bytes());
    Ok(mac.verify_slice(expected).is_ok())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn generates_twelve_uppercase_hex_characters() {
        let code = PairingCode::generate().unwrap();
        assert_eq!(code.as_str().len(), 12);
        assert!(
            code.as_str()
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
        );
        assert_eq!(code.formatted().len(), 14);
    }

    #[test]
    fn parses_dashes_and_lowercase() {
        let code = PairingCode::parse(" a1b2-c3d4-e5f6 ").unwrap();
        assert_eq!(code.as_str(), "A1B2C3D4E5F6");
        assert_eq!(code.formatted(), "A1B2-C3D4-E5F6");
    }

    #[test]
    fn rejects_malformed_codes() {
        assert!(PairingCode::parse("").is_none());
        assert!(PairingCode::parse("A1B2-C3D4").is_none());
        assert!(PairingCode::parse("A1B2-C3D4-E5FG").is_none());
    }

    #[test]
    fn hmac_verification_accepts_only_the_same_code() {
        let key = [7_u8; 32];
        let code = PairingCode::parse("A1B2C3D4E5F6").unwrap();
        let other = PairingCode::parse("000000000000").unwrap();
        let mac = compute_hmac(&key, &code).unwrap();
        assert!(verify_hmac(&key, &code, &mac).unwrap());
        assert!(!verify_hmac(&key, &other, &mac).unwrap());
        assert!(!verify_hmac(&[8_u8; 32], &code, &mac).unwrap());
    }
}
