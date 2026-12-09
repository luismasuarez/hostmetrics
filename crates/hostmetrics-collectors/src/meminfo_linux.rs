//! Parser for Linux `/proc/meminfo`.
//!
//! `sysinfo` exposes totals but not page cache, buffers or reclaimable slab.
//! Resources groups those under "cached", so the memory collector reads them
//! from `/proc/meminfo` and falls back to `sysinfo` when the file is missing.

use hostmetrics_model::MemorySnapshot;

const KIB: u64 = 1024;

/// Raw counters parsed from `/proc/meminfo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemInfo {
    /// `MemTotal` in bytes.
    pub total_bytes: u64,
    /// `MemFree` in bytes.
    pub free_bytes: u64,
    /// `MemAvailable` in bytes.
    pub available_bytes: u64,
    /// `Buffers` in bytes.
    pub buffers_bytes: u64,
    /// `Cached` plus `SReclaimable` in bytes.
    pub cached_bytes: u64,
    /// `SwapTotal` in bytes.
    pub swap_total_bytes: u64,
    /// `SwapFree` in bytes.
    pub swap_free_bytes: u64,
}

impl MemInfo {
    /// Parses the contents of `/proc/meminfo`.
    ///
    /// Returns `None` when `MemTotal` or `MemFree` is missing or unparsable.
    pub fn parse(contents: &str) -> Option<Self> {
        let mut total = None;
        let mut free = None;
        let mut available = None;
        let mut buffers = 0_u64;
        let mut cached = 0_u64;
        let mut reclaimable = 0_u64;
        let mut swap_total = 0_u64;
        let mut swap_free = 0_u64;

        for line in contents.lines() {
            let mut fields = line.split_whitespace();
            let Some(key) = fields.next() else {
                continue;
            };
            let Some(value) = fields.next().and_then(|value| value.parse::<u64>().ok()) else {
                continue;
            };
            let bytes = value.saturating_mul(KIB);

            match key.trim_end_matches(':') {
                "MemTotal" => total = Some(bytes),
                "MemFree" => free = Some(bytes),
                "MemAvailable" => available = Some(bytes),
                "Buffers" => buffers = bytes,
                "Cached" => cached = bytes,
                "SReclaimable" => reclaimable = bytes,
                "SwapTotal" => swap_total = bytes,
                "SwapFree" => swap_free = bytes,
                _ => {}
            }
        }

        let total_bytes = total?;
        let free_bytes = free?;
        let cached_bytes = cached.saturating_add(reclaimable);
        let available_bytes = available.unwrap_or_else(|| {
            free_bytes
                .saturating_add(buffers)
                .saturating_add(cached_bytes)
        });

        Some(Self {
            total_bytes,
            free_bytes,
            available_bytes: available_bytes.min(total_bytes),
            buffers_bytes: buffers,
            cached_bytes,
            swap_total_bytes: swap_total,
            swap_free_bytes: swap_free,
        })
    }

    /// Builds the public memory section.
    pub fn to_snapshot(&self) -> MemorySnapshot {
        MemorySnapshot {
            total_bytes: self.total_bytes,
            used_bytes: self.total_bytes.saturating_sub(self.available_bytes),
            available_bytes: self.available_bytes,
            free_bytes: self.free_bytes,
            cached_bytes: Some(self.cached_bytes),
            buffers_bytes: Some(self.buffers_bytes),
            swap_total_bytes: self.swap_total_bytes,
            swap_used_bytes: self.swap_total_bytes.saturating_sub(self.swap_free_bytes),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    // Sample captured from a real Linux host; see hostmetrics-test-support.
    const PROC_MEMINFO: &str = concat!(
        "MemTotal:       16384000 kB\n",
        "MemFree:         8192000 kB\n",
        "MemAvailable:   12288000 kB\n",
        "Buffers:          131072 kB\n",
        "Cached:          2097152 kB\n",
        "SReclaimable:     524288 kB\n",
        "SwapCached:            0 kB\n",
        "SwapTotal:       2097152 kB\n",
        "SwapFree:        2097152 kB\n",
    );

    #[test]
    fn parses_real_meminfo() {
        let info = MemInfo::parse(PROC_MEMINFO).unwrap();
        assert_eq!(info.total_bytes, 16_384_000 * KIB);
        assert_eq!(info.free_bytes, 8_192_000 * KIB);
        assert_eq!(info.available_bytes, 12_288_000 * KIB);
        assert_eq!(info.buffers_bytes, 131_072 * KIB);
        assert_eq!(info.cached_bytes, (2_097_152 + 524_288) * KIB);
        assert_eq!(info.swap_total_bytes, 2_097_152 * KIB);
        assert_eq!(info.swap_free_bytes, 2_097_152 * KIB);

        let snapshot = info.to_snapshot();
        assert_eq!(snapshot.used_bytes, (16_384_000 - 12_288_000) * KIB);
        assert_eq!(snapshot.swap_used_bytes, 0);
    }

    #[test]
    fn falls_back_to_free_plus_cache_when_available_is_missing() {
        let contents = "MemTotal: 1000 kB\nMemFree: 400 kB\nBuffers: 100 kB\nCached: 200 kB\n";
        let info = MemInfo::parse(contents).unwrap();
        assert_eq!(info.available_bytes, 700 * KIB);
        assert_eq!(info.swap_total_bytes, 0);
    }

    #[test]
    fn rejects_contents_without_total() {
        assert!(MemInfo::parse("MemFree: 400 kB\n").is_none());
        assert!(MemInfo::parse("").is_none());
    }
}
