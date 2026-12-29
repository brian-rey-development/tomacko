//! An engine with a folder of books, and what the tests need to look at it.

use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use tempfile::TempDir;
use tokio::time::timeout;
use tomacko_core::Status;
use tomacko_engine::{Engine, EngineConfig, Snapshot};

use crate::koreader::{Event, KoReader, Profile};

const PATIENCE: Duration = Duration::from_secs(10);

pub(crate) struct Desk {
    pub(crate) engine: Engine,
    pub(crate) folder: TempDir,
}

impl Desk {
    pub(crate) async fn new() -> Self {
        Self::with_config(EngineConfig::default()).await
    }

    pub(crate) async fn with_config(mut config: EngineConfig) -> Self {
        config.settings.port = 0;
        Self {
            engine: Engine::start(config).await.unwrap(),
            folder: tempfile::tempdir().unwrap(),
        }
    }

    pub(crate) async fn add(&self, name: &str, content: impl AsRef<[u8]>) {
        let path = write(self.folder.path(), name, content);
        let rejected = self.engine.add(vec![path]).await;
        assert!(rejected.is_empty(), "{rejected:?}");
    }

    pub(crate) async fn connect(&self, profile: Profile) -> KoReader {
        KoReader::connect(self.engine.snapshot().port, profile).await
    }

    pub(crate) fn statuses(&self) -> Vec<Status> {
        let items = self.engine.snapshot().queue.items().to_vec();
        items.into_iter().map(|item| item.status).collect()
    }

    pub(crate) async fn wait_for(&self, condition: impl FnMut(&Snapshot) -> bool) {
        let mut changes = self.engine.subscribe();
        timeout(PATIENCE, changes.wait_for(condition))
            .await
            .expect("the condition was never met")
            .unwrap();
    }

    pub(crate) async fn wait_until_delivered(&self) {
        self.wait_for(|snapshot| {
            let mut items = snapshot.queue.items().iter();
            items.all(|item| matches!(item.status, Status::Sent | Status::Failed(_)))
        })
        .await;
    }
}

pub(crate) fn write(folder: &Path, name: &str, content: impl AsRef<[u8]>) -> PathBuf {
    let path = folder.join(name);
    fs::write(&path, content).unwrap();
    path
}

pub(crate) fn received(path: &str, content: impl Into<Vec<u8>>) -> Event {
    Event::Received {
        path: path.to_owned(),
        content: content.into(),
    }
}

/// Keeps the device answering while the test looks at the engine.
pub(crate) fn keep_answering(mut device: KoReader) {
    tokio::spawn(async move { while device.next_event().await != Event::Closed {} });
}
