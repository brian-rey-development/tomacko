//! The icons, which are glyphs of a font reduced to the ones in use. To add one,
//! subset `lucide.ttf` from <https://lucide.dev> again with its code point.

use iced::{
    Font,
    widget::{Text, text},
};

pub(crate) const ICON_FONT: &[u8] = include_bytes!("../../assets/icons.ttf");

#[derive(Debug, Clone, Copy)]
pub(super) enum Icon {
    ArrowUp,
    BookOpen,
    BookPlus,
    Check,
    Clock,
    Cross,
    FolderPlus,
    Lock,
    Plug,
    Plus,
    Port,
    Retry,
    Settings,
    Trash,
    Warning,
    Wifi,
}

impl Icon {
    pub(super) fn view<'a>(self, size: f32) -> Text<'a> {
        text(self.glyph())
            .font(Font::with_name("lucide"))
            .size(size)
            .line_height(1.0)
    }

    const fn glyph(self) -> char {
        match self {
            Self::ArrowUp => '\u{e04a}',
            Self::BookOpen => '\u{e05f}',
            Self::BookPlus => '\u{e3f3}',
            Self::Check => '\u{e226}',
            Self::Clock => '\u{e087}',
            Self::Cross => '\u{e1b2}',
            Self::FolderPlus => '\u{e0d9}',
            Self::Lock => '\u{e531}',
            Self::Plug => '\u{e45d}',
            Self::Plus => '\u{e13d}',
            Self::Port => '\u{e620}',
            Self::Retry => '\u{e149}',
            Self::Settings => '\u{e154}',
            Self::Trash => '\u{e18e}',
            Self::Warning => '\u{e193}',
            Self::Wifi => '\u{e1ae}',
        }
    }
}
