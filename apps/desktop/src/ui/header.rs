//! The state of the connection and, while there is none, how to connect.

use iced::{
    Element, Fill,
    widget::{column, container, row, text, text::Wrapping},
};
use inkferry_engine::{Device, Link, LinkFailure, Snapshot};

use super::{controls, icon::Icon, style};
use crate::{main_screen::MainMessage, texts::Texts};

const BYTES_PER_GB: u64 = 1_000_000_000;
const ICON_SIZE: f32 = 26.0;

pub(crate) fn view<'a>(snapshot: &'a Snapshot, texts: &'static Texts) -> Element<'a, MainMessage> {
    let content = match &snapshot.link {
        Link::Waiting { last_failure } => {
            let warning = warning(snapshot, *last_failure, texts)
                .map(|warning| controls::detail(warning).style(text::warning).into());
            let description = column![
                controls::title(texts.waiting),
                text(texts.how_to_connect),
                controls::detail(manual_address(snapshot, texts)).style(style::muted),
            ];
            row![
                Icon::WIFI.view(ICON_SIZE).style(style::muted),
                description
                    .extend(warning)
                    .spacing(style::SMALL)
                    .width(Fill),
                view_settings(texts),
            ]
        }
        Link::Connected {
            device,
            is_ejecting,
        } => row![
            Icon::TABLET.view(ICON_SIZE).style(text::success),
            view_device(device, texts),
            view_settings(texts),
            view_disconnect(*is_ejecting, texts),
        ],
    };
    content.spacing(style::MEDIUM).into()
}

fn view_device<'a>(device: &'a Device, texts: &'static Texts) -> Element<'a, MainMessage> {
    let free_space = (texts.connected)(&gigabytes(device.free_bytes));
    let description = column![
        controls::title(&device.name).wrapping(Wrapping::None),
        controls::detail(free_space).style(style::muted),
    ];
    container(description).width(Fill).clip(true).into()
}

fn view_disconnect(is_ejecting: bool, texts: &'static Texts) -> Element<'static, MainMessage> {
    let (label, action) = if is_ejecting {
        (texts.disconnecting, None)
    } else {
        (texts.disconnect, Some(MainMessage::Eject))
    };
    controls::small_button(label)
        .style(style::outlined)
        .on_press_maybe(action)
        .into()
}

fn view_settings(texts: &'static Texts) -> Element<'static, MainMessage> {
    controls::icon_button(Icon::SETTINGS, texts.settings, MainMessage::OpenSettings)
}

/// A device that failed to connect did find this computer, so its failure goes
/// before the discovery problem.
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
    (texts.manual_address)(&addresses.join(", "))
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
