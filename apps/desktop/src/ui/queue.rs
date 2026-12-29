//! The books, grouped by what happens to them, and the buttons to add more.

mod item;

use iced::{
    Center, Element, Fill, padding,
    widget::{
        Column, center, column, container, keyed_column, row, scrollable, scrollable::Scrollbar,
        space, text, text::Wrapping,
    },
};
use inkferry_core::{QueueItem, Status};

use super::{controls, icon::Icon, rejected, style};
use crate::{
    main_screen::{MainMessage, MainScreen},
    texts::Texts,
};

const EMPTY_ICON_SIZE: f32 = 24.0;

pub(super) fn view<'a>(screen: &'a MainScreen, texts: &'static Texts) -> Element<'a, MainMessage> {
    if screen.is_drop_target {
        let hint = controls::heading(texts.drop_books);
        return center(hint).style(style::drop_target).into();
    }
    let items = screen.snapshot.queue.items();
    let content = if items.is_empty() {
        column![view_empty(texts)]
    } else {
        column![view_summary(items, texts), view_groups(items, texts)]
    };
    content.extend(rejected::view(screen, texts)).into()
}

pub(super) fn view_actions(
    screen: &MainScreen,
    texts: &'static Texts,
) -> Element<'static, MainMessage> {
    let count = screen.snapshot.queue.items().len();
    let note = if screen.is_adding {
        texts.adding.to_owned()
    } else if count > 0 {
        (texts.book_count)(count)
    } else {
        String::new()
    };
    row![
        controls::text_button(controls::labeled(Icon::PLUS, texts.add_books))
            .style(style::filled)
            .on_press(MainMessage::PickFiles),
        controls::text_button(controls::labeled(Icon::FOLDER_PLUS, texts.add_folder))
            .style(style::quiet)
            .on_press(MainMessage::PickFolder),
        space().width(Fill),
        controls::detail(note)
            .style(style::muted)
            .wrapping(Wrapping::None),
    ]
    .spacing(style::SMALL)
    .align_y(Center)
    .into()
}

fn view_empty(texts: &'static Texts) -> Element<'static, MainMessage> {
    let content = column![
        Icon::BOOK.view(EMPTY_ICON_SIZE).style(style::muted),
        controls::heading(texts.no_books),
        controls::detail(texts.formats).style(style::muted).center(),
    ];
    center(content.spacing(style::SMALL).align_x(Center))
        .padding(style::LARGE)
        .into()
}

fn view_summary(items: &[QueueItem], texts: &'static Texts) -> Element<'static, MainMessage> {
    let total = items.len();
    let sent = items
        .iter()
        .filter(|item| item.status == Status::Sent)
        .count();
    let count = (texts.completed_count)(sent, total);
    let title = row![
        controls::heading(texts.transfers).width(Fill),
        controls::detail(count).style(style::muted),
    ];
    let percent = u8::try_from(sent * 100 / total).unwrap_or(100);
    column![title.align_y(Center), controls::progress(percent)]
        .spacing(style::SMALL)
        .padding(style::LARGE)
        .into()
}

fn view_groups<'a>(items: &'a [QueueItem], texts: &'static Texts) -> Element<'a, MainMessage> {
    let group = |label, belongs: fn(&Status) -> bool, action| {
        let items: Vec<_> = items.iter().filter(|item| belongs(&item.status)).collect();
        (!items.is_empty()).then(|| view_group(label, &items, action, texts))
    };
    let clear = controls::text_button(controls::detail(texts.clear))
        .padding(0)
        .style(style::link)
        .on_press(MainMessage::RemoveSent);
    let groups = [
        group(texts.transferring, Status::is_sending, None),
        group(
            texts.failed,
            |status| matches!(status, Status::Failed(_)),
            None,
        ),
        group(texts.queued, |status| *status == Status::Pending, None),
        group(
            texts.completed,
            |status| *status == Status::Sent,
            Some(clear.into()),
        ),
    ];
    let mut list = Column::new().spacing(style::LARGE);
    for (position, group) in groups.into_iter().flatten().enumerate() {
        if position > 0 {
            list = list.push(controls::separator());
        }
        list = list.push(group);
    }
    let scrollbar = Scrollbar::new()
        .width(style::SCROLLBAR_WIDTH)
        .scroller_width(style::SCROLLBAR_WIDTH)
        .margin(style::SCROLLBAR_MARGIN);
    let list =
        scrollable(container(list).padding(padding::horizontal(style::LARGE).bottom(style::LARGE)))
            .direction(scrollable::Direction::Vertical(scrollbar))
            .style(style::scrollbar)
            .height(Fill);
    list.into()
}

fn view_group<'a>(
    label: &str,
    items: &[&'a QueueItem],
    action: Option<Element<'a, MainMessage>>,
    texts: &'static Texts,
) -> Element<'a, MainMessage> {
    let label = label.to_uppercase();
    // Only one book is sent at a time.
    let label = if items.iter().any(|item| item.status.is_sending()) {
        label
    } else {
        format!("{label} · {}", items.len())
    };
    let title = row![
        text(label)
            .size(style::LABEL_SIZE)
            .style(style::muted)
            .width(Fill)
    ]
    .extend(action)
    .align_y(Center);
    let rows = items
        .iter()
        .map(|item| (item.book.id, item::view(item, texts)));
    column![title, keyed_column(rows)]
        .spacing(style::SMALL)
        .into()
}
