//! Sizes, colors and widget styles.

#![expect(clippy::unreadable_literal, reason = "colors are read as RRGGBB")]

use iced::{
    Border, Color, Font, Padding, Theme, border, color, font,
    theme::{Mode, Palette},
    widget::{button, checkbox, container, progress_bar, rule, scrollable, text, text_input},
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

pub(crate) const BAR_PADDING: [f32; 2] = [MEDIUM, LARGE];
pub(crate) const BUTTON_PADDING: [f32; 2] = [6.0, 12.0];
/// For buttons without background at the right edge, so that they line up with it.
pub(crate) const LINK_PADDING: Padding = Padding {
    top: SMALL,
    right: 0.0,
    bottom: SMALL,
    left: 2.0 * SMALL,
};
pub(crate) const INPUT_PADDING: [f32; 2] = [7.0, MEDIUM];

pub(crate) const CHECKBOX_SIZE: f32 = 15.0;
pub(crate) const DOT_SIZE: f32 = 6.0;
pub(crate) const PROGRESS_HEIGHT: f32 = 4.0;
pub(crate) const SCROLLBAR_WIDTH: f32 = 6.0;
pub(crate) const SCROLLBAR_MARGIN: f32 = 2.0;

/// By name, because the one that `SansSerif` gives has no bold on macOS.
pub(crate) const FONT: Font = if cfg!(target_os = "macos") {
    Font::with_name("Helvetica Neue")
} else if cfg!(windows) {
    Font::with_name("Segoe UI")
} else {
    Font::DEFAULT
};
pub(crate) const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..FONT
};

const RADIUS: f32 = 6.0;

/// Much lower values do not reach a contrast of 4.5 on every background.
const MUTED_OPACITY: f32 = 0.66;
const LINE_OPACITY: f32 = 0.12;
const FILL_OPACITY: f32 = 0.08;

/// Dark enough for white text in both themes.
const ACTION: Color = color!(0x3b5f8c);
const ACTION_HOVERED: Color = color!(0x466d9d);
const ACTION_PRESSED: Color = color!(0x32527a);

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

/// For text that moves or changes. Without a background of its own, iced leaves
/// behind the edges of some letters.
pub(crate) fn surface(theme: &Theme) -> container::Style {
    container::Style::default().background(theme.palette().background)
}

pub(crate) fn success_dot(theme: &Theme) -> container::Style {
    container::Style::default()
        .background(theme.palette().success)
        .border(border::rounded(DOT_SIZE / 2.0))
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
pub(crate) fn primary(_: &Theme, status: button::Status) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Active => (ACTION, Color::WHITE),
        button::Status::Hovered => (ACTION_HOVERED, Color::WHITE),
        button::Status::Pressed => (ACTION_PRESSED, Color::WHITE),
        button::Status::Disabled => (ACTION.scale_alpha(0.4), Color::WHITE.scale_alpha(0.7)),
    };
    button::Style {
        background: Some(background.into()),
        text_color,
        border: border::rounded(RADIUS),
        ..button::Style::default()
    }
}

/// No background until the pointer is over it.
pub(crate) fn quiet(theme: &Theme, status: button::Status) -> button::Style {
    let (fill, text) = match status {
        button::Status::Active | button::Status::Disabled => (0.0, MUTED_OPACITY),
        button::Status::Hovered | button::Status::Pressed => (FILL_OPACITY, 1.0),
    };
    button::Style {
        background: Some(text_with(theme, fill).into()),
        text_color: text_with(theme, text),
        border: border::rounded(RADIUS),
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

pub(crate) fn check(theme: &Theme, status: checkbox::Status) -> checkbox::Style {
    let (checkbox::Status::Active { is_checked }
    | checkbox::Status::Hovered { is_checked }
    | checkbox::Status::Disabled { is_checked }) = status;
    let (background, border) = if is_checked {
        (ACTION, ACTION)
    } else {
        (theme.palette().background, text_with(theme, 0.5))
    };
    checkbox::Style {
        background: background.into(),
        icon_color: Color::WHITE,
        border: border::rounded(3).width(1).color(border),
        text_color: None,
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
