use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{Book, BookId};

/// The books to deliver, in order, and what happened to each one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Queue {
    items: Vec<QueueItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueueItem {
    pub book: Arc<Book>,
    pub status: Status,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pending,
    Sending { percent: u8 },
    Sent,
    Failed(Failure),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    /// The device does not open this format.
    UnsupportedFormat,
    /// The file was moved, deleted or cannot be read.
    Unreadable,
    /// The device refused the book, for the reason it gives.
    Rejected(String),
}

impl Queue {
    pub fn items(&self) -> &[QueueItem] {
        &self.items
    }

    pub fn pending_count(&self) -> usize {
        self.items
            .iter()
            .filter(|item| item.status == Status::Pending)
            .count()
    }

    /// Adds a book. If it is already here it is queued again from its new
    /// location, unless it is being sent. Returns whether the queue changed.
    pub fn push(&mut self, book: Book) -> bool {
        let id = book.id;
        let next = QueueItem {
            book: Arc::new(book),
            status: Status::Pending,
        };
        match self.items.iter_mut().find(|item| item.book.id == id) {
            Some(current) if current.status.is_sending() || *current == next => return false,
            Some(current) => *current = next,
            None => self.items.push(next),
        }
        true
    }

    /// Queues again a book that was delivered or failed.
    pub fn retry(&mut self, id: BookId) -> bool {
        match self.status_mut(id) {
            Some(status @ (Status::Sent | Status::Failed(_))) => {
                *status = Status::Pending;
                true
            }
            _ => false,
        }
    }

    /// Removes a book, unless it is being sent.
    pub fn remove(&mut self, id: BookId) -> bool {
        self.discard(|item| item.book.id == id && !item.status.is_sending())
    }

    pub fn remove_sent(&mut self) -> bool {
        self.discard(|item| item.status == Status::Sent)
    }

    /// Takes the next pending book, which becomes the one being sent.
    pub fn claim_next(&mut self) -> Option<Arc<Book>> {
        let item = self
            .items
            .iter_mut()
            .find(|item| item.status == Status::Pending)?;
        item.status = Status::Sending { percent: 0 };
        Some(Arc::clone(&item.book))
    }

    /// Returns whether the status changed.
    pub fn set_status(&mut self, id: BookId, status: Status) -> bool {
        match self.status_mut(id) {
            Some(current) if *current != status => {
                *current = status;
                true
            }
            _ => false,
        }
    }

    /// Puts back in line the book whose delivery was cut short.
    pub fn release_interrupted(&mut self) {
        for item in &mut self.items {
            if item.status.is_sending() {
                item.status = Status::Pending;
            }
        }
    }

    fn status_mut(&mut self, id: BookId) -> Option<&mut Status> {
        self.items
            .iter_mut()
            .find(|item| item.book.id == id)
            .map(|item| &mut item.status)
    }

    fn discard(&mut self, should_discard: impl Fn(&QueueItem) -> bool) -> bool {
        let previous_len = self.items.len();
        self.items.retain(|item| !should_discard(item));
        self.items.len() != previous_len
    }
}

impl Status {
    pub const fn is_sending(&self) -> bool {
        matches!(self, Self::Sending { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::fixtures::book;

    fn queue(count: u8) -> Queue {
        let mut queue = Queue::default();
        for seed in 0..count {
            queue.push(book(seed, "Title"));
        }
        queue
    }

    #[test]
    fn books_are_claimed_in_order() {
        let mut queue = queue(2);

        assert_eq!(queue.claim_next().unwrap().id, book(0, "Title").id);
        assert_eq!(queue.claim_next().unwrap().id, book(1, "Title").id);
        assert_eq!(queue.claim_next(), None);
    }

    #[test]
    fn pushing_the_same_book_only_matters_once_it_is_done() {
        let mut queue = queue(1);
        let id = queue.items()[0].book.id;

        assert!(!queue.push(book(0, "Title")));
        queue.set_status(id, Status::Sent);
        assert!(queue.push(book(0, "Title")));

        assert_eq!(queue.items().len(), 1);
        assert_eq!(queue.pending_count(), 1);
    }

    #[test]
    fn a_book_that_was_moved_is_sent_from_its_new_location() {
        let mut queue = queue(1);
        let mut moved = book(0, "Title");
        moved.path = "elsewhere.epub".into();

        assert!(queue.push(moved.clone()));

        assert_eq!(*queue.claim_next().unwrap(), moved);
        assert!(!queue.push(book(0, "Title")));
    }

    #[test]
    fn the_book_being_sent_cannot_be_removed() {
        let mut queue = queue(1);
        let id = queue.claim_next().unwrap().id;

        assert!(!queue.remove(id));
        queue.release_interrupted();
        assert!(queue.remove(id));
    }

    #[test]
    fn only_delivered_books_are_cleared() {
        let mut queue = queue(2);
        let id = queue.items()[0].book.id;
        queue.set_status(id, Status::Sent);

        assert!(queue.remove_sent());
        assert_eq!(queue.items().len(), 1);
        assert!(!queue.remove_sent());
    }
}
