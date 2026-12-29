use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProtocolError {
    #[error("the frame does not start with a valid length")]
    InvalidLength,
    #[error("the frame announces {0} bytes, more than the protocol allows")]
    FrameTooLarge(usize),
    #[error("the frame carries unexpected JSON: {0}")]
    InvalidJson(#[from] serde_json::Error),
}
