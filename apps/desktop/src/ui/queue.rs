//! The books, what happens to each one and how to add more.

use iced::{
    Center, Element, Fill,
    widget::{
        Column, center, column, container, keyed_column, progress_bar, row, rule, scrollable,
        space, stack, text, text::Wrapping,
    },
};
use inkferry_core::{Book, Failure, QueueItem, Status};
use inkferry_engine::{IngestError, Rejected};

use super::{
    controls,
    icon::Icon,
    style::{self, Tone},
};
use crate::{
    desk::{Desk, DeskMessage},
    texts::Texts,
};

const COVER_WIDTH: f32 = 38.0;
const COVER_HEIGHT: f32 = 46.0;

/// Keeps every status aligned, whether or not the book can be removed.
const REMOVE_WIDTH: f32 = 36.0;

/// Keeps the queue in place when there starts to be something to clear.
const SUMMARY_HEIGHT: f32 = 32.0;

/// How many rejected files to explain, so they never push the queue out.
const MAX_EXPLAINED: usize = 3;

pub(crate) fn view<'a>(desk: &'a Desk, texts: &'static Texts) -> Element<'a, DeskMessage> {
    let items = desk.snapshot.queue.items();
    let content = if desk.is_drop_target {
        column![view_drop_target(texts)]
    } else if items.is_empty() {
        column![view_empty(desk, texts)].extend(view_rejected(desk, texts))
    } else {
        column![view_summary(items, texts), view_items(items, texts)]
            .extend(view_rejected(desk, texts))
            .push(view_actions(desk, texts))
    };
    content.spacing(style::MEDIUM).into()
}

fn view_drop_target(texts: &'static Texts) -> Element<'static, DeskMessage> {
    let content = column![
        controls::tile(Icon::BookPlus, Tone::Accent),
        text(texts.drop_books)
            .size(style::HEADING_SIZE)
            .font(style::BOLD),
    ];
    center(content.spacing(style::MEDIUM).align_x(Center))
        .style(style::drop_target)
        .into()
}

fn view_empty<'a>(desk: &Desk, texts: &'static Texts) -> Element<'a, DeskMessage> {
    let content = column![
        controls::tile(Icon::BookPlus, Tone::Accent),
        text(texts.no_books)
            .size(style::HEADING_SIZE)
            .font(style::BOLD)
            .center(),
        controls::detail(texts.formats).style(style::muted).center(),
        view_actions(desk, texts),
    ];
    controls::card(center(content.spacing(style::MEDIUM).align_x(Center)))
        .height(Fill)
        .padding(style::CARD_PADDING)
        .into()
}

fn view_actions<'a>(desk: &Desk, texts: &'static Texts) -> Element<'a, DeskMessage> {
    let adding = controls::detail(texts.adding).style(style::muted);
    row![
        controls::primary_button(Icon::Plus, texts.add_books).on_press(DeskMessage::PickFiles),
        controls::secondary_button(Icon::FolderPlus, texts.add_folder)
            .on_press(DeskMessage::PickFolder),
    ]
    .extend(desk.is_adding.then(|| adding.into()))
    .spacing(style::MEDIUM)
    .align_y(Center)
    .into()
}

/// How many books there are of each kind, with the icon that each one has below.
fn view_summary(items: &[QueueItem], texts: &'static Texts) -> Element<'static, DeskMessage> {
    let count = |is_counted: fn(&Status) -> bool| {
        items.iter().filter(|item| is_counted(&item.status)).count()
    };
    let sent = count(|status| *status == Status::Sent);
    let failed = count(|status| matches!(status, Status::Failed(_)));
    let counts = [
        (items.len() - sent - failed, Icon::Clock, Tone::Muted),
        (sent, Icon::Check, Tone::Success),
        (failed, Icon::Warning, Tone::Danger),
    ];
    let badges = counts
        .into_iter()
        .filter(|(count, ..)| *count > 0)
        .map(|(count, icon, tone)| {
            container(controls::labeled(icon, controls::detail(count)))
                .padding([style::SMALL / 2.0, style::SMALL])
                .style(move |theme| tone.area(theme))
                .into()
        });
    row![
        text(texts.books)
            .size(style::HEADING_SIZE)
            .font(style::BOLD)
    ]
    .extend(badges)
    .push(space().width(Fill))
    .extend((sent > 0).then(|| {
        controls::small_button(Icon::Trash, texts.remove_sent)
            .style(style::quiet)
            .on_press(DeskMessage::RemoveSent)
            .into()
    }))
    .spacing(style::SMALL)
    .height(SUMMARY_HEIGHT)
    .align_y(Center)
    .into()
}

fn view_items<'a>(items: &'a [QueueItem], texts: &'static Texts) -> Element<'a, DeskMessage> {
    let rows = items.iter().enumerate().map(|(position, item)| {
        let line = (position > 0).then(|| rule::horizontal(1).style(style::line).into());
        let row = Column::new().extend(line).push(view_item(item, texts));
        (item.book.id, row.into())
    });
    let bar = scrollable::Scrollbar::new()
        .width(style::SCROLLBAR_WIDTH)
        .scroller_width(style::SCROLLBAR_WIDTH)
        .margin(style::SCROLLBAR_MARGIN);
    let list = scrollable(keyed_column(rows))
        .direction(scrollable::Direction::Vertical(bar))
        .style(style::scrollbar)
        .width(Fill);
    let card = controls::card(list).padding(style::LIST_PADDING);
    container(card).height(Fill).into()
}

fn view_item<'a>(item: &'a QueueItem, texts: &'static Texts) -> Element<'a, DeskMessage> {
    let title = text(&item.book.metadata.title)
        .font(style::BOLD)
        .wrapping(Wrapping::WordOrGlyph);
    let description = column![title]
        .extend(view_detail(item, texts))
        .spacing(style::SMALL / 2.0)
        .width(Fill);
    let content = row![
        view_cover(&item.book),
        description,
        view_status(item, texts),
        view_remove(item, texts),
    ];
    let content = container(content.spacing(style::MEDIUM).align_y(Center))
        .padding([style::MEDIUM, style::CARD_PADDING])
        .style(style::row);
    stack![content].extend(view_progress(&item.status)).into()
}

/// Stands for the cover, and says the format.
fn view_cover(book: &Book) -> Element<'static, DeskMessage> {
    let format = text(book.format.extension().to_uppercase())
        .size(style::TINY_SIZE)
        .font(style::BOLD);
    center(format)
        .width(COVER_WIDTH)
        .height(COVER_HEIGHT)
        .style(|theme| Tone::Accent.area(theme))
        .into()
}

/// The line under the title: what went wrong or, if nothing did, whose book it
/// is.
fn view_detail<'a>(item: &'a QueueItem, texts: &'static Texts) -> Option<Element<'a, DeskMessage>> {
    let detail = match &item.status {
        Status::Failed(failure) => {
            controls::detail(describe(failure, texts)).style(|theme| Tone::Danger.text(theme))
        }
        _ => controls::detail(byline(&item.book)?).style(style::muted),
    };
    Some(detail.into())
}

/// The authors and the series, as far as they are known.
fn byline(book: &Book) -> Option<String> {
    let authors = Some(book.metadata.authors.join(", ")).filter(|authors| !authors.is_empty());
    let series = book
        .metadata
        .series
        .as_ref()
        .map(|series| match series.index {
            Some(index) => format!("{} #{index}", series.name),
            None => series.name.clone(),
        });
    let parts: Vec<_> = authors.into_iter().chain(series).collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

fn describe(failure: &Failure, texts: &'static Texts) -> String {
    match failure {
        Failure::UnsupportedFormat => texts.unsupported_format.to_owned(),
        Failure::Unreadable => texts.unreadable.to_owned(),
        Failure::Rejected(reason) => (texts.rejected)(reason),
    }
}

/// A bar over the lower edge of the row, so the row does not change its height.
fn view_progress(status: &Status) -> Option<Element<'static, DeskMessage>> {
    let Status::Sending { percent } = status else {
        return None;
    };
    let bar = progress_bar(0.0..=100.0, f32::from(*percent))
        .girth(style::PROGRESS_HEIGHT)
        .style(style::progress);
    Some(container(bar).align_bottom(Fill).into())
}

fn view_status(item: &QueueItem, texts: &'static Texts) -> Element<'static, DeskMessage> {
    let (icon, label, tone) = match item.status {
        Status::Pending => (Icon::Clock, texts.pending.to_owned(), Tone::Muted),
        Status::Sending { percent } => (Icon::ArrowUp, format!("{percent} %"), Tone::Accent),
        Status::Sent => (Icon::Check, texts.sent.to_owned(), Tone::Success),
        Status::Failed(_) => {
            return controls::small_button(Icon::Retry, texts.try_again)
                .on_press(DeskMessage::Retry(item.book.id))
                .into();
        }
    };
    container(controls::labeled(icon, controls::detail(label)))
        .style(move |theme| container::Style {
            text_color: tone.text(theme).color,
            ..container::Style::default()
        })
        .into()
}

fn view_remove(item: &QueueItem, texts: &'static Texts) -> Element<'static, DeskMessage> {
    if matches!(item.status, Status::Sending { .. }) {
        return space().width(REMOVE_WIDTH).into();
    }
    controls::icon_button(Icon::Cross, texts.remove, DeskMessage::Remove(item.book.id))
}

fn view_rejected<'a>(desk: &Desk, texts: &'static Texts) -> Option<Element<'a, DeskMessage>> {
    if desk.rejected.is_empty() {
        return None;
    }
    let rejected = || desk.rejected.iter().flat_map(|files| files.iter());
    let hidden = rejected().count().saturating_sub(MAX_EXPLAINED);
    let lines = rejected()
        .take(MAX_EXPLAINED)
        .map(|file| explain(file, texts))
        .chain((hidden > 0).then(|| (texts.more_rejected)(hidden)))
        .map(|line| {
            controls::detail(line)
                .wrapping(Wrapping::WordOrGlyph)
                .into()
        });
    let dismiss = controls::icon_button(Icon::Cross, texts.dismiss, DeskMessage::DismissRejected);
    let lines = Column::with_children(lines).spacing(style::SMALL / 2.0);
    Some(controls::warning(lines, Some(dismiss)).into())
}

fn explain(file: &Rejected, texts: &'static Texts) -> String {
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
