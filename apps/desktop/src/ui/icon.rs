//! Icons from Lucide. `icons.ttf` only has the glyphs listed here: to add one,
//! subset the font from <https://lucide.dev> again.

use iced::{
    Font,
    widget::{Text, text},
};

pub(crate) const ICON_FONT: &[u8] = include_bytes!("../../assets/icons.ttf");

#[derive(Debug, Clone, Copy)]
pub(super) struct Icon(char);

impl Icon {
    pub(super) const BOOK: Self = Self('\u{e05e}');
    pub(super) const CHEVRON_DOWN: Self = Self('\u{e06d}');
    pub(super) const CHEVRON_RIGHT: Self = Self('\u{e06f}');
    pub(super) const CIRCLE_ARROW_UP: Self = Self('\u{e07b}');
    pub(super) const CIRCLE_CHECK: Self = Self('\u{e226}');
    pub(super) const CLOCK: Self = Self('\u{e087}');
    pub(super) const FOLDER_PLUS: Self = Self('\u{e0d9}');
    pub(super) const PLUS: Self = Self('\u{e13d}');
    pub(super) const SETTINGS: Self = Self('\u{e154}');
    pub(super) const TABLET: Self = Self('\u{e17e}');
    pub(super) const TRIANGLE_ALERT: Self = Self('\u{e193}');
    pub(super) const WIFI: Self = Self('\u{e1ae}');
    pub(super) const X: Self = Self('\u{e1b2}');

    pub(super) fn view<'a>(self, size: f32) -> Text<'a> {
        text(self.0)
            .font(Font::with_name("lucide"))
            .size(size)
            .line_height(1.0)
    }
}
