use std::{io, path::PathBuf};

use thiserror::Error;

/// A file or folder that could not become a book.
#[derive(Debug)]
pub struct Rejected {
    pub path: PathBuf,
    pub reason: IngestError,
}

#[derive(Debug, Error)]
pub enum IngestError {
    #[error("KOReader does not open this kind of file")]
    UnsupportedFormat,
    #[error("the file is empty")]
    Empty,
    #[error("the folder has no books")]
    NoBooks,
    #[error("the name has characters that are not valid Unicode")]
    InvalidName,
    #[error("it cannot be read: {0}")]
    Io(#[from] io::Error),
}
