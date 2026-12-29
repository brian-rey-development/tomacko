//! The domain: what a book is, where it stands in the queue and how it is named
//! on the device. Nothing here touches the disk or the network.

mod book;
mod format;
mod queue;
mod shelf;

pub use book::{Book, BookId, Metadata, Series};
pub use format::Format;
pub use queue::{Failure, Queue, QueueItem, Status};
pub use shelf::Shelf;
