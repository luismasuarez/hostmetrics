//! Storage adapters: redb repositories and the audit log.
//!
//! The redb database holds paired devices, token digests, the active pairing
//! record and small metadata values. The audit log is a separate JSON Lines
//! file so operators can ship it without opening the database.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod audit;
pub mod error;
pub mod redb_store;

pub use audit::{AuditEvent, AuditLog};
pub use error::StorageError;
pub use redb_store::RedbStore;
