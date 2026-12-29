use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{StorageError, file};

const DEFAULT_PORT: u16 = 9090;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// The first TCP port to try.
    pub port: u16,
    /// Must match the one set in `KOReader`. Without it, any device can connect.
    pub password: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            password: None,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Result<Self, StorageError> {
        file::load(path, |content| toml::from_str(content))
    }

    pub fn save(&self, path: &Path) -> Result<(), StorageError> {
        file::save(path, toml::to_string(self))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn survives_a_round_trip() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("new/settings.toml");
        let settings = Settings {
            port: 9100,
            password: Some("secret".to_owned()),
        };

        assert_eq!(Settings::load(&path).unwrap(), Settings::default());
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), settings);
    }

    #[test]
    fn a_damaged_file_is_reported_and_kept() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.toml");

        // A misspelled password must not leave the server open to anyone.
        for content in ["port = 'x'", "pasword = 'secret'"] {
            fs::write(&path, content).unwrap();
            assert!(matches!(
                Settings::load(&path),
                Err(StorageError::Damaged { .. })
            ));
            assert_eq!(fs::read_to_string(&path).unwrap(), content);
        }
    }
}
