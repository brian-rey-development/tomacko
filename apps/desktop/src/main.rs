//! Sends books to `KOReader` from a window.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod finder;
mod handoff;
mod main_screen;
mod texts;
mod ui;

use std::{
    env,
    io::Cursor,
    path::{self, PathBuf},
};

use iced::{Pixels, Settings, Size, window};
use tracing_subscriber::EnvFilter;

use app::App;

const WINDOW_ICON: &[u8] = include_bytes!("../assets/icon.png");
const WINDOW_SIZE: Size = Size::new(480.0, 600.0);
const MIN_WINDOW_SIZE: Size = Size::new(420.0, 420.0);

fn main() -> iced::Result {
    let files: Vec<PathBuf> = env::args_os()
        .skip(1)
        .filter_map(|file| path::absolute(file).ok())
        .collect();
    if is_taken_by_open_window(&files) {
        return Ok(());
    }
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    iced::application(move || App::new(files.clone()), App::update, App::view)
        .title("Tomacko")
        .theme(App::theme)
        .subscription(App::subscription)
        .settings(Settings {
            fonts: vec![ui::ICON_FONT.into()],
            default_font: ui::FONT,
            default_text_size: Pixels(ui::BODY_SIZE),
            ..Settings::default()
        })
        .window(window::Settings {
            size: WINDOW_SIZE,
            min_size: Some(MIN_WINDOW_SIZE),
            icon: window_icon(),
            // `App` exits once the device is disconnected.
            exit_on_close_request: false,
            ..window::Settings::default()
        })
        .run()
}

fn is_taken_by_open_window(files: &[PathBuf]) -> bool {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .is_ok_and(|runtime| runtime.block_on(handoff::send(files)).is_ok())
}

fn window_icon() -> Option<window::Icon> {
    let mut reader = png::Decoder::new(Cursor::new(WINDOW_ICON))
        .read_info()
        .ok()?;
    let mut pixels = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut pixels).ok()?;
    window::icon::from_rgba(pixels, info.width, info.height).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_icon_is_valid() {
        assert!(window_icon().is_some());
    }
}
