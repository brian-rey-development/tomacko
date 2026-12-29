use std::time::Duration;

use tomacko_core::{Format, Shelf};
use tomacko_protocol::{
    Challenge, DisplayMessage, GetBookCount, GetDeviceInformation, GetFreeSpace,
    GetInitializationInfo, SetDeviceInfo, ShelvedBook,
};
use uuid::Uuid;

use super::connection::Connection;
use crate::{Device, error::SessionError};

/// The calibre version to pose as. `KOReader` changes its behavior before 4.18.
const CALIBRE_VERSION: [u16; 3] = [7, 0, 0];

/// Limits on the memory a malicious device can take.
const MAX_BOOKS: usize = 50_000;
const MAX_PATH_BYTES: usize = 1024;

/// How long to wait for the device to hang up after a wrong password.
const GOODBYE_TIMEOUT: Duration = Duration::from_secs(3);

/// A device that introduced itself and is ready to receive books.
pub(crate) struct Peer {
    pub(crate) connection: Connection,
    /// Tells devices apart, because their names may be the same.
    pub(crate) store_id: String,
    pub(crate) device: Device,
    pub(crate) formats: Vec<Format>,
    pub(crate) shelf: Shelf,
}

pub(crate) async fn handshake(
    mut connection: Connection,
    password: Option<&str>,
) -> Result<Peer, SessionError> {
    let formats = authenticate(&mut connection, password).await?;
    let (name, store_id) = identify(&mut connection).await?;
    let free_bytes = connection.call(&GetFreeSpace {}).await?.bytes;
    let shelf = read_shelf(&mut connection).await?;
    Ok(Peer {
        connection,
        store_id,
        device: Device { name, free_bytes },
        formats,
        shelf,
    })
}

/// Checks the password and returns the formats the device opens.
async fn authenticate(
    connection: &mut Connection,
    password: Option<&str>,
) -> Result<Vec<Format>, SessionError> {
    let challenge = Challenge::random();
    let info = connection
        .call(&GetInitializationInfo {
            calibre_version: CALIBRE_VERSION,
            password_challenge: challenge.as_str(),
        })
        .await?;
    if password.is_some_and(|password| !challenge.accepts(password, &info.password_hash)) {
        connection.send(&DisplayMessage::WRONG_PASSWORD).await?;
        connection.wait_for_close(GOODBYE_TIMEOUT).await;
        return Err(SessionError::WrongPassword);
    }
    let is_accepted = |format: &Format| {
        info.accepted_extensions
            .iter()
            .any(|extension| extension.eq_ignore_ascii_case(format.extension()))
    };
    Ok(Format::ALL.iter().copied().filter(is_accepted).collect())
}

/// Returns the name and the identifier of the device. If this is its first time,
/// it gets one to remember.
async fn identify(connection: &mut Connection) -> Result<(String, String), SessionError> {
    let device = connection.call(&GetDeviceInformation {}).await?.device_info;
    let uuid = device
        .device_store_uuid
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    connection
        .call(&SetDeviceInfo {
            device_name: &device.device_name,
            device_store_uuid: &uuid,
        })
        .await?;
    Ok((device.device_name, uuid))
}

async fn read_shelf(connection: &mut Connection) -> Result<Shelf, SessionError> {
    let count = connection.call(&GetBookCount {}).await?.count;
    if count > MAX_BOOKS {
        return Err(SessionError::TooManyBooks(count));
    }
    let mut shelf = Shelf::default();
    for _ in 0..count {
        let book: ShelvedBook = connection.receive_ok().await?;
        if book.lpath.len() <= MAX_PATH_BYTES {
            shelf.insert(book.lpath, book.uuid.and_then(|uuid| uuid.parse().ok()));
        }
    }
    Ok(shelf)
}
