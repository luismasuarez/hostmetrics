//! CPU and load-average collector.

use std::time::Duration;

use hostmetrics_model::{Capability, CpuCore, CpuSnapshot, LoadAverage};
use hostmetrics_plugin_api::{
    CollectContext, CollectError, Collector, CollectorId, CollectorMetadata, SnapshotBuilder,
};
use sysinfo::{CpuRefreshKind, RefreshKind, System};

use crate::util::{non_negative, percentage};

/// Stable identifier of the CPU collector.
pub const COLLECTOR_ID: &str = "cpu";

/// Samples aggregate and per-core CPU usage.
pub struct CpuCollector {
    system: System,
}

impl CpuCollector {
    /// Creates the collector and primes the CPU counters.
    pub fn new() -> Result<Self, CollectError> {
        let system = System::new_with_specifics(
            RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
        )
        .map_err(|error| CollectError::unavailable(format!("CPU information: {error}")))?;
        Ok(Self { system })
    }
}

impl Collector for CpuCollector {
    fn metadata(&self) -> CollectorMetadata {
        CollectorMetadata::new(
            CollectorId::new(COLLECTOR_ID),
            env!("CARGO_PKG_VERSION"),
            Duration::from_secs(1),
            &[Capability::Cpu],
        )
    }

    fn collect(
        &mut self,
        _ctx: &CollectContext<'_>,
        out: &mut SnapshotBuilder,
    ) -> Result<(), CollectError> {
        self.system.refresh_cpu_all();

        let per_core: Vec<CpuCore> = self
            .system
            .cpus()
            .iter()
            .enumerate()
            .map(|(index, cpu)| CpuCore {
                id: u32::try_from(index).unwrap_or(u32::MAX),
                usage_percent: percentage(cpu.usage()),
                frequency_mhz: cpu.frequency(),
            })
            .collect();

        let load_average = System::load_average().ok().map(|load| LoadAverage {
            one: non_negative(load.one as f32),
            five: non_negative(load.five as f32),
            fifteen: non_negative(load.fifteen as f32),
        });

        out.set_cpu(CpuSnapshot {
            overall_usage_percent: percentage(self.system.global_cpu_usage()),
            frequency_mhz: average_frequency(&per_core),
            per_core,
            load_average,
        });
        Ok(())
    }
}

fn average_frequency(cores: &[CpuCore]) -> Option<u64> {
    let mut total = 0_u128;
    let mut count = 0_u128;
    for core in cores {
        if core.frequency_mhz > 0 {
            total += u128::from(core.frequency_mhz);
            count += 1;
        }
    }
    if count == 0 {
        return None;
    }
    u64::try_from(total / count).ok()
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
    fn collects_aggregate_and_per_core_usage() {
        let host = crate::host::detect_host_info();
        let now = OffsetDateTime::now_utc();
        let mut builder = SnapshotBuilder::new(1, now, host.clone());
        let mut collector = CpuCollector::new().unwrap();

        collector.collect(&context(&host), &mut builder).unwrap();

        let snapshot = builder.build();
        let cpu = snapshot.cpu.as_ref().unwrap();
        assert!(!cpu.per_core.is_empty());
        assert!((0.0..=100.0).contains(&cpu.overall_usage_percent));
        assert!(
            cpu.per_core
                .iter()
                .all(|core| (0.0..=100.0).contains(&core.usage_percent))
        );
        assert_eq!(
            cpu.per_core.iter().map(|core| core.id).max(),
            Some(u32::try_from(cpu.per_core.len() - 1).unwrap())
        );
        assert!(snapshot.validate().is_ok());
    }

    #[test]
    fn averages_only_known_frequencies() {
        let cores = vec![
            CpuCore {
                id: 0,
                usage_percent: 0.0,
                frequency_mhz: 1000,
            },
            CpuCore {
                id: 1,
                usage_percent: 0.0,
                frequency_mhz: 3000,
            },
            CpuCore {
                id: 2,
                usage_percent: 0.0,
                frequency_mhz: 0,
            },
        ];
        assert_eq!(average_frequency(&cores), Some(2000));
        assert_eq!(average_frequency(&cores[2..]), None);
    }
}
