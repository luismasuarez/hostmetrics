//! Default configuration and data locations.

use std::env;
use std::path::PathBuf;

/// Resolves the configuration path, honoring an explicit override first.
pub fn resolve_config_path(explicit: Option<PathBuf>) -> PathBuf {
    explicit.unwrap_or_else(default_config_path)
}

/// Returns `$XDG_CONFIG_HOME/hostmetrics/config.toml` or its conventional
/// fallback under `$HOME`.
pub fn default_config_path() -> PathBuf {
    base_dir("XDG_CONFIG_HOME", ".config")
        .join("hostmetrics")
        .join("config.toml")
}

/// Returns `$XDG_DATA_HOME/hostmetrics` or its conventional fallback under
/// `$HOME`.
pub fn default_data_dir() -> PathBuf {
    base_dir("XDG_DATA_HOME", ".local/share").join("hostmetrics")
}

fn base_dir(xdg_variable: &str, fallback: &str) -> PathBuf {
    if let Some(value) = env::var_os(xdg_variable).filter(|value| !value.is_empty()) {
        return PathBuf::from(value);
    }
    if let Some(home) = env::var_os("HOME").filter(|value| !value.is_empty()) {
        return PathBuf::from(home).join(fallback);
    }
    PathBuf::from(".")
}
