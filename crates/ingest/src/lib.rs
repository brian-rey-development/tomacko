//! Turns the files and folders a person picks into books ready to be queued.

mod epub;
mod error;
mod load;
mod scan;

pub use error::{IngestError, Rejected};
pub use load::load;
pub use scan::scan;
