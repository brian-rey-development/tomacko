//! What happens to the books of the queue.

use std::fs;

use serde_json::json;
use tomacko_core::{Failure, Status};
use tomacko_engine::{EngineConfig, Link, LinkFailure};
use tomacko_storage::QueueFile;

use crate::{
    desk::{Desk, keep_answering, received, write},
    koreader::{Event, Profile},
};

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
    desk.add("unsupported.pdf", "unsupported").await;
    desk.add("deleted.txt", "deleted").await;
    desk.add("replaced.txt", "replaced").await;
    desk.add("good.txt", "good").await;
    fs::remove_file(desk.folder.path().join("deleted.txt")).unwrap();
    write(desk.folder.path(), "replaced.txt", "REPLACED");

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
async fn closing_finishes_the_book_being_sent() {
    let desk = Desk::new().await;
    let content = vec![b'x'; 32 * 1024 * 1024];
    desk.add("book.txt", &content).await;
    let mut device = desk.connect(Profile::default()).await;
    let reading =
        tokio::spawn(async move { [device.next_event().await, device.next_event().await] });
    desk.wait_for(|snapshot| snapshot.queue.items()[0].status.is_sending())
        .await;

    desk.engine.shutdown().await;

    assert_eq!(desk.statuses(), [Status::Sent]);
    let expected = [received("book.txt", content), Event::Ejected];
    assert_eq!(reading.await.unwrap(), expected);
}

#[tokio::test]
async fn the_free_space_is_kept_up_to_date() {
    let desk = Desk::new().await;
    desk.add("book.txt", "book").await;
    keep_answering(
        desk.connect(Profile {
            free_bytes: 100,
            ..Profile::default()
        })
        .await,
    );

    desk.wait_for(|snapshot| {
        matches!(&snapshot.link, Link::Connected { device, .. } if device.free_bytes == 96)
    })
    .await;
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
