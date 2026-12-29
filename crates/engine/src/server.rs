//! The server: discovery, handshakes and the session with the device.

mod connection;
pub(crate) mod discovery;
mod handshake;
pub(crate) mod network;
mod session;

use std::{future, net::Ipv4Addr, time::Duration};

use tokio::{
    net::{TcpListener, TcpStream},
    select,
    sync::watch,
    task::{JoinError, JoinHandle, JoinSet},
    time::{sleep, timeout},
};
use tokio_util::sync::CancellationToken;
use tracing::{debug, warn};

use self::{
    connection::Connection,
    handshake::{Peer, handshake},
    session::Session,
};
use crate::{
    Link, LinkFailure, Snapshot,
    error::{EngineError, SessionError},
};

/// How many consecutive ports to try before giving up.
const PORT_ATTEMPTS: u16 = 10;
const MAX_HANDSHAKES: usize = 8;
const RETRY_DELAY: Duration = Duration::from_millis(500);

/// A slow device with thousands of books takes a while to list them.
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(120);

/// Listens on the first free port, starting from the preferred one.
pub(crate) async fn bind(port: u16) -> Result<TcpListener, EngineError> {
    let mut candidate = port;
    loop {
        match TcpListener::bind((Ipv4Addr::UNSPECIFIED, candidate)).await {
            Ok(listener) => return Ok(listener),
            Err(source) => {
                candidate = candidate
                    .checked_add(1)
                    .filter(|next| next - port < PORT_ATTEMPTS)
                    .ok_or(EngineError::NoPort { port, source })?;
            }
        }
    }
}

/// Accepts devices and keeps a session with the last one that completed the
/// handshake. A device that lost its connection can always come back. A
/// different one waits until the previous has been told to leave: without a
/// goodbye, `KOReader` connects again and the two would never stop taking the
/// place of each other.
pub(crate) struct Server {
    pub(crate) socket: TcpListener,
    pub(crate) password: Option<String>,
    pub(crate) snapshot: watch::Sender<Snapshot>,
}

impl Server {
    pub(crate) async fn run(self, shutdown: CancellationToken) {
        let mut handshakes = JoinSet::new();
        let mut session: Option<Active> = None;
        let mut next = None;
        loop {
            select! {
                () = shutdown.cancelled() => break,
                accepted = self.socket.accept(), if handshakes.len() < MAX_HANDSHAKES => {
                    match accepted {
                        Ok((stream, _)) => {
                            handshakes.spawn(greet(stream, self.password.clone()));
                        }
                        Err(error) => {
                            warn!(%error, "cannot accept a connection");
                            sleep(RETRY_DELAY).await;
                        }
                    }
                }
                Some(outcome) = handshakes.join_next() => {
                    if let Some(peer) = self.admit(outcome) {
                        if let Some(current) = &session {
                            self.dismiss(current, &peer);
                        }
                        next = Some(peer);
                    }
                }
                () = ended(&mut session) => session = None,
            }
            if session.is_none()
                && let Some(peer) = next.take()
            {
                session = Some(Active::start(peer, self.snapshot.clone()));
            }
        }
        if let Some(session) = session {
            // The device cannot be interrupted while it receives a book, so
            // this waits for the current one.
            self.snapshot.send_if_modified(Snapshot::eject);
            join(session.task).await;
        }
    }

    /// Makes room for another connection. If it is from the same device, the
    /// current one is dead.
    fn dismiss(&self, current: &Active, next: &Peer) {
        if current.store_id == next.store_id {
            current.task.abort();
        } else {
            self.snapshot.send_if_modified(Snapshot::eject);
        }
    }

    /// Returns the device, or records why the handshake failed.
    fn admit(&self, outcome: Result<Result<Peer, SessionError>, JoinError>) -> Option<Peer> {
        match outcome {
            Ok(Ok(peer)) => return Some(peer),
            Ok(Err(SessionError::WrongPassword)) => {
                self.snapshot.send_if_modified(|snapshot| {
                    let is_waiting = matches!(snapshot.link, Link::Waiting { .. });
                    if is_waiting {
                        snapshot.link = Link::Waiting {
                            last_failure: Some(LinkFailure::WrongPassword),
                        };
                    }
                    is_waiting
                });
            }
            Ok(Err(error)) => debug!(%error, "handshake failed"),
            Err(error) => warn!(%error, "handshake crashed"),
        }
        None
    }
}

async fn greet(stream: TcpStream, password: Option<String>) -> Result<Peer, SessionError> {
    stream.set_nodelay(true)?;
    let handshake = handshake(Connection::new(stream), password.as_deref());
    timeout(HANDSHAKE_TIMEOUT, handshake)
        .await
        .map_err(|_| SessionError::TimedOut)?
}

/// The session that is running.
struct Active {
    store_id: String,
    task: JoinHandle<()>,
}

impl Active {
    fn start(peer: Peer, snapshot: watch::Sender<Snapshot>) -> Self {
        Self {
            store_id: peer.store_id.clone(),
            task: tokio::spawn(Session::new(peer, snapshot).run()),
        }
    }
}

/// Waits until the session has released the queue. Without one, waits forever.
async fn ended(session: &mut Option<Active>) {
    match session {
        Some(session) => join(&mut session.task).await,
        None => future::pending().await,
    }
}

async fn join(task: impl Future<Output = Result<(), JoinError>>) {
    if let Err(error) = task.await
        && error.is_panic()
    {
        warn!(%error, "session crashed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_busy_port_falls_through_to_the_next() {
        let first = bind(0).await.unwrap();
        let port = first.local_addr().unwrap().port();

        let second = bind(port).await.unwrap();

        assert_ne!(second.local_addr().unwrap().port(), port);
    }
}
