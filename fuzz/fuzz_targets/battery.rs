#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let contents = String::from_utf8_lossy(data);
    if let Some(battery) = hostmetrics_collectors::parsers::BatteryUevent::parse(&contents) {
        let _ = battery.is_battery();
        let _ = battery.to_snapshot();
    }
});
