//! Widgets shared by several screens.

use iced::{
    Center, Element, Fill,
    widget::{Button, Text, button, column, container, row, rule, text, tooltip},
};

use super::{icon::Icon, style};

const ICON_SIZE: f32 = 16.0;

/// A bar at the top, a bar at the bottom and the content in between.
pub(super) fn page<'a, Message: 'a>(
    header: impl Into<Element<'a, Message>>,
    content: impl Into<Element<'a, Message>>,
    footer: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let bar = |content| {
        container(content)
            .padding(style::BAR_PADDING)
            .width(Fill)
            .style(style::bar)
    };
    column![
        bar(header.into()),
        rule::horizontal(1).style(style::line),
        container(content).height(Fill),
        rule::horizontal(1).style(style::line),
        bar(footer.into()),
    ]
    .into()
}

pub(super) fn title(content: &str) -> Text<'_> {
    text(content).size(style::TITLE_SIZE).font(style::BOLD)
}

pub(super) fn detail<'a>(content: impl text::IntoFragment<'a>) -> Text<'a> {
    text(content).size(style::DETAIL_SIZE)
}

pub(super) fn small_icon<'a>(icon: Icon) -> Text<'a> {
    icon.view(ICON_SIZE)
}

/// Text next to its icon, for [`large_button`].
pub(super) fn labeled<'a, Message: 'a>(icon: Icon, label: &'a str) -> Element<'a, Message> {
    row![small_icon(icon), text(label)]
        .spacing(style::SMALL)
        .align_y(Center)
        .into()
}

pub(super) fn large_button<'a, Message: 'a>(
    label: impl Into<Element<'a, Message>>,
) -> Button<'a, Message> {
    button(label).padding(style::LARGE_BUTTON_PADDING)
}

pub(super) fn small_button<'a, Message: 'a>(label: &'a str) -> Button<'a, Message> {
    button(detail(label)).padding(style::SMALL_BUTTON_PADDING)
}

pub(super) fn icon_button<'a, Message: Clone + 'a>(
    icon: Icon,
    label: &'a str,
    message: Message,
) -> Element<'a, Message> {
    let button = button(small_icon(icon))
        .padding(style::SMALL)
        .style(style::quiet)
        .on_press(message);
    with_hint(button, label)
}

/// Shows the label while the pointer is over the content.
pub(super) fn with_hint<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    label: &'a str,
) -> Element<'a, Message> {
    let hint = container(detail(label))
        .padding(style::SMALL)
        .style(style::hint);
    tooltip(content, hint, tooltip::Position::Bottom).into()
}
