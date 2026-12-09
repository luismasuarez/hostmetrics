//! Parser for Linux `/proc/diskstats`.
//!
//! The kernel reports counters per block device, including partitions. The
//! parser keeps one entry per whole device so partition counters are never
//! added to their parent disk. Sector counters use the fixed 512-byte unit
//! documented by the kernel, independent of the physical sector size.

use std::collections::BTreeMap;

/// Bytes in a `/proc/diskstats` sector.
pub const SECTOR_BYTES: u64 = 512;

/// Raw counters for one block device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskStat {
    /// Kernel device name, for example `sda` or `nvme0n1`.
    pub name: String,
    /// Sectors read since boot.
    pub sectors_read: u64,
    /// Sectors written since boot.
    pub sectors_written: u64,
}

impl DiskStat {
    /// Bytes read since boot.
    pub const fn read_bytes(&self) -> u64 {
        self.sectors_read.saturating_mul(SECTOR_BYTES)
    }

    /// Bytes written since boot.
    pub const fn written_bytes(&self) -> u64 {
        self.sectors_written.saturating_mul(SECTOR_BYTES)
    }
}

/// Parses `/proc/diskstats` into whole-device counters.
///
/// The file may list both a disk and its partitions. A whole-device entry
/// always wins; a partition is only kept when its parent is not listed.
pub fn parse(contents: &str) -> BTreeMap<String, DiskStat> {
    let mut stats: BTreeMap<String, DiskStat> = BTreeMap::new();

    for line in contents.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        // major, minor, name, reads, reads_merged, sectors_read, ...
        // and at least sector counters for reads and writes.
        if fields.len() < 10 {
            continue;
        }
        let device = fields[2];
        let Some(sectors_read) = fields[5].parse::<u64>().ok() else {
            continue;
        };
        let Some(sectors_written) = fields[9].parse::<u64>().ok() else {
            continue;
        };

        let whole = whole_device(device);
        let is_whole = whole == device;
        if !is_whole && stats.contains_key(&whole) {
            continue;
        }
        stats.insert(
            whole,
            DiskStat {
                name: device.to_owned(),
                sectors_read,
                sectors_written,
            },
        );
    }

    stats
}

/// Returns the whole-device name for a kernel device name.
///
/// For example `sda1` maps to `sda`, `nvme0n1p2` to `nvme0n1`, and virtual
/// devices such as `dm-0`, `md0` or `loop3` are returned unchanged.
pub fn whole_device(name: &str) -> String {
    let base = name.rsplit('/').next().unwrap_or(name);

    if base.starts_with("nvme") || base.starts_with("mmcblk") {
        if let Some(index) = base.rfind('p') {
            let suffix = &base[index + 1..];
            if !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit()) {
                return base[..index].to_owned();
            }
        }
        return base.to_owned();
    }

    if base.starts_with("dm-")
        || base.starts_with("md")
        || base.starts_with("loop")
        || base.starts_with("ram")
        || base.starts_with("zram")
        || base.starts_with("sr")
    {
        return base.to_owned();
    }

    let trimmed = base.trim_end_matches(|character: char| character.is_ascii_digit());
    if trimmed.len() < base.len()
        && trimmed.ends_with(|character: char| character.is_ascii_alphabetic())
    {
        return trimmed.to_owned();
    }
    base.to_owned()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use hostmetrics_test_support::fixtures;

    use super::*;

    #[test]
    fn parses_real_diskstats_without_double_counting_partitions() {
        let stats = parse(fixtures::PROC_DISKSTATS);
        assert_eq!(stats.len(), 1);
        let disk = stats.get("sda").unwrap();
        assert_eq!(disk.name, "sda");
        assert_eq!(disk.sectors_read, 20_000);
        assert_eq!(disk.sectors_written, 10_000);
        assert_eq!(disk.read_bytes(), 20_000 * SECTOR_BYTES);
        assert_eq!(disk.written_bytes(), 10_000 * SECTOR_BYTES);
    }

    #[test]
    fn keeps_partition_when_parent_is_absent() {
        let contents = "   8       1 sda1 900 0 18000 90 400 0 8000 40 0 90 40\n";
        let stats = parse(contents);
        let disk = stats.get("sda").unwrap();
        assert_eq!(disk.name, "sda1");
        assert_eq!(disk.sectors_read, 18_000);
    }

    #[test]
    fn ignores_short_or_malformed_lines() {
        let contents = "\n  8 0 sda 1 2\nnot a diskstats line\n";
        assert!(parse(contents).is_empty());
    }

    #[test]
    fn normalizes_kernel_device_names() {
        assert_eq!(whole_device("sda1"), "sda");
        assert_eq!(whole_device("/dev/sda1"), "sda");
        assert_eq!(whole_device("nvme0n1p2"), "nvme0n1");
        assert_eq!(whole_device("mmcblk0p1"), "mmcblk0");
        assert_eq!(whole_device("dm-0"), "dm-0");
        assert_eq!(whole_device("md0"), "md0");
        assert_eq!(whole_device("loop3"), "loop3");
        assert_eq!(whole_device("sr0"), "sr0");
        assert_eq!(whole_device("sda"), "sda");
    }
}
