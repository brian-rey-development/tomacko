use std::{
    fs::{self, File},
    io,
    path::PathBuf,
    sync::Arc,
};

use tomacko_core::Queue;
use tracing::warn;

use crate::{StorageError, file};

/// The queue on disk. It belongs to one process at a time, so two windows never
/// overwrite each other's changes.
#[derive(Debug, Clone)]
pub struct QueueFile {
    path: PathBuf,
    /// Held while any clone exists.
    _lock: Arc<File>,
}

impl QueueFile {
    pub fn lock(path: PathBuf) -> Result<Self, StorageError> {
        let lock_path = path.with_extension("lock");
        let open = || {
            if let Some(folder) = path.parent() {
                fs::create_dir_all(folder)?;
            }
            File::create(&lock_path)
        };
        let lock = open().map_err(file::io_error(&lock_path))?;
        match lock.try_lock() {
            Ok(()) => Ok(Self {
                path,
                _lock: Arc::new(lock),
            }),
            Err(fs::TryLockError::WouldBlock) => Err(StorageError::InUse),
            Err(fs::TryLockError::Error(error)) => Err(file::io_error(&lock_path)(error)),
        }
    }

    /// Reads the queue. A damaged file is set aside to start with an empty one.
    pub fn load(&self) -> Result<Queue, StorageError> {
        match file::load(&self.path, |content| serde_json::from_str(content)) {
            Err(error @ StorageError::Damaged { .. }) => {
                warn!(%error, "starting with an empty queue");
                self.set_aside().map_err(file::io_error(&self.path))?;
                Ok(Queue::default())
            }
            outcome => outcome,
        }
    }

    pub fn save(&self, queue: &Queue) -> Result<(), StorageError> {
        file::save(&self.path, serde_json::to_string(queue))
    }

    fn set_aside(&self) -> io::Result<()> {
        fs::rename(&self.path, self.path.with_extension("damaged.json"))
    }
}

#[cfg(test)]
mod tests {
    use tomacko_core::{Book, BookId, Format, Metadata};

    use super::*;

    #[test]
    fn survives_a_round_trip() {
        let folder = tempfile::tempdir().unwrap();
        let file = QueueFile::lock(folder.path().join("new/queue.json")).unwrap();
        let mut queue = Queue::default();
        queue.push(Book {
            id: BookId::from_sha1([7; 20]),
            path: "book.epub".into(),
            format: Format::Epub,
            size: 1,
            metadata: Metadata::default(),
        });

        assert_eq!(file.load().unwrap(), Queue::default());
        file.save(&queue).unwrap();
        assert_eq!(file.load().unwrap(), queue);
    }

    #[test]
    fn a_damaged_queue_is_set_aside() {
        for content in [b"[{", b"\xff\xfe"] {
            let folder = tempfile::tempdir().unwrap();
            let path = folder.path().join("queue.json");
            fs::write(&path, content).unwrap();

            let queue = QueueFile::lock(path).unwrap().load().unwrap();

            assert_eq!(queue, Queue::default());
            let copy = fs::read(folder.path().join("queue.damaged.json"));
            assert_eq!(copy.unwrap(), content);
        }
    }

    #[test]
    fn only_one_owner_at_a_time() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("queue.json");

        let first = QueueFile::lock(path.clone()).unwrap();
        assert!(matches!(
            QueueFile::lock(path.clone()),
            Err(StorageError::InUse)
        ));
        drop(first);
        assert!(QueueFile::lock(path).is_ok());
    }
}
