//! Why the application could not start.

use iced::{
    Center, Element,
    widget::{center, column, text},
};
use inkferry_engine::EngineError;
use inkferry_storage::StorageError;

use super::{
    controls,
    icon::Icon,
    style::{self, Tone},
};
use crate::{app::Message, texts::Texts};

pub(super) fn view<'a>(error: &EngineError, texts: &'static Texts) -> Element<'a, Message> {
    let detail =
        detail(error).map(|detail| controls::detail(detail).style(style::muted).center().into());
    let content = column![
        controls::tile(Icon::Warning, Tone::Danger),
        controls::title(texts.cannot_start),
        text(describe(error, texts)).center(),
    ]
    .extend(detail)
    .push(controls::primary_button(Icon::Retry, texts.try_again).on_press(Message::Start));
    center(content.spacing(style::MEDIUM).align_x(Center)).into()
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

/// What the system says about it, in its own words.
fn detail(error: &EngineError) -> Option<String> {
    match error {
        EngineError::NoPort { source, .. }
        | EngineError::Storage(StorageError::Io { source, .. }) => Some(source.to_string()),
        EngineError::Storage(StorageError::Damaged { reason, .. }) => Some(reason.clone()),
        EngineError::Storage(StorageError::NoHomeFolder | StorageError::InUse) => None,
    }
}
