//! The subset of calibre's wireless protocol that `KOReader` speaks.
//!
//! Nothing here performs I/O. The reference is `KOReader`'s own client,
//! `plugins/calibre.koplugin/wireless.lua`.

mod challenge;
pub mod discovery;
mod error;
mod frame;
mod message;
mod opcode;

pub use challenge::Challenge;
pub use error::ProtocolError;
pub use frame::{Frame, decode, encode};
pub use message::{
    Ack, BookMetadata, DeviceInfo, DeviceInformation, DisplayMessage, FreeSpace, GetBookCount,
    GetDeviceInformation, GetFreeSpace, GetInitializationInfo, InitializationInfo, Message, Noop,
    Rejection, Request, SendBook, SetDeviceInfo, ShelvedBook, ShelvedBookCount,
};
pub use opcode::Opcode;
