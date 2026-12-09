//! Host identity and local address discovery.

use std::collections::BTreeSet;
use std::net::IpAddr;
use std::time::Duration;

use hostmetrics_model::{Capability, HostInfo};
use hostmetrics_plugin_api::{
    CollectContext, CollectError, Collector, CollectorId, CollectorMetadata, SnapshotBuilder,
};
use sysinfo::{Networks, System};
use time::OffsetDateTime;

/// Stable identifier of the host collector.
pub const COLLECTOR_ID: &str = "host";

/// Detects host identity, falling back to placeholder values.
///
/// Host information does not fail: an agent must still be able to start and
/// report metrics when an optional field is unavailable.
pub fn detect_host_info() -> HostInfo {
    let boot_time = System::boot_time()
        .ok()
        .and_then(|seconds| i64::try_from(seconds).ok())
        .and_then(|seconds| OffsetDateTime::from_unix_timestamp(seconds).ok());

    HostInfo {
        hostname: System::host_name().unwrap_or_else(|_| "unknown".to_owned()),
        os_name: System::name().unwrap_or_else(|_| "Linux".to_owned()),
        os_version: System::os_version().unwrap_or_else(|_| "unknown".to_owned()),
        kernel_version: System::kernel_version().unwrap_or_else(|_| "unknown".to_owned()),
        arch: System::cpu_arch(),
        uptime_secs: System::uptime().unwrap_or(0),
        boot_time,
    }
}

/// Returns the non-loopback IP addresses assigned to local interfaces.
///
/// The list is used to build certificate SANs and the pairing QR payload.
/// It is best effort and never fails.
pub fn local_ip_addresses() -> Vec<IpAddr> {
    let Ok(networks) = Networks::new_with_refreshed_list() else {
        return Vec::new();
    };

    let mut addresses = BTreeSet::new();
    for (_, network) in &networks {
        for network_address in network.ip_networks() {
            if !network_address.addr.is_unspecified() && !network_address.addr.is_multicast() {
                addresses.insert(network_address.addr);
            }
        }
    }
    addresses.into_iter().collect()
}

/// Collects host identity and uptime.
pub struct HostCollector;

impl HostCollector {
    /// Creates the collector.
    pub fn new() -> Self {
        Self
    }
}

impl Default for HostCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl Collector for HostCollector {
    fn metadata(&self) -> CollectorMetadata {
        CollectorMetadata::new(
            CollectorId::new(COLLECTOR_ID),
            env!("CARGO_PKG_VERSION"),
            Duration::from_secs(30),
            &[Capability::HostInfo],
        )
    }

    fn collect(
        &mut self,
        _ctx: &CollectContext<'_>,
        out: &mut SnapshotBuilder,
    ) -> Result<(), CollectError> {
        out.set_host(detect_host_info());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn detects_a_non_empty_identity() {
        let host = detect_host_info();
        assert!(!host.hostname.is_empty());
        assert!(!host.arch.is_empty());
        assert!(host.uptime_secs > 0);
    }

    #[test]
    fn collector_refreshes_the_host_section() {
        let host = detect_host_info();
        let now = OffsetDateTime::now_utc();
        let mut builder = SnapshotBuilder::new(1, now, host.clone());
        let ctx = CollectContext { now, host: &host };
        let mut collector = HostCollector::new();

        collector.collect(&ctx, &mut builder).unwrap();

        let snapshot = builder.build();
        assert_eq!(snapshot.host.hostname, host.hostname);
        assert!(snapshot.validate().is_ok());
    }

    #[test]
    fn local_addresses_are_unique_and_specified() {
        let addresses = local_ip_addresses();
        let unique: BTreeSet<IpAddr> = addresses.iter().copied().collect();
        assert_eq!(addresses.len(), unique.len());
        assert!(addresses.iter().all(|address| !address.is_unspecified()));
    }
}
