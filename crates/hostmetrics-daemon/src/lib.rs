//! Hostmetrics agent library: CLI, configuration and process wiring.
//!
//! `main.rs` is a thin wrapper around [`cli`]. Exposing the library lets
//! integration tests, benchmarks and fuzz targets exercise configuration and
//! CLI parsing without spawning the daemon.

#![forbid(unsafe_code)]

mod admin;
mod app;
mod bootstrap;
pub mod cli;
pub mod config;
mod paths;
mod telemetry;
