//! Every message the server sends, next to the reply it gets. Only the fields
//! `KOReader` reads or writes are declared.

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::Opcode;

/// Something the server sends to the device.
pub trait Message: Serialize {
    const OPCODE: Opcode;
}

/// A message the device answers.
pub trait Request: Message {
    type Reply: DeserializeOwned;
}

macro_rules! message {
    ($message:ty, $opcode:ident) => {
        impl Message for $message {
            const OPCODE: Opcode = Opcode::$opcode;
        }
    };
    ($message:ty, $opcode:ident -> $reply:ty) => {
        message!($message, $opcode);

        impl Request for $message {
            type Reply = $reply;
        }
    };
}

message!(GetInitializationInfo<'_>, GET_INITIALIZATION_INFO -> InitializationInfo);
message!(GetDeviceInformation, GET_DEVICE_INFORMATION -> DeviceInformation);
message!(SetDeviceInfo<'_>, SET_CALIBRE_DEVICE_INFO -> Ack);
message!(GetFreeSpace, FREE_SPACE -> FreeSpace);
message!(GetBookCount, GET_BOOK_COUNT -> ShelvedBookCount);
message!(SendBook<'_>, SEND_BOOK -> Ack);
message!(Noop, NOOP -> Ack);
message!(DisplayMessage, DISPLAY_MESSAGE);

/// A reply without content. Lua cannot tell an empty table from an empty list,
/// so it may arrive as `{}` or `[]`.
#[derive(Debug, Deserialize)]
pub struct Ack {}

/// The content of an [`Opcode::ERROR`] reply.
#[derive(Debug, Deserialize)]
pub struct Rejection {
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct GetInitializationInfo<'a> {
    /// `KOReader` only reports rejected books to calibre 4.18 or later.
    pub calibre_version: [u16; 3],
    #[serde(rename = "passwordChallenge")]
    pub password_challenge: &'a str,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializationInfo {
    pub accepted_extensions: Vec<String>,
    pub password_hash: String,
}

#[derive(Debug, Serialize)]
pub struct GetDeviceInformation {}

#[derive(Debug, Deserialize)]
pub struct DeviceInformation {
    pub device_info: DeviceInfo,
}

#[derive(Debug, Deserialize)]
pub struct DeviceInfo {
    pub device_name: String,
    /// Missing until a server assigns one with [`SetDeviceInfo`].
    pub device_store_uuid: Option<String>,
}

/// Saved by the device, which identifies itself with it from then on.
#[derive(Debug, Serialize)]
pub struct SetDeviceInfo<'a> {
    pub device_name: &'a str,
    pub device_store_uuid: &'a str,
}

#[derive(Debug, Serialize)]
pub struct GetFreeSpace {}

#[derive(Debug, Deserialize)]
pub struct FreeSpace {
    #[serde(rename = "free_space_on_device")]
    pub bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct GetBookCount {}

/// Followed by one OK frame with a [`ShelvedBook`] per book counted.
#[derive(Debug, Deserialize)]
pub struct ShelvedBookCount {
    pub count: usize,
}

/// A book the device already has.
#[derive(Debug, Deserialize)]
pub struct ShelvedBook {
    pub lpath: String,
    pub uuid: Option<String>,
}

/// Announces a book. Once accepted, exactly `length` raw bytes must follow.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SendBook<'a> {
    pub lpath: &'a str,
    pub length: u64,
    pub this_book: usize,
    pub total_books: usize,
    pub metadata: BookMetadata<'a>,
}

#[derive(Debug, Serialize)]
pub struct BookMetadata<'a> {
    pub uuid: String,
    /// The same as in [`SendBook`]: `KOReader` indexes the book by this one.
    pub lpath: &'a str,
    pub title: &'a str,
    pub authors: &'a [String],
    pub tags: &'a [String],
    pub series: Option<&'a str>,
    pub series_index: Option<f64>,
    pub size: u64,
}

/// Keeps the connection alive or, when ejecting, asks the device to leave.
#[derive(Debug, Serialize)]
pub struct Noop {
    pub ejecting: bool,
}

/// Something for the device to show. `KOReader` only reacts to password errors.
#[derive(Debug, Serialize)]
pub struct DisplayMessage {
    #[serde(rename = "messageKind")]
    kind: u8,
}

impl DisplayMessage {
    pub const WRONG_PASSWORD: Self = Self { kind: 1 };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_replies_arrive_as_table_or_list() {
        assert!(serde_json::from_str::<Ack>("{}").is_ok());
        assert!(serde_json::from_str::<Ack>("[]").is_ok());
    }
}
