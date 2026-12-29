//! Everything that talks to the device: how it finds this computer, how it
//! introduces itself and how it receives its books.

mod connection;
pub(crate) mod discovery;
mod handshake;
pub(crate) mod network;
mod session;

use std::{net::Ipv4Addr, time::Duration};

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

/// Enough for a slow device with thousands of books.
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
/// handshake, so a device that lost its connection can always come back.
pub(crate) struct Server {
    pub(crate) socket: TcpListener,
    pub(crate) password: Option<String>,
    pub(crate) snapshot: watch::Sender<Snapshot>,
}

impl Server {
    pub(crate) async fn run(self, shutdown: CancellationToken) {
        let mut handshakes = JoinSet::new();
        let mut session = None;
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
                        if let Some(previous) = session.take() {
                            stop(previous).await;
                        }
                        let next = Session::new(peer, self.snapshot.clone());
                        session = Some(tokio::spawn(next.run()));
                    }
                }
            }
        }
        if let Some(session) = session {
            // The device cannot be interrupted while it receives a book, so
            // this waits for the current one.
            self.snapshot.send_if_modified(Snapshot::eject);
            join(session).await;
        }
    }

    /// Returns the device, or records why it could not come in.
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

/// Aborts a session and waits until it has released the queue.
async fn stop(session: JoinHandle<()>) {
    session.abort();
    join(session).await;
}

async fn join(session: JoinHandle<()>) {
    if let Err(error) = session.await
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
