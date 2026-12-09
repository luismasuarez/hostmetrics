//! Core orchestration: sampler, collector scheduling and backoff.
//!
//! The sampler owns all collectors on a dedicated OS thread. It runs each
//! collector on its own cadence, isolates panics, backs off failing collectors
//! and publishes immutable snapshots through a `tokio::sync::watch` channel.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod merge;
pub mod sampler;
pub mod schedule;

pub use sampler::{
    CollectorHealth, CollectorStatus, Sampler, SamplerClient, SamplerConfig, SamplerError,
    SamplerHandle, SamplerView, ScheduledCollector,
};
pub use schedule::Backoff;
