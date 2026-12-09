//! Network interface collector built on `sysinfo`.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use hostmetrics_model::{Capability, NetworkSnapshot};
use hostmetrics_plugin_api::{
    CollectContext, CollectError, Collector, CollectorId, CollectorMetadata, SnapshotBuilder,
};
use sysinfo::{InterfaceOperationalState, Networks};

use crate::privacy::Privacy;
use crate::util::non_negative_f64;

/// Stable identifier of the network collector.
pub const COLLECTOR_ID: &str = "network";

/// Samples interface counters and calculates per-second rates.
pub struct NetworkCollector {
    networks: Networks,
    privacy: Privacy,
    previous: BTreeMap<String, (u64, u64)>,
    last_at: Option<Instant>,
}

impl NetworkCollector {
    /// Creates the collector and primes the kernel counters.
    pub fn new() -> Result<Self, CollectError> {
        let networks = Networks::new_with_refreshed_list()
            .map_err(|error| CollectError::unavailable(format!("network information: {error}")))?;
        Ok(Self {
            networks,
            privacy: Privacy::default(),
            previous: BTreeMap::new(),
            last_at: None,
        })
    }

    /// Applies the privacy policy.
    pub fn with_privacy(mut self, privacy: Privacy) -> Self {
        self.privacy = privacy;
        self
    }
}

impl Collector for NetworkCollector {
    fn metadata(&self) -> CollectorMetadata {
        CollectorMetadata::new(
            CollectorId::new(COLLECTOR_ID),
            env!("CARGO_PKG_VERSION"),
            Duration::from_secs(1),
            &[Capability::Network],
        )
    }

    fn collect(
        &mut self,
        _ctx: &CollectContext<'_>,
        out: &mut SnapshotBuilder,
    ) -> Result<(), CollectError> {
        self.networks.refresh(true);

        let now = Instant::now();
        let elapsed_secs = self
            .last_at
            .map(|last| now.duration_since(last).as_secs_f64())
            .unwrap_or(0.0);

        let mut interfaces: Vec<NetworkSnapshot> = Vec::new();
        let mut current: BTreeMap<String, (u64, u64)> = BTreeMap::new();

        for (name, data) in self.networks.iter() {
            let interface = name.to_string_lossy().into_owned();
            let received_total = data.total_received();
            let transmitted_total = data.total_transmitted();
            current.insert(interface.clone(), (received_total, transmitted_total));

            let (received_bytes_per_sec, transmitted_bytes_per_sec) =
                match self.previous.get(&interface) {
                    Some((previous_received, previous_transmitted)) if elapsed_secs > 0.0 => {
                        let received = received_total.saturating_sub(*previous_received);
                        let transmitted = transmitted_total.saturating_sub(*previous_transmitted);
                        (
                            non_negative_f64(u64_to_f64(received) / elapsed_secs),
                            non_negative_f64(u64_to_f64(transmitted) / elapsed_secs),
                        )
                    }
                    Some(_) | None => (0.0, 0.0),
                };

            let mac_address = if self.privacy.redact_macs {
                None
            } else {
                let address = data.mac_address();
                if address.is_unspecified() {
                    None
                } else {
                    Some(address.to_string())
                }
            };

            let ip_addresses = if self.privacy.redact_ips {
                Vec::new()
            } else {
                data.ip_networks()
                    .iter()
                    .map(|network| network.addr.to_string())
                    .collect()
            };

            interfaces.push(NetworkSnapshot {
                interface,
                mac_address,
                state: Some(operational_state(data.operational_state()).to_owned()),
                received_bytes_total: received_total,
                transmitted_bytes_total: transmitted_total,
                received_bytes_per_sec,
                transmitted_bytes_per_sec,
                link_speed_bps: data
                    .receive_link_speed()
                    .or_else(|| data.transmit_link_speed()),
                ip_addresses,
            });
        }

        self.previous = current;
        self.last_at = Some(now);
        interfaces.sort_by(|left, right| left.interface.cmp(&right.interface));
        out.set_networks(interfaces);
        Ok(())
    }
}

fn u64_to_f64(value: u64) -> f64 {
    // u64 loses precision above 2^53 but byte counters never reach that on a
    // single interface in practice.
    value as f64
}

fn operational_state(state: InterfaceOperationalState) -> &'static str {
    match state {
        InterfaceOperationalState::Up => "up",
        InterfaceOperationalState::Down => "down",
        InterfaceOperationalState::Testing => "testing",
        InterfaceOperationalState::Unknown => "unknown",
        InterfaceOperationalState::Dormant => "dormant",
        InterfaceOperationalState::NotPresent => "not_present",
        InterfaceOperationalState::LowerLayerDown => "lower_layer_down",
        _ => "unknown",
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use hostmetrics_model::HostInfo;
    use time::OffsetDateTime;

    use super::*;

    fn context(host: &HostInfo) -> CollectContext<'_> {
        CollectContext {
            now: OffsetDateTime::now_utc(),
            host,
        }
    }

    #[test]
    fn collects_sorted_interfaces() {
        let host = crate::host::detect_host_info();
        let mut builder = SnapshotBuilder::new(1, OffsetDateTime::now_utc(), host.clone());
        let mut collector = NetworkCollector::new().unwrap();

        collector.collect(&context(&host), &mut builder).unwrap();

        let snapshot = builder.build();
        assert!(
            snapshot
                .networks
                .windows(2)
                .all(|pair| pair[0].interface <= pair[1].interface)
        );
        assert!(
            snapshot
                .networks
                .iter()
                .all(|network| network.received_bytes_per_sec >= 0.0)
        );
        assert!(snapshot.validate().is_ok());
    }

    #[test]
    fn first_sample_has_zero_rates() {
        let host = crate::host::detect_host_info();
        let mut builder = SnapshotBuilder::new(1, OffsetDateTime::now_utc(), host.clone());
        let mut collector = NetworkCollector::new().unwrap();

        collector.collect(&context(&host), &mut builder).unwrap();

        let snapshot = builder.build();
        assert!(snapshot.networks.iter().all(|network| {
            network.received_bytes_per_sec == 0.0 && network.transmitted_bytes_per_sec == 0.0
        }));
    }

    #[test]
    fn privacy_redacts_addresses() {
        let host = crate::host::detect_host_info();
        let mut builder = SnapshotBuilder::new(1, OffsetDateTime::now_utc(), host.clone());
        let mut collector = NetworkCollector::new().unwrap().with_privacy(Privacy {
            redact_ips: true,
            redact_macs: true,
            ..Privacy::default()
        });

        collector.collect(&context(&host), &mut builder).unwrap();

        let snapshot = builder.build();
        assert!(
            snapshot
                .networks
                .iter()
                .all(|network| network.mac_address.is_none() && network.ip_addresses.is_empty())
        );
    }

    #[test]
    fn maps_operational_states_to_snake_case() {
        assert_eq!(operational_state(InterfaceOperationalState::Up), "up");
        assert_eq!(operational_state(InterfaceOperationalState::Down), "down");
        assert_eq!(
            operational_state(InterfaceOperationalState::LowerLayerDown),
            "lower_layer_down"
        );
    }
}
