//! Local administration over a Unix domain socket.
//!
//! The daemon owns the redb file, so `hostmetrics pair` and
//! `hostmetrics devices` cannot open the database directly while the daemon is
//! running. They talk to this owner-only socket instead.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use hostmetrics_auth::{AuthService, Device, PairingGrant};
use hostmetrics_storage::{AuditEvent, AuditLog};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::watch;
use uuid::Uuid;

const MAX_ADMIN_REQUEST_BYTES: u64 = 8 * 1024;

/// Administrative request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum AdminRequest {
    /// Create a pairing code.
    Pair {
        /// Device name hint recorded in the audit log.
        #[serde(default = "default_device_name")]
        device_name: String,
    },
    /// List paired devices.
    Devices,
    /// Revoke a device.
    Revoke {
        /// Device identifier.
        device_id: Uuid,
    },
}

/// Administrative response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminResponse {
    /// Whether the request succeeded.
    pub ok: bool,
    /// Pairing code, for `pair`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pairing: Option<PairingGrant>,
    /// Devices, for `devices`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub devices: Option<Vec<Device>>,
    /// Error message, when `ok` is false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl AdminResponse {
    fn pairing(grant: PairingGrant) -> Self {
        Self {
            ok: true,
            pairing: Some(grant),
            devices: None,
            error: None,
        }
    }

    fn devices(devices: Vec<Device>) -> Self {
        Self {
            ok: true,
            pairing: None,
            devices: Some(devices),
            error: None,
        }
    }

    fn success() -> Self {
        Self {
            ok: true,
            pairing: None,
            devices: None,
            error: None,
        }
    }

    fn failure(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            pairing: None,
            devices: None,
            error: Some(message.into()),
        }
    }
}

/// Binds the admin socket, replacing a stale socket file.
///
/// Fails when another daemon is already listening.
pub async fn bind(path: &Path) -> io::Result<UnixListener> {
    prepare_socket(path).await?;
    let listener = UnixListener::bind(path)?;
    set_socket_permissions(path)?;
    Ok(listener)
}

/// Serves the admin socket until `shutdown` becomes true.
pub async fn serve(
    listener: UnixListener,
    path: PathBuf,
    auth: Arc<AuthService>,
    audit: Arc<AuditLog>,
    mut shutdown: watch::Receiver<bool>,
) -> io::Result<()> {
    tracing::info!(path = %path.display(), "admin socket listening");

    loop {
        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
            }
            accepted = listener.accept() => {
                match accepted {
                    Ok((stream, _)) => {
                        let auth = Arc::clone(&auth);
                        let audit = Arc::clone(&audit);
                        tokio::spawn(async move {
                            if let Err(error) = handle_connection(stream, auth, audit).await {
                                tracing::warn!(error = %error, "admin connection failed");
                            }
                        });
                    }
                    Err(error) => tracing::warn!(error = %error, "admin accept failed"),
                }
            }
        }
    }

    drop(listener);
    let _ = std::fs::remove_file(&path);
    Ok(())
}

async fn prepare_socket(path: &Path) -> io::Result<()> {
    if !path.exists() {
        return Ok(());
    }

    match UnixStream::connect(path).await {
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::AddrInUse,
            format!(
                "another hostmetrics daemon is already listening on {}",
                path.display()
            ),
        )),
        Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => {
            std::fs::remove_file(path)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io::Error::new(
            io::ErrorKind::AddrInUse,
            format!(
                "a socket exists at {} but cannot be reached: {error}",
                path.display()
            ),
        )),
    }
}

fn set_socket_permissions(path: &Path) -> io::Result<()> {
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

async fn handle_connection(
    stream: UnixStream,
    auth: Arc<AuthService>,
    audit: Arc<AuditLog>,
) -> io::Result<()> {
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half.take(MAX_ADMIN_REQUEST_BYTES));
    let mut line = String::new();
    reader.read_line(&mut line).await?;

    if line.trim().is_empty() {
        return write_response(&mut write_half, &AdminResponse::failure("empty request")).await;
    }

    let response = match serde_json::from_str::<AdminRequest>(line.trim()) {
        Ok(request) => dispatch(request, &auth, &audit),
        Err(error) => AdminResponse::failure(format!("invalid request: {error}")),
    };
    write_response(&mut write_half, &response).await
}

fn dispatch(request: AdminRequest, auth: &AuthService, audit: &AuditLog) -> AdminResponse {
    match request {
        AdminRequest::Pair { device_name } => match auth.create_pairing() {
            Ok(grant) => {
                record_audit(
                    audit,
                    AuditEvent::new("pairing_created", "success")
                        .with_detail(format!("device hint: {device_name}")),
                );
                AdminResponse::pairing(grant)
            }
            Err(error) => {
                record_audit(
                    audit,
                    AuditEvent::new("pairing_created", "failure").with_detail(error.to_string()),
                );
                AdminResponse::failure(error.to_string())
            }
        },
        AdminRequest::Devices => match auth.list_devices() {
            Ok(devices) => AdminResponse::devices(devices),
            Err(error) => AdminResponse::failure(error.to_string()),
        },
        AdminRequest::Revoke { device_id } => match auth.revoke_device(device_id) {
            Ok(()) => {
                record_audit(
                    audit,
                    AuditEvent::new("device_revoked", "success").with_device(device_id),
                );
                AdminResponse::success()
            }
            Err(error) => AdminResponse::failure(error.to_string()),
        },
    }
}

fn record_audit(audit: &AuditLog, event: AuditEvent) {
    if let Err(error) = audit.record(&event) {
        tracing::warn!(error = %error, "failed to write admin audit event");
    }
}

async fn write_response(
    write_half: &mut tokio::net::unix::OwnedWriteHalf,
    response: &AdminResponse,
) -> io::Result<()> {
    let mut bytes = serde_json::to_vec(response)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    bytes.push(b'\n');
    write_half.write_all(&bytes).await?;
    write_half.shutdown().await
}

/// Error returned by the admin client.
#[derive(Debug, thiserror::Error)]
pub enum AdminError {
    /// The daemon is not listening.
    #[error("hostmetrics daemon is not running at {path}: {source}")]
    Connect {
        /// Socket path.
        path: PathBuf,
        /// Underlying error.
        source: io::Error,
    },
    /// The response could not be decoded.
    #[error("admin protocol error: {0}")]
    Protocol(String),
    /// A read or write failed.
    #[error("io error: {0}")]
    Io(#[from] io::Error),
    /// The daemon did not answer in time.
    #[error("admin request timed out after {0} seconds")]
    Timeout(u64),
}

/// Sends one request to the daemon and returns its response.
pub async fn request(path: &Path, request: &AdminRequest) -> Result<AdminResponse, AdminError> {
    const TIMEOUT_SECS: u64 = 5;
    match tokio::time::timeout(
        std::time::Duration::from_secs(TIMEOUT_SECS),
        request_inner(path, request),
    )
    .await
    {
        Ok(result) => result,
        Err(_) => Err(AdminError::Timeout(TIMEOUT_SECS)),
    }
}

async fn request_inner(path: &Path, request: &AdminRequest) -> Result<AdminResponse, AdminError> {
    let stream = UnixStream::connect(path)
        .await
        .map_err(|source| AdminError::Connect {
            path: path.to_path_buf(),
            source,
        })?;
    let (read_half, mut write_half) = stream.into_split();

    let mut bytes =
        serde_json::to_vec(request).map_err(|error| AdminError::Protocol(error.to_string()))?;
    bytes.push(b'\n');
    write_half.write_all(&bytes).await?;
    write_half.shutdown().await?;

    let mut reader = BufReader::new(read_half);
    let mut line = String::new();
    let read = reader.read_line(&mut line).await?;
    if read == 0 {
        return Err(AdminError::Protocol(
            "daemon closed the connection without a response".to_owned(),
        ));
    }
    serde_json::from_str(line.trim()).map_err(|error| AdminError::Protocol(error.to_string()))
}

fn default_device_name() -> String {
    "android".to_owned()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::time::Duration;

    use hostmetrics_storage::RedbStore;

    use super::*;

    async fn wait_for_socket(path: &Path) {
        for _ in 0..100 {
            if path.exists() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("admin socket was not created");
    }

    #[tokio::test]
    async fn pairs_lists_and_revokes_over_the_socket() {
        let directory = tempfile::tempdir().unwrap();
        let store = Arc::new(RedbStore::open(directory.path().join("state.redb")).unwrap());
        let auth = Arc::new(AuthService::new(store).unwrap());
        let audit = Arc::new(AuditLog::open(directory.path().join("audit.jsonl")).unwrap());
        let path = directory.path().join("control.sock");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let listener = bind(&path).await.unwrap();
        let server = tokio::spawn(serve(
            listener,
            path.clone(),
            Arc::clone(&auth),
            Arc::clone(&audit),
            shutdown_rx,
        ));
        wait_for_socket(&path).await;

        let response = request(
            &path,
            &AdminRequest::Pair {
                device_name: "Pixel".to_owned(),
            },
        )
        .await
        .unwrap();
        assert!(response.ok);
        let grant = response.pairing.unwrap();
        assert_eq!(grant.code.len(), 14);

        let device = auth.pair(&grant.code, "Pixel").unwrap().device;

        let response = request(&path, &AdminRequest::Devices).await.unwrap();
        let devices = response.devices.unwrap();
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].id, device.id);

        let response = request(
            &path,
            &AdminRequest::Revoke {
                device_id: device.id,
            },
        )
        .await
        .unwrap();
        assert!(response.ok);

        let response = request(&path, &AdminRequest::Devices).await.unwrap();
        assert!(response.devices.unwrap()[0].is_revoked());

        shutdown_tx.send(true).unwrap();
        server.await.unwrap().unwrap();
        assert!(!path.exists());
    }

    #[tokio::test]
    async fn rejects_unknown_commands() {
        let directory = tempfile::tempdir().unwrap();
        let store = Arc::new(RedbStore::open(directory.path().join("state.redb")).unwrap());
        let auth = Arc::new(AuthService::new(store).unwrap());
        let audit = Arc::new(AuditLog::open(directory.path().join("audit.jsonl")).unwrap());
        let path = directory.path().join("control.sock");

        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let listener = bind(&path).await.unwrap();
        let server = tokio::spawn(serve(
            listener,
            path.clone(),
            Arc::clone(&auth),
            Arc::clone(&audit),
            shutdown_rx,
        ));
        wait_for_socket(&path).await;

        let mut stream = UnixStream::connect(&path).await.unwrap();
        stream
            .write_all(b"{\"command\":\"explode\"}\n")
            .await
            .unwrap();
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        reader.read_line(&mut line).await.unwrap();
        let response: AdminResponse = serde_json::from_str(line.trim()).unwrap();
        assert!(!response.ok);
        assert!(response.error.unwrap().contains("invalid request"));

        shutdown_tx.send(true).unwrap();
        server.await.unwrap().unwrap();
    }
}
