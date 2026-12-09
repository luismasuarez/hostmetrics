//! Raw Linux fixtures captured from real hosts.
//!
//! The collector parsers are written against these samples, not against
//! idealized documentation.

/// Sample `/proc/meminfo`.
pub const PROC_MEMINFO: &str = include_str!("proc_meminfo.txt");

/// Sample `/proc/diskstats`.
pub const PROC_DISKSTATS: &str = include_str!("proc_diskstats.txt");

/// Sample `/sys/class/power_supply/BAT0/uevent`.
pub const BATTERY_UEVENT: &str = include_str!("battery_uevent.txt");
