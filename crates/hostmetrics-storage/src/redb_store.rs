//! redb-backed implementation of the authentication store.

use std::path::{Path, PathBuf};

use hostmetrics_auth::{
    AuthStore, Device, PairingRecord, StoreError, TokenDigest, TokenRecord, fill_random,
};
use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::StorageError;

const DEVICES: TableDefinition<&str, &[u8]> = TableDefinition::new("devices");
const TOKENS: TableDefinition<&[u8], &[u8]> = TableDefinition::new("tokens");
const PAIRING: TableDefinition<&str, &[u8]> = TableDefinition::new("pairing");
const META: TableDefinition<&str, &[u8]> = TableDefinition::new("meta");

const ACTIVE_PAIRING: &str = "active";
const PAIRING_KEY: &str = "pairing_key";
const HOST_ID: &str = "host_id";

const PAIRING_KEY_BYTES: usize = 32;

/// redb database holding devices, token digests, pairing state and metadata.
pub struct RedbStore {
    db: Database,
    path: PathBuf,
}

impl RedbStore {
    /// Opens or creates the database with owner-only permissions.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            ensure_private_dir(parent)?;
        }

        // Create the file with the final mode before redb takes ownership of it.
        let mut options = std::fs::OpenOptions::new();
        options.create(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        options.open(path)?;
        set_private_file_mode(path)?;

        let db = Database::create(path)?;
        let store = Self {
            db,
            path: path.to_path_buf(),
        };
        store.initialize()?;
        Ok(store)
    }

    /// Returns the path of the database file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the stable host identifier, creating it on first use.
    pub fn host_id(&self) -> Result<String, StorageError> {
        if let Some(value) = self.read_meta(HOST_ID)? {
            return String::from_utf8(value)
                .map_err(|error| StorageError::invalid_data(format!("invalid host id: {error}")));
        }

        let host_id = Uuid::new_v4().to_string();
        self.write_meta(HOST_ID, host_id.as_bytes())?;
        Ok(host_id)
    }

    fn initialize(&self) -> Result<(), StorageError> {
        let transaction = self.db.begin_write()?;
        {
            transaction.open_table(DEVICES)?;
            transaction.open_table(TOKENS)?;
            transaction.open_table(PAIRING)?;
            transaction.open_table(META)?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn load_or_create_pairing_key(&self) -> Result<[u8; PAIRING_KEY_BYTES], StorageError> {
        if let Some(value) = self.read_meta(PAIRING_KEY)? {
            return value.try_into().map_err(|value: Vec<u8>| {
                StorageError::invalid_data(format!(
                    "pairing key must be {PAIRING_KEY_BYTES} bytes, got {}",
                    value.len()
                ))
            });
        }

        let mut key = [0_u8; PAIRING_KEY_BYTES];
        fill_random(&mut key).map_err(|error| StorageError::invalid_data(error.to_string()))?;
        self.write_meta(PAIRING_KEY, &key)?;
        Ok(key)
    }

    fn read_meta(&self, key: &str) -> Result<Option<Vec<u8>>, StorageError> {
        let transaction = self.db.begin_read()?;
        let table = transaction.open_table(META)?;
        Ok(table.get(key)?.map(|value| value.value().to_vec()))
    }

    fn write_meta(&self, key: &str, value: &[u8]) -> Result<(), StorageError> {
        let transaction = self.db.begin_write()?;
        {
            let mut table = transaction.open_table(META)?;
            table.insert(key, value)?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn load_pairing(&self) -> Result<Option<PairingRecord>, StorageError> {
        let transaction = self.db.begin_read()?;
        let table = transaction.open_table(PAIRING)?;
        match table.get(ACTIVE_PAIRING)? {
            Some(value) => Ok(Some(serde_json::from_slice(value.value())?)),
            None => Ok(None),
        }
    }

    fn save_pairing(&self, record: &PairingRecord) -> Result<(), StorageError> {
        let encoded = serde_json::to_vec(record)?;
        let transaction = self.db.begin_write()?;
        {
            let mut table = transaction.open_table(PAIRING)?;
            table.insert(ACTIVE_PAIRING, encoded.as_slice())?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn clear_pairing(&self) -> Result<(), StorageError> {
        let transaction = self.db.begin_write()?;
        {
            let mut table = transaction.open_table(PAIRING)?;
            table.remove(ACTIVE_PAIRING)?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn put_device(&self, device: &Device) -> Result<(), StorageError> {
        let encoded = serde_json::to_vec(device)?;
        let key = device.id.to_string();
        let transaction = self.db.begin_write()?;
        {
            let mut table = transaction.open_table(DEVICES)?;
            table.insert(key.as_str(), encoded.as_slice())?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn get_device(&self, id: Uuid) -> Result<Option<Device>, StorageError> {
        let key = id.to_string();
        let transaction = self.db.begin_read()?;
        let table = transaction.open_table(DEVICES)?;
        match table.get(key.as_str())? {
            Some(value) => Ok(Some(serde_json::from_slice(value.value())?)),
            None => Ok(None),
        }
    }

    fn all_devices(&self) -> Result<Vec<Device>, StorageError> {
        let transaction = self.db.begin_read()?;
        let table = transaction.open_table(DEVICES)?;
        let mut devices = Vec::new();
        for entry in table.iter()? {
            let (_, value) = entry?;
            devices.push(serde_json::from_slice::<Device>(value.value())?);
        }
        devices.sort_by_key(|device| (device.created_at, device.id));
        Ok(devices)
    }

    fn put_token(&self, digest: &TokenDigest, token: &TokenRecord) -> Result<(), StorageError> {
        let encoded = serde_json::to_vec(token)?;
        let transaction = self.db.begin_write()?;
        {
            let mut table = transaction.open_table(TOKENS)?;
            table.insert(digest.as_bytes().as_slice(), encoded.as_slice())?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn find_token(&self, digest: &TokenDigest) -> Result<Option<TokenRecord>, StorageError> {
        let transaction = self.db.begin_read()?;
        let table = transaction.open_table(TOKENS)?;
        match table.get(digest.as_bytes().as_slice())? {
            Some(value) => Ok(Some(serde_json::from_slice(value.value())?)),
            None => Ok(None),
        }
    }

    fn revoke_tokens_for_device(
        &self,
        device_id: Uuid,
        at: OffsetDateTime,
    ) -> Result<usize, StorageError> {
        let digests: Vec<Vec<u8>> = {
            let transaction = self.db.begin_read()?;
            let table = transaction.open_table(TOKENS)?;
            let mut digests = Vec::new();
            for entry in table.iter()? {
                let (key, value) = entry?;
                let record: TokenRecord = serde_json::from_slice(value.value())?;
                if record.device_id == device_id && record.revoked_at.is_none() {
                    digests.push(key.value().to_vec());
                }
            }
            digests
        };

        if digests.is_empty() {
            return Ok(0);
        }

        let transaction = self.db.begin_write()?;
        {
            let mut table = transaction.open_table(TOKENS)?;
            for digest in &digests {
                let encoded = {
                    let Some(value) = table.get(digest.as_slice())? else {
                        continue;
                    };
                    let mut record: TokenRecord = serde_json::from_slice(value.value())?;
                    record.revoked_at = Some(at);
                    serde_json::to_vec(&record)?
                };
                table.insert(digest.as_slice(), encoded.as_slice())?;
            }
        }
        transaction.commit()?;
        Ok(digests.len())
    }
}

impl AuthStore for RedbStore {
    fn pairing_key(&self) -> Result<[u8; 32], StoreError> {
        self.load_or_create_pairing_key().map_err(StoreError::from)
    }

    fn active_pairing(&self) -> Result<Option<PairingRecord>, StoreError> {
        self.load_pairing().map_err(StoreError::from)
    }

    fn save_pairing(&self, record: &PairingRecord) -> Result<(), StoreError> {
        self.save_pairing(record).map_err(StoreError::from)
    }

    fn clear_pairing(&self) -> Result<(), StoreError> {
        self.clear_pairing().map_err(StoreError::from)
    }

    fn put_device(&self, device: &Device) -> Result<(), StoreError> {
        self.put_device(device).map_err(StoreError::from)
    }

    fn get_device(&self, id: Uuid) -> Result<Option<Device>, StoreError> {
        self.get_device(id).map_err(StoreError::from)
    }

    fn list_devices(&self) -> Result<Vec<Device>, StoreError> {
        self.all_devices().map_err(StoreError::from)
    }

    fn put_token(&self, digest: &TokenDigest, token: &TokenRecord) -> Result<(), StoreError> {
        self.put_token(digest, token).map_err(StoreError::from)
    }

    fn find_token(&self, digest: &TokenDigest) -> Result<Option<TokenRecord>, StoreError> {
        self.find_token(digest).map_err(StoreError::from)
    }

    fn revoke_tokens_for_device(
        &self,
        device_id: Uuid,
        at: OffsetDateTime,
    ) -> Result<usize, StoreError> {
        self.revoke_tokens_for_device(device_id, at)
            .map_err(StoreError::from)
    }
}

/// Creates a directory with owner-only permissions if it does not exist.
pub(crate) fn ensure_private_dir(path: &Path) -> Result<(), StorageError> {
    if path.as_os_str().is_empty() {
        return Ok(());
    }
    std::fs::create_dir_all(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(path)?.permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(path, permissions)?;
    }
    Ok(())
}

fn set_private_file_mode(path: &Path) -> Result<(), StorageError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(path)?.permissions();
        permissions.set_mode(0o600);
        std::fs::set_permissions(path, permissions)?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::collections::BTreeSet;

    use hostmetrics_auth::Scope;
    use time::OffsetDateTime;

    use super::*;

    fn open(directory: &tempfile::TempDir) -> RedbStore {
        RedbStore::open(directory.path().join("state/hostmetrics.redb")).unwrap()
    }

    fn device(name: &str) -> Device {
        let now = OffsetDateTime::now_utc();
        Device {
            id: Uuid::new_v4(),
            name: name.to_owned(),
            scopes: BTreeSet::from([Scope::Read]),
            created_at: now,
            last_seen_at: now,
            revoked_at: None,
        }
    }

    fn token(device_id: Uuid) -> TokenRecord {
        let now = OffsetDateTime::now_utc();
        TokenRecord {
            id: Uuid::new_v4(),
            device_id,
            scopes: BTreeSet::from([Scope::Read]),
            created_at: now,
            expires_at: None,
            revoked_at: None,
            last_used_at: None,
        }
    }

    #[test]
    fn creates_the_database_with_owner_only_permissions() {
        let directory = tempfile::tempdir().unwrap();
        let store = open(&directory);
        assert!(store.path().exists());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(store.path())
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }
    }

    #[test]
    fn pairing_key_is_stable_across_reopen() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state/hostmetrics.redb");
        let first = RedbStore::open(&path).unwrap();
        let key = first.pairing_key().unwrap();
        drop(first);

        let second = RedbStore::open(&path).unwrap();
        assert_eq!(second.pairing_key().unwrap(), key);
    }

    #[test]
    fn host_id_is_stable_across_reopen() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("state/hostmetrics.redb");
        let first = RedbStore::open(&path).unwrap();
        let host_id = first.host_id().unwrap();
        drop(first);

        let second = RedbStore::open(&path).unwrap();
        assert_eq!(second.host_id().unwrap(), host_id);
    }

    #[test]
    fn stores_and_clears_the_active_pairing() {
        let directory = tempfile::tempdir().unwrap();
        let store = open(&directory);
        assert!(store.active_pairing().unwrap().is_none());

        let now = OffsetDateTime::now_utc();
        let record = PairingRecord {
            code_hmac: vec![1, 2, 3],
            created_at: now,
            expires_at: now + time::Duration::seconds(300),
            attempts_left: 5,
        };
        store.save_pairing(&record).unwrap();
        assert_eq!(store.active_pairing().unwrap(), Some(record));

        store.clear_pairing().unwrap();
        assert!(store.active_pairing().unwrap().is_none());
    }

    #[test]
    fn round_trips_devices_and_tokens() {
        let directory = tempfile::tempdir().unwrap();
        let store = open(&directory);
        let device = device("Pixel");
        store.put_device(&device).unwrap();
        assert_eq!(store.get_device(device.id).unwrap(), Some(device.clone()));

        let token = token(device.id);
        let digest = TokenDigest::digest("secret-token");
        store.put_token(&digest, &token).unwrap();
        assert_eq!(store.find_token(&digest).unwrap(), Some(token));
        assert!(
            store
                .find_token(&TokenDigest::digest("other"))
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn lists_devices_in_creation_order() {
        let directory = tempfile::tempdir().unwrap();
        let store = open(&directory);
        let mut first = device("first");
        first.created_at = OffsetDateTime::now_utc() - time::Duration::seconds(60);
        let second = device("second");
        store.put_device(&second).unwrap();
        store.put_device(&first).unwrap();

        let names: Vec<String> = store
            .all_devices()
            .unwrap()
            .into_iter()
            .map(|device| device.name)
            .collect();
        assert_eq!(names, vec!["first", "second"]);
    }

    #[test]
    fn revokes_every_token_of_a_device() {
        let directory = tempfile::tempdir().unwrap();
        let store = open(&directory);
        let pixel = device("Pixel");
        let tablet = device("Tablet");
        let first = token(pixel.id);
        let second = token(pixel.id);
        let foreign = token(tablet.id);
        let first_digest = TokenDigest::digest("first");
        let second_digest = TokenDigest::digest("second");
        let foreign_digest = TokenDigest::digest("foreign");
        store.put_token(&first_digest, &first).unwrap();
        store.put_token(&second_digest, &second).unwrap();
        store.put_token(&foreign_digest, &foreign).unwrap();

        let revoked = store
            .revoke_tokens_for_device(pixel.id, OffsetDateTime::now_utc())
            .unwrap();
        assert_eq!(revoked, 2);
        assert!(
            store
                .find_token(&first_digest)
                .unwrap()
                .unwrap()
                .revoked_at
                .is_some()
        );
        assert!(
            store
                .find_token(&second_digest)
                .unwrap()
                .unwrap()
                .revoked_at
                .is_some()
        );
        assert!(
            store
                .find_token(&foreign_digest)
                .unwrap()
                .unwrap()
                .revoked_at
                .is_none()
        );
    }
}
