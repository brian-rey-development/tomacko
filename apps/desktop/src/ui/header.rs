//! The state of the connection and, while there is none, how to connect.

use iced::{
    Center, Element, Fill,
    widget::{column, container, row, text, text::Wrapping},
};
use inkferry_engine::{Device, Link, LinkFailure, Snapshot};

use super::{controls, icon::Icon, style};
use crate::{main_screen::MainMessage, texts::Texts};

const BYTES_PER_GB: u64 = 1_000_000_000;
const ICON_SIZE: f32 = 20.0;
const CHECK_SIZE: f32 = 12.0;

pub(crate) fn view<'a>(snapshot: &'a Snapshot, texts: &'static Texts) -> Element<'a, MainMessage> {
    let settings = controls::icon_button(Icon::SETTINGS, texts.settings, MainMessage::OpenSettings);
    let content = match &snapshot.link {
        Link::Waiting { last_failure } => row![
            Icon::WIFI.view(ICON_SIZE).style(style::muted),
            view_instructions(snapshot, *last_failure, texts),
            settings,
        ],
        Link::Connected {
            device,
            is_ejecting,
        } => row![
            Icon::TABLET.view(ICON_SIZE),
            view_device(device, texts),
            settings,
            view_disconnect(*is_ejecting, texts),
        ]
        .align_y(Center),
    };
    content.spacing(style::MEDIUM).into()
}

fn view_instructions(
    snapshot: &Snapshot,
    last_failure: Option<LinkFailure>,
    texts: &'static Texts,
) -> Element<'static, MainMessage> {
    let warning = warning(snapshot, last_failure, texts)
        .map(|warning| controls::detail(warning).style(text::warning).into());
    column![
        controls::heading(texts.waiting),
        text(texts.how_to_connect),
        controls::detail(manual_address(snapshot, texts)).style(style::muted),
    ]
    .extend(warning)
    .spacing(style::SMALL / 2.0)
    .width(Fill)
    .into()
}

fn view_device<'a>(device: &'a Device, texts: &'static Texts) -> Element<'a, MainMessage> {
    let (name, model) = split_model(&device.name);
    let free_space = (texts.available)(&gigabytes(device.free_bytes));
    let details: Vec<_> = [Some(texts.connected), model, Some(&free_space)]
        .into_iter()
        .flatten()
        .collect();
    let details = row![
        Icon::CIRCLE_CHECK.view(CHECK_SIZE).style(text::success),
        controls::detail(details.join(" · "))
            .style(style::muted)
            .wrapping(Wrapping::None),
    ];
    let description = column![
        controls::heading(name).wrapping(Wrapping::None),
        details.spacing(style::SMALL / 2.0).align_y(Center),
    ];
    container(description).width(Fill).clip(true).into()
}

fn view_disconnect(is_ejecting: bool, texts: &'static Texts) -> Element<'static, MainMessage> {
    let (label, action) = if is_ejecting {
        (texts.disconnecting, None)
    } else {
        (texts.disconnect, Some(MainMessage::Eject))
    };
    controls::text_button(controls::detail(label))
        .style(style::outlined)
        .on_press_maybe(action)
        .into()
}

/// `KOReader` calls itself `KOReader (<model>)`.
fn split_model(name: &str) -> (&str, Option<&str>) {
    name.strip_suffix(')')
        .and_then(|name| name.split_once(" ("))
        .map_or((name, None), |(name, model)| (name, Some(model)))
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
    fn the_model_is_not_part_of_the_name() {
        assert_eq!(
            split_model("KOReader (Kobo_nova)"),
            ("KOReader", Some("Kobo_nova"))
        );
        assert_eq!(split_model("My e-reader"), ("My e-reader", None));
    }

    #[test]
    fn free_space_has_one_decimal() {
        assert_eq!(gigabytes(12_345_678_901), "12.3 GB");
        assert_eq!(gigabytes(50_000_000), "0.0 GB");
    }
}
