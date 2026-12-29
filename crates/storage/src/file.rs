use std::{
    fmt::Display,
    fs,
    io::{self, Write},
    path::Path,
};

use tempfile::NamedTempFile;

use crate::StorageError;

/// Reads and parses a file. A missing one is the same as the default value.
pub(crate) fn load<T: Default, E: Display>(
    path: &Path,
    parse: impl FnOnce(&str) -> Result<T, E>,
) -> Result<T, StorageError> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(T::default()),
        Err(error) => return Err(io_error(path)(error)),
    };
    parse(&content).map_err(|error| damaged(path, &error))
}

/// Replaces a file in one step, so an interruption never leaves half of it. The
/// result is only readable by its owner.
pub(crate) fn save<E: Display>(
    path: &Path,
    content: Result<String, E>,
) -> Result<(), StorageError> {
    let content = content.map_err(|error| damaged(path, &error))?;
    let folder = path.parent().unwrap_or(Path::new("."));
    let write = || {
        fs::create_dir_all(folder)?;
        let mut file = NamedTempFile::new_in(folder)?;
        file.write_all(content.as_bytes())?;
        file.as_file().sync_all()?;
        file.persist(path)?;
        Ok(())
    };
    write().map_err(io_error(path))
}

pub(crate) fn io_error(path: &Path) -> impl FnOnce(io::Error) -> StorageError {
    let path = path.to_owned();
    |source| StorageError::Io { path, source }
}

fn damaged(path: &Path, reason: &impl Display) -> StorageError {
    StorageError::Damaged {
        path: path.to_owned(),
        reason: reason.to_string(),
    }
}
