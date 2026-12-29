//! The logo as pixels, for the window and the tray.

use std::io::Cursor;

const FILE: &[u8] = include_bytes!("../assets/icon.png");

pub(crate) struct Logo {
    pub(crate) rgba: Vec<u8>,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

impl Logo {
    pub(crate) fn decode() -> Option<Self> {
        let mut reader = png::Decoder::new(Cursor::new(FILE)).read_info().ok()?;
        let mut rgba = vec![0; reader.output_buffer_size()?];
        let info = reader.next_frame(&mut rgba).ok()?;
        Some(Self {
            rgba,
            width: info.width,
            height: info.height,
        })
    }
}
