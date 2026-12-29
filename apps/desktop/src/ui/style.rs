//! Sizes, colors and widget styles.

#![expect(clippy::unreadable_literal, reason = "colors are read as RRGGBB")]

use iced::{
    Border, Color, Font, Theme, border, color, font,
    theme::{Mode, Palette},
    widget::{button, container, progress_bar, rule, scrollable, text, text_input},
};

/// Between unrelated things, and from the content to the edge of the window.
pub(crate) const LARGE: f32 = 20.0;
/// Between the parts of one thing.
pub(crate) const MEDIUM: f32 = 12.0;
/// Between things that read as one.
pub(crate) const SMALL: f32 = 6.0;

pub(crate) const TITLE_SIZE: f32 = 20.0;
pub(crate) const BODY_SIZE: f32 = 15.0;
pub(crate) const DETAIL_SIZE: f32 = 13.0;

pub(crate) const BAR_PADDING: [f32; 2] = [16.0, LARGE];
pub(crate) const ROW_PADDING: [f32; 2] = [10.0, LARGE];
pub(crate) const LARGE_BUTTON_PADDING: [f32; 2] = [9.0, 16.0];
pub(crate) const SMALL_BUTTON_PADDING: [f32; 2] = [5.0, 10.0];

pub(crate) const PROGRESS_HEIGHT: f32 = 3.0;
pub(crate) const SCROLLBAR_WIDTH: f32 = 6.0;
pub(crate) const SCROLLBAR_MARGIN: f32 = 2.0;

pub(crate) const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..Font::DEFAULT
};

const RADIUS: f32 = 6.0;

/// Lower values do not reach a contrast of 4.5 on every background.
const MUTED_OPACITY: f32 = 0.66;
const BORDER_OPACITY: f32 = 0.5;
const LINE_OPACITY: f32 = 0.12;
const BAR_OPACITY: f32 = 0.04;

const LIGHT: Palette = Palette {
    background: color!(0xffffff),
    text: color!(0x1b1d21),
    primary: color!(0x24508a),
    success: color!(0x25692a),
    warning: color!(0x805300),
    danger: color!(0xb3261e),
};

const DARK: Palette = Palette {
    background: color!(0x1a1b1e),
    text: color!(0xececec),
    primary: color!(0x9cc2f2),
    success: color!(0x8fd19e),
    warning: color!(0xe6b566),
    danger: color!(0xf2a19a),
};

pub(crate) fn theme(mode: Mode) -> Theme {
    match mode {
        Mode::None | Mode::Light => Theme::custom("Light", LIGHT),
        Mode::Dark => Theme::custom("Dark", DARK),
    }
}

pub(crate) fn muted(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(text_with(theme, MUTED_OPACITY)),
    }
}

pub(crate) fn bar(theme: &Theme) -> container::Style {
    container::Style::default().background(text_with(theme, BAR_OPACITY))
}

pub(crate) fn line(theme: &Theme) -> rule::Style {
    rule::Style {
        color: text_with(theme, LINE_OPACITY),
        ..rule::default(theme)
    }
}

/// Rows need a background of their own. Without it, iced leaves behind the edges
/// of some letters when a row moves.
pub(crate) fn row(theme: &Theme) -> container::Style {
    container::Style::default().background(theme.palette().background)
}

pub(crate) fn drop_target(theme: &Theme) -> container::Style {
    let accent = theme.palette().primary;
    container::Style::default()
        .background(accent.scale_alpha(LINE_OPACITY))
        .color(accent)
}

pub(crate) fn hint(theme: &Theme) -> container::Style {
    container::Style::default()
        .background(theme.palette().text)
        .color(theme.palette().background)
        .border(border::rounded(RADIUS))
}

pub(crate) fn primary(theme: &Theme, status: button::Status) -> button::Style {
    let opacity = match status {
        button::Status::Active => 1.0,
        button::Status::Hovered => 0.9,
        button::Status::Pressed => 0.8,
        button::Status::Disabled => 0.4,
    };
    button::Style {
        background: Some(theme.palette().primary.scale_alpha(opacity).into()),
        text_color: theme.palette().background,
        border: border::rounded(RADIUS),
        ..button::Style::default()
    }
}

pub(crate) fn outlined(theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        text_color: match status {
            button::Status::Disabled => text_with(theme, MUTED_OPACITY),
            _ => theme.palette().text,
        },
        border: border::rounded(RADIUS)
            .width(1)
            .color(text_with(theme, BORDER_OPACITY)),
        ..quiet(theme, status)
    }
}

/// No background or border until the pointer is over it.
pub(crate) fn quiet(theme: &Theme, status: button::Status) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Hovered | button::Status::Pressed => (
            Some(text_with(theme, LINE_OPACITY).into()),
            theme.palette().text,
        ),
        button::Status::Active | button::Status::Disabled => {
            (None, text_with(theme, MUTED_OPACITY))
        }
    };
    button::Style {
        background,
        text_color,
        border: border::rounded(RADIUS),
        ..button::Style::default()
    }
}

pub(crate) fn input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let (width, color) = match status {
        text_input::Status::Focused { .. } => (2, theme.palette().primary),
        _ => (1, text_with(theme, BORDER_OPACITY)),
    };
    text_input::Style {
        background: theme.palette().background.into(),
        border: border::rounded(RADIUS).width(width).color(color),
        ..text_input::default(theme, status)
    }
}

pub(crate) fn scrollbar(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let opacity = match status {
        scrollable::Status::Active { .. } => 0.2,
        scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. } => 0.4,
    };
    let rail = scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: text_with(theme, opacity).into(),
            border: border::rounded(SCROLLBAR_WIDTH / 2.0),
        },
    };
    scrollable::Style {
        vertical_rail: rail,
        ..scrollable::default(theme, status)
    }
}

pub(crate) fn progress(theme: &Theme) -> progress_bar::Style {
    progress_bar::Style {
        background: text_with(theme, LINE_OPACITY).into(),
        bar: theme.palette().primary.into(),
        border: Border::default(),
    }
}

fn text_with(theme: &Theme, opacity: f32) -> Color {
    theme.palette().text.scale_alpha(opacity)
}
