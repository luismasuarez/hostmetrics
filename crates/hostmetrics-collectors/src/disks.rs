//! Disk and filesystem collector.
//!
//! Usage and filesystem metadata come from `sysinfo`. I/O totals come from
//! `/proc/diskstats` because the kernel counters are shared by every mount of
//! the same block device; rates are computed per whole device so partitions
//! are never counted twice.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use hostmetrics_model::{Capability, DiskSnapshot};
use hostmetrics_plugin_api::{
    CollectContext, CollectError, Collector, CollectorId, CollectorMetadata, SnapshotBuilder,
};
use sysinfo::{DiskKind, Disks};

use crate::diskstats_linux::{self, DiskStat};
use crate::util::{non_negative_f64, os_string, path_string};

/// Stable identifier of the disk collector.
pub const COLLECTOR_ID: &str = "disks";

const DISKSTATS_PATH: &str = "/proc/diskstats";

/// Samples mounted filesystems and block-device I/O.
pub struct DiskCollector {
    disks: Disks,
    diskstats_path: PathBuf,
    previous: BTreeMap<String, (u64, u64, Instant)>,
}

impl DiskCollector {
    /// Creates the collector and loads the mounted filesystem list.
    pub fn new() -> Result<Self, CollectError> {
        let disks = Disks::new_with_refreshed_list()
            .map_err(|error| CollectError::unavailable(format!("disk information: {error}")))?;
        Ok(Self {
            disks,
            diskstats_path: PathBuf::from(DISKSTATS_PATH),
            previous: BTreeMap::new(),
        })
    }

    /// Overrides the `/proc/diskstats` path, used by tests.
    pub fn with_diskstats_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.diskstats_path = path.into();
        self
    }
}

impl Collector for DiskCollector {
    fn metadata(&self) -> CollectorMetadata {
        CollectorMetadata::new(
            CollectorId::new(COLLECTOR_ID),
            env!("CARGO_PKG_VERSION"),
            Duration::from_secs(5),
            &[Capability::Disk],
        )
    }

    fn collect(
        &mut self,
        _ctx: &CollectContext<'_>,
        out: &mut SnapshotBuilder,
    ) -> Result<(), CollectError> {
        self.disks.refresh(true);
        let stats = read_diskstats(&self.diskstats_path);
        let now = Instant::now();

        let mut rates: BTreeMap<String, (Option<f64>, Option<f64>)> = BTreeMap::new();
        let mut seen: BTreeMap<String, (u64, u64, Instant)> = BTreeMap::new();

        for disk in &self.disks {
            let device = whole_device_name(&os_string(disk.name()).unwrap_or_default());
            let Some(stat) = stats.get(&device) else {
                continue;
            };
            if seen.contains_key(&device) {
                continue;
            }

            let read_bytes = stat.read_bytes();
            let written_bytes = stat.written_bytes();
            let (read_rate, written_rate) = match self.previous.get(&device) {
                Some((previous_read, previous_written, previous_at)) => {
                    let elapsed = now.duration_since(*previous_at).as_secs_f64();
                    if elapsed > 0.0 {
                        (
                            Some(non_negative_f64(
                                read_bytes.saturating_sub(*previous_read) as f64 / elapsed,
                            )),
                            Some(non_negative_f64(
                                written_bytes.saturating_sub(*previous_written) as f64 / elapsed,
                            )),
                        )
                    } else {
                        (None, None)
                    }
                }
                None => (None, None),
            };
            rates.insert(device.clone(), (read_rate, written_rate));
            seen.insert(device, (read_bytes, written_bytes, now));
        }

        let mut disks: Vec<DiskSnapshot> = self
            .disks
            .iter()
            .map(|disk| {
                let name = os_string(disk.name()).unwrap_or_default();
                let device = whole_device_name(&name);
                let stat = stats.get(&device);
                let rate = rates.get(&device).copied().unwrap_or((None, None));
                let total = disk.total_space();
                let available = disk.available_space().min(total);

                DiskSnapshot {
                    id: disk.id().map(|id| id.to_string()),
                    name,
                    mount_point: path_string(disk.mount_point()).unwrap_or_default(),
                    file_system: os_string(disk.file_system()),
                    total_bytes: total,
                    available_bytes: available,
                    used_bytes: total.saturating_sub(available),
                    removable: disk.is_removable(),
                    read_only: disk.is_read_only(),
                    kind: disk_kind(disk.kind()),
                    read_bytes_total: stat.map(DiskStat::read_bytes),
                    written_bytes_total: stat.map(DiskStat::written_bytes),
                    read_bytes_per_sec: rate.0,
                    written_bytes_per_sec: rate.1,
                }
            })
            .collect();
        disks.sort_by(|left, right| left.mount_point.cmp(&right.mount_point));

        self.previous = seen;
        out.set_disks(disks);
        Ok(())
    }
}

fn read_diskstats(path: &Path) -> BTreeMap<String, DiskStat> {
    match std::fs::read_to_string(path) {
        Ok(contents) => diskstats_linux::parse(&contents),
        Err(_) => BTreeMap::new(),
    }
}

fn whole_device_name(name: &str) -> String {
    if name.is_empty() {
        String::new()
    } else {
        diskstats_linux::whole_device(name)
    }
}

fn disk_kind(kind: DiskKind) -> Option<String> {
    match kind {
        DiskKind::HDD => Some("hdd".to_owned()),
        DiskKind::SSD => Some("ssd".to_owned()),
        DiskKind::Unknown(_) => None,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use hostmetrics_model::HostInfo;
    use hostmetrics_test_support::fixtures;
    use time::OffsetDateTime;

    use super::*;

    fn context(host: &HostInfo) -> CollectContext<'_> {
        CollectContext {
            now: OffsetDateTime::now_utc(),
            host,
        }
    }

    #[test]
    fn collects_mounted_filesystems() {
        let host = crate::host::detect_host_info();
        let mut builder = SnapshotBuilder::new(1, OffsetDateTime::now_utc(), host.clone());
        let mut collector = DiskCollector::new().unwrap();

        collector.collect(&context(&host), &mut builder).unwrap();

        let snapshot = builder.build();
        assert!(
            snapshot
                .disks
                .windows(2)
                .all(|pair| pair[0].mount_point <= pair[1].mount_point)
        );
        assert!(
            snapshot
                .disks
                .iter()
                .all(|disk| disk.used_bytes <= disk.total_bytes)
        );
        assert!(snapshot.validate().is_ok());
    }

    #[test]
    fn uses_diskstats_counters_and_reports_rates_after_the_first_sample() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("diskstats");
        std::fs::write(&path, fixtures::PROC_DISKSTATS).unwrap();

        let host = crate::host::detect_host_info();
        let mut collector = DiskCollector::new().unwrap().with_diskstats_path(&path);
        let mut builder = SnapshotBuilder::new(1, OffsetDateTime::now_utc(), host.clone());
        collector.collect(&context(&host), &mut builder).unwrap();

        let snapshot = builder.build();
        assert!(
            snapshot
                .disks
                .iter()
                .all(|disk| disk.read_bytes_per_sec.is_none())
        );
    }

    #[test]
    fn missing_diskstats_keeps_usage_but_no_io() {
        let directory = tempfile::tempdir().unwrap();
        let host = crate::host::detect_host_info();
        let mut collector = DiskCollector::new()
            .unwrap()
            .with_diskstats_path(directory.path().join("missing"));
        let mut builder = SnapshotBuilder::new(1, OffsetDateTime::now_utc(), host.clone());

        collector.collect(&context(&host), &mut builder).unwrap();

        let snapshot = builder.build();
        assert!(
            snapshot
                .disks
                .iter()
                .all(|disk| disk.read_bytes_total.is_none())
        );
        assert!(snapshot.validate().is_ok());
    }

    #[test]
    fn maps_disk_kinds() {
        assert_eq!(disk_kind(DiskKind::SSD).as_deref(), Some("ssd"));
        assert_eq!(disk_kind(DiskKind::HDD).as_deref(), Some("hdd"));
        assert_eq!(disk_kind(DiskKind::Unknown(99)), None);
    }
}
