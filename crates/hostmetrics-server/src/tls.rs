//! Self-signed TLS material and the axum-server entry point.

use std::future::Future;
use std::io::Write;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration as StdDuration;

use axum::Router;
use axum_server::Handle;
use axum_server::tls_rustls::RustlsConfig;
use rcgen::{CertificateParams, DnType, KeyPair, PKCS_ECDSA_P256_SHA256};
use rustls_pki_types::CertificateDer;
use rustls_pki_types::pem::PemObject;
use sha2::{Digest, Sha256};
use time::OffsetDateTime;

/// Certificate file name inside the TLS directory.
pub const CERT_FILE: &str = "cert.pem";
/// Private key file name inside the TLS directory.
pub const KEY_FILE: &str = "key.pem";

const VALIDITY_DAYS: i64 = 3650;

/// Generated or loaded TLS identity.
#[derive(Debug, Clone)]
pub struct TlsIdentity {
    /// PEM-encoded certificate chain.
    pub cert_pem: Vec<u8>,
    /// PEM-encoded private key.
    pub key_pem: Vec<u8>,
    /// SHA-256 fingerprint of the leaf certificate, uppercase hex with colons.
    pub fingerprint_sha256: String,
    /// Subject alternative names included in the certificate.
    pub sans: Vec<String>,
}

/// TLS material error.
#[derive(Debug, thiserror::Error)]
pub enum TlsError {
    /// A filesystem operation failed.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// Certificate generation failed.
    #[error("certificate generation failed: {0}")]
    Rcgen(#[from] rcgen::Error),
    /// The stored certificate could not be parsed.
    #[error("invalid certificate PEM: {0}")]
    InvalidPem(String),
    /// Only one of the two TLS files exists.
    #[error("incomplete TLS material in {0}: cert.pem and key.pem must exist together")]
    Incomplete(PathBuf),
}

impl TlsIdentity {
    /// Loads the certificate and key from `directory`, generating them when
    /// both files are missing.
    ///
    /// Certificate regeneration requires re-pairing every client because the
    /// pinning identity changes. The caller decides when to delete the files.
    pub fn load_or_generate(
        directory: &Path,
        hostname: &str,
        extra_sans: &[String],
    ) -> Result<Self, TlsError> {
        std::fs::create_dir_all(directory)?;
        set_private_dir(directory)?;

        let cert_path = directory.join(CERT_FILE);
        let key_path = directory.join(KEY_FILE);

        match (cert_path.exists(), key_path.exists()) {
            (true, true) => Self::load(&cert_path, &key_path),
            (false, false) => {
                let identity = Self::generate(hostname, extra_sans)?;
                write_private(&cert_path, &identity.cert_pem)?;
                write_private(&key_path, &identity.key_pem)?;
                Ok(identity)
            }
            _ => Err(TlsError::Incomplete(directory.to_path_buf())),
        }
    }

    /// Loads existing material without generating anything.
    ///
    /// Returns `None` when both files are absent.
    pub fn load_from_dir(directory: &Path) -> Result<Option<Self>, TlsError> {
        let cert_path = directory.join(CERT_FILE);
        let key_path = directory.join(KEY_FILE);
        match (cert_path.exists(), key_path.exists()) {
            (true, true) => Self::load(&cert_path, &key_path).map(Some),
            (false, false) => Ok(None),
            _ => Err(TlsError::Incomplete(directory.to_path_buf())),
        }
    }

    fn load(cert_path: &Path, key_path: &Path) -> Result<Self, TlsError> {
        let cert_pem = std::fs::read(cert_path)?;
        let key_pem = std::fs::read(key_path)?;
        let fingerprint_sha256 = fingerprint_from_pem(&cert_pem)?;
        Ok(Self {
            cert_pem,
            key_pem,
            fingerprint_sha256,
            sans: Vec::new(),
        })
    }

    fn generate(hostname: &str, extra_sans: &[String]) -> Result<Self, TlsError> {
        let mut sans = std::collections::BTreeSet::new();
        sans.insert("localhost".to_owned());
        sans.insert("127.0.0.1".to_owned());
        sans.insert("::1".to_owned());
        if !hostname.trim().is_empty() {
            sans.insert(hostname.trim().to_owned());
        }
        for san in extra_sans {
            let san = san.trim();
            if !san.is_empty() {
                sans.insert(san.to_owned());
            }
        }
        let sans: Vec<String> = sans.into_iter().collect();

        let mut params = CertificateParams::new(sans.clone())?;
        params.is_ca = rcgen::IsCa::NoCa;
        let common_name = if hostname.trim().is_empty() {
            "hostmetrics"
        } else {
            hostname.trim()
        };
        params
            .distinguished_name
            .push(DnType::CommonName, common_name);
        params.not_before = OffsetDateTime::now_utc() - time::Duration::days(1);
        params.not_after = OffsetDateTime::now_utc() + time::Duration::days(VALIDITY_DAYS);

        let key_pair = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?;
        let certificate = params.self_signed(&key_pair)?;
        let fingerprint_sha256 = fingerprint(certificate.der().as_ref());

        Ok(Self {
            cert_pem: certificate.pem().into_bytes(),
            key_pem: key_pair.serialize_pem().into_bytes(),
            fingerprint_sha256,
            sans,
        })
    }

    /// Builds the rustls configuration used by axum-server.
    pub async fn rustls_config(&self) -> Result<RustlsConfig, TlsError> {
        RustlsConfig::from_pem(self.cert_pem.clone(), self.key_pem.clone())
            .await
            .map_err(TlsError::Io)
    }
}

/// Serves `router` over TLS until `shutdown` resolves, then drains in-flight
/// requests for up to ten seconds.
pub async fn serve<F>(
    address: SocketAddr,
    config: RustlsConfig,
    router: Router,
    shutdown: F,
) -> Result<(), TlsError>
where
    F: Future<Output = ()> + Send + 'static,
{
    let handle = Handle::new();
    let graceful = handle.clone();
    tokio::spawn(async move {
        shutdown.await;
        graceful.graceful_shutdown(Some(StdDuration::from_secs(10)));
    });

    axum_server::bind_rustls(address, config)
        .handle(handle)
        .serve(router.into_make_service_with_connect_info::<SocketAddr>())
        .await
        .map_err(TlsError::Io)
}

fn fingerprint_from_pem(cert_pem: &[u8]) -> Result<String, TlsError> {
    let certificate = CertificateDer::pem_slice_iter(cert_pem)
        .next()
        .ok_or_else(|| TlsError::InvalidPem("no certificate found".to_owned()))?
        .map_err(|error| TlsError::InvalidPem(error.to_string()))?;
    Ok(fingerprint(certificate.as_ref()))
}

fn fingerprint(der: &[u8]) -> String {
    let digest = Sha256::digest(der);
    digest
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<String>>()
        .join(":")
}

fn write_private(path: &Path, contents: &[u8]) -> Result<(), TlsError> {
    let mut options = std::fs::OpenOptions::new();
    options.create(true).truncate(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(contents)?;
    file.sync_all()?;
    set_private_file(path)?;
    Ok(())
}

fn set_private_dir(path: &Path) -> Result<(), TlsError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(path)?.permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(path, permissions)?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

fn set_private_file(path: &Path) -> Result<(), TlsError> {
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
    fn generates_stable_material_with_owner_only_permissions() {
        let directory = tempfile::tempdir().unwrap();
        let tls_directory = directory.path().join("tls");

        let first =
            TlsIdentity::load_or_generate(&tls_directory, "test-host", &["192.0.2.10".to_owned()])
                .unwrap();
        assert_eq!(first.fingerprint_sha256.len(), 95);
        assert!(first.cert_pem.starts_with(b"-----BEGIN CERTIFICATE-----"));
        assert!(first.key_pem.starts_with(b"-----BEGIN PRIVATE KEY-----"));
        assert!(first.sans.contains(&"localhost".to_owned()));
        assert!(first.sans.contains(&"192.0.2.10".to_owned()));

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for file in [CERT_FILE, KEY_FILE] {
                let mode = std::fs::metadata(tls_directory.join(file))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777;
                assert_eq!(mode, 0o600);
            }
            let mode = std::fs::metadata(&tls_directory)
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o700);
        }

        let second = TlsIdentity::load_or_generate(&tls_directory, "test-host", &[]).unwrap();
        assert_eq!(second.fingerprint_sha256, first.fingerprint_sha256);
        assert_eq!(second.cert_pem, first.cert_pem);
    }

    #[tokio::test]
    async fn rustls_accepts_the_generated_material() {
        let directory = tempfile::tempdir().unwrap();
        let identity =
            TlsIdentity::load_or_generate(&directory.path().join("tls"), "localhost", &[]).unwrap();
        assert!(identity.rustls_config().await.is_ok());
    }

    #[test]
    fn rejects_incomplete_material() {
        let directory = tempfile::tempdir().unwrap();
        let tls_directory = directory.path().join("tls");
        std::fs::create_dir_all(&tls_directory).unwrap();
        std::fs::write(
            tls_directory.join(CERT_FILE),
            b"-----BEGIN CERTIFICATE-----",
        )
        .unwrap();

        assert!(matches!(
            TlsIdentity::load_or_generate(&tls_directory, "localhost", &[]),
            Err(TlsError::Incomplete(_))
        ));
    }
}
