//! The notice about files that could not be added.

use iced::{
    Element, Fill,
    widget::{Column, column, container, row, rule, text, text::Wrapping},
};
use inkferry_engine::{IngestError, Rejected};

use super::{controls, icon::Icon, style};
use crate::{
    main_screen::{MainMessage, MainScreen},
    texts::Texts,
};

const MAX_LINES: usize = 3;

pub(super) fn view<'a>(
    screen: &MainScreen,
    texts: &'static Texts,
) -> Option<Element<'a, MainMessage>> {
    if screen.rejected.is_empty() {
        return None;
    }
    let files = || screen.rejected.iter().flat_map(|files| files.iter());
    let hidden = files().count().saturating_sub(MAX_LINES);
    let lines = files()
        .take(MAX_LINES)
        .map(|file| describe(file, texts))
        .chain((hidden > 0).then(|| (texts.more_rejected)(hidden)))
        .map(|line| {
            controls::detail(line)
                .wrapping(Wrapping::WordOrGlyph)
                .into()
        });
    let notice = row![
        controls::small_icon(Icon::TRIANGLE_ALERT).style(text::warning),
        Column::with_children(lines)
            .spacing(style::SMALL / 2.0)
            .width(Fill),
        controls::icon_button(Icon::X, texts.dismiss, MainMessage::DismissRejected),
    ];
    let notice = container(notice.spacing(style::MEDIUM)).padding(style::ROW_PADDING);
    Some(column![rule::horizontal(1).style(style::line), notice].into())
}

fn describe(file: &Rejected, texts: &'static Texts) -> String {
    let name = file.path.file_name().unwrap_or(file.path.as_os_str());
    let reason = match file.reason {
        IngestError::UnsupportedFormat => texts.not_a_book,
        IngestError::Empty => texts.empty_file,
        IngestError::NoBooks => texts.empty_folder,
        IngestError::InvalidName => texts.invalid_name,
        IngestError::Io(_) => texts.no_permission,
    };
    format!("{}: {reason}", name.to_string_lossy())
}
