//! The screen shown when the engine cannot start.

use iced::{
    Center, Element,
    widget::{center, column, text},
};
use inkferry_engine::EngineError;
use inkferry_storage::StorageError;

use super::{controls, icon::Icon, style};
use crate::{app::Message, texts::Texts};

const ICON_SIZE: f32 = 24.0;

pub(super) fn view<'a>(error: &EngineError, texts: &'static Texts) -> Element<'a, Message> {
    let cause = system_error(error)
        .map(|cause| controls::detail(cause).style(style::muted).center().into());
    let retry = controls::text_button(texts.try_again)
        .style(style::primary)
        .on_press(Message::Start);
    let content = column![
        Icon::TRIANGLE_ALERT.view(ICON_SIZE).style(text::danger),
        controls::heading(texts.cannot_start),
        text(describe(error, texts)).center(),
    ]
    .extend(cause)
    .push(retry);
    center(content.spacing(style::MEDIUM).align_x(Center))
        .padding(style::LARGE)
        .into()
}

fn describe(error: &EngineError, texts: &'static Texts) -> String {
    match error {
        EngineError::NoPort { port, .. } => (texts.no_free_port)(*port),
        EngineError::Storage(error) => match error {
            StorageError::NoHomeFolder => texts.no_home_folder.to_owned(),
            StorageError::InUse => texts.already_open.to_owned(),
            StorageError::Io { path, .. } => (texts.no_access)(&path.to_string_lossy()),
            StorageError::Damaged { path, .. } => (texts.damaged)(&path.to_string_lossy()),
        },
    }
}

fn system_error(error: &EngineError) -> Option<String> {
    match error {
        EngineError::NoPort { source, .. }
        | EngineError::Storage(StorageError::Io { source, .. }) => Some(source.to_string()),
        EngineError::Storage(StorageError::Damaged { reason, .. }) => Some(reason.clone()),
        EngineError::Storage(StorageError::NoHomeFolder | StorageError::InUse) => None,
    }
}
