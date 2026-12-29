//! Books, their formats, the delivery queue and the paths on the device. There
//! is no I/O here.

mod book;
mod format;
mod queue;
mod shelf;

pub use book::{Book, BookId, Metadata, Series};
pub use format::Format;
pub use queue::{Failure, Queue, QueueItem, Status};
pub use shelf::Shelf;
