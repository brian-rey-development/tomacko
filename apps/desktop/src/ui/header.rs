//! Whether an e-reader is connected and, if not, how to connect it.

use iced::{
    Center, Element, Fill,
    widget::{Column, Row, center, column, container, row, text, text::Wrapping},
};
use inkferry_engine::{Device, Link, LinkFailure, Snapshot};

use super::{
    controls,
    icon::Icon,
    style::{self, Tone},
};
use crate::{desk::DeskMessage, texts::Texts};

const BYTES_PER_GB: u64 = 1_000_000_000;
const STEP_SIZE: f32 = 22.0;

pub(crate) fn view<'a>(snapshot: &'a Snapshot, texts: &'static Texts) -> Element<'a, DeskMessage> {
    let content = match &snapshot.link {
        Link::Waiting { last_failure } => view_waiting(snapshot, *last_failure, texts),
        Link::Connected {
            device,
            is_ejecting,
        } => view_connected(device, *is_ejecting, texts).into(),
    };
    controls::card(content).padding(style::CARD_PADDING).into()
}

fn view_waiting<'a>(
    snapshot: &Snapshot,
    last_failure: Option<LinkFailure>,
    texts: &'static Texts,
) -> Element<'a, DeskMessage> {
    let steps = texts
        .steps
        .iter()
        .enumerate()
        .map(|(index, step)| view_step(index + 1, step));
    column![
        view_title(
            controls::tile(Icon::Wifi, Tone::Accent).into(),
            texts.waiting,
            texts.same_network.to_owned(),
            row![view_settings(texts)],
        ),
        Column::with_children(steps).spacing(style::SMALL),
        controls::detail(manual_address(snapshot, texts)).style(style::muted),
    ]
    .extend(
        warning(snapshot, last_failure, texts)
            .map(|warning| controls::warning(controls::detail(warning), None).into()),
    )
    .spacing(style::MEDIUM)
    .into()
}

fn view_connected<'a>(
    device: &'a Device,
    is_ejecting: bool,
    texts: &'static Texts,
) -> Row<'a, DeskMessage> {
    let (label, action) = if is_ejecting {
        (texts.disconnecting, None)
    } else {
        (texts.disconnect, Some(DeskMessage::Eject))
    };
    view_title(
        controls::tile(Icon::BookOpen, Tone::Success).into(),
        &device.name,
        (texts.connected)(&gigabytes(device.free_bytes)),
        row![
            view_settings(texts),
            controls::small_button(Icon::Plug, label).on_press_maybe(action),
        ],
    )
}

fn view_title<'a>(
    icon: Element<'a, DeskMessage>,
    title: &'a str,
    detail: String,
    actions: Row<'a, DeskMessage>,
) -> Row<'a, DeskMessage> {
    let names = column![
        controls::title(title).wrapping(Wrapping::None),
        controls::detail(detail).style(style::muted),
    ];
    row![
        icon,
        container(names).width(Fill).clip(true),
        actions.spacing(style::SMALL).align_y(Center),
    ]
    .spacing(style::MEDIUM)
    .align_y(Center)
}

fn view_step(number: usize, step: &'static str) -> Element<'static, DeskMessage> {
    let number = center(controls::detail(number).font(style::BOLD))
        .width(STEP_SIZE)
        .height(STEP_SIZE)
        .style(|theme| Tone::Accent.area(theme));
    row![number, text(step)]
        .spacing(style::MEDIUM)
        .align_y(Center)
        .into()
}

fn view_settings(texts: &'static Texts) -> Element<'static, DeskMessage> {
    controls::icon_button(Icon::Settings, texts.settings, DeskMessage::OpenSettings)
}

/// What keeps the device from connecting, as far as it is known. A device that
/// failed did find this computer, so its failure says more than any obstacle.
fn warning(
    snapshot: &Snapshot,
    last_failure: Option<LinkFailure>,
    texts: &'static Texts,
) -> Option<&'static str> {
    match last_failure {
        Some(LinkFailure::WrongPassword) => Some(texts.wrong_password),
        Some(LinkFailure::ConnectionLost) => Some(texts.connection_lost),
        None => (!snapshot.is_discoverable).then_some(texts.not_discoverable),
    }
}

fn manual_address(snapshot: &Snapshot, texts: &'static Texts) -> String {
    let addresses: Vec<_> = snapshot
        .manual_addresses()
        .map(|address| address.to_string())
        .collect();
    if addresses.is_empty() {
        return texts.no_network.to_owned();
    }
    (texts.manual_address)(&addresses.join(" / "))
}

fn gigabytes(bytes: u64) -> String {
    let tenths = bytes / (BYTES_PER_GB / 10);
    format!("{}.{} GB", tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_space_has_one_decimal() {
        assert_eq!(gigabytes(12_345_678_901), "12.3 GB");
        assert_eq!(gigabytes(50_000_000), "0.0 GB");
    }
}
