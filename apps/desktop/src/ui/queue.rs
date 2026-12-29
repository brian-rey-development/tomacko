//! The list of books and the buttons to add more.

mod item;

use iced::{
    Center, Element, Fill,
    widget::{
        center, column, container, keyed_column, row, rule, scrollable, scrollable::Scrollbar, text,
    },
};
use inkferry_core::{QueueItem, Status};

use super::{controls, icon::Icon, rejected, style};
use crate::{
    main_screen::{MainMessage, MainScreen},
    texts::Texts,
};

const EMPTY_ICON_SIZE: f32 = 32.0;

/// Fixed, so the list does not move when the button to clear it appears.
const SUMMARY_HEIGHT: f32 = 44.0;

pub(super) fn view<'a>(screen: &'a MainScreen, texts: &'static Texts) -> Element<'a, MainMessage> {
    if screen.is_drop_target {
        let hint = text(texts.drop_books).font(style::BOLD);
        return center(hint).style(style::drop_target).into();
    }
    let items = screen.snapshot.queue.items();
    let content = if items.is_empty() {
        column![view_empty(texts)]
    } else {
        column![
            view_summary(items, texts),
            rule::horizontal(1).style(style::line),
            view_items(items, texts),
        ]
    };
    content.extend(rejected::view(screen, texts)).into()
}

pub(super) fn view_actions(
    screen: &MainScreen,
    texts: &'static Texts,
) -> Element<'static, MainMessage> {
    let adding = controls::detail(texts.adding).style(style::muted);
    row![
        controls::large_button(controls::labeled(Icon::PLUS, texts.add_books))
            .style(style::primary)
            .on_press(MainMessage::PickFiles),
        controls::large_button(controls::labeled(Icon::FOLDER_PLUS, texts.add_folder))
            .style(style::outlined)
            .on_press(MainMessage::PickFolder),
    ]
    .extend(screen.is_adding.then(|| adding.into()))
    .spacing(style::MEDIUM)
    .align_y(Center)
    .into()
}

fn view_empty(texts: &'static Texts) -> Element<'static, MainMessage> {
    let content = column![
        Icon::BOOK_OPEN.view(EMPTY_ICON_SIZE).style(style::muted),
        text(texts.no_books).font(style::BOLD),
        controls::detail(texts.formats).style(style::muted).center(),
    ];
    center(content.spacing(style::SMALL).align_x(Center))
        .padding(style::LARGE)
        .into()
}

fn view_summary(items: &[QueueItem], texts: &'static Texts) -> Element<'static, MainMessage> {
    let count = |is_counted: fn(&Status) -> bool| {
        items.iter().filter(|item| is_counted(&item.status)).count()
    };
    let sent = count(|status| *status == Status::Sent);
    let failed = count(|status| matches!(status, Status::Failed(_)));
    let counts: Vec<_> = [
        (items.len() - sent - failed, texts.count_to_send),
        (sent, texts.count_sent),
        (failed, texts.count_failed),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, describe)| describe(count))
    .collect();
    let clear = (sent > 0).then(|| {
        controls::small_button(texts.remove_sent)
            .style(style::quiet)
            .on_press(MainMessage::RemoveSent)
            .into()
    });
    row![text(counts.join(", ")).font(style::BOLD).width(Fill)]
        .extend(clear)
        .padding([0.0, style::LARGE])
        .height(SUMMARY_HEIGHT)
        .align_y(Center)
        .into()
}

fn view_items<'a>(items: &'a [QueueItem], texts: &'static Texts) -> Element<'a, MainMessage> {
    let rows = items
        .iter()
        .map(|item| (item.book.id, item::view(item, texts)));
    let scrollbar = Scrollbar::new()
        .width(style::SCROLLBAR_WIDTH)
        .scroller_width(style::SCROLLBAR_WIDTH)
        .margin(style::SCROLLBAR_MARGIN);
    let list = scrollable(keyed_column(rows))
        .direction(scrollable::Direction::Vertical(scrollbar))
        .style(style::scrollbar)
        .width(Fill);
    container(list).height(Fill).into()
}
