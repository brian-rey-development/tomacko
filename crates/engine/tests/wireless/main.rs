//! The engine against a simulated device, over real sockets.

#![expect(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a panic is how a test fails"
)]

mod koreader;

use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use inkferry_core::{Failure, Status};
use inkferry_engine::{Engine, EngineConfig, Link, LinkFailure, Snapshot};
use inkferry_storage::{QueueFile, Settings};
use serde_json::json;
use tempfile::TempDir;
use tokio::time::timeout;

use koreader::{Event, KoReader, Profile};

const PATIENCE: Duration = Duration::from_secs(10);

struct Desk {
    engine: Engine,
    folder: TempDir,
}

impl Desk {
    async fn new() -> Self {
        Self::with_config(EngineConfig::default()).await
    }

    async fn with_config(mut config: EngineConfig) -> Self {
        config.settings.port = 0;
        Self {
            engine: Engine::start(config).await.unwrap(),
            folder: tempfile::tempdir().unwrap(),
        }
    }

    async fn add(&self, name: &str, content: impl AsRef<[u8]>) {
        let path = write(self.folder.path(), name, content);
        let rejected = self.engine.add(vec![path]).await;
        assert!(rejected.is_empty(), "{rejected:?}");
    }

    async fn connect(&self, profile: Profile) -> KoReader {
        KoReader::connect(self.engine.snapshot().port, profile).await
    }

    fn statuses(&self) -> Vec<Status> {
        let items = self.engine.snapshot().queue.items().to_vec();
        items.into_iter().map(|item| item.status).collect()
    }

    async fn wait_for(&self, condition: impl FnMut(&Snapshot) -> bool) {
        let mut changes = self.engine.subscribe();
        timeout(PATIENCE, changes.wait_for(condition))
            .await
            .expect("the condition was never met")
            .unwrap();
    }

    async fn wait_until_delivered(&self) {
        self.wait_for(|snapshot| {
            let mut items = snapshot.queue.items().iter();
            items.all(|item| matches!(item.status, Status::Sent | Status::Failed(_)))
        })
        .await;
    }
}

fn write(folder: &Path, name: &str, content: impl AsRef<[u8]>) -> PathBuf {
    let path = folder.join(name);
    fs::write(&path, content).unwrap();
    path
}

fn received(path: &str, content: impl Into<Vec<u8>>) -> Event {
    Event::Received {
        path: path.to_owned(),
        content: content.into(),
    }
}

/// Keeps the device answering while the test looks at the engine.
fn keep_answering(mut device: KoReader) {
    tokio::spawn(async move { while device.next_event().await != Event::Closed {} });
}

#[tokio::test]
async fn delivers_what_was_queued_before_and_after_connecting() {
    let desk = Desk::new().await;
    let large = vec![b'x'; 3 * 1024 * 1024 + 7];
    desk.add("large.txt", &large).await;
    desk.add("small.epub", "[0,{}]").await;

    let mut device = desk.connect(Profile::default()).await;
    assert_eq!(device.next_event().await, received("large.txt", large));
    assert_eq!(device.next_event().await, received("small.epub", "[0,{}]"));

    desk.add("late.txt", "late").await;
    assert_eq!(device.next_event().await, received("late.txt", "late"));
    keep_answering(device);
    desk.wait_until_delivered().await;

    assert_eq!(desk.statuses(), vec![Status::Sent; 3]);
}

#[tokio::test]
async fn a_book_added_at_any_moment_is_noticed() {
    let desk = Desk::new().await;
    keep_answering(desk.connect(Profile::default()).await);

    // Enough for some to arrive right when the session is about to wait.
    for number in 0..1000 {
        let name = format!("{number}.txt");
        desk.add(&name, &name).await;
        desk.wait_until_delivered().await;
        desk.engine.remove_sent();
    }
}

#[tokio::test]
async fn a_failed_book_does_not_stop_the_others() {
    let desk = Desk::new().await;
    desk.add("refused.txt", "refused").await;
    desk.add("unsupported.azw3", "unsupported").await;
    desk.add("deleted.txt", "deleted").await;
    desk.add("replaced.txt", "replaced").await;
    desk.add("good.txt", "good").await;
    fs::remove_file(desk.folder.path().join("deleted.txt")).unwrap();
    write(desk.folder.path(), "replaced.txt", "something else");

    keep_answering(
        desk.connect(Profile {
            refusals: ["No space left on device"].into(),
            ..Profile::default()
        })
        .await,
    );
    desk.wait_until_delivered().await;

    assert_eq!(
        desk.statuses(),
        [
            Status::Failed(Failure::Rejected("No space left on device".to_owned())),
            Status::Failed(Failure::UnsupportedFormat),
            Status::Failed(Failure::Unreadable),
            Status::Failed(Failure::Unreadable),
            Status::Sent,
        ]
    );
}

#[tokio::test]
async fn does_not_overwrite_the_books_of_the_device() {
    let desk = Desk::new().await;
    desk.add("title.txt", "new").await;

    let mut device = desk
        .connect(Profile {
            shelf: vec![json!({"priKey": 1, "lpath": "Title.txt", "uuid": null})],
            ..Profile::default()
        })
        .await;

    assert_eq!(device.next_event().await, received("title (2).txt", "new"));
}

#[tokio::test]
async fn an_interrupted_delivery_starts_over_with_the_next_connection() {
    let desk = Desk::new().await;
    let content = vec![b'x'; 8 * 1024 * 1024];
    desk.add("book.txt", &content).await;

    let mut device = desk
        .connect(Profile {
            is_hanging_up: true,
            ..Profile::default()
        })
        .await;
    assert_eq!(device.next_event().await, Event::Closed);
    drop(device);
    desk.wait_for(|snapshot| {
        snapshot.link
            == Link::Waiting {
                last_failure: Some(LinkFailure::ConnectionLost),
            }
    })
    .await;
    assert_eq!(desk.statuses(), [Status::Pending]);

    let mut device = desk.connect(Profile::default()).await;
    assert_eq!(device.next_event().await, received("book.txt", content));
}

#[tokio::test]
async fn a_new_connection_replaces_the_previous_one() {
    let desk = Desk::new().await;
    let mut stale = desk.connect(Profile::default()).await;
    desk.add("first.txt", "first").await;
    assert_eq!(stale.next_event().await, received("first.txt", "first"));

    let mut current = desk.connect(Profile::default()).await;

    // The first book was never confirmed, so it goes out again.
    assert_eq!(current.next_event().await, received("first.txt", "first"));
    assert_eq!(stale.next_event().await, Event::Closed);
}

#[tokio::test]
async fn only_devices_with_the_password_can_connect() {
    let desk = Desk::with_config(EngineConfig {
        settings: Settings {
            password: Some("secret".to_owned()),
            ..Settings::default()
        },
        queue_file: None,
    })
    .await;
    desk.add("book.txt", "book").await;

    let mut intruder = desk
        .connect(Profile {
            password: Some("guess"),
            ..Profile::default()
        })
        .await;
    assert_eq!(intruder.next_event().await, Event::WrongPassword);
    drop(intruder);
    desk.wait_for(|snapshot| {
        snapshot.link
            == Link::Waiting {
                last_failure: Some(LinkFailure::WrongPassword),
            }
    })
    .await;

    let mut owner = desk
        .connect(Profile {
            password: Some("secret"),
            ..Profile::default()
        })
        .await;
    assert_eq!(owner.next_event().await, received("book.txt", "book"));
}

#[tokio::test]
async fn either_side_can_end_the_session() {
    let desk = Desk::new().await;
    let is_connected = |snapshot: &Snapshot| matches!(snapshot.link, Link::Connected { .. });
    let is_idle = |snapshot: &Snapshot| snapshot.link == Link::Waiting { last_failure: None };

    let mut device = desk.connect(Profile::default()).await;
    let (event, ()) = tokio::join!(device.next_event(), async {
        desk.wait_for(is_connected).await;
        desk.engine.eject();
    });
    assert_eq!(event, Event::Ejected);
    desk.wait_for(is_idle).await;

    desk.add("book.txt", "book").await;
    let mut device = desk.connect(Profile::default()).await;
    device.next_event().await;
    device.confirm_and_disconnect().await;
    desk.wait_for(is_idle).await;
    drop(device);
    assert_eq!(desk.statuses(), [Status::Sent]);
}

#[tokio::test]
async fn the_queue_survives_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let start = || {
        let path = folder.path().join("queue.json");
        Desk::with_config(EngineConfig {
            queue_file: Some(QueueFile::lock(path).unwrap()),
            ..EngineConfig::default()
        })
    };
    let desk = start().await;
    desk.add("book.txt", "book").await;
    let queue = desk.engine.snapshot().queue;
    desk.engine.shutdown().await;
    drop(desk);

    assert_eq!(start().await.engine.snapshot().queue, queue);
}
