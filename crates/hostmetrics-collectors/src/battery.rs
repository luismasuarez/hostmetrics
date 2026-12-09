//! Battery collector for Linux `/sys/class/power_supply`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use hostmetrics_model::{BatterySnapshot, Capability};
use hostmetrics_plugin_api::{
    CollectContext, CollectError, Collector, CollectorId, CollectorMetadata, SnapshotBuilder,
};

use crate::battery_linux::BatteryUevent;

/// Stable identifier of the battery collector.
pub const COLLECTOR_ID: &str = "batteries";

const POWER_SUPPLY_DIR: &str = "/sys/class/power_supply";

/// Samples batteries and UPS devices from sysfs.
pub struct BatteryCollector {
    directory: PathBuf,
}

impl BatteryCollector {
    /// Creates the collector using `/sys/class/power_supply`.
    pub fn new() -> Self {
        Self {
            directory: PathBuf::from(POWER_SUPPLY_DIR),
        }
    }

    /// Overrides the sysfs directory, used by tests.
    pub fn with_sysfs_dir(mut self, directory: impl Into<PathBuf>) -> Self {
        self.directory = directory.into();
        self
    }
}

impl Default for BatteryCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl Collector for BatteryCollector {
    fn metadata(&self) -> CollectorMetadata {
        CollectorMetadata::new(
            CollectorId::new(COLLECTOR_ID),
            env!("CARGO_PKG_VERSION"),
            Duration::from_secs(10),
            &[Capability::Battery],
        )
    }

    fn collect(
        &mut self,
        _ctx: &CollectContext<'_>,
        out: &mut SnapshotBuilder,
    ) -> Result<(), CollectError> {
        let mut batteries = read_batteries(&self.directory);
        batteries.sort_by(|left, right| left.id.cmp(&right.id));
        out.set_batteries(batteries);
        Ok(())
    }
}

fn read_batteries(directory: &Path) -> Vec<BatterySnapshot> {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };

    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let uevent = entry.path().join("uevent");
            let contents = std::fs::read_to_string(uevent).ok()?;
            let parsed = BatteryUevent::parse(&contents)?;
            parsed.is_battery().then(|| parsed.to_snapshot())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use hostmetrics_test_support::fixtures;
    use time::OffsetDateTime;

    use super::*;

    #[test]
    fn reads_batteries_from_a_sysfs_tree() {
        let directory = tempfile::tempdir().unwrap();
        let battery_dir = directory.path().join("BAT0");
        std::fs::create_dir_all(&battery_dir).unwrap();
        std::fs::write(battery_dir.join("uevent"), fixtures::BATTERY_UEVENT).unwrap();
        let mains_dir = directory.path().join("AC");
        std::fs::create_dir_all(&mains_dir).unwrap();
        std::fs::write(
            mains_dir.join("uevent"),
            "POWER_SUPPLY_NAME=AC\nPOWER_SUPPLY_TYPE=Mains\n",
        )
        .unwrap();

        let host = crate::host::detect_host_info();
        let mut builder = SnapshotBuilder::new(1, OffsetDateTime::now_utc(), host.clone());
        let mut collector = BatteryCollector::new().with_sysfs_dir(directory.path());

        collector
            .collect(
                &CollectContext {
                    now: OffsetDateTime::now_utc(),
                    host: &host,
                },
                &mut builder,
            )
            .unwrap();

        let snapshot = builder.build();
        assert_eq!(snapshot.batteries.len(), 1);
        assert_eq!(snapshot.batteries[0].id, "BAT0");
        assert!(snapshot.validate().is_ok());
    }

    #[test]
    fn a_missing_sysfs_directory_means_no_batteries() {
        let host = crate::host::detect_host_info();
        let mut builder = SnapshotBuilder::new(1, OffsetDateTime::now_utc(), host.clone());
        let mut collector =
            BatteryCollector::new().with_sysfs_dir("/nonexistent/hostmetrics/power_supply");

        collector
            .collect(
                &CollectContext {
                    now: OffsetDateTime::now_utc(),
                    host: &host,
                },
                &mut builder,
            )
            .unwrap();

        assert!(builder.build().batteries.is_empty());
    }

    #[test]
    fn reads_the_host_batteries_without_failing() {
        let host = crate::host::detect_host_info();
        let mut builder = SnapshotBuilder::new(1, OffsetDateTime::now_utc(), host.clone());
        let mut collector = BatteryCollector::new();

        collector
            .collect(
                &CollectContext {
                    now: OffsetDateTime::now_utc(),
                    host: &host,
                },
                &mut builder,
            )
            .unwrap();

        assert!(builder.build().validate().is_ok());
    }
}
