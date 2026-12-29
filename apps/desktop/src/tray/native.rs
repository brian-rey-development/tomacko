//! The tray of macOS and Windows.

use std::{error::Error, sync::Arc};

use iced::{
    Task,
    futures::{StreamExt, channel::mpsc, stream},
};
use tracing::warn;
use tray_icon::{
    MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};

use super::TrayEvent;
use crate::{logo::Logo, texts::Texts};

const OPEN: &str = "open";
const QUIT: &str = "quit";

/// Removes the icon when dropped.
pub(crate) type Icon = TrayIcon;

/// Has to be called from the main thread, once the app is running.
pub(crate) fn show(texts: &Texts) -> (Option<Icon>, Task<TrayEvent>) {
    match build(texts) {
        Ok(icon) => {
            let events = stream::iter([TrayEvent::Shown]).chain(listen());
            (Some(icon), Task::stream(events))
        }
        Err(error) => {
            warn!(%error, "cannot show the icon in the tray");
            (None, Task::none())
        }
    }
}

fn build(texts: &Texts) -> Result<TrayIcon, Box<dyn Error>> {
    let logo = Logo::decode().ok_or("the logo is not valid")?;
    let menu = Menu::with_items(&[
        &MenuItem::with_id(OPEN, texts.open, true, None),
        &MenuItem::with_id(QUIT, texts.quit, true, None),
    ])?;
    let icon = tray_icon::Icon::from_rgba(logo.rgba, logo.width, logo.height)?;
    Ok(TrayIconBuilder::new()
        .with_icon(icon)
        .with_tooltip("Tomacko")
        .with_menu(Box::new(menu))
        // On Windows, the left button opens the app.
        .with_menu_on_left_click(cfg!(target_os = "macos"))
        .build()?)
}

fn listen() -> mpsc::UnboundedReceiver<TrayEvent> {
    let (sender, events) = mpsc::unbounded();
    let clicks = sender.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        let event = match event.id.as_ref() {
            OPEN => TrayEvent::Open,
            QUIT => TrayEvent::Quit,
            _ => return,
        };
        let _ = sender.unbounded_send(event);
    })));
    TrayIconEvent::set_event_handler(Some(move |event| {
        if cfg!(windows) && is_left_click(&event) {
            let _ = clicks.unbounded_send(TrayEvent::Open);
        }
    }));
    events
}

fn is_left_click(event: &TrayIconEvent) -> bool {
    matches!(
        event,
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        }
    )
}
