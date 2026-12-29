use serde::{Deserialize, Serialize};

/// Identifies the kind of a message. Unknown codes are representable, so the
/// receiver decides what to do with them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Opcode(u8);

impl Opcode {
    pub const OK: Self = Self(0);
    pub const SET_CALIBRE_DEVICE_INFO: Self = Self(1);
    pub const GET_DEVICE_INFORMATION: Self = Self(3);
    pub const FREE_SPACE: Self = Self(5);
    pub const GET_BOOK_COUNT: Self = Self(6);
    pub const SEND_BOOK: Self = Self(8);
    pub const GET_INITIALIZATION_INFO: Self = Self(9);
    pub const NOOP: Self = Self(12);
    pub const DISPLAY_MESSAGE: Self = Self(17);
    pub const ERROR: Self = Self(20);
}
