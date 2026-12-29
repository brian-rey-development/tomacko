use std::time::Duration;

use bytes::BytesMut;
use serde::de::DeserializeOwned;
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::{Instant, timeout},
};
use tomacko_protocol::{Frame, Message, Opcode, Rejection, Request, decode, encode};
use tracing::warn;

use crate::error::SessionError;

/// How long the device may take to answer or to accept more data.
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(30);
const CHUNK_BYTES: usize = 64 * 1024;

/// A typed conversation with a device over TCP.
pub(crate) struct Connection {
    stream: TcpStream,
    received: BytesMut,
    last_activity: Instant,
}

impl Connection {
    pub(crate) fn new(stream: TcpStream) -> Self {
        Self {
            stream,
            received: BytesMut::new(),
            last_activity: Instant::now(),
        }
    }

    pub(crate) const fn last_activity(&self) -> Instant {
        self.last_activity
    }

    /// Sends a request and waits for its reply.
    pub(crate) async fn call<R: Request>(&mut self, request: &R) -> Result<R::Reply, SessionError> {
        self.send(request).await?;
        self.receive_ok().await
    }

    pub(crate) async fn send<M: Message>(&mut self, message: &M) -> Result<(), SessionError> {
        self.write(&encode(M::OPCODE, message)?).await
    }

    /// Waits for a successful reply.
    pub(crate) async fn receive_ok<T: DeserializeOwned>(&mut self) -> Result<T, SessionError> {
        let frame = timeout(RESPONSE_TIMEOUT, self.receive())
            .await
            .map_err(|_| SessionError::TimedOut)??;
        match frame.opcode {
            Opcode::OK => Ok(frame.parse()?),
            Opcode::ERROR => Err(SessionError::Rejected(frame.parse::<Rejection>()?.message)),
            Opcode::NOOP => Err(SessionError::Goodbye),
            opcode => Err(SessionError::UnexpectedReply(opcode)),
        }
    }

    /// Waits for whatever the device sends next, for as long as it takes. No
    /// data is lost if the returned future is dropped.
    pub(crate) async fn receive(&mut self) -> Result<Frame, SessionError> {
        loop {
            if let Some(frame) = decode(&mut self.received)? {
                self.last_activity = Instant::now();
                return Ok(frame);
            }
            if self.stream.read_buf(&mut self.received).await? == 0 {
                return Err(SessionError::HungUp);
            }
        }
    }

    /// Sends exactly `length` raw bytes, reporting how many went out so far. The
    /// device cannot be told to stop waiting for them, so if the file fails the
    /// rest is filled with zeros. Returns whether the whole file was sent.
    pub(crate) async fn send_file(
        &mut self,
        mut file: impl AsyncRead + Unpin,
        length: u64,
        mut on_progress: impl FnMut(u64),
    ) -> Result<bool, SessionError> {
        let mut chunk = vec![0; CHUNK_BYTES];
        let mut remaining = length;
        let mut is_whole = true;
        while remaining > 0 {
            let limit =
                usize::try_from(remaining).map_or(CHUNK_BYTES, |left| left.min(CHUNK_BYTES));
            let mut ready = 0;
            if is_whole {
                ready = file
                    .read(&mut chunk[..limit])
                    .await
                    .inspect_err(|error| warn!(%error, "the file failed halfway"))
                    .unwrap_or(0);
                is_whole = ready > 0;
            }
            if !is_whole {
                chunk.fill(0);
                ready = limit;
            }
            self.write(&chunk[..ready]).await?;
            remaining -= ready as u64;
            on_progress(length - remaining);
        }
        Ok(is_whole)
    }

    /// Waits for the device to hang up, ignoring anything it still sends.
    pub(crate) async fn wait_for_close(&mut self, limit: Duration) {
        let drain = async { while self.receive().await.is_ok() {} };
        // Running out of time is fine: the connection is over either way.
        let _ = timeout(limit, drain).await;
    }

    async fn write(&mut self, bytes: &[u8]) -> Result<(), SessionError> {
        timeout(RESPONSE_TIMEOUT, self.stream.write_all(bytes))
            .await
            .map_err(|_| SessionError::TimedOut)??;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use tokio::net::TcpListener;

    use super::*;

    #[tokio::test]
    async fn a_file_that_ends_early_still_fills_the_promised_length() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let address = listener.local_addr().unwrap();
        let mut device = TcpStream::connect(address).await.unwrap();
        let mut connection = Connection::new(listener.accept().await.unwrap().0);

        let is_whole = connection.send_file(&b"abc"[..], 5, |_| {}).await.unwrap();
        drop(connection);

        assert!(!is_whole);
        let mut received = Vec::new();
        device.read_to_end(&mut received).await.unwrap();
        assert_eq!(received, b"abc\0\0");
    }
}
