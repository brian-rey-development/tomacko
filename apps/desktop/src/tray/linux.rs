//! The tray of the Linux desktops that have one.

use iced::{
    Task,
    futures::{StreamExt, channel::mpsc, stream},
};
use ksni::{MenuItem, ToolTip, Tray, TrayMethods, menu::StandardItem};
use tracing::warn;

use super::TrayEvent;
use crate::{logo::Logo, texts::Texts};

const RGBA_BYTES: usize = 4;

/// Never exists, because the icon lives as long as its events are followed.
pub(crate) enum Icon {}

struct AppTray {
    texts: &'static Texts,
    icon: Vec<ksni::Icon>,
    sender: mpsc::UnboundedSender<TrayEvent>,
}

impl AppTray {
    fn send(&self, event: TrayEvent) {
        let _ = self.sender.unbounded_send(event);
    }
}

impl Tray for AppTray {
    fn id(&self) -> String {
        "tomacko".to_owned()
    }

    fn title(&self) -> String {
        "Tomacko".to_owned()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: self.title(),
            ..ToolTip::default()
        }
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.icon.clone()
    }

    fn activate(&mut self, _: i32, _: i32) {
        self.send(TrayEvent::Open);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            item(self.texts.open, TrayEvent::Open),
            item(self.texts.quit, TrayEvent::Quit),
        ]
    }
}

pub(crate) fn show(texts: &'static Texts) -> (Option<Icon>, Task<TrayEvent>) {
    let events = stream::once(start(texts)).filter_map(|events| async { events });
    (None, Task::stream(events.flatten()))
}

async fn start(texts: &'static Texts) -> Option<impl stream::Stream<Item = TrayEvent>> {
    let (sender, events) = mpsc::unbounded();
    let tray = AppTray {
        texts,
        icon: Logo::decode().map(to_argb).into_iter().collect(),
        sender,
    };
    let handle = tray
        .spawn()
        .await
        .inspect_err(|error| warn!(%error, "cannot show the icon in the tray"))
        .ok()?;
    let events = events.map(move |event| {
        let _keep_alive = &handle;
        event
    });
    Some(stream::iter([TrayEvent::Shown]).chain(events))
}

fn item(label: &str, event: TrayEvent) -> MenuItem<AppTray> {
    StandardItem {
        label: label.to_owned(),
        activate: Box::new(move |tray: &mut AppTray| tray.send(event)),
        ..StandardItem::default()
    }
    .into()
}

fn to_argb(mut logo: Logo) -> ksni::Icon {
    for pixel in logo.rgba.as_chunks_mut::<RGBA_BYTES>().0 {
        pixel.rotate_right(1);
    }
    ksni::Icon {
        width: logo.width.cast_signed(),
        height: logo.height.cast_signed(),
        data: logo.rgba,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_transparency_of_the_icon_goes_first() {
        let logo = Logo {
            rgba: vec![1, 2, 3, 255],
            width: 1,
            height: 1,
        };
        assert_eq!(to_argb(logo).data, [255, 1, 2, 3]);
    }
}
