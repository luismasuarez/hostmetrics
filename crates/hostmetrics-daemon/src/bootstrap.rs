//! `hostmetrics init`: create configuration, database and TLS material.

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use hostmetrics_collectors::{detect_host_info, local_ip_addresses};
use hostmetrics_server::TlsIdentity;
use hostmetrics_storage::{AuditLog, RedbStore};

use crate::config::Config;

/// Options for `hostmetrics init`.
#[derive(Debug, Clone)]
pub struct InitOptions {
    /// Configuration file to create or update.
    pub config_path: PathBuf,
    /// Override for `storage.data_dir`.
    pub data_dir: Option<PathBuf>,
    /// Override for `server.bind`.
    pub bind: Option<String>,
    /// Override for `server.port`.
    pub port: Option<u16>,
    /// Opt in to LAN access.
    pub lan: bool,
    /// Update an existing configuration.
    pub force: bool,
}

/// Summary printed after initialization.
#[derive(Debug)]
pub struct InitReport {
    /// Configuration file path.
    pub config_path: PathBuf,
    /// Data directory.
    pub data_dir: PathBuf,
    /// Stable host identifier.
    pub host_id: String,
    /// TLS certificate fingerprint.
    pub fingerprint: String,
    /// Bind address.
    pub address: String,
}

/// Creates the configuration, database, audit log and TLS certificate.
pub fn init(options: InitOptions) -> Result<InitReport> {
    let exists = options.config_path.exists();
    if exists && !options.force {
        bail!(
            "configuration already exists at {}; pass --force to update it",
            options.config_path.display()
        );
    }

    let mut config = if exists {
        Config::load(&options.config_path).with_context(|| {
            format!(
                "load the existing configuration at {}",
                options.config_path.display()
            )
        })?
    } else {
        Config::default()
    };

    if let Some(data_dir) = options.data_dir {
        config.storage.data_dir = data_dir;
    }
    if let Some(bind) = options.bind {
        config.server.bind = bind;
    }
    if let Some(port) = options.port {
        config.server.port = port;
    }
    if options.lan {
        config.server.lan = true;
        if config.server.bind == "127.0.0.1" {
            config.server.bind = "0.0.0.0".to_owned();
        }
    }
    config.validate().context("validate the configuration")?;

    std::fs::create_dir_all(&config.storage.data_dir).context("create the data directory")?;

    let store = RedbStore::open(config.database_path()).context("create the database")?;
    let host_id = store.host_id().context("initialize the host identifier")?;
    drop(store);

    let audit = AuditLog::open(config.audit_path()).context("create the audit log")?;
    drop(audit);

    let host = detect_host_info();
    let sans: Vec<String> = local_ip_addresses()
        .into_iter()
        .map(|address| address.to_string())
        .collect();
    let tls = TlsIdentity::load_or_generate(&config.tls_dir(), &host.hostname, &sans)
        .context("create TLS material")?;

    config
        .save(&options.config_path)
        .context("write the configuration")?;

    let address = config.bind_address().context("resolve the bind address")?;

    Ok(InitReport {
        config_path: options.config_path,
        data_dir: config.storage.data_dir,
        host_id,
        fingerprint: tls.fingerprint_sha256,
        address: address.to_string(),
    })
}
