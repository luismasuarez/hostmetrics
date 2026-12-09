#![no_main]

use hostmetrics_auth::pairing::{PairingCode, compute_hmac, verify_hmac};
use libfuzzer_sys::fuzz_target;

const KEY: [u8; 32] = [0x42; 32];

fuzz_target!(|data: &[u8]| {
    let Ok(input) = std::str::from_utf8(data) else {
        return;
    };
    let Some(code) = PairingCode::parse(input) else {
        return;
    };

    let _ = code.formatted();
    if let Ok(digest) = compute_hmac(&KEY, &code) {
        let _ = verify_hmac(&KEY, &code, &digest);
    }
    // Arbitrary expected bytes must be rejected, never panic.
    let _ = verify_hmac(&KEY, &code, data);
});
