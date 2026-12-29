use std::{io, sync::Arc, time::Duration};

use tokio::{
    fs::File,
    select,
    sync::watch,
    task::spawn_blocking,
    time::{sleep_until, timeout},
};
use tomacko_core::{Book, Failure, Status};
use tomacko_ingest::identify;
use tomacko_protocol::{BookMetadata, GetFreeSpace, Noop, SendBook};
use tracing::{info, warn};

use super::handshake::Peer;
use crate::{Link, LinkFailure, Snapshot, error::SessionError};

/// `KOReader` gives up on a server that stays silent for five minutes.
const KEEP_ALIVE: Duration = Duration::from_secs(60);

/// How long to wait for the answer to a goodbye.
const GOODBYE_TIMEOUT: Duration = Duration::from_secs(3);

/// A connected device. Creating a session marks the link as connected. Dropping
/// it marks the link as waiting and returns the unfinished book to the queue.
pub(crate) struct Session {
    peer: Peer,
    snapshot: watch::Sender<Snapshot>,
    failure: Option<LinkFailure>,
}

impl Session {
    pub(crate) fn new(peer: Peer, snapshot: watch::Sender<Snapshot>) -> Self {
        info!(device = peer.device.name, "connected");
        snapshot.send_modify(|snapshot| {
            snapshot.link = Link::Connected {
                device: peer.device.clone(),
                is_ejecting: false,
            };
        });
        Self {
            peer,
            snapshot,
            failure: None,
        }
    }

    pub(crate) async fn run(mut self) {
        match self.serve().await {
            Ok(()) | Err(SessionError::Goodbye) => info!("disconnected"),
            Err(error) => {
                warn!(%error, "connection lost");
                self.failure = Some(LinkFailure::ConnectionLost);
            }
        }
    }

    /// Delivers books until the device leaves or is asked to.
    async fn serve(&mut self) -> Result<(), SessionError> {
        let mut changes = self.snapshot.subscribe();
        loop {
            // Whatever changes from here on wakes up the wait below.
            changes.mark_unchanged();
            self.deliver_pending().await?;
            if changes.borrow().is_ejecting() {
                let goodbye = self.peer.connection.call(&Noop { ejecting: true });
                // The session is over, whether the device answers or not.
                let _ = timeout(GOODBYE_TIMEOUT, goodbye).await;
                return Ok(());
            }
            let keep_alive_at = self.peer.connection.last_activity() + KEEP_ALIVE;
            select! {
                // The sender lives in `self`, so this can only mean a change.
                _ = changes.changed() => {}
                message = self.peer.connection.receive() => {
                    return match message {
                        // The device only speaks first to say goodbye.
                        Ok(_) | Err(SessionError::HungUp) => Ok(()),
                        Err(error) => Err(error),
                    };
                }
                () = sleep_until(keep_alive_at) => {
                    self.peer.connection.call(&Noop { ejecting: false }).await?;
                }
            }
        }
    }

    async fn deliver_pending(&mut self) -> Result<(), SessionError> {
        let mut position = 0;
        while let Some((book, pending)) = self.claim_next() {
            let status = match self.deliver(&book, position, position + pending).await {
                Ok(status) => status,
                Err(SessionError::Rejected(reason)) => Status::Failed(Failure::Rejected(reason)),
                Err(error) => return Err(error),
            };
            info!(title = book.metadata.title, ?status, "delivery finished");
            set_status(&self.snapshot, &book, status);
            position += 1;
        }
        Ok(())
    }

    /// Takes the next book along with how many were pending, unless the session
    /// has to end.
    fn claim_next(&self) -> Option<(Arc<Book>, usize)> {
        let mut claimed = None;
        self.snapshot.send_if_modified(|snapshot| {
            if !snapshot.is_ejecting() {
                let pending = snapshot.queue.pending_count();
                claimed = snapshot.queue.claim_next().map(|book| (book, pending));
            }
            claimed.is_some()
        });
        claimed
    }

    async fn deliver(
        &mut self,
        book: &Book,
        this_book: usize,
        total_books: usize,
    ) -> Result<Status, SessionError> {
        if !self.peer.formats.contains(&book.format) {
            return Ok(Status::Failed(Failure::UnsupportedFormat));
        }
        let file = match open(book).await {
            Ok(file) => file,
            Err(error) => {
                warn!(path = %book.path.display(), %error, "cannot send the file");
                return Ok(Status::Failed(Failure::Unreadable));
            }
        };
        let length = book.size;
        let path = self.peer.shelf.path_for(book);
        self.peer
            .connection
            .call(&SendBook {
                lpath: &path,
                length,
                this_book,
                total_books,
                metadata: describe(book, &path),
            })
            .await?;
        let snapshot = &self.snapshot;
        let is_whole = self
            .peer
            .connection
            .send_file(file, length, |sent| {
                let percent = u8::try_from(sent * 100 / length).unwrap_or(100);
                set_status(snapshot, book, Status::Sending { percent });
            })
            .await?;
        // The device answers this once it has written the whole book.
        let space = self.peer.connection.call(&GetFreeSpace {}).await?;
        self.snapshot
            .send_if_modified(|snapshot| snapshot.set_free_bytes(space.bytes));
        self.peer.shelf.insert(path, Some(book.id));
        Ok(if is_whole {
            Status::Sent
        } else {
            Status::Failed(Failure::Unreadable)
        })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.snapshot.send_modify(|snapshot| {
            snapshot.queue.release_interrupted();
            snapshot.link = Link::Waiting {
                last_failure: self.failure,
            };
        });
    }
}

fn set_status(snapshot: &watch::Sender<Snapshot>, book: &Book, status: Status) {
    snapshot.send_if_modified(|snapshot| snapshot.queue.set_status(book.id, status));
}

/// Opens a book, unless another file has taken its place.
async fn open(book: &Book) -> io::Result<File> {
    let path = book.path.clone();
    let id = spawn_blocking(move || identify(&path)).await??;
    if id != book.id {
        return Err(io::Error::other("its content has changed"));
    }
    File::open(&book.path).await
}

fn describe<'a>(book: &'a Book, path: &'a str) -> BookMetadata<'a> {
    let series = book.metadata.series.as_ref();
    BookMetadata {
        uuid: book.id.to_string(),
        lpath: path,
        title: &book.metadata.title,
        authors: &book.metadata.authors,
        tags: &book.metadata.tags,
        series: series.map(|series| series.name.as_str()),
        // `KOReader` cannot show a series without a number.
        series_index: series.map(|series| series.index.unwrap_or(1.0)),
        size: book.size,
    }
}
