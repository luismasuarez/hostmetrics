//! Process collector built on `sysinfo`.
//!
//! The same sweep feeds the process list and the application grouping so the
//! sampler never duplicates the (expensive) process table.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use hostmetrics_model::{AppGroup, Capability, ProcessInfo, ProcessStatus};
use hostmetrics_plugin_api::{
    CollectContext, CollectError, Collector, CollectorId, CollectorMetadata, SnapshotBuilder,
};
use sysinfo::{
    Pid, ProcessRefreshKind, ProcessStatus as SysinfoStatus, ProcessesToUpdate, System, UpdateKind,
    Users,
};
use time::OffsetDateTime;

use crate::privacy::Privacy;
use crate::util::{non_negative, os_string, path_string, percentage};

/// Stable identifier of the process collector.
pub const COLLECTOR_ID: &str = "processes";

const PROCESS_CAPABILITIES: &[Capability] = &[Capability::Process];
const PROCESS_AND_APP_CAPABILITIES: &[Capability] = &[Capability::Process, Capability::App];

/// Samples the process table and, optionally, groups processes into apps.
pub struct ProcessCollector {
    system: System,
    users: Option<Users>,
    privacy: Privacy,
    include_apps: bool,
}

impl ProcessCollector {
    /// Creates the collector with applications grouped by default.
    pub fn new() -> Result<Self, CollectError> {
        let system = System::new()
            .map_err(|error| CollectError::unavailable(format!("process information: {error}")))?;
        Ok(Self {
            system,
            users: None,
            privacy: Privacy::default(),
            include_apps: true,
        })
    }

    /// Applies the privacy policy.
    pub fn with_privacy(mut self, privacy: Privacy) -> Self {
        self.privacy = privacy;
        self
    }

    /// Enables or disables application aggregation.
    pub fn with_apps(mut self, include_apps: bool) -> Self {
        self.include_apps = include_apps;
        self
    }
}

impl Collector for ProcessCollector {
    fn metadata(&self) -> CollectorMetadata {
        let capabilities = if self.include_apps {
            PROCESS_AND_APP_CAPABILITIES
        } else {
            PROCESS_CAPABILITIES
        };
        CollectorMetadata::new(
            CollectorId::new(COLLECTOR_ID),
            env!("CARGO_PKG_VERSION"),
            Duration::from_secs(2),
            capabilities,
        )
    }

    fn collect(
        &mut self,
        _ctx: &CollectContext<'_>,
        out: &mut SnapshotBuilder,
    ) -> Result<(), CollectError> {
        let process_refresh = ProcessRefreshKind::nothing()
            .with_cpu()
            .with_memory()
            .with_exe(UpdateKind::OnlyIfNotSet)
            .with_cmd(if self.privacy.redact_cmdline {
                UpdateKind::Never
            } else {
                UpdateKind::OnlyIfNotSet
            })
            .with_user(if self.privacy.redact_users {
                UpdateKind::Never
            } else {
                UpdateKind::OnlyIfNotSet
            });
        self.system
            .refresh_processes_specifics(ProcessesToUpdate::All, true, process_refresh);

        if !self.privacy.redact_users && self.users.is_none() {
            self.users = Users::new_with_refreshed_list().ok();
        }
        let users = self.users.as_ref();

        let mut items: Vec<ProcessInfo> = self
            .system
            .processes()
            .values()
            .map(|process| process_info(process, &self.privacy, users))
            .collect();
        items.sort_by_key(|process| process.pid);

        if self.include_apps {
            out.set_apps(group_apps(&items));
        }
        out.set_processes(items);
        Ok(())
    }
}

fn process_info(
    process: &sysinfo::Process,
    privacy: &Privacy,
    users: Option<&Users>,
) -> ProcessInfo {
    let user = if privacy.redact_users {
        None
    } else {
        process
            .user_id()
            .and_then(|uid| users.and_then(|users| users.get_user_by_id(uid)))
            .map(|user| user.name().to_owned())
    };
    let cmdline = if privacy.redact_cmdline {
        None
    } else {
        join_cmdline(process.cmd())
    };
    let mut info = ProcessInfo {
        pid: process.pid().as_u32(),
        parent_pid: process.parent().map(Pid::as_u32),
        name: os_string(process.name()).unwrap_or_else(|| "unknown".to_owned()),
        user,
        status: map_status(process.status()),
        cpu_percent: non_negative(process.cpu_usage()),
        memory_bytes: process.memory(),
        virtual_memory_bytes: process.virtual_memory(),
        start_time: to_datetime(process.start_time()),
        run_time_secs: process.run_time(),
        cmdline,
        executable: process.exe().and_then(path_string),
        gpu_percent: None,
        gpu_memory_bytes: None,
    };
    redact_process(&mut info, privacy);
    info
}

fn redact_process(info: &mut ProcessInfo, privacy: &Privacy) {
    if privacy.redact_cmdline {
        info.cmdline = None;
    }
    if privacy.redact_users {
        info.user = None;
    }
}

fn join_cmdline(parts: &[OsString]) -> Option<String> {
    let joined = parts
        .iter()
        .map(|part| part.to_string_lossy())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if joined.is_empty() {
        None
    } else {
        Some(joined)
    }
}

fn group_apps(processes: &[ProcessInfo]) -> Vec<AppGroup> {
    let mut groups: BTreeMap<String, AppGroup> = BTreeMap::new();

    for process in processes {
        let key = process
            .executable
            .as_ref()
            .filter(|executable| !executable.is_empty())
            .cloned()
            .unwrap_or_else(|| process.name.to_lowercase());
        if key.is_empty() {
            continue;
        }

        let group = groups.entry(key.clone()).or_insert_with(|| AppGroup {
            id: key.clone(),
            name: display_name(&key, &process.name),
            executable: process.executable.clone(),
            pids: Vec::new(),
            process_count: 0,
            cpu_percent: 0.0,
            memory_bytes: 0,
            gpu_percent: None,
        });
        group.pids.push(process.pid);
        group.cpu_percent += process.cpu_percent;
        group.memory_bytes = group.memory_bytes.saturating_add(process.memory_bytes);
        if let Some(gpu) = process.gpu_percent {
            group.gpu_percent = Some(group.gpu_percent.unwrap_or(0.0) + gpu);
        }
    }

    let mut apps: Vec<AppGroup> = groups
        .into_values()
        .map(|mut app| {
            app.pids.sort_unstable();
            app.pids.dedup();
            app.process_count = app.pids.len();
            app.cpu_percent = non_negative(app.cpu_percent);
            app.gpu_percent = app.gpu_percent.map(percentage);
            app
        })
        .collect();

    apps.sort_by(|left, right| {
        right
            .cpu_percent
            .total_cmp(&left.cpu_percent)
            .then_with(|| right.memory_bytes.cmp(&left.memory_bytes))
            .then_with(|| left.id.cmp(&right.id))
    });
    apps
}

fn display_name(key: &str, process_name: &str) -> String {
    if key.contains('/') {
        Path::new(key)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| key.to_owned())
    } else {
        process_name.to_owned()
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

    fn process(
        pid: u32,
        name: &str,
        executable: Option<&str>,
        cpu: f32,
        memory: u64,
    ) -> ProcessInfo {
        ProcessInfo {
            pid,
            parent_pid: None,
            name: name.to_owned(),
            user: Some("alice".to_owned()),
            status: ProcessStatus::Sleeping,
            cpu_percent: cpu,
            memory_bytes: memory,
            virtual_memory_bytes: 0,
            start_time: None,
            run_time_secs: 1,
            cmdline: Some("secret --token abc".to_owned()),
            executable: executable.map(str::to_owned),
            gpu_percent: None,
            gpu_memory_bytes: None,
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
        assert!(
            processes
                .items
                .iter()
                .all(|process| process.cmdline.is_none() && process.user.is_none())
        );
        assert!(!snapshot.apps.is_empty());
        assert!(snapshot.validate().is_ok());
    }

    #[test]
    fn maps_sysinfo_statuses() {
        assert_eq!(map_status(SysinfoStatus::Run), ProcessStatus::Running);
        assert_eq!(map_status(SysinfoStatus::Sleep), ProcessStatus::Sleeping);
        assert_eq!(map_status(SysinfoStatus::Zombie), ProcessStatus::Zombie);
        assert_eq!(map_status(SysinfoStatus::Waking), ProcessStatus::Unknown);
    }

    #[test]
    fn redaction_hides_personal_fields() {
        let mut info = process(1, "demo", Some("/usr/bin/demo"), 1.0, 10);
        redact_process(&mut info, &Privacy::default());
        assert!(info.cmdline.is_none());
        assert!(info.user.is_none());

        let mut info = process(1, "demo", Some("/usr/bin/demo"), 1.0, 10);
        redact_process(
            &mut info,
            &Privacy {
                redact_cmdline: false,
                redact_users: false,
                redact_ips: false,
                redact_macs: false,
            },
        );
        assert!(info.cmdline.is_some());
        assert!(info.user.is_some());
    }

    #[test]
    fn joins_command_lines() {
        let parts = [OsString::from("/usr/bin/demo"), OsString::from("--verbose")];
        assert_eq!(
            join_cmdline(&parts).as_deref(),
            Some("/usr/bin/demo --verbose")
        );
        assert!(join_cmdline(&[]).is_none());
    }

    #[test]
    fn groups_by_executable_and_sorts_by_cpu() {
        let items = vec![
            process(30, "worker-b", Some("/opt/worker"), 5.0, 100),
            process(10, "worker-a", Some("/opt/worker"), 10.0, 200),
            process(20, "shell", Some("/usr/bin/sh"), 1.0, 50),
            process(40, "orphan", None, 20.0, 10),
        ];

        let apps = group_apps(&items);

        assert_eq!(apps.len(), 3);
        assert_eq!(apps[0].id, "orphan");
        assert_eq!(apps[0].name, "orphan");
        assert_eq!(apps[1].id, "/opt/worker");
        assert_eq!(apps[1].name, "worker");
        assert_eq!(apps[1].process_count, 2);
        assert_eq!(apps[1].pids, vec![10, 30]);
        assert!((apps[1].cpu_percent - 15.0).abs() < f32::EPSILON);
        assert_eq!(apps[1].memory_bytes, 300);
        assert_eq!(apps[2].id, "/usr/bin/sh");
    }
}
