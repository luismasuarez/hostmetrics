//! Stable extension points for Hostmetrics collectors.
//!
//! A collector is a Rust type that implements [`Collector`]. Built-in collectors
//! are registered explicitly by the daemon; external collectors can be added as
//! separate crates in the workspace or as path dependencies.
//!
//! The API follows semantic versioning. [`PLUGIN_API_VERSION`] is the runtime
//! guard for future dynamic plugins; compile-time plugins are protected by
//! Cargo's own version resolution.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod builder;
pub mod collector;
pub mod error;
pub mod metadata;
pub mod version;

pub use builder::SnapshotBuilder;
pub use collector::{CollectContext, Collector};
pub use error::CollectError;
pub use metadata::{CollectorId, CollectorMetadata};
pub use version::PLUGIN_API_VERSION;
