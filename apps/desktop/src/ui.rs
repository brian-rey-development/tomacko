//! Everything the window draws.

mod controls;
mod failure;
mod header;
mod icon;
mod queue;
mod rejected;
mod settings_form;
mod style;

use iced::{
    Element,
    widget::{center, text},
};

pub(crate) use icon::ICON_FONT;
pub(crate) use settings_form::SettingsForm;
pub(crate) use style::{BODY_SIZE, FONT, theme};

use crate::{
    app::{Message, Stage},
    main_screen::MainScreen,
    texts::Texts,
};

pub(crate) fn view<'a>(stage: &'a Stage, texts: &'static Texts) -> Element<'a, Message> {
    match stage {
        Stage::Starting(_) => view_wait(texts.starting),
        Stage::Running(screen) => view_main(screen, texts),
        Stage::Closing { is_sending: false } => view_wait(texts.closing),
        Stage::Closing { is_sending: true } => view_wait(texts.closing_after_book),
        Stage::Failed(error, _) => failure::view(error, texts),
    }
}

fn view_wait(reason: &str) -> Element<'_, Message> {
    center(text(reason).style(style::muted)).into()
}

fn view_main<'a>(screen: &'a MainScreen, texts: &'static Texts) -> Element<'a, Message> {
    if let Some(form) = &screen.form {
        return form.view(screen.is_busy(), texts);
    }
    controls::page(
        header::view(&screen.snapshot, texts),
        queue::view(screen, texts),
        queue::view_actions(screen, texts),
    )
    .map(Message::Main)
}
