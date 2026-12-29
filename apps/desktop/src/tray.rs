//! The icon next to the clock, which keeps the app at hand without a window.

#[cfg(not(any(target_os = "macos", windows)))]
#[path = "tray/linux.rs"]
mod system;
#[cfg(any(target_os = "macos", windows))]
#[path = "tray/native.rs"]
mod system;

pub(crate) use system::{Icon, show};

#[derive(Debug, Clone, Copy)]
pub(crate) enum TrayEvent {
    /// The icon is there. Some Linux desktops have no place for it.
    Shown,
    Open,
    Quit,
}
