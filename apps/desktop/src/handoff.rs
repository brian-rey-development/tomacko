//! Hands files over to the window that is already open. They travel through a
//! local socket as a line of JSON, which is answered with a byte.

use std::{
    io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use iced::futures::{Stream, stream};
use interprocess::local_socket::{
    ConnectOptions, GenericFilePath, GenericNamespaced, ListenerOptions, Name,
    tokio::{Listener, prelude::*},
};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    time,
};
use tomacko_storage::Location;

const TIMEOUT: Duration = Duration::from_secs(3);
const RETRY_INTERVAL: Duration = Duration::from_millis(100);
const MAX_MESSAGE_BYTES: u64 = 4 * 1024 * 1024;

/// Fails if no window takes the files. Without files, the window only comes to
/// the front.
pub(crate) async fn send(files: &[PathBuf]) -> io::Result<()> {
    send_to(&socket_path()?, files).await
}

/// Like [`send`], but gives the other window time to finish opening.
pub(crate) async fn send_when_ready(files: &[PathBuf]) -> io::Result<()> {
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let outcome = send(files).await;
        if outcome.is_ok() || Instant::now() > deadline {
            return outcome;
        }
        time::sleep(RETRY_INTERVAL).await;
    }
}

/// The files that arrive while the stream exists. Only the instance that locked
/// the queue may call this, because it replaces any previous listener.
pub(crate) fn receive() -> impl Stream<Item = Vec<PathBuf>> {
    stream::unfold(None, |listener| async {
        let listener = match listener {
            Some(listener) => listener,
            None => listen(&socket_path().ok()?).ok()?,
        };
        let files = next(&listener).await;
        Some((files, Some(listener)))
    })
}

async fn send_to(socket: &Path, files: &[PathBuf]) -> io::Result<()> {
    let mut message = serde_json::to_vec(files)?;
    message.push(b'\n');
    let name = socket_name(socket)?;
    time::timeout(TIMEOUT, async {
        let mut connection = ConnectOptions::new().name(name).connect_tokio().await?;
        connection.write_all(&message).await?;
        connection.read_u8().await?;
        Ok(())
    })
    .await?
}

fn listen(socket: &Path) -> io::Result<Listener> {
    ListenerOptions::new()
        .name(socket_name(socket)?)
        .try_overwrite(true)
        .create_tokio()
}

/// Skips the connections that do not send a valid message.
async fn next(listener: &Listener) -> Vec<PathBuf> {
    loop {
        match time::timeout(TIMEOUT, listener.accept()).await {
            Ok(Ok(connection)) => {
                if let Ok(Ok(files)) = time::timeout(TIMEOUT, read(connection)).await {
                    return files;
                }
            }
            // Do not spin if the system runs out of resources.
            Ok(Err(_)) => time::sleep(TIMEOUT).await,
            Err(_) => {}
        }
    }
}

async fn read(connection: LocalSocketStream) -> io::Result<Vec<PathBuf>> {
    let mut message = String::new();
    BufReader::new(&connection)
        .take(MAX_MESSAGE_BYTES)
        .read_line(&mut message)
        .await?;
    let files = serde_json::from_str(&message)?;
    (&connection).write_u8(0).await?;
    Ok(files)
}

fn socket_path() -> io::Result<PathBuf> {
    let location = Location::of_current_user().map_err(io::Error::other)?;
    Ok(location.queue_file.with_extension("sock"))
}

fn socket_name(path: &Path) -> io::Result<Name<'_>> {
    if cfg!(windows) {
        // Pipes are not files, but the path keeps the name unique for each user.
        let name = path.to_string_lossy().replace('\\', "/");
        name.to_ns_name::<GenericNamespaced>()
    } else {
        path.to_fs_name::<GenericFilePath>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn files_reach_the_open_window() {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join("queue.sock");
        let files = [
            PathBuf::from("/books/one\ntwo.epub"),
            PathBuf::from("ñ.pdf"),
        ];

        assert!(send_to(&socket, &files).await.is_err());

        let listener = listen(&socket).unwrap();
        let (sent, received) = tokio::join!(send_to(&socket, &files), next(&listener));
        sent.unwrap();
        assert_eq!(received, files);

        drop(listener);
        assert!(send_to(&socket, &files).await.is_err());
    }

    #[tokio::test]
    async fn an_invalid_message_does_not_stop_the_listener() {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join("queue.sock");
        let listener = listen(&socket).unwrap();
        let connect = || async {
            let name = socket_name(&socket).unwrap();
            ConnectOptions::new().name(name).connect_tokio().await
        };

        let send = async {
            connect()
                .await
                .unwrap()
                .write_all(b"hello\n")
                .await
                .unwrap();
            drop(connect().await.unwrap());
            send_to(&socket, &[]).await.unwrap();
        };
        let ((), received) = tokio::join!(send, next(&listener));
        assert_eq!(received, Vec::<PathBuf>::new());
    }
}
