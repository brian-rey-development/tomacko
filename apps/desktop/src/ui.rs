//! What the window looks like, from top to bottom: the header with the state of
//! the connection and the queue with the books.

mod controls;
mod failure;
mod header;
mod icon;
mod queue;
mod settings_form;
mod style;

use iced::{
    Element,
    widget::{center, column, container, text},
};

pub(crate) use icon::ICON_FONT;
pub(crate) use settings_form::SettingsForm;
pub(crate) use style::{BODY_SIZE, theme};

use crate::{
    app::{Message, Stage},
    desk::Desk,
    texts::Texts,
};

pub(crate) fn view<'a>(stage: &'a Stage, texts: &'static Texts) -> Element<'a, Message> {
    let content = match stage {
        Stage::Starting(_) => view_pause(texts.starting),
        Stage::Running(desk) => view_desk(desk, texts),
        Stage::Closing => view_pause(texts.closing),
        Stage::Failed(error) => failure::view(error, texts),
    };
    container(content).padding(style::LARGE).into()
}

fn view_pause(reason: &str) -> Element<'_, Message> {
    center(text(reason).style(style::muted)).into()
}

fn view_desk<'a>(desk: &'a Desk, texts: &'static Texts) -> Element<'a, Message> {
    if let Some(form) = &desk.form {
        return form.view(desk.is_busy(), texts);
    }
    let content = column![
        header::view(&desk.snapshot, texts),
        queue::view(desk, texts),
    ]
    .spacing(style::LARGE);
    Element::from(content).map(Message::Desk)
}
