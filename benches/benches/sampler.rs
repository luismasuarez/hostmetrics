//! Benchmarks for the sampler's per-tick work: collection, merge and output.

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use hostmetrics_core::merge::merge;
use hostmetrics_model::{
    AppGroup, Capability, CpuCore, CpuSnapshot, HostInfo, MemorySnapshot, ProcessInfo,
    ProcessSnapshot, ProcessStatus, SCHEMA_VERSION, Snapshot,
};
use hostmetrics_plugin_api::{CollectContext, Collector, SnapshotBuilder};
use hostmetrics_test_support::FakeCollector;
use time::OffsetDateTime;

const PROCESS_COUNT: u32 = 500;

fn host() -> HostInfo {
    HostInfo {
        hostname: "bench-host".to_owned(),
        os_name: "Linux".to_owned(),
        os_version: "7.0".to_owned(),
        kernel_version: "7.0.0".to_owned(),
        arch: "x86_64".to_owned(),
        uptime_secs: 86_400,
        boot_time: None,
    }
}

fn now() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(1_700_000_000).unwrap_or(OffsetDateTime::UNIX_EPOCH)
}

fn process(pid: u32) -> ProcessInfo {
    ProcessInfo {
        pid,
        parent_pid: (pid > 1).then_some(1),
        name: format!("worker-{pid}"),
        user: Some("hostmetrics".to_owned()),
        status: ProcessStatus::Sleeping,
        cpu_percent: (pid % 100) as f32 / 10.0,
        memory_bytes: 4 * 1024 * 1024,
        virtual_memory_bytes: 64 * 1024 * 1024,
        start_time: None,
        run_time_secs: 3600,
        cmdline: None,
        executable: Some(format!("/usr/bin/worker-{pid}")),
        gpu_percent: None,
        gpu_memory_bytes: None,
    }
}

fn full_snapshot() -> Snapshot {
    let mut snapshot = Snapshot::empty(1, now(), host());
    snapshot.cpu = Some(CpuSnapshot {
        overall_usage_percent: 22.5,
        per_core: (0..16)
            .map(|id| CpuCore {
                id,
                usage_percent: 20.0,
                frequency_mhz: 3200,
            })
            .collect(),
        load_average: None,
        frequency_mhz: Some(3200),
    });
    snapshot.memory = Some(MemorySnapshot {
        total_bytes: 32 * 1024 * 1024 * 1024,
        used_bytes: 8 * 1024 * 1024 * 1024,
        available_bytes: 24 * 1024 * 1024 * 1024,
        free_bytes: 16 * 1024 * 1024 * 1024,
        cached_bytes: Some(4 * 1024 * 1024 * 1024),
        buffers_bytes: Some(512 * 1024 * 1024),
        swap_total_bytes: 0,
        swap_used_bytes: 0,
    });
    snapshot.processes = Some(ProcessSnapshot::new(
        (1..=PROCESS_COUNT).map(process).collect(),
    ));
    snapshot.apps = (1..=50)
        .map(|id| AppGroup {
            id: format!("app-{id}"),
            name: format!("App {id}"),
            executable: Some(format!("/usr/bin/app-{id}")),
            pids: vec![id],
            process_count: 1,
            cpu_percent: 1.0,
            memory_bytes: 1024 * 1024,
            gpu_percent: None,
        })
        .collect();
    snapshot
}

fn cpu_tick() -> Snapshot {
    let mut snapshot = Snapshot::empty(2, now(), host());
    snapshot.cpu = Some(CpuSnapshot {
        overall_usage_percent: 30.0,
        per_core: (0..16)
            .map(|id| CpuCore {
                id,
                usage_percent: 30.0,
                frequency_mhz: 3200,
            })
            .collect(),
        load_average: None,
        frequency_mhz: Some(3200),
    });
    snapshot
}

fn sampler(criterion: &mut Criterion) {
    criterion.bench_function("merge_cpu_tick_into_full_snapshot", |bencher| {
        bencher.iter_batched(
            || (full_snapshot(), cpu_tick()),
            |(mut target, source)| {
                merge(&mut target, source, &[Capability::Cpu]);
                black_box(target);
            },
            criterion::BatchSize::SmallInput,
        );
    });

    criterion.bench_function("collect_and_merge_cpu_memory", |bencher| {
        let host = host();
        let now = now();
        let mut collector = FakeCollector::new(
            "bench",
            Duration::from_secs(1),
            &[Capability::Cpu, Capability::Memory],
        );
        bencher.iter_batched(
            || {
                let builder = SnapshotBuilder::new(3, now, host.clone());
                let context = CollectContext { now, host: &host };
                (builder, context)
            },
            |(mut builder, context)| {
                collector.collect(&context, &mut builder).ok();
                let source = builder.build();
                let mut target = full_snapshot();
                merge(&mut target, source, &[Capability::Cpu, Capability::Memory]);
                black_box(target);
            },
            criterion::BatchSize::SmallInput,
        );
    });

    criterion.bench_function("serialize_full_snapshot_json", |bencher| {
        let snapshot = full_snapshot();
        assert_eq!(snapshot.schema_version, SCHEMA_VERSION);
        bencher.iter(|| serde_json::to_vec(black_box(&snapshot)));
    });
}

criterion_group!(benches, sampler);
criterion_main!(benches);
