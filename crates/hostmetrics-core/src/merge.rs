//! Merges a collector's partial snapshot into the accumulated snapshot.

use hostmetrics_model::{Capability, Snapshot};

/// Copies the sections a collector declared into `target`.
///
/// Collectors may run on different cadences, so a CPU tick must not erase the
/// process list produced by an earlier process tick. Sections are selected by
/// the collector's declared capabilities instead of by inspecting the payload;
/// an empty vector still means "this collector found none".
pub(crate) fn merge(target: &mut Snapshot, mut source: Snapshot, capabilities: &[Capability]) {
    target.snapshot_id = source.snapshot_id;
    target.captured_at = source.captured_at;

    for capability in capabilities {
        match capability {
            Capability::HostInfo => target.host = source.host.clone(),
            Capability::Cpu => {
                if source.cpu.is_some() {
                    target.cpu = source.cpu.take();
                }
            }
            Capability::Memory => {
                if source.memory.is_some() {
                    target.memory = source.memory.take();
                }
            }
            Capability::Gpu => target.gpus = std::mem::take(&mut source.gpus),
            Capability::Network => target.networks = std::mem::take(&mut source.networks),
            Capability::Disk => target.disks = std::mem::take(&mut source.disks),
            Capability::Battery => target.batteries = std::mem::take(&mut source.batteries),
            Capability::Component => target.components = std::mem::take(&mut source.components),
            Capability::Process => {
                if source.processes.is_some() {
                    target.processes = source.processes.take();
                }
            }
            Capability::App => target.apps = std::mem::take(&mut source.apps),
            Capability::Control => {}
        }
    }

    for (key, value) in std::mem::take(&mut source.extensions) {
        target.extensions.insert(key, value);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use hostmetrics_model::{
        CpuCore, CpuSnapshot, HostInfo, MemorySnapshot, ProcessInfo, ProcessStatus, Snapshot,
    };
    use time::OffsetDateTime;

    use super::*;

    fn host() -> HostInfo {
        HostInfo {
            hostname: "test-host".to_owned(),
            os_name: "Linux".to_owned(),
            os_version: "7.0".to_owned(),
            kernel_version: "7.0.0".to_owned(),
            arch: "x86_64".to_owned(),
            uptime_secs: 3600,
            boot_time: None,
        }
    }

    fn now() -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap()
    }

    fn cpu(usage: f32) -> CpuSnapshot {
        CpuSnapshot {
            overall_usage_percent: usage,
            per_core: vec![CpuCore {
                id: 0,
                usage_percent: usage,
                frequency_mhz: 1000,
            }],
            load_average: None,
            frequency_mhz: Some(1000),
        }
    }

    #[test]
    fn replaces_only_declared_sections() {
        let mut target = Snapshot::empty(1, now(), host());
        target.cpu = Some(cpu(10.0));
        target.memory = Some(MemorySnapshot {
            total_bytes: 1024,
            used_bytes: 512,
            available_bytes: 512,
            free_bytes: 256,
            cached_bytes: None,
            buffers_bytes: None,
            swap_total_bytes: 0,
            swap_used_bytes: 0,
        });
        target.processes = Some(hostmetrics_model::ProcessSnapshot::new(vec![ProcessInfo {
            pid: 1,
            parent_pid: None,
            name: "init".to_owned(),
            user: None,
            status: ProcessStatus::Sleeping,
            cpu_percent: 0.0,
            memory_bytes: 0,
            virtual_memory_bytes: 0,
            start_time: None,
            run_time_secs: 1,
            cmdline: None,
            executable: None,
            gpu_percent: None,
            gpu_memory_bytes: None,
        }]));

        let mut source = Snapshot::empty(2, now(), host());
        source.cpu = Some(cpu(90.0));
        source.memory = Some(MemorySnapshot {
            total_bytes: 2048,
            used_bytes: 1,
            available_bytes: 2047,
            free_bytes: 2047,
            cached_bytes: None,
            buffers_bytes: None,
            swap_total_bytes: 0,
            swap_used_bytes: 0,
        });

        merge(&mut target, source, &[Capability::Cpu]);

        assert_eq!(target.snapshot_id, 2);
        assert_eq!(target.cpu.as_ref().unwrap().overall_usage_percent, 90.0);
        assert_eq!(target.memory.as_ref().unwrap().total_bytes, 1024);
        assert!(target.processes.is_some());
    }

    #[test]
    fn empty_vectors_clear_the_section() {
        let mut target = Snapshot::empty(1, now(), host());
        target.gpus.push(hostmetrics_model::GpuSnapshot {
            id: "gpu0".to_owned(),
            vendor: None,
            model: None,
            pci_id: None,
            usage_percent: None,
            memory_used_bytes: None,
            memory_total_bytes: None,
            temperature_celsius: None,
            power_watts: None,
        });
        let source = Snapshot::empty(2, now(), host());

        merge(&mut target, source, &[Capability::Gpu]);

        assert!(target.gpus.is_empty());
    }

    #[test]
    fn merges_apps_only_when_the_capability_is_declared() {
        let mut target = Snapshot::empty(1, now(), host());
        let mut source = Snapshot::empty(2, now(), host());
        source.apps.push(hostmetrics_model::AppGroup {
            id: "demo".to_owned(),
            name: "demo".to_owned(),
            executable: None,
            pids: vec![7],
            process_count: 1,
            cpu_percent: 1.0,
            memory_bytes: 2,
            gpu_percent: None,
        });

        merge(&mut target, source.clone(), &[Capability::Process]);
        assert!(target.apps.is_empty());

        merge(&mut target, source, &[Capability::App]);
        assert_eq!(target.apps.len(), 1);
        assert_eq!(target.apps[0].id, "demo");
    }
}
