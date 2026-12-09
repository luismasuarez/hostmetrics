//! Authentication service: pairing, token issuance and verification.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::device::Device;
use crate::error::AuthError;
use crate::pairing::{
    PAIRING_MAX_ATTEMPTS, PAIRING_TTL, PairingCode, PairingGrant, PairingRecord, compute_hmac,
    verify_hmac,
};
use crate::scope::Scope;
use crate::store::AuthStore;
use crate::token::{self, TokenDigest, TokenRecord};

/// Minimum interval between persisted last-seen updates.
const TOUCH_INTERVAL: Duration = Duration::from_secs(60);

/// Authenticated caller derived from a bearer token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Principal {
    /// Device that owns the token.
    pub device_id: Uuid,
    /// Device display name.
    pub device_name: String,
    /// Scopes carried by the token.
    pub scopes: BTreeSet<Scope>,
}

impl Principal {
    /// Returns whether the principal carries `scope`.
    pub fn has_scope(&self, scope: Scope) -> bool {
        self.scopes.contains(&scope)
    }
}

/// Result of a successful pairing.
#[derive(Debug, Clone)]
pub struct PairedDevice {
    /// The newly created device.
    pub device: Device,
    /// The bearer token. Returned to the client exactly once.
    pub token: String,
    /// Token expiry, when one was set.
    pub expires_at: Option<OffsetDateTime>,
}

/// Stateful authentication service backed by an [`AuthStore`].
pub struct AuthService {
    store: Arc<dyn AuthStore>,
    pairing_key: [u8; 32],
}

impl AuthService {
    /// Creates the service, loading or generating the pairing HMAC key.
    pub fn new(store: Arc<dyn AuthStore>) -> Result<Self, AuthError> {
        let pairing_key = store.pairing_key()?;
        Ok(Self { store, pairing_key })
    }

    /// Creates a new pairing code, replacing any active one.
    pub fn create_pairing(&self) -> Result<PairingGrant, AuthError> {
        let code = PairingCode::generate()?;
        let now = OffsetDateTime::now_utc();
        let expires_at = now + PAIRING_TTL;
        let record = PairingRecord {
            code_hmac: compute_hmac(&self.pairing_key, &code)?,
            created_at: now,
            expires_at,
            attempts_left: PAIRING_MAX_ATTEMPTS,
        };
        self.store.save_pairing(&record)?;
        Ok(PairingGrant {
            code: code.formatted(),
            expires_at,
        })
    }

    /// Exchanges a pairing code for a device and a bearer token.
    pub fn pair(&self, code: &str, device_name: &str) -> Result<PairedDevice, AuthError> {
        let name = validate_device_name(device_name)?;
        let now = OffsetDateTime::now_utc();

        let Some(mut record) = self.store.active_pairing()? else {
            return Err(AuthError::NoActivePairing);
        };

        if now >= record.expires_at {
            self.store.clear_pairing()?;
            return Err(AuthError::PairingExpired);
        }
        if record.attempts_left == 0 {
            return Err(AuthError::TooManyAttempts);
        }

        let matches = match PairingCode::parse(code) {
            Some(parsed) => verify_hmac(&self.pairing_key, &parsed, &record.code_hmac)?,
            None => false,
        };

        if !matches {
            record.attempts_left = record.attempts_left.saturating_sub(1);
            self.store.save_pairing(&record)?;
            return Err(if record.attempts_left == 0 {
                AuthError::TooManyAttempts
            } else {
                AuthError::InvalidPairingCode
            });
        }

        let scopes = BTreeSet::from([Scope::Read]);
        let device = Device {
            id: Uuid::new_v4(),
            name,
            scopes: scopes.clone(),
            created_at: now,
            last_seen_at: now,
            revoked_at: None,
        };
        let raw_token = token::generate()?;
        let digest = TokenDigest::digest(&raw_token);
        let token_record = TokenRecord {
            id: Uuid::new_v4(),
            device_id: device.id,
            scopes,
            created_at: now,
            expires_at: None,
            revoked_at: None,
            last_used_at: Some(now),
        };

        self.store.put_device(&device)?;
        self.store.put_token(&digest, &token_record)?;
        self.store.clear_pairing()?;

        Ok(PairedDevice {
            device,
            token: raw_token,
            expires_at: None,
        })
    }

    /// Verifies a bearer token and returns its principal.
    pub fn authenticate(&self, raw_token: &str) -> Result<Principal, AuthError> {
        let digest = TokenDigest::digest(raw_token);
        let Some(mut token_record) = self.store.find_token(&digest)? else {
            return Err(AuthError::InvalidToken);
        };

        let now = OffsetDateTime::now_utc();
        if token_record.revoked_at.is_some() {
            return Err(AuthError::TokenRevoked);
        }
        if !token_record.is_active_at(now) {
            return Err(AuthError::TokenExpired);
        }

        let Some(mut device) = self.store.get_device(token_record.device_id)? else {
            return Err(AuthError::InvalidToken);
        };
        if device.is_revoked() {
            return Err(AuthError::DeviceRevoked);
        }

        if should_touch(token_record.last_used_at, now) {
            token_record.last_used_at = Some(now);
            device.last_seen_at = now;
            // Best effort: a failed touch must not reject an otherwise valid request.
            let _ = self.store.put_token(&digest, &token_record);
            let _ = self.store.put_device(&device);
        }

        Ok(Principal {
            device_id: device.id,
            device_name: device.name,
            scopes: token_record.scopes,
        })
    }

    /// Lists paired devices ordered by creation time.
    pub fn list_devices(&self) -> Result<Vec<Device>, AuthError> {
        Ok(self.store.list_devices()?)
    }

    /// Issues a fresh token for a device and revokes every previous token.
    ///
    /// The new token is returned exactly once, like the pairing token.
    pub fn rotate_token(&self, device_id: Uuid) -> Result<PairedDevice, AuthError> {
        let now = OffsetDateTime::now_utc();
        let Some(mut device) = self.store.get_device(device_id)? else {
            return Err(AuthError::DeviceNotFound);
        };
        if device.is_revoked() {
            return Err(AuthError::DeviceRevoked);
        }

        self.store.revoke_tokens_for_device(device_id, now)?;

        let raw_token = token::generate()?;
        let digest = TokenDigest::digest(&raw_token);
        let scopes = device.scopes.clone();
        let token_record = TokenRecord {
            id: Uuid::new_v4(),
            device_id,
            scopes,
            created_at: now,
            expires_at: None,
            revoked_at: None,
            last_used_at: Some(now),
        };
        self.store.put_token(&digest, &token_record)?;

        device.last_seen_at = now;
        self.store.put_device(&device)?;

        Ok(PairedDevice {
            device,
            token: raw_token,
            expires_at: None,
        })
    }

    /// Revokes a device. Its tokens stop authenticating immediately.
    pub fn revoke_device(&self, device_id: Uuid) -> Result<(), AuthError> {
        let Some(mut device) = self.store.get_device(device_id)? else {
            return Err(AuthError::DeviceNotFound);
        };
        if !device.is_revoked() {
            device.revoked_at = Some(OffsetDateTime::now_utc());
            self.store.put_device(&device)?;
        }
        Ok(())
    }
}

fn should_touch(last_used_at: Option<OffsetDateTime>, now: OffsetDateTime) -> bool {
    match last_used_at {
        Some(last_used_at) => now - last_used_at >= TOUCH_INTERVAL,
        None => true,
    }
}

fn validate_device_name(input: &str) -> Result<String, AuthError> {
    let name = input.trim();
    if name.is_empty() {
        return Err(AuthError::InvalidDeviceName {
            reason: "must not be empty".to_owned(),
        });
    }
    if name.chars().count() > 64 {
        return Err(AuthError::InvalidDeviceName {
            reason: "must be at most 64 characters".to_owned(),
        });
    }
    if name.chars().any(char::is_control) {
        return Err(AuthError::InvalidDeviceName {
            reason: "must not contain control characters".to_owned(),
        });
    }
    Ok(name.to_owned())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::collections::HashMap;
    use std::sync::Mutex;

    use crate::StoreError;

    use super::*;

    #[derive(Default)]
    struct MemoryStore {
        state: Mutex<MemoryState>,
    }

    #[derive(Default)]
    struct MemoryState {
        pairing: Option<PairingRecord>,
        devices: HashMap<Uuid, Device>,
        tokens: HashMap<[u8; 32], TokenRecord>,
    }

    impl AuthStore for MemoryStore {
        fn pairing_key(&self) -> Result<[u8; 32], StoreError> {
            Ok([42_u8; 32])
        }

        fn active_pairing(&self) -> Result<Option<PairingRecord>, StoreError> {
            let state = self.state.lock().unwrap();
            Ok(state.pairing.clone())
        }

        fn save_pairing(&self, record: &PairingRecord) -> Result<(), StoreError> {
            let mut state = self.state.lock().unwrap();
            state.pairing = Some(record.clone());
            Ok(())
        }

        fn clear_pairing(&self) -> Result<(), StoreError> {
            let mut state = self.state.lock().unwrap();
            state.pairing = None;
            Ok(())
        }

        fn put_device(&self, device: &Device) -> Result<(), StoreError> {
            let mut state = self.state.lock().unwrap();
            state.devices.insert(device.id, device.clone());
            Ok(())
        }

        fn get_device(&self, id: Uuid) -> Result<Option<Device>, StoreError> {
            let state = self.state.lock().unwrap();
            Ok(state.devices.get(&id).cloned())
        }

        fn list_devices(&self) -> Result<Vec<Device>, StoreError> {
            let state = self.state.lock().unwrap();
            let mut devices: Vec<Device> = state.devices.values().cloned().collect();
            devices.sort_by_key(|device| device.created_at);
            Ok(devices)
        }

        fn put_token(&self, digest: &TokenDigest, token: &TokenRecord) -> Result<(), StoreError> {
            let mut state = self.state.lock().unwrap();
            state.tokens.insert(*digest.as_bytes(), token.clone());
            Ok(())
        }

        fn find_token(&self, digest: &TokenDigest) -> Result<Option<TokenRecord>, StoreError> {
            let state = self.state.lock().unwrap();
            Ok(state.tokens.get(digest.as_bytes()).cloned())
        }

        fn revoke_tokens_for_device(
            &self,
            device_id: Uuid,
            at: OffsetDateTime,
        ) -> Result<usize, StoreError> {
            let mut state = self.state.lock().unwrap();
            let mut revoked = 0;
            for record in state.tokens.values_mut() {
                if record.device_id == device_id && record.revoked_at.is_none() {
                    record.revoked_at = Some(at);
                    revoked += 1;
                }
            }
            Ok(revoked)
        }
    }

    fn service() -> (Arc<MemoryStore>, AuthService) {
        let store = Arc::new(MemoryStore::default());
        let service = AuthService::new(store.clone()).unwrap();
        (store, service)
    }

    fn pair(service: &AuthService, code: &str, name: &str) -> Result<PairedDevice, AuthError> {
        service.pair(code, name)
    }

    #[test]
    fn full_pairing_and_authentication_flow() {
        let (_store, service) = service();
        let grant = service.create_pairing().unwrap();
        let code = grant.code.replace('-', "");

        let paired = pair(&service, &code, "Pixel").unwrap();
        assert_eq!(paired.device.name, "Pixel");
        assert!(paired.device.scopes.contains(&Scope::Read));

        let principal = service.authenticate(&paired.token).unwrap();
        assert_eq!(principal.device_id, paired.device.id);
        assert!(principal.has_scope(Scope::Read));
        assert!(!principal.has_scope(Scope::Control));

        let devices = service.list_devices().unwrap();
        assert_eq!(devices.len(), 1);

        service.revoke_device(paired.device.id).unwrap();
        assert!(matches!(
            service.authenticate(&paired.token),
            Err(AuthError::DeviceRevoked)
        ));
    }

    #[test]
    fn pairing_code_is_single_use() {
        let (_store, service) = service();
        let grant = service.create_pairing().unwrap();
        let code = grant.code.replace('-', "");
        pair(&service, &code, "Pixel").unwrap();
        assert!(matches!(
            pair(&service, &code, "Pixel"),
            Err(AuthError::NoActivePairing)
        ));
    }

    #[test]
    fn wrong_code_consumes_attempts() {
        let (_store, service) = service();
        service.create_pairing().unwrap();
        for attempt in 0..PAIRING_MAX_ATTEMPTS {
            let result = pair(&service, "000000000000", "Pixel");
            if attempt + 1 == PAIRING_MAX_ATTEMPTS {
                assert!(matches!(result, Err(AuthError::TooManyAttempts)));
            } else {
                assert!(matches!(result, Err(AuthError::InvalidPairingCode)));
            }
        }
        assert!(matches!(
            pair(&service, "000000000000", "Pixel"),
            Err(AuthError::TooManyAttempts)
        ));
    }

    #[test]
    fn expired_pairing_code_is_rejected() {
        let (store, service) = service();
        let _grant = service.create_pairing().unwrap();
        {
            let mut state = store.state.lock().unwrap();
            let record = state.pairing.as_mut().unwrap();
            record.expires_at = OffsetDateTime::now_utc() - Duration::from_secs(1);
        }
        assert!(matches!(
            pair(&service, "A1B2C3D4E5F6", "Pixel"),
            Err(AuthError::PairingExpired)
        ));
    }

    #[test]
    fn rejects_blank_device_names() {
        let (_store, service) = service();
        let grant = service.create_pairing().unwrap();
        let code = grant.code.replace('-', "");
        assert!(matches!(
            pair(&service, &code, "   "),
            Err(AuthError::InvalidDeviceName { .. })
        ));
    }

    #[test]
    fn rejects_unknown_tokens() {
        let (_store, service) = service();
        assert!(matches!(
            service.authenticate(&"0".repeat(64)),
            Err(AuthError::InvalidToken)
        ));
    }

    #[test]
    fn rejects_expired_tokens() {
        let (store, service) = service();
        let grant = service.create_pairing().unwrap();
        let paired = pair(&service, &grant.code.replace('-', ""), "Pixel").unwrap();
        let digest = TokenDigest::digest(&paired.token);
        {
            let mut state = store.state.lock().unwrap();
            let record = state.tokens.get_mut(digest.as_bytes()).unwrap();
            record.expires_at = Some(OffsetDateTime::now_utc() - Duration::from_secs(1));
        }
        assert!(matches!(
            service.authenticate(&paired.token),
            Err(AuthError::TokenExpired)
        ));
    }

    #[test]
    fn rejects_revoked_tokens() {
        let (store, service) = service();
        let grant = service.create_pairing().unwrap();
        let paired = pair(&service, &grant.code.replace('-', ""), "Pixel").unwrap();
        let digest = TokenDigest::digest(&paired.token);
        {
            let mut state = store.state.lock().unwrap();
            let record = state.tokens.get_mut(digest.as_bytes()).unwrap();
            record.revoked_at = Some(OffsetDateTime::now_utc());
        }
        assert!(matches!(
            service.authenticate(&paired.token),
            Err(AuthError::TokenRevoked)
        ));
    }

    #[test]
    fn revoking_an_unknown_device_fails() {
        let (_store, service) = service();
        assert!(matches!(
            service.revoke_device(Uuid::new_v4()),
            Err(AuthError::DeviceNotFound)
        ));
    }

    #[test]
    fn rotation_issues_a_new_token_and_revokes_the_previous_one() {
        let (_store, service) = service();
        let grant = service.create_pairing().unwrap();
        let paired = pair(&service, &grant.code.replace('-', ""), "Pixel").unwrap();

        let rotated = service.rotate_token(paired.device.id).unwrap();
        assert_ne!(rotated.token, paired.token);
        assert_eq!(rotated.device.id, paired.device.id);
        assert!(matches!(
            service.authenticate(&paired.token),
            Err(AuthError::TokenRevoked)
        ));
        assert!(service.authenticate(&rotated.token).is_ok());
    }

    #[test]
    fn rotating_a_revoked_device_fails() {
        let (_store, service) = service();
        let grant = service.create_pairing().unwrap();
        let paired = pair(&service, &grant.code.replace('-', ""), "Pixel").unwrap();
        service.revoke_device(paired.device.id).unwrap();

        assert!(matches!(
            service.rotate_token(paired.device.id),
            Err(AuthError::DeviceRevoked)
        ));
    }

    #[test]
    fn rotating_an_unknown_device_fails() {
        let (_store, service) = service();
        assert!(matches!(
            service.rotate_token(Uuid::new_v4()),
            Err(AuthError::DeviceNotFound)
        ));
    }
}
