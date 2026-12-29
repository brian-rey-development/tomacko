//! The visual language: white cards over a soft page, one accent for what can be
//! done and a color for each thing that can happen.

#![expect(clippy::unreadable_literal, reason = "colors are read as RRGGBB")]

use iced::{
    Border, Color, Font, Padding, Theme, border, color, font,
    theme::{Mode, Palette},
    widget::{button, container, progress_bar, rule, scrollable, text, text_input},
};

/// Spacing between unrelated things, and around the window.
pub(crate) const LARGE: f32 = 20.0;
/// Spacing between the parts of one thing.
pub(crate) const MEDIUM: f32 = 12.0;
/// Spacing between the border of a card and what is in it.
pub(crate) const CARD_PADDING: f32 = 16.0;
/// Spacing between things that go together.
pub(crate) const SMALL: f32 = 6.0;

pub(crate) const TITLE_SIZE: f32 = 20.0;
pub(crate) const HEADING_SIZE: f32 = 17.0;
pub(crate) const BODY_SIZE: f32 = 15.0;
pub(crate) const DETAIL_SIZE: f32 = 13.0;
pub(crate) const TINY_SIZE: f32 = 10.0;

pub(crate) const BUTTON_PADDING: Padding = Padding {
    top: 10.0,
    right: 16.0,
    bottom: 10.0,
    left: 16.0,
};
pub(crate) const SMALL_BUTTON_PADDING: Padding = Padding {
    top: 6.0,
    right: 10.0,
    bottom: 6.0,
    left: 10.0,
};

/// What a list needs to stay inside of the round corners of its card.
pub(crate) const LIST_PADDING: [f32; 2] = [8.0, 1.0];

pub(crate) const PROGRESS_HEIGHT: f32 = 3.0;

pub(crate) const BOLD: Font = Font {
    weight: font::Weight::Bold,
    ..Font::DEFAULT
};

/// The width of a scrollbar and its distance to the border.
pub(crate) const SCROLLBAR_WIDTH: f32 = 6.0;
pub(crate) const SCROLLBAR_MARGIN: f32 = 2.0;

const RADIUS: f32 = 8.0;
const CARD_RADIUS: f32 = 12.0;

/// The least that still reads well on every surface.
const MUTED_OPACITY: f32 = 0.66;
const BORDER_OPACITY: f32 = 0.5;
const TINT_OPACITY: f32 = 0.12;

const PAPER: Palette = Palette {
    background: color!(0xf3f3f1),
    text: color!(0x1b1d21),
    primary: color!(0x24508a),
    success: color!(0x25692a),
    warning: color!(0x805300),
    danger: color!(0xb3261e),
};

const INK: Palette = Palette {
    background: color!(0x141518),
    text: color!(0xececec),
    primary: color!(0x9cc2f2),
    success: color!(0x8fd19e),
    warning: color!(0xe6b566),
    danger: color!(0xf2a19a),
};

const PAPER_SURFACE: Color = color!(0xffffff);
const INK_SURFACE: Color = color!(0x202226);

pub(crate) fn theme(mode: Mode) -> Theme {
    match mode {
        Mode::None | Mode::Light => Theme::custom("Paper", PAPER),
        Mode::Dark => Theme::custom("Ink", INK),
    }
}

/// What a color says.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Tone {
    Muted,
    Accent,
    Success,
    Warning,
    Danger,
}

impl Tone {
    /// For text and icons.
    pub(crate) fn text(self, theme: &Theme) -> text::Style {
        text::Style {
            color: Some(self.color(theme)),
        }
    }

    /// For small areas, with their text in the same tone.
    pub(crate) fn area(self, theme: &Theme) -> container::Style {
        let color = self.color(theme);
        container::Style::default()
            .background(Color {
                a: TINT_OPACITY,
                ..color
            })
            .color(color)
            .border(border::rounded(RADIUS))
    }

    fn color(self, theme: &Theme) -> Color {
        let palette = theme.palette();
        match self {
            Self::Muted => palette.text.scale_alpha(MUTED_OPACITY),
            Self::Accent => palette.primary,
            Self::Success => palette.success,
            Self::Warning => palette.warning,
            Self::Danger => palette.danger,
        }
    }
}

/// There is no shadow because iced paints it again, darker, on every update.
pub(crate) fn card(theme: &Theme) -> container::Style {
    container::Style::default()
        .background(surface(theme))
        .border(border::rounded(CARD_RADIUS).width(1).color(faint(theme)))
}

/// A card that is about to receive files.
pub(crate) fn drop_target(theme: &Theme) -> container::Style {
    let accent = theme.palette().primary;
    Tone::Accent
        .area(theme)
        .border(border::rounded(CARD_RADIUS).width(2).color(accent))
}

/// Paints what is behind a row of the queue. When a row moves, iced repaints its
/// background whole but forgets the edges of letters that stick out of theirs.
pub(crate) fn row(theme: &Theme) -> container::Style {
    container::Style::default().background(surface(theme))
}

pub(crate) fn hint(theme: &Theme) -> container::Style {
    container::Style::default()
        .background(theme.palette().text)
        .color(theme.palette().background)
        .border(border::rounded(RADIUS))
}

pub(crate) fn primary(theme: &Theme, status: button::Status) -> button::Style {
    let accent = theme.palette().primary;
    let opacity = match status {
        button::Status::Active => 1.0,
        button::Status::Hovered => 0.9,
        button::Status::Pressed => 0.8,
        button::Status::Disabled => 0.4,
    };
    button::Style {
        background: Some(accent.scale_alpha(opacity).into()),
        text_color: surface(theme),
        border: border::rounded(RADIUS),
        ..button::Style::default()
    }
}

pub(crate) fn outlined(theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(match status {
            button::Status::Active | button::Status::Disabled => surface(theme).into(),
            button::Status::Hovered | button::Status::Pressed => faint(theme).into(),
        }),
        text_color: text_of_button(theme, status),
        border: border::rounded(RADIUS)
            .width(1)
            .color(theme.palette().text.scale_alpha(0.2)),
        ..button::Style::default()
    }
}

/// A button without shape until the pointer is over it.
pub(crate) fn quiet(theme: &Theme, status: button::Status) -> button::Style {
    let is_active = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style {
        background: is_active.then(|| faint(theme).into()),
        text_color: if is_active {
            theme.palette().text
        } else {
            Tone::Muted.color(theme)
        },
        border: border::rounded(RADIUS),
        ..button::Style::default()
    }
}

pub(crate) fn input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border = border::rounded(RADIUS);
    text_input::Style {
        border: match status {
            text_input::Status::Focused { .. } => border.width(2).color(theme.palette().primary),
            _ => border
                .width(1)
                .color(theme.palette().text.scale_alpha(BORDER_OPACITY)),
        },
        background: surface(theme).into(),
        ..text_input::default(theme, status)
    }
}

/// Only the part that moves is visible, and it stands out when it can be dragged.
pub(crate) fn scrollbar(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let opacity = match status {
        scrollable::Status::Active { .. } => 0.2,
        scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. } => 0.4,
    };
    let rail = scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: theme.palette().text.scale_alpha(opacity).into(),
            border: border::rounded(SCROLLBAR_WIDTH / 2.0),
        },
    };
    scrollable::Style {
        vertical_rail: rail,
        horizontal_rail: rail,
        ..scrollable::default(theme, status)
    }
}

pub(crate) fn line(theme: &Theme) -> rule::Style {
    rule::Style {
        color: faint(theme),
        ..rule::default(theme)
    }
}

pub(crate) fn progress(theme: &Theme) -> progress_bar::Style {
    progress_bar::Style {
        background: faint(theme).into(),
        bar: theme.palette().primary.into(),
        border: Border::default(),
    }
}

pub(crate) fn muted(theme: &Theme) -> text::Style {
    Tone::Muted.text(theme)
}

fn surface(theme: &Theme) -> Color {
    if theme.extended_palette().is_dark {
        INK_SURFACE
    } else {
        PAPER_SURFACE
    }
}

fn faint(theme: &Theme) -> Color {
    theme.palette().text.scale_alpha(0.08)
}

fn text_of_button(theme: &Theme, status: button::Status) -> Color {
    match status {
        button::Status::Disabled => Tone::Muted.color(theme),
        _ => theme.palette().text,
    }
}
