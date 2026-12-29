use std::{
    fmt::Display,
    io::{self, Write},
    pin::pin,
};

use inkferry_core::{Failure, QueueItem, Status};
use inkferry_engine::{Link, LinkFailure, Rejected, Snapshot};
use tokio::{select, sync::watch};

/// Prints what happens to the queue, one line per event.
pub(crate) struct Progress {
    link: Link,
    items: Vec<QueueItem>,
}

impl Progress {
    pub(crate) const fn new() -> Self {
        Self {
            link: Link::Waiting { last_failure: None },
            items: Vec::new(),
        }
    }

    /// Prints changes until every file was added and no book is left to
    /// deliver. Returns whether all of them made it to the device.
    pub(crate) async fn follow(
        &mut self,
        mut changes: watch::Receiver<Snapshot>,
        adding: impl Future<Output = Vec<Rejected>>,
    ) -> bool {
        let mut adding = pin!(adding);
        let mut rejected = None;
        while rejected.is_none() || unsent_count(&self.items) > 0 {
            select! {
                outcome = &mut adding, if rejected.is_none() => {
                    print_rejected(&outcome);
                    rejected = Some(outcome);
                }
                change = changes.changed() => {
                    if change.is_err() {
                        break;
                    }
                }
            }
            let snapshot = changes.borrow_and_update().clone();
            self.update(snapshot);
        }
        if self.items.is_empty() {
            print("There is nothing to send.");
            return false;
        }
        let is_sent = |item: &QueueItem| item.status == Status::Sent;
        rejected.is_some_and(|files| files.is_empty()) && self.items.iter().all(is_sent)
    }

    pub(crate) fn is_sending(&self) -> bool {
        self.items
            .iter()
            .any(|item| matches!(item.status, Status::Sending { .. }))
    }

    fn update(&mut self, snapshot: Snapshot) {
        let items = snapshot.queue.items();
        if self.items.is_empty() && !items.is_empty() {
            print_instructions(&snapshot);
        }
        if self.link != snapshot.link {
            print_link(&snapshot.link);
        }
        for (position, item) in items.iter().enumerate() {
            let previous = self.items.get(position).map(|item| &item.status);
            if previous != Some(&item.status) {
                print_item(item);
            }
        }
        self.items = items.to_vec();
        self.link = snapshot.link;
    }
}

/// How many books still have to be delivered.
pub(crate) fn unsent_count(items: &[QueueItem]) -> usize {
    items
        .iter()
        .filter(|item| matches!(item.status, Status::Pending | Status::Sending { .. }))
        .count()
}

/// Prints a line, even if nobody is reading anymore.
pub(crate) fn print(line: impl Display) {
    let _ = writeln!(io::stdout(), "{line}");
}

fn print_rejected(files: &[Rejected]) {
    for file in files {
        print(format_args!(
            "Skipped: {} ({})",
            file.path.display(),
            file.reason
        ));
    }
}

fn print_instructions(snapshot: &Snapshot) {
    let addresses: Vec<_> = snapshot
        .manual_addresses()
        .map(|address| address.to_string())
        .collect();
    if addresses.is_empty() {
        print("This computer is not connected to any network.");
        return;
    }
    print("In KOReader, open Tools > Calibre and tap Connect.");
    let addresses = addresses.join(" or ");
    if snapshot.is_discoverable {
        print(format_args!(
            "If it finds nothing, enter {addresses} as server address."
        ));
    } else {
        print(format_args!(
            "Another program, maybe calibre, is in the way: enter {addresses} as server address."
        ));
    }
}

fn print_link(link: &Link) {
    match link {
        Link::Connected { device, .. } => print(format_args!("Connected to {}.", device.name)),
        Link::Waiting { last_failure } => print(match last_failure {
            Some(LinkFailure::WrongPassword) => "A device has the wrong password.",
            Some(LinkFailure::ConnectionLost) => "Connection lost. Connect again to continue.",
            None => "Disconnected.",
        }),
    }
}

fn print_item(item: &QueueItem) {
    let title = &item.book.metadata.title;
    match &item.status {
        Status::Sent => print(format_args!("Sent: {title}")),
        Status::Failed(failure) => print(format_args!("Failed: {title} ({})", describe(failure))),
        Status::Pending | Status::Sending { .. } => {}
    }
}

fn describe(failure: &Failure) -> &str {
    match failure {
        Failure::UnsupportedFormat => "the device does not open this format",
        Failure::Unreadable => "the file changed or cannot be read",
        Failure::Rejected(reason) => reason,
    }
}
