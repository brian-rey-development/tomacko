//! The pieces that several screens share, so they always look the same.

use iced::{
    Center, Element, Fill,
    widget::{Button, Container, Text, button, center, container, row, text, tooltip},
};

use super::{
    icon::Icon,
    style::{self, Tone},
};

const ICON_SIZE: f32 = 16.0;
const TILE_SIZE: f32 = 44.0;
const TILE_ICON_SIZE: f32 = 22.0;

pub(super) fn title(content: &str) -> Text<'_> {
    text(content).size(style::TITLE_SIZE).font(style::BOLD)
}

pub(super) fn detail<'a>(content: impl text::IntoFragment<'a>) -> Text<'a> {
    text(content).size(style::DETAIL_SIZE)
}

pub(super) fn card<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
) -> Container<'a, Message> {
    container(content).width(Fill).style(style::card)
}

/// A large icon that says what a screen or a card is about.
pub(super) fn tile<'a, Message: 'a>(icon: Icon, tone: Tone) -> Container<'a, Message> {
    center(icon.view(TILE_ICON_SIZE))
        .width(TILE_SIZE)
        .height(TILE_SIZE)
        .style(move |theme| tone.area(theme))
}

/// Something that needs attention, along with what can be done about it.
pub(super) fn warning<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    action: Option<Element<'a, Message>>,
) -> Container<'a, Message> {
    let content = row![
        Icon::Warning.view(ICON_SIZE),
        container(content).width(Fill)
    ];
    container(content.extend(action).spacing(style::MEDIUM))
        .padding(style::MEDIUM)
        .style(|theme| Tone::Warning.area(theme))
}

/// The one thing to do next. There is at most one on screen.
pub(super) fn primary_button<'a, Message: 'a>(icon: Icon, label: &'a str) -> Button<'a, Message> {
    button(labeled(icon, text(label).font(style::BOLD)))
        .padding(style::BUTTON_PADDING)
        .style(style::primary)
}

/// The alternative to a primary button, next to it.
pub(super) fn secondary_button<'a, Message: 'a>(icon: Icon, label: &'a str) -> Button<'a, Message> {
    button(labeled(icon, text(label)))
        .padding(style::BUTTON_PADDING)
        .style(style::outlined)
}

/// An action about something nearby.
pub(super) fn small_button<'a, Message: 'a>(icon: Icon, label: &'a str) -> Button<'a, Message> {
    button(labeled(icon, detail(label)))
        .padding(style::SMALL_BUTTON_PADDING)
        .style(style::outlined)
}

/// An action that is common enough to be known by its icon. The label shows up
/// when the pointer is over it.
pub(super) fn icon_button<'a, Message: Clone + 'a>(
    icon: Icon,
    label: &'a str,
    message: Message,
) -> Element<'a, Message> {
    let button = button(icon.view(ICON_SIZE))
        .padding(style::SMALL_BUTTON_PADDING)
        .style(style::quiet)
        .on_press(message);
    let hint = container(detail(label))
        .padding(style::SMALL)
        .style(style::hint);
    tooltip(button, hint, tooltip::Position::Bottom).into()
}

/// Text after the icon that represents it.
pub(super) fn labeled<'a, Message: 'a>(icon: Icon, label: Text<'a>) -> Element<'a, Message> {
    row![icon.view(ICON_SIZE), label]
        .spacing(style::SMALL)
        .align_y(Center)
        .into()
}
