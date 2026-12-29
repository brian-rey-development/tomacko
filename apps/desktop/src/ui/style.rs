//! Sizes, colors and widget styles.

#![expect(clippy::unreadable_literal, reason = "colors are read as RRGGBB")]

use iced::{
    Border, Color, Font, Padding, Theme, border, color, font,
    theme::{Mode, Palette},
    widget::{button, container, progress_bar, rule, scrollable, text, text_input},
};

/// Between groups, and from the content to the edge of the window.
pub(crate) const LARGE: f32 = 16.0;
/// Between the parts of a group.
pub(crate) const MEDIUM: f32 = 10.0;
/// Between things that read as one.
pub(crate) const SMALL: f32 = 6.0;

pub(crate) const HEADING_SIZE: f32 = 14.0;
pub(crate) const BODY_SIZE: f32 = 13.0;
pub(crate) const DETAIL_SIZE: f32 = 12.0;
pub(crate) const LABEL_SIZE: f32 = 11.0;

pub(crate) const BAR_PADDING: [f32; 2] = [MEDIUM, LARGE];
pub(crate) const BUTTON_PADDING: [f32; 2] = [6.0, 12.0];
/// Nothing on the right, so that the icon lines up with the edge of the content.
pub(crate) const ICON_BUTTON_PADDING: Padding = Padding {
    top: SMALL,
    right: 0.0,
    bottom: SMALL,
    left: 2.0 * SMALL,
};
pub(crate) const INPUT_PADDING: [f32; 2] = [7.0, MEDIUM];

pub(crate) const PROGRESS_HEIGHT: f32 = 4.0;
pub(crate) const SCROLLBAR_WIDTH: f32 = 6.0;
pub(crate) const SCROLLBAR_MARGIN: f32 = 2.0;

pub(crate) const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..Font::DEFAULT
};

const RADIUS: f32 = 6.0;
/// More than half the height of any button, which makes its ends round.
const BUTTON_RADIUS: f32 = 20.0;

/// Lower values do not reach a contrast of 4.5 on every background.
const MUTED_OPACITY: f32 = 0.66;
const LINE_OPACITY: f32 = 0.12;
const FILL_OPACITY: f32 = 0.08;

const LIGHT: Palette = Palette {
    background: color!(0xffffff),
    text: color!(0x1b1d21),
    primary: color!(0x3f6ea5),
    success: color!(0x25692a),
    warning: color!(0x805300),
    danger: color!(0xb3261e),
};

const DARK: Palette = Palette {
    background: color!(0x151517),
    text: color!(0xececec),
    primary: color!(0x5b86b8),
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
    container::Style::default().background(theme.palette().primary.scale_alpha(LINE_OPACITY))
}

pub(crate) fn hint(theme: &Theme) -> container::Style {
    container::Style::default()
        .background(theme.palette().text)
        .color(theme.palette().background)
        .border(border::rounded(RADIUS))
}

/// For the main action of a screen.
pub(crate) fn filled(theme: &Theme, status: button::Status) -> button::Style {
    let (fill, text) = match status {
        button::Status::Active => (FILL_OPACITY, 1.0),
        button::Status::Hovered => (0.14, 1.0),
        button::Status::Pressed => (0.18, 1.0),
        button::Status::Disabled => (0.04, 0.4),
    };
    button::Style {
        background: Some(text_with(theme, fill).into()),
        text_color: text_with(theme, text),
        border: border::rounded(BUTTON_RADIUS),
        ..button::Style::default()
    }
}

pub(crate) fn outlined(theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        border: border::rounded(BUTTON_RADIUS)
            .width(1)
            .color(text_with(theme, 0.2)),
        ..quiet(theme, status)
    }
}

/// No background or border until the pointer is over it.
pub(crate) fn quiet(theme: &Theme, status: button::Status) -> button::Style {
    let (fill, text) = match status {
        button::Status::Active | button::Status::Disabled => (0.0, MUTED_OPACITY),
        button::Status::Hovered | button::Status::Pressed => (FILL_OPACITY, 1.0),
    };
    button::Style {
        background: Some(text_with(theme, fill).into()),
        text_color: text_with(theme, text),
        border: border::rounded(BUTTON_RADIUS),
        ..button::Style::default()
    }
}

/// A button that is only its text or its icon.
pub(crate) fn link(theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: None,
        ..quiet(theme, status)
    }
}

pub(crate) fn input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let (width, color) = match status {
        text_input::Status::Focused { .. } => (2, theme.palette().primary),
        _ => (1, text_with(theme, 0.5)),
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
        border: border::rounded(PROGRESS_HEIGHT / 2.0),
    }
}

fn text_with(theme: &Theme, opacity: f32) -> Color {
    theme.palette().text.scale_alpha(opacity)
}
