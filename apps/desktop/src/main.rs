//! Sends books to `KOReader` from a window.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod app_window;
mod dock;
mod finder;
mod handoff;
mod logo;
mod main_screen;
mod startup;
mod texts;
mod tray;
mod ui;

use std::{
    env,
    path::{self, PathBuf},
};

use iced::{Pixels, Settings};
use tracing_subscriber::EnvFilter;

use app::App;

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
    iced::daemon(move || App::new(files.clone()), App::update, App::view)
        .title("Tomacko")
        .theme(App::theme)
        .subscription(App::subscription)
        .settings(Settings {
            fonts: vec![ui::ICON_FONT.into()],
            default_font: ui::FONT,
            default_text_size: Pixels(ui::BODY_SIZE),
            ..Settings::default()
        })
        .run()
}

fn is_taken_by_open_window(files: &[PathBuf]) -> bool {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .is_ok_and(|runtime| runtime.block_on(handoff::send(files)).is_ok())
}
