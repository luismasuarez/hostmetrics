#![no_main]

use hostmetrics_daemon::config::Config;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(contents) = std::str::from_utf8(data) else {
        return;
    };
    if let Ok(config) = toml::from_str::<Config>(contents) {
        let _ = config.validate();
        let _ = config.bind_address();
        let _ = config.tls_dir();
        let _ = config.database_path();
        let _ = config.audit_path();
        let _ = config.socket_path();
    }
});
