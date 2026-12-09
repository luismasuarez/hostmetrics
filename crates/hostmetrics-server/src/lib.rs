//! HTTP API, bearer authentication and TLS for Hostmetrics.
//!
//! The server is transport and policy only: metrics come from
//! `hostmetrics-core`, credentials from `hostmetrics-auth` and durable state
//! from `hostmetrics-storage`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod auth;
pub mod error;
pub mod handlers;
pub mod openapi;
pub mod request;
pub mod router;
pub mod state;
pub mod tls;

pub use error::{ApiError, ProblemDetails};
pub use openapi::document_json;
pub use router::router;
pub use state::AppState;
pub use tls::{TlsError, TlsIdentity};
