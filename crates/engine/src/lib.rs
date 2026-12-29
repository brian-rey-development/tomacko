//! The wireless server. An [`Engine`] receives commands and publishes a
//! [`Snapshot`] with everything a frontend needs to show.

mod engine;
mod error;
mod intake;
mod persistence;
mod server;
mod snapshot;

pub use engine::{Engine, EngineConfig};
pub use error::EngineError;
pub use inkferry_ingest::{IngestError, Rejected};
pub use snapshot::{Device, Link, LinkFailure, Snapshot};
