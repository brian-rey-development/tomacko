use std::path::PathBuf;

use inkferry_ingest::{Rejected, load, scan};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

use crate::Snapshot;

/// Queues files and folders until told to stop. Every book is published as soon
/// as it is read, so a large folder starts to be delivered right away. Returns
/// what could not be added.
pub(crate) fn add(
    snapshot: &watch::Sender<Snapshot>,
    paths: Vec<PathBuf>,
    stop: &CancellationToken,
) -> Vec<Rejected> {
    let mut rejected = Vec::new();
    for path in scan(paths).take_while(|_| !stop.is_cancelled()) {
        match path.and_then(load) {
            Ok(book) => {
                snapshot.send_if_modified(|snapshot| snapshot.queue.push(book));
            }
            Err(rejection) => rejected.push(rejection),
        }
    }
    rejected
}
