#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let contents = String::from_utf8_lossy(data);
    let stats = hostmetrics_collectors::parsers::parse_diskstats(&contents);
    for stat in stats.values() {
        let _ = stat.read_bytes();
        let _ = stat.written_bytes();
    }
});
