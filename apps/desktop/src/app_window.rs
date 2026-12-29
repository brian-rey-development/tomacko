//! The only window of the app, which can close while the app keeps running.

use std::time::Duration;

use iced::{Size, Subscription, Task, time, window};

use crate::{dock, logo::Logo};

const SIZE: Size = Size::new(480.0, 600.0);
const MIN_SIZE: Size = Size::new(420.0, 420.0);
const DOCK_INTERVAL: Duration = Duration::from_millis(300);

pub(crate) struct AppWindow {
    /// Present while the window is open.
    id: Option<window::Id>,
}

impl AppWindow {
    pub(crate) fn open<T: Send + 'static>() -> (Self, Task<T>) {
        let (id, opening) = window::open(settings());
        (Self { id: Some(id) }, opening.then(window::gain_focus))
    }

    /// Brings the window to the front, or opens it again.
    pub(crate) fn show<T: Send + 'static>(&mut self) -> Task<T> {
        if let Some(id) = self.id {
            return Task::batch([window::minimize(id, false), window::gain_focus(id)]);
        }
        dock::enter();
        let (window, opening) = Self::open();
        *self = window;
        opening
    }

    pub(crate) fn close<T>(&mut self) -> Task<T> {
        let Some(id) = self.id.take() else {
            return Task::none();
        };
        dock::leave();
        window::close(id)
    }

    /// On a Mac, opening an app that is already running only brings it to the
    /// front. No event says so, so it has to be checked.
    pub(crate) fn watch_dock(&self) -> Subscription<time::Instant> {
        if dock::IS_AVAILABLE && self.id.is_none() {
            time::every(DOCK_INTERVAL)
        } else {
            Subscription::none()
        }
    }

    pub(crate) fn show_if_wanted<T: Send + 'static>(&mut self) -> Task<T> {
        if self.id.is_none() && dock::is_in_front() {
            self.show()
        } else {
            Task::none()
        }
    }
}

fn settings() -> window::Settings {
    window::Settings {
        size: SIZE,
        min_size: Some(MIN_SIZE),
        icon: icon(),
        // `App` decides whether to stay in the tray or to quit.
        exit_on_close_request: false,
        #[cfg(target_os = "linux")]
        platform_specific: window::settings::PlatformSpecific {
            // The name of the `.desktop` file, which has the icon for Wayland.
            application_id: "tomacko".to_owned(),
            ..window::settings::PlatformSpecific::default()
        },
        ..window::Settings::default()
    }
}

fn icon() -> Option<window::Icon> {
    let logo = Logo::decode()?;
    window::icon::from_rgba(logo.rgba, logo.width, logo.height).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_valid() {
        assert!(icon().is_some());
    }
}
