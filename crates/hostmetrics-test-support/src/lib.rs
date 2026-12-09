//! Test doubles and raw fixtures for Hostmetrics.
//!
//! This crate is only used from tests. It depends on the public model and
//! plugin API, so it also acts as a compile-time proof that the SPI is usable
//! from an external crate.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod fake_collector;
pub mod fixtures;

pub use fake_collector::{FakeBehavior, FakeCollector};
