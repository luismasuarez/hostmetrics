#![no_main]

use hostmetrics_model::Snapshot;
use hostmetrics_server::handlers::PairRequest;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(request) = serde_json::from_slice::<PairRequest>(data) {
        let _ = (request.code, request.device_name);
    }
    if let Ok(snapshot) = serde_json::from_slice::<Snapshot>(data) {
        let _ = snapshot.validate();
    }
});
