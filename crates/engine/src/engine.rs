use std::path::PathBuf;

use inkferry_core::{BookId, Queue};
use inkferry_ingest::Rejected;
use inkferry_storage::{QueueFile, Settings};
use tokio::sync::watch;
use tokio_util::{
    sync::{CancellationToken, DropGuard},
    task::TaskTracker,
};
use tracing::error;

use crate::{
    EngineError, Link, Snapshot, intake, persistence,
    server::{self, Server, discovery, network},
};

#[derive(Debug, Clone, Default)]
pub struct EngineConfig {
    pub settings: Settings,
    /// Where to keep the queue between runs, if it has to be kept.
    pub queue_file: Option<QueueFile>,
}

/// A running server. It stops when dropped, but only [`Engine::shutdown`] says
/// goodbye to the device and waits for everything to be saved.
#[derive(Debug)]
pub struct Engine {
    snapshot: watch::Sender<Snapshot>,
    serving: TaskGroup,
    saving: TaskGroup,
}

impl Engine {
    pub async fn start(config: EngineConfig) -> Result<Self, EngineError> {
        let mut queue = match &config.queue_file {
            Some(file) => file.load()?,
            None => Queue::default(),
        };
        queue.release_interrupted();
        let socket = server::bind(config.settings.port).await?;
        let port = socket
            .local_addr()
            .map_err(|source| EngineError::NoPort {
                port: config.settings.port,
                source,
            })?
            .port();
        let discovery_sockets = discovery::bind().await;
        let snapshot = watch::Sender::new(Snapshot {
            port,
            addresses: network::local_addresses(),
            is_discoverable: !discovery_sockets.is_empty(),
            link: Link::Waiting { last_failure: None },
            queue: queue.clone(),
        });

        let saving = TaskGroup::new();
        if let Some(file) = config.queue_file {
            saving.tasks.spawn(persistence::save_changes(
                file,
                queue,
                snapshot.subscribe(),
                saving.stop.clone(),
            ));
        }
        let serving = TaskGroup::new();
        let host_name = gethostname::gethostname().to_string_lossy().into_owned();
        for socket in discovery_sockets {
            serving.spawn(discovery::respond(socket, host_name.clone(), port));
        }
        serving.spawn(network::track_addresses(snapshot.clone()));
        let server = Server {
            socket,
            // An empty password is what KOReader sends when it has none.
            password: config
                .settings
                .password
                .filter(|password| !password.is_empty()),
            snapshot: snapshot.clone(),
        };
        serving.tasks.spawn(server.run(serving.stop.clone()));

        Ok(Self {
            snapshot,
            serving,
            saving,
        })
    }

    pub fn subscribe(&self) -> watch::Receiver<Snapshot> {
        self.snapshot.subscribe()
    }

    pub fn snapshot(&self) -> Snapshot {
        self.snapshot.borrow().clone()
    }

    /// Queues files, and every book inside folders. Returns what could not be
    /// added.
    pub async fn add(&self, paths: Vec<PathBuf>) -> Vec<Rejected> {
        let snapshot = self.snapshot.clone();
        let stop = self.serving.stop.clone();
        self.serving
            .tasks
            .spawn_blocking(move || intake::add(&snapshot, paths, &stop))
            .await
            .unwrap_or_else(|error| {
                error!(%error, "adding files crashed");
                Vec::new()
            })
    }

    pub fn retry(&self, id: BookId) {
        self.update_queue(|queue| queue.retry(id));
    }

    pub fn remove(&self, id: BookId) {
        self.update_queue(|queue| queue.remove(id));
    }

    pub fn remove_sent(&self) {
        self.update_queue(Queue::remove_sent);
    }

    /// Disconnects the device once the book being sent, if any, is complete.
    pub fn eject(&self) {
        self.snapshot.send_if_modified(Snapshot::eject);
    }

    /// Stops the server first and then saves the state it left behind.
    pub async fn shutdown(&self) {
        self.serving.finish().await;
        self.saving.finish().await;
    }

    fn update_queue(&self, update: impl FnOnce(&mut Queue) -> bool) {
        self.snapshot
            .send_if_modified(|snapshot| update(&mut snapshot.queue));
    }
}

/// A group of tasks that stops together.
#[derive(Debug)]
struct TaskGroup {
    tasks: TaskTracker,
    stop: CancellationToken,
    _stop_on_drop: DropGuard,
}

impl TaskGroup {
    fn new() -> Self {
        let stop = CancellationToken::new();
        Self {
            tasks: TaskTracker::new(),
            _stop_on_drop: stop.clone().drop_guard(),
            stop,
        }
    }

    /// Runs a task that is cancelled when the group stops.
    fn spawn(&self, task: impl Future<Output = ()> + Send + 'static) {
        let stop = self.stop.clone();
        self.tasks.spawn(async move {
            stop.run_until_cancelled(task).await;
        });
    }

    async fn finish(&self) {
        self.stop.cancel();
        self.tasks.close();
        self.tasks.wait().await;
    }
}
