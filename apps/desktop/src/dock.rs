//! Whether the app is in front on a Mac, where it can be without a window.

pub(crate) const IS_AVAILABLE: bool = cfg!(target_os = "macos");

#[cfg(target_os = "macos")]
mod application {
    use objc2::{MainThreadMarker, rc::Retained};
    use objc2_app_kit::NSApplication;

    fn current() -> Option<Retained<NSApplication>> {
        MainThreadMarker::new().map(NSApplication::sharedApplication)
    }

    pub(crate) fn is_in_front() -> bool {
        current().is_some_and(|app| app.isActive() && !app.isHidden())
    }

    pub(crate) fn enter() {
        if let Some(app) = current() {
            app.unhide(None);
        }
    }

    /// Gives the front to the previous app, so coming back can be noticed.
    pub(crate) fn leave() {
        if let Some(app) = current() {
            app.hide(None);
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod application {
    pub(crate) fn is_in_front() -> bool {
        false
    }

    pub(crate) fn enter() {}

    pub(crate) fn leave() {}
}

pub(crate) use application::{enter, is_in_front, leave};
