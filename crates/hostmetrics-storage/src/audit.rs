//! Append-only audit log in JSON Lines format.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::net::IpAddr;
use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::StorageError;

/// One audit record.
#[derive(Debug, Clone, Serialize)]
pub struct AuditEvent {
    /// Event time in UTC.
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
    /// Stable event name, for example `pairing_succeeded`.
    pub event: String,
    /// Outcome: `success`, `failure` or `info`.
    pub outcome: String,
    /// Device involved, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<Uuid>,
    /// Client IP address, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_ip: Option<IpAddr>,
    /// Additional context. Must never contain tokens or pairing codes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl AuditEvent {
    /// Creates an event at the current time.
    pub fn new(event: impl Into<String>, outcome: impl Into<String>) -> Self {
        Self {
            at: OffsetDateTime::now_utc(),
            event: event.into(),
            outcome: outcome.into(),
            device_id: None,
            remote_ip: None,
            detail: None,
        }
    }

    /// Adds the involved device.
    pub fn with_device(mut self, device_id: Uuid) -> Self {
        self.device_id = Some(device_id);
        self
    }

    /// Adds the client address.
    pub fn with_remote_ip(mut self, remote_ip: Option<IpAddr>) -> Self {
        self.remote_ip = remote_ip;
        self
    }

    /// Adds non-sensitive context.
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// Thread-safe append-only JSONL audit writer.
pub struct AuditLog {
    file: Mutex<File>,
}

impl AuditLog {
    /// Opens or creates the audit log with owner-only permissions.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            crate::redb_store::ensure_private_dir(parent)?;
        }

        let mut options = OpenOptions::new();
        options.create(true).append(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let file = options.open(path)?;
        set_private_file_mode(path)?;

        Ok(Self {
            file: Mutex::new(file),
        })
    }

    /// Appends one event and flushes it to disk.
    pub fn record(&self, event: &AuditEvent) -> Result<(), StorageError> {
        let mut file = self
            .file
            .lock()
            .map_err(|_| StorageError::invalid_data("audit log lock poisoned"))?;
        serde_json::to_writer(&mut *file, event)?;
        file.write_all(b"\n")?;
        file.flush()?;
        Ok(())
    }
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

    use super::*;

    #[test]
    fn appends_one_json_object_per_line() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("audit.jsonl");
        let log = AuditLog::open(&path).unwrap();

        log.record(&AuditEvent::new("pairing_created", "success").with_detail("expires in 300s"))
            .unwrap();
        log.record(&AuditEvent::new("auth_failed", "failure"))
            .unwrap();

        let contents = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = contents.lines().collect();
        assert_eq!(lines.len(), 2);
        let first: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(first["event"], "pairing_created");
        assert_eq!(first["outcome"], "success");
    }

    #[test]
    fn creates_the_file_with_owner_only_permissions() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("audit.jsonl");
        let _log = AuditLog::open(&path).unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
    }
}
