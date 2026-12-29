use inkferry_core::Queue;
use inkferry_storage::QueueFile;
use tokio::{sync::watch, task::spawn_blocking};
use tokio_util::sync::CancellationToken;
use tracing::error;

use crate::Snapshot;

/// Saves the queue every time it changes, until told to stop. Progress does not
/// count as a change, since an interrupted delivery starts over.
pub(crate) async fn save_changes(
    file: QueueFile,
    mut saved: Queue,
    mut changes: watch::Receiver<Snapshot>,
    stop: CancellationToken,
) {
    loop {
        let is_last = stop
            .run_until_cancelled(changes.changed())
            .await
            .is_none_or(|change| change.is_err());
        let mut queue = changes.borrow_and_update().queue.clone();
        queue.release_interrupted();
        if queue != saved && save(file.clone(), queue.clone()).await {
            saved = queue;
        }
        if is_last {
            return;
        }
    }
}

/// Returns whether it was saved. If not, the next change tries again.
async fn save(file: QueueFile, queue: Queue) -> bool {
    match spawn_blocking(move || file.save(&queue)).await {
        Ok(Ok(())) => return true,
        Ok(Err(error)) => error!(%error, "cannot save the queue"),
        Err(error) => error!(%error, "saving the queue crashed"),
    }
    false
}
