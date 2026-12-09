//! Process collector built on `sysinfo`.

use std::time::Duration;

use hostmetrics_model::{Capability, ProcessInfo, ProcessStatus};
use hostmetrics_plugin_api::{
    CollectContext, CollectError, Collector, CollectorId, CollectorMetadata, SnapshotBuilder,
};
use sysinfo::{
    Pid, ProcessRefreshKind, ProcessStatus as SysinfoStatus, ProcessesToUpdate, System, UpdateKind,
};
use time::OffsetDateTime;

use crate::util::{non_negative, os_string, path_string};

/// Stable identifier of the process collector.
pub const COLLECTOR_ID: &str = "processes";

/// Samples the process table.
pub struct ProcessCollector {
    system: System,
}

impl ProcessCollector {
    /// Creates the collector.
    pub fn new() -> Result<Self, CollectError> {
        let system = System::new()
            .map_err(|error| CollectError::unavailable(format!("process information: {error}")))?;
        Ok(Self { system })
    }
}

impl Collector for ProcessCollector {
    fn metadata(&self) -> CollectorMetadata {
        CollectorMetadata::new(
            CollectorId::new(COLLECTOR_ID),
            env!("CARGO_PKG_VERSION"),
            Duration::from_secs(2),
            &[Capability::Process],
        )
    }

    fn collect(
        &mut self,
        _ctx: &CollectContext<'_>,
        out: &mut SnapshotBuilder,
    ) -> Result<(), CollectError> {
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .with_exe(UpdateKind::OnlyIfNotSet),
        );

        let mut items: Vec<ProcessInfo> =
            self.system.processes().values().map(process_info).collect();
        items.sort_by_key(|process| process.pid);
        out.set_processes(items);
        Ok(())
    }
}

fn process_info(process: &sysinfo::Process) -> ProcessInfo {
    ProcessInfo {
        pid: process.pid().as_u32(),
        parent_pid: process.parent().map(Pid::as_u32),
        name: os_string(process.name()).unwrap_or_else(|| "unknown".to_owned()),
        user: None,
        status: map_status(process.status()),
        cpu_percent: non_negative(process.cpu_usage()),
        memory_bytes: process.memory(),
        virtual_memory_bytes: process.virtual_memory(),
        start_time: to_datetime(process.start_time()),
        run_time_secs: process.run_time(),
        cmdline: None,
        executable: process.exe().and_then(path_string),
        gpu_percent: None,
        gpu_memory_bytes: None,
    }
}

fn map_status(status: SysinfoStatus) -> ProcessStatus {
    match status {
        SysinfoStatus::Run => ProcessStatus::Running,
        SysinfoStatus::Sleep => ProcessStatus::Sleeping,
        SysinfoStatus::Idle => ProcessStatus::Idle,
        SysinfoStatus::UninterruptibleDiskSleep => ProcessStatus::UninterruptibleDiskSleep,
        SysinfoStatus::Stop => ProcessStatus::Stopped,
        SysinfoStatus::Tracing => ProcessStatus::Tracing,
        SysinfoStatus::Zombie => ProcessStatus::Zombie,
        SysinfoStatus::Dead => ProcessStatus::Dead,
        SysinfoStatus::Parked => ProcessStatus::Parked,
        SysinfoStatus::LockBlocked => ProcessStatus::LockBlocked,
        _ => ProcessStatus::Unknown,
    }
}

fn to_datetime(seconds_since_epoch: u64) -> Option<OffsetDateTime> {
    let seconds = i64::try_from(seconds_since_epoch).ok()?;
    OffsetDateTime::from_unix_timestamp(seconds).ok()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use hostmetrics_model::HostInfo;

    use super::*;

    fn context(host: &HostInfo) -> CollectContext<'_> {
        CollectContext {
            now: OffsetDateTime::now_utc(),
            host,
        }
    }

    #[test]
    fn collects_and_sorts_processes() {
        let host = crate::host::detect_host_info();
        let now = OffsetDateTime::now_utc();
        let mut builder = SnapshotBuilder::new(1, now, host.clone());
        let mut collector = ProcessCollector::new().unwrap();

        collector.collect(&context(&host), &mut builder).unwrap();

        let snapshot = builder.build();
        let processes = snapshot.processes.as_ref().unwrap();
        assert!(!processes.items.is_empty());
        assert_eq!(processes.total, processes.items.len());
        assert!(
            processes
                .items
                .windows(2)
                .all(|pair| pair[0].pid <= pair[1].pid)
        );
        assert!(snapshot.validate().is_ok());
    }

    #[test]
    fn maps_sysinfo_statuses() {
        assert_eq!(map_status(SysinfoStatus::Run), ProcessStatus::Running);
        assert_eq!(map_status(SysinfoStatus::Sleep), ProcessStatus::Sleeping);
        assert_eq!(map_status(SysinfoStatus::Zombie), ProcessStatus::Zombie);
        assert_eq!(map_status(SysinfoStatus::Waking), ProcessStatus::Unknown);
    }
}
