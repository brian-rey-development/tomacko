use iced::{
    Alignment, Center, Element, Fill,
    widget::{column, container, progress_bar, row, text, text::Wrapping},
};
use inkferry_core::{Book, Failure, QueueItem, Status};

use crate::{
    main_screen::MainMessage,
    texts::Texts,
    ui::{controls, icon::Icon, style},
};

const PADDING: [f32; 2] = [5.0, 0.0];

pub(super) fn view<'a>(item: &'a QueueItem, texts: &'static Texts) -> Element<'a, MainMessage> {
    let title = text(&item.book.metadata.title).wrapping(Wrapping::WordOrGlyph);
    let detail = |content| controls::detail(content).wrapping(Wrapping::WordOrGlyph);
    let book = || detail(describe_book(&item.book)).style(style::muted);
    let icon = controls::small_icon;
    let remove = || controls::icon_link(Icon::X, texts.remove, MainMessage::Remove(item.book.id));

    let content = match &item.status {
        Status::Pending => row![
            controls::with_hint(icon(Icon::CLOCK).style(style::muted), texts.waiting_turn),
            column![title, book()].width(Fill),
            remove(),
        ],
        Status::Sending { percent } => row![
            controls::with_hint(
                icon(Icon::CIRCLE_ARROW_UP).style(text::primary),
                texts.sending
            ),
            column![title, book(), view_progress(*percent)].width(Fill),
        ],
        Status::Sent => row![
            icon(Icon::CIRCLE_CHECK).style(text::success),
            column![title.style(style::muted), book()].width(Fill),
        ],
        Status::Failed(failure) => {
            let reason = detail(describe_failure(failure, texts)).style(text::danger);
            let retry = controls::link(texts.try_again).on_press(MainMessage::Retry(item.book.id));
            row![
                icon(Icon::TRIANGLE_ALERT).style(text::danger),
                column![title, reason].width(Fill),
                retry,
                remove(),
            ]
        }
    };
    let alignment = if item.status.is_sending() {
        Alignment::Start
    } else {
        Alignment::Center
    };
    container(content.spacing(style::MEDIUM).align_y(alignment))
        .padding(PADDING)
        .style(style::surface)
        .into()
}

fn view_progress(percent: u8) -> Element<'static, MainMessage> {
    row![
        progress_bar(0.0..=100.0, f32::from(percent))
            .girth(style::PROGRESS_HEIGHT)
            .style(style::progress),
        controls::detail(format!("{percent}%")).style(style::muted),
    ]
    .spacing(style::MEDIUM)
    .align_y(Center)
    .into()
}

/// The authors and the series or, if both are unknown, the format.
fn describe_book(book: &Book) -> String {
    let authors = book.metadata.authors.join(", ");
    let series = book
        .metadata
        .series
        .as_ref()
        .map(|series| match series.index {
            Some(index) => format!("{} #{index}", series.name),
            None => series.name.clone(),
        });
    match series {
        Some(series) if authors.is_empty() => series,
        Some(series) => format!("{authors} · {series}"),
        None if authors.is_empty() => book.format.extension().to_uppercase(),
        None => authors,
    }
}

fn describe_failure(failure: &Failure, texts: &'static Texts) -> String {
    match failure {
        Failure::UnsupportedFormat => texts.unsupported_format.to_owned(),
        Failure::Unreadable => texts.unreadable.to_owned(),
        Failure::Rejected(reason) => (texts.rejected)(reason),
    }
}
