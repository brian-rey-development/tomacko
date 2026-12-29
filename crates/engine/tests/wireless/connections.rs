//! Who is connected, and how that starts and ends.

use tomacko_core::Status;
use tomacko_engine::{EngineConfig, Link, LinkFailure, Snapshot};
use tomacko_storage::Settings;

use crate::{
    desk::{Desk, received},
    koreader::{Event, Profile},
};

#[tokio::test]
async fn a_device_that_comes_back_takes_its_own_place() {
    let desk = Desk::new().await;
    let profile = || Profile {
        store_id: Some("one"),
        ..Profile::default()
    };
    let mut stale = desk.connect(profile()).await;
    desk.add("first.txt", "first").await;
    assert_eq!(stale.next_event().await, received("first.txt", "first"));

    let mut current = desk.connect(profile()).await;

    // The first book was never confirmed, so it goes out again.
    assert_eq!(current.next_event().await, received("first.txt", "first"));
    assert_eq!(stale.next_event().await, Event::Closed);
}

#[tokio::test]
async fn another_device_waits_for_the_current_book() {
    let desk = Desk::new().await;
    let content = vec![b'x'; 8 * 1024 * 1024];
    desk.add("first.txt", &content).await;
    let connect = |store_id| {
        desk.connect(Profile {
            store_id: Some(store_id),
            ..Profile::default()
        })
    };
    let mut first = connect("one").await;
    // Stops answering before it confirms the book.
    assert_eq!(first.next_event().await, received("first.txt", content));
    desk.add("second.txt", "second").await;

    let mut second = connect("two").await;
    let (next, ()) = tokio::join!(second.next_event(), async {
        desk.wait_for(|snapshot| {
            matches!(
                snapshot.link,
                Link::Connected {
                    is_ejecting: true,
                    ..
                }
            )
        })
        .await;
        assert_eq!(first.next_event().await, Event::Ejected);
    });

    assert_eq!(next, received("second.txt", "second"));
    assert_eq!(desk.statuses()[0], Status::Sent);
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
