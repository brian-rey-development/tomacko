//! Sends books to `KOReader` from a window.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod main_screen;
mod texts;
mod ui;

use iced::{Pixels, Settings, Size, window};
use tracing_subscriber::EnvFilter;

use app::App;

const WINDOW_SIZE: Size = Size::new(480.0, 600.0);
const MIN_WINDOW_SIZE: Size = Size::new(420.0, 420.0);

fn main() -> iced::Result {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    iced::application(App::new, App::update, App::view)
        .title("Inkferry")
        .theme(App::theme)
        .subscription(App::subscription)
        .settings(Settings {
            fonts: vec![ui::ICON_FONT.into()],
            default_text_size: Pixels(ui::BODY_SIZE),
            ..Settings::default()
        })
        .window(window::Settings {
            size: WINDOW_SIZE,
            min_size: Some(MIN_WINDOW_SIZE),
            // `App` exits once the device is disconnected.
            exit_on_close_request: false,
            ..window::Settings::default()
        })
        .run()
}
