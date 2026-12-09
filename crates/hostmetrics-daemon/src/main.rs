//! Hostmetrics agent binary.
//!
//! M0 only prints the version. The CLI, configuration, sampler wiring and
//! graceful shutdown land in M1.

#![forbid(unsafe_code)]

fn main() {
    println!(
        "hostmetrics {} (M0 complete; daemon lands in M1)",
        env!("CARGO_PKG_VERSION")
    );
}
