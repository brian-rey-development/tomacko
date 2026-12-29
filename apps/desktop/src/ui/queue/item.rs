use iced::{
    Center, Element, Fill, Theme,
    widget::{column, container, progress_bar, row, rule, space, stack, text, text::Wrapping},
};
use inkferry_core::{Book, Failure, QueueItem, Status};

use crate::{
    main_screen::MainMessage,
    texts::Texts,
    ui::{controls, icon::Icon, style},
};

/// The width of the button to remove a book, which leaves a gap when missing.
const REMOVE_WIDTH: f32 = 28.0;

pub(super) fn view<'a>(item: &'a QueueItem, texts: &'static Texts) -> Element<'a, MainMessage> {
    let title = text(&item.book.metadata.title).wrapping(Wrapping::WordOrGlyph);
    let title = if item.status == Status::Sent {
        title.style(style::muted)
    } else {
        title
    };
    let content = row![
        view_status(&item.status, texts),
        column![title, view_detail(item, texts)].width(Fill),
    ]
    .extend(view_outcome(item, texts))
    .push(view_remove(item, texts))
    .spacing(style::MEDIUM)
    .align_y(Center);
    let content = container(content)
        .padding(style::ROW_PADDING)
        .style(style::row);
    column![
        stack![content].extend(view_progress(&item.status)),
        rule::horizontal(1).style(style::line),
    ]
    .into()
}

fn view_status(status: &Status, texts: &'static Texts) -> Element<'static, MainMessage> {
    let (icon, label, style): (_, _, fn(&Theme) -> text::Style) = match status {
        Status::Pending => (Icon::CLOCK, texts.pending, style::muted),
        Status::Sending { .. } => (Icon::ARROW_UP, texts.sending, text::primary),
        Status::Sent => (Icon::CIRCLE_CHECK, texts.sent, text::success),
        Status::Failed(_) => (Icon::TRIANGLE_ALERT, texts.failed, text::danger),
    };
    controls::with_hint(controls::small_icon(icon).style(style), label)
}

fn view_detail<'a>(item: &'a QueueItem, texts: &'static Texts) -> Element<'a, MainMessage> {
    let detail = match &item.status {
        Status::Failed(failure) => {
            controls::detail(describe_failure(failure, texts)).style(text::danger)
        }
        _ => controls::detail(describe_book(&item.book)).style(style::muted),
    };
    detail.wrapping(Wrapping::WordOrGlyph).into()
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
        Some(series) => format!("{authors} ({series})"),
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

fn view_outcome(item: &QueueItem, texts: &'static Texts) -> Option<Element<'static, MainMessage>> {
    match item.status {
        Status::Sending { percent } => Some(
            controls::detail(format!("{percent} %"))
                .style(text::primary)
                .into(),
        ),
        Status::Failed(_) => Some(
            controls::small_button(texts.try_again)
                .style(style::outlined)
                .on_press(MainMessage::Retry(item.book.id))
                .into(),
        ),
        Status::Pending | Status::Sent => None,
    }
}

fn view_remove(item: &QueueItem, texts: &'static Texts) -> Element<'static, MainMessage> {
    if item.status.is_sending() {
        return space().width(REMOVE_WIDTH).into();
    }
    controls::icon_button(Icon::X, texts.remove, MainMessage::Remove(item.book.id))
}

/// A bar over the bottom edge of the row, so its height does not change.
fn view_progress(status: &Status) -> Option<Element<'static, MainMessage>> {
    let Status::Sending { percent } = status else {
        return None;
    };
    let bar = progress_bar(0.0..=100.0, f32::from(*percent))
        .girth(style::PROGRESS_HEIGHT)
        .style(style::progress);
    Some(container(bar).align_bottom(Fill).into())
}
