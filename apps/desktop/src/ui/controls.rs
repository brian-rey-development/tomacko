//! Widgets shared by several screens.

use iced::{
    Center, Element, Fill,
    widget::{
        Button, ProgressBar, Rule, Text, button, column, container, progress_bar, row, rule, text,
        tooltip,
    },
};

use super::{icon::Icon, style};

const ICON_SIZE: f32 = 15.0;

/// A bar at the top, a bar at the bottom and the content in between.
pub(super) fn page<'a, Message: 'a>(
    header: impl Into<Element<'a, Message>>,
    content: impl Into<Element<'a, Message>>,
    footer: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let bar = |content| container(content).padding(style::BAR_PADDING).width(Fill);
    column![
        bar(header.into()),
        separator(),
        container(content).height(Fill),
        separator(),
        bar(footer.into()),
    ]
    .into()
}

pub(super) fn separator<'a>() -> Rule<'a> {
    rule::horizontal(1).style(style::line)
}

pub(super) fn heading<'a>(content: impl text::IntoFragment<'a>) -> Text<'a> {
    text(content).size(style::HEADING_SIZE).font(style::BOLD)
}

pub(super) fn detail<'a>(content: impl text::IntoFragment<'a>) -> Text<'a> {
    text(content).size(style::DETAIL_SIZE)
}

pub(super) fn small_icon<'a>(icon: Icon) -> Text<'a> {
    icon.view(ICON_SIZE)
}

pub(super) fn progress<'a>(percent: u8) -> ProgressBar<'a> {
    progress_bar(0.0..=100.0, f32::from(percent))
        .girth(style::PROGRESS_HEIGHT)
        .style(style::progress)
}

/// Text next to its icon, to put in a button.
pub(super) fn labeled<'a, Message: 'a>(icon: Icon, label: &'a str) -> Element<'a, Message> {
    row![small_icon(icon), text(label)]
        .spacing(style::SMALL)
        .align_y(Center)
        .into()
}

pub(super) fn text_button<'a, Message: 'a>(
    label: impl Into<Element<'a, Message>>,
) -> Button<'a, Message> {
    button(label).padding(style::BUTTON_PADDING)
}

/// The label shows up while the pointer is over the button.
pub(super) fn icon_button<'a, Message: Clone + 'a>(
    icon: Icon,
    label: &'a str,
    message: Message,
) -> Element<'a, Message> {
    let button = button(small_icon(icon))
        .padding(style::ICON_BUTTON_PADDING)
        .style(style::link)
        .on_press(message);
    let hint = container(detail(label))
        .padding(style::SMALL)
        .style(style::hint);
    tooltip(button, hint, tooltip::Position::Bottom).into()
}
