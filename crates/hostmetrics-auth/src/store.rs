//! Persistence port for pairing records, devices and tokens.

use time::OffsetDateTime;
use uuid::Uuid;

use crate::device::Device;
use crate::error::StoreError;
use crate::pairing::PairingRecord;
use crate::token::{TokenDigest, TokenRecord};
/// Persistence operations required by [`AuthService`](crate::AuthService).
///
/// Implementations must be safe to share across threads. The redb adapter in
/// `hostmetrics-storage` is the production implementation.
pub trait AuthStore: Send + Sync {
    /// Returns the HMAC key used for pairing codes, creating it on first use.
    fn pairing_key(&self) -> Result<[u8; 32], StoreError>;

    /// Returns the currently active pairing record, if any.
    fn active_pairing(&self) -> Result<Option<PairingRecord>, StoreError>;

    /// Creates or replaces the active pairing record.
    fn save_pairing(&self, record: &PairingRecord) -> Result<(), StoreError>;

    /// Deletes the active pairing record.
    fn clear_pairing(&self) -> Result<(), StoreError>;

    /// Creates or replaces a device.
    fn put_device(&self, device: &Device) -> Result<(), StoreError>;

    /// Loads a device by identifier.
    fn get_device(&self, id: Uuid) -> Result<Option<Device>, StoreError>;

    /// Lists all devices ordered by creation time.
    fn list_devices(&self) -> Result<Vec<Device>, StoreError>;

    /// Creates or replaces a token record keyed by its digest.
    fn put_token(&self, digest: &TokenDigest, token: &TokenRecord) -> Result<(), StoreError>;

    /// Looks up a token record by digest.
    fn find_token(&self, digest: &TokenDigest) -> Result<Option<TokenRecord>, StoreError>;

    /// Revokes every active token that belongs to `device_id`.
    ///
    /// Returns how many token records were revoked. The new token is written
    /// separately, so a failure here never leaves the device without a token
    /// by surprise: rotation only proceeds when this operation succeeds.
    fn revoke_tokens_for_device(
        &self,
        device_id: Uuid,
        at: OffsetDateTime,
    ) -> Result<usize, StoreError>;
}
