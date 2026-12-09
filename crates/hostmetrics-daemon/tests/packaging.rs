//! Packaging invariants that must not regress silently.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use hostmetrics_daemon::config::Config;

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

#[test]
fn systemd_unit_keeps_hardening_and_gpu_access() {
    let path = repository_root().join("packaging/systemd/hostmetrics.service");
    let unit = std::fs::read_to_string(path).expect("systemd unit");

    for directive in [
        "NoNewPrivileges=true",
        "ProtectSystem=strict",
        "ProtectHome=true",
        "CapabilityBoundingSet=",
        "RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX",
        "SystemCallFilter=@system-service",
        "SystemCallArchitectures=native",
        "StateDirectory=hostmetrics",
    ] {
        assert!(
            unit.contains(directive),
            "systemd unit is missing {directive}"
        );
    }

    // The collector needs the host process table and /proc/stat, and the GPU
    // collector needs device nodes. These directives would make it useless.
    for forbidden in [
        "PrivateDevices=true",
        "ProtectProc=invisible",
        "ProcSubset=pid",
    ] {
        assert!(
            !unit.contains(forbidden),
            "systemd unit must not set {forbidden}"
        );
    }
}

#[test]
fn packaged_config_is_valid_and_system_scoped() {
    let path = repository_root().join("packaging/config/hostmetrics.toml");
    let config = Config::load(&path).expect("packaged configuration");

    config.validate().expect("valid packaged configuration");
    assert_eq!(
        config.storage.data_dir,
        PathBuf::from("/var/lib/hostmetrics")
    );
    assert!(!config.server.lan);
    assert_eq!(config.server.bind, "127.0.0.1");
}

#[test]
fn debian_metadata_uses_version_and_arch_placeholders() {
    let path = repository_root().join("packaging/debian/control.in");
    let control = std::fs::read_to_string(path).expect("control template");

    assert!(control.contains("@VERSION@"));
    assert!(control.contains("@ARCH@"));
    assert!(control.contains("Package: hostmetrics"));
    assert!(control.contains("Architecture: @ARCH@"));
}
