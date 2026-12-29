use std::path::PathBuf;

use directories::ProjectDirs;

use crate::StorageError;

/// Where each system keeps the files of an application.
#[derive(Debug, Clone)]
pub struct Location {
    pub settings_file: PathBuf,
    pub queue_file: PathBuf,
}

impl Location {
    pub fn of_current_user() -> Result<Self, StorageError> {
        let folders = ProjectDirs::from("", "", "Inkferry").ok_or(StorageError::NoHomeFolder)?;
        Ok(Self {
            settings_file: folders.config_dir().join("settings.toml"),
            queue_file: folders.data_dir().join("queue.json"),
        })
    }
}
