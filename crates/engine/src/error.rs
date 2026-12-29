use std::io;

use inkferry_protocol::{Opcode, ProtocolError};
use inkferry_storage::StorageError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("cannot listen on port {port} or the ones after it: {source}")]
    NoPort { port: u16, source: io::Error },
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// Why a conversation with a device ended early.
#[derive(Debug, Error)]
pub(crate) enum SessionError {
    #[error("the device said goodbye")]
    Goodbye,
    #[error("the device hung up")]
    HungUp,
    #[error("the device stopped responding")]
    TimedOut,
    #[error("the device does not have the right password")]
    WrongPassword,
    #[error("the device refused the request: {0}")]
    Rejected(String),
    #[error("unexpected reply from the device: {0:?}")]
    UnexpectedReply(Opcode),
    #[error("the device claims to have {0} books")]
    TooManyBooks(usize),
    #[error(transparent)]
    Protocol(#[from] ProtocolError),
    #[error(transparent)]
    Io(#[from] io::Error),
}
