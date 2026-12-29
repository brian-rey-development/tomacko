//! The books to send, the ones already sent and the buttons to add more.

mod item;

use iced::{
    Center, Element, Fill, padding,
    widget::{
        Column, button, center, column, container, keyed_column, row, scrollable,
        scrollable::Scrollbar, stack, text,
    },
};
use tomacko_core::{QueueItem, Status};

use super::{controls, icon::Icon, rejected, style};
use crate::{
    main_screen::{MainMessage, MainScreen},
    texts::Texts,
};

const EMPTY_ICON_SIZE: f32 = 24.0;

pub(super) fn view<'a>(screen: &'a MainScreen, texts: &'static Texts) -> Element<'a, MainMessage> {
    let items = screen.snapshot.queue.items();
    let content = if items.is_empty() {
        column![view_empty(texts)]
    } else {
        column![
            view_title(items, texts),
            view_books(items, screen.is_completed_collapsed, texts),
        ]
    };
    let content = content.extend(rejected::view(screen, texts));
    // On top, because replacing the list would lose its position.
    stack![content]
        .extend(screen.is_drop_target.then(|| view_drop_hint(texts)))
        .into()
}

fn view_drop_hint(texts: &'static Texts) -> Element<'static, MainMessage> {
    let hint = controls::heading(texts.drop_books);
    container(center(hint).style(style::drop_target))
        .style(style::surface)
        .into()
}

pub(super) fn view_actions(
    screen: &MainScreen,
    texts: &'static Texts,
) -> Element<'static, MainMessage> {
    let note = screen
        .is_adding
        .then(|| controls::detail(texts.adding).style(style::muted).into());
    row![
        controls::text_button(controls::labeled(Icon::PLUS, texts.add_books))
            .style(style::primary)
            .on_press(MainMessage::PickFiles),
        controls::text_button(controls::labeled(Icon::FOLDER_PLUS, texts.add_folder))
            .style(style::quiet)
            .on_press(MainMessage::PickFolder),
    ]
    .extend(note)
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

fn view_title(items: &[QueueItem], texts: &'static Texts) -> Element<'static, MainMessage> {
    let sent = items
        .iter()
        .filter(|item| item.status == Status::Sent)
        .count();
    let count = (texts.sent_count)(sent, items.len());
    row![
        controls::heading(texts.transfer_queue).width(Fill),
        controls::detail(count).style(style::muted),
    ]
    .align_y(Center)
    .padding(padding::all(style::LARGE).bottom(style::SMALL))
    .into()
}

fn view_books<'a>(
    items: &'a [QueueItem],
    is_completed_collapsed: bool,
    texts: &'static Texts,
) -> Element<'a, MainMessage> {
    let (sent, mut to_send): (Vec<_>, Vec<_>) =
        items.iter().partition(|item| item.status == Status::Sent);
    to_send.sort_by_key(|item| match item.status {
        Status::Sending { .. } => 0,
        Status::Failed(_) => 1,
        Status::Pending | Status::Sent => 2,
    });

    let mut content = Column::new().spacing(style::MEDIUM);
    if !to_send.is_empty() {
        content = content.push(view_items(&to_send, texts));
    }
    if !to_send.is_empty() && !sent.is_empty() {
        content = content.push(controls::separator());
    }
    if !sent.is_empty() {
        content = content.push(view_completed(&sent, is_completed_collapsed, texts));
    }
    let content =
        container(content).padding(padding::horizontal(style::LARGE).bottom(style::LARGE));

    let scrollbar = Scrollbar::new()
        .width(style::SCROLLBAR_WIDTH)
        .scroller_width(style::SCROLLBAR_WIDTH)
        .margin(style::SCROLLBAR_MARGIN);
    scrollable(content)
        .direction(scrollable::Direction::Vertical(scrollbar))
        .style(style::scrollbar)
        .height(Fill)
        .into()
}

fn view_completed<'a>(
    items: &[&'a QueueItem],
    is_collapsed: bool,
    texts: &'static Texts,
) -> Element<'a, MainMessage> {
    let chevron = if is_collapsed {
        Icon::CHEVRON_RIGHT
    } else {
        Icon::CHEVRON_DOWN
    };
    let label = row![
        controls::small_icon(chevron),
        row![text(texts.completed).style(text::base), text(items.len())].spacing(style::SMALL),
    ];
    let toggle = button(label.spacing(style::MEDIUM).align_y(Center))
        .padding([style::SMALL, 0.0])
        .width(Fill)
        .style(style::link)
        .on_press(MainMessage::ToggleCompleted);
    let clear = controls::link(texts.clear).on_press(MainMessage::RemoveSent);
    let books = (!is_collapsed).then(|| view_items(items, texts));
    column![row![toggle, clear].align_y(Center)]
        .extend(books)
        .into()
}

fn view_items<'a>(items: &[&'a QueueItem], texts: &'static Texts) -> Element<'a, MainMessage> {
    let rows = items
        .iter()
        .map(|item| (item.book.id, item::view(item, texts)));
    keyed_column(rows).into()
}
