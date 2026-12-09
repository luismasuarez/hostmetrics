//! Benchmarks for the pure Linux text parsers.

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use hostmetrics_collectors::parsers::{BatteryUevent, MemInfo, parse_diskstats, whole_device};
use hostmetrics_test_support::fixtures;

fn parsers(criterion: &mut Criterion) {
    criterion.bench_function("parse_meminfo", |bencher| {
        bencher.iter(|| MemInfo::parse(black_box(fixtures::PROC_MEMINFO)));
    });

    criterion.bench_function("parse_diskstats", |bencher| {
        bencher.iter(|| parse_diskstats(black_box(fixtures::PROC_DISKSTATS)));
    });

    criterion.bench_function("parse_battery_uevent", |bencher| {
        bencher.iter(|| BatteryUevent::parse(black_box(fixtures::BATTERY_UEVENT)));
    });

    criterion.bench_function("normalize_device_name", |bencher| {
        bencher.iter(|| whole_device(black_box("nvme0n1p3")));
    });
}

criterion_group!(benches, parsers);
criterion_main!(benches);
