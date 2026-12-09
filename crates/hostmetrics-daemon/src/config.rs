//! TOML configuration.

use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const DEFAULT_BIND: &str = "127.0.0.1";
const DEFAULT_PORT: u16 = 7878;
const MAX_INTERVAL_SECS: u64 = 24 * 60 * 60;

/// Root configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// HTTP and TLS settings.
    #[serde(default)]
    pub server: ServerConfig,
    /// Durable storage settings.
    #[serde(default)]
    pub storage: StorageConfig,
    /// Collector toggles and cadences.
    #[serde(default)]
    pub collectors: CollectorsConfig,
    /// Data redaction policy.
    #[serde(default)]
    pub privacy: PrivacyConfig,
}

/// HTTP server settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServerConfig {
    /// Address to bind. Non-loopback addresses require `lan = true`.
    #[serde(default = "default_bind")]
    pub bind: String,
    /// TCP port.
    #[serde(default = "default_port")]
    pub port: u16,
    /// Explicit opt-in to serve beyond loopback.
    #[serde(default)]
    pub lan: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind: default_bind(),
            port: default_port(),
            lan: false,
        }
    }
}

/// Storage settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StorageConfig {
    /// Directory holding the redb database, audit log, TLS material and socket.
    #[serde(default = "crate::paths::default_data_dir")]
    pub data_dir: PathBuf,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            data_dir: crate::paths::default_data_dir(),
        }
    }
}

/// Collector toggles. Missing sections use the collector's default cadence.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollectorsConfig {
    /// Host identity and uptime.
    #[serde(default)]
    pub host: CollectorConfig,
    /// CPU usage and load average.
    #[serde(default)]
    pub cpu: CollectorConfig,
    /// RAM and swap.
    #[serde(default)]
    pub memory: CollectorConfig,
    /// Process table.
    #[serde(default)]
    pub processes: CollectorConfig,
    /// Application aggregation derived from the process table.
    #[serde(default)]
    pub apps: CollectorConfig,
    /// Network interfaces.
    #[serde(default)]
    pub network: CollectorConfig,
    /// Disks and filesystems.
    #[serde(default)]
    pub disks: CollectorConfig,
    /// GPUs.
    #[serde(default)]
    pub gpus: CollectorConfig,
    /// Temperature sensors.
    #[serde(default)]
    pub components: CollectorConfig,
    /// Batteries and UPS devices.
    #[serde(default)]
    pub batteries: CollectorConfig,
}

impl CollectorsConfig {
    /// Returns whether at least one collector is enabled.
    pub fn any_enabled(&self) -> bool {
        self.host.enabled
            || self.cpu.enabled
            || self.memory.enabled
            || self.processes.enabled
            || self.apps.enabled
            || self.network.enabled
            || self.disks.enabled
            || self.gpus.enabled
            || self.components.enabled
            || self.batteries.enabled
    }
}

/// Data redaction policy applied by the collectors.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrivacyConfig {
    /// Hide process command lines.
    #[serde(default = "default_true")]
    pub redact_cmdline: bool,
    /// Hide process owner names.
    #[serde(default = "default_true")]
    pub redact_users: bool,
    /// Hide network interface IP addresses.
    #[serde(default)]
    pub redact_ips: bool,
    /// Hide network interface MAC addresses.
    #[serde(default = "default_true")]
    pub redact_macs: bool,
}

impl Default for PrivacyConfig {
    fn default() -> Self {
        Self {
            redact_cmdline: true,
            redact_users: true,
            redact_ips: false,
            redact_macs: true,
        }
    }
}

/// One collector's configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollectorConfig {
    /// Whether the collector runs.
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// Sampling interval in seconds. `null` uses the collector default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interval_secs: Option<u64>,
}

impl Default for CollectorConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_secs: None,
        }
    }
}

impl Config {
    /// Loads and validates a configuration file.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        let contents = std::fs::read_to_string(path)?;
        let config: Self = toml::from_str(&contents)?;
        config.validate()?;
        Ok(config)
    }

    /// Serializes the configuration and writes it with owner-only permissions.
    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
            set_private_dir(parent)?;
        }
        let contents = toml::to_string_pretty(self)?;

        let mut options = std::fs::OpenOptions::new();
        options.create(true).truncate(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(path)?;
        use std::io::Write;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        set_private_file(path)?;
        Ok(())
    }

    /// Checks invariants that would make the daemon misbehave.
    pub fn validate(&self) -> Result<(), ConfigError> {
        let address = self.bind_address()?;
        if address.port() == 0 {
            return Err(ConfigError::invalid(
                "server.port must be between 1 and 65535",
            ));
        }
        if !address.ip().is_loopback() && !self.server.lan {
            return Err(ConfigError::invalid(
                "server.bind is not loopback; set server.lan = true to opt in",
            ));
        }
        if self.storage.data_dir.as_os_str().is_empty() {
            return Err(ConfigError::invalid("storage.data_dir must not be empty"));
        }
        if !self.storage.data_dir.is_absolute() {
            return Err(ConfigError::invalid(
                "storage.data_dir must be an absolute path",
            ));
        }
        for (name, collector) in [
            ("host", &self.collectors.host),
            ("cpu", &self.collectors.cpu),
            ("memory", &self.collectors.memory),
            ("processes", &self.collectors.processes),
            ("apps", &self.collectors.apps),
            ("network", &self.collectors.network),
            ("disks", &self.collectors.disks),
            ("gpus", &self.collectors.gpus),
            ("components", &self.collectors.components),
            ("batteries", &self.collectors.batteries),
        ] {
            if let Some(interval) = collector.interval_secs
                && (!(1..=MAX_INTERVAL_SECS).contains(&interval))
            {
                return Err(ConfigError::invalid(format!(
                    "collectors.{name}.interval_secs must be between 1 and {MAX_INTERVAL_SECS}"
                )));
            }
        }
        if self.collectors.apps.enabled && !self.collectors.processes.enabled {
            return Err(ConfigError::invalid(
                "collectors.apps requires collectors.processes to be enabled",
            ));
        }
        if !self.collectors.any_enabled() {
            return Err(ConfigError::invalid(
                "at least one collector must be enabled",
            ));
        }
        Ok(())
    }

    /// Parses the bind address and port.
    pub fn bind_address(&self) -> Result<SocketAddr, ConfigError> {
        let ip: IpAddr = self.server.bind.parse().map_err(|_| {
            ConfigError::invalid(format!(
                "server.bind is not an IP address: {}",
                self.server.bind
            ))
        })?;
        Ok(SocketAddr::new(ip, self.server.port))
    }

    /// TLS certificate directory.
    pub fn tls_dir(&self) -> PathBuf {
        self.storage.data_dir.join("tls")
    }

    /// redb database path.
    pub fn database_path(&self) -> PathBuf {
        self.storage.data_dir.join("hostmetrics.redb")
    }

    /// Audit log path.
    pub fn audit_path(&self) -> PathBuf {
        self.storage.data_dir.join("audit.jsonl")
    }

    /// Local admin socket path.
    pub fn socket_path(&self) -> PathBuf {
        self.storage.data_dir.join("control.sock")
    }
}

/// Configuration error.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// File access failed.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// The TOML could not be parsed.
    #[error("invalid TOML: {0}")]
    Parse(#[from] toml::de::Error),
    /// The TOML could not be serialized.
    #[error("failed to encode TOML: {0}")]
    Serialize(#[from] toml::ser::Error),
    /// A value is outside its allowed range.
    #[error("invalid configuration: {message}")]
    Invalid {
        /// Human-readable reason.
        message: String,
    },
}

impl ConfigError {
    fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid {
            message: message.into(),
        }
    }
}

fn default_bind() -> String {
    DEFAULT_BIND.to_owned()
}

fn default_port() -> u16 {
    DEFAULT_PORT
}

fn default_enabled() -> bool {
    true
}

fn default_true() -> bool {
    true
}

fn set_private_dir(path: &Path) -> Result<(), ConfigError> {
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

fn set_private_file(path: &Path) -> Result<(), ConfigError> {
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
    fn defaults_are_loopback_only() {
        let config = Config::default();
        config.validate().unwrap();
        assert_eq!(config.bind_address().unwrap().to_string(), "127.0.0.1:7878");
        assert!(!config.server.lan);
    }

    #[test]
    fn rejects_non_loopback_without_opt_in() {
        let mut config = Config::default();
        config.server.bind = "0.0.0.0".to_owned();
        assert!(config.validate().is_err());

        config.server.lan = true;
        config.validate().unwrap();
    }

    #[test]
    fn rejects_unknown_fields() {
        let raw = r#"
[server]
bind = "127.0.0.1"
surprise = true
"#;
        assert!(toml::from_str::<Config>(raw).is_err());
    }

    #[test]
    fn rejects_unknown_collectors() {
        let raw = r#"
[collectors.gpu]
enabled = true
"#;
        assert!(toml::from_str::<Config>(raw).is_err());
    }

    #[test]
    fn rejects_invalid_intervals() {
        let mut config = Config::default();
        config.collectors.cpu.interval_secs = Some(0);
        assert!(config.validate().is_err());

        config.collectors.cpu.interval_secs = Some(MAX_INTERVAL_SECS + 1);
        assert!(config.validate().is_err());

        config.collectors.cpu.interval_secs = Some(2);
        config.validate().unwrap();
    }

    #[test]
    fn requires_an_enabled_collector() {
        let mut config = Config::default();
        config.collectors.host.enabled = false;
        config.collectors.cpu.enabled = false;
        config.collectors.memory.enabled = false;
        config.collectors.processes.enabled = false;
        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_relative_data_directories() {
        let mut config = Config::default();
        config.storage.data_dir = PathBuf::from("relative/data");
        assert!(config.validate().is_err());
    }

    #[test]
    fn defaults_enable_every_collector_and_safe_privacy() {
        let config = Config::default();
        config.validate().unwrap();
        assert!(config.collectors.apps.enabled);
        assert!(config.collectors.network.enabled);
        assert!(config.collectors.disks.enabled);
        assert!(config.collectors.gpus.enabled);
        assert!(config.collectors.components.enabled);
        assert!(config.collectors.batteries.enabled);
        assert!(config.privacy.redact_cmdline);
        assert!(config.privacy.redact_users);
        assert!(!config.privacy.redact_ips);
        assert!(config.privacy.redact_macs);
    }

    #[test]
    fn apps_require_the_process_collector() {
        let mut config = Config::default();
        config.collectors.processes.enabled = false;
        assert!(config.validate().is_err());

        config.collectors.apps.enabled = false;
        config.validate().unwrap();
    }

    #[test]
    fn parses_the_privacy_section() {
        let raw = r#"
[privacy]
redact_cmdline = false
redact_ips = true
"#;
        let config: Config = toml::from_str(raw).unwrap();
        assert!(!config.privacy.redact_cmdline);
        assert!(config.privacy.redact_ips);
        assert!(config.privacy.redact_users);
        assert!(config.privacy.redact_macs);

        let raw = r#"
[privacy]
surprise = true
"#;
        assert!(toml::from_str::<Config>(raw).is_err());
    }

    #[test]
    fn round_trips_through_a_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config.toml");
        let mut config = Config::default();
        config.storage.data_dir = directory.path().join("data");
        config.server.lan = true;
        config.server.bind = "0.0.0.0".to_owned();
        config.collectors.cpu.interval_secs = Some(2);

        config.save(&path).unwrap();
        let loaded = Config::load(&path).unwrap();
        assert_eq!(loaded.server.bind, "0.0.0.0");
        assert_eq!(loaded.collectors.cpu.interval_secs, Some(2));
        assert_eq!(loaded.storage.data_dir, config.storage.data_dir);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
    }
}
