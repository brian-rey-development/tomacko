use std::{
    fs::File,
    io,
    path::{Path, PathBuf},
};

use sha1::{Digest, Sha1};
use tomacko_core::{Book, BookId, Format, Metadata};
use tracing::warn;

use crate::{IngestError, Rejected, epub};

/// Reads a book from disk. Without a readable title, it uses the file name.
pub fn load(path: PathBuf) -> Result<Book, Rejected> {
    match read(&path) {
        Ok(contents) => Ok(Book {
            id: contents.id,
            metadata: read_metadata(&path, contents.format),
            path,
            format: contents.format,
            size: contents.size,
        }),
        Err(reason) => Err(Rejected { path, reason }),
    }
}

/// The identity of the book a file has right now.
pub fn identify(path: &Path) -> io::Result<BookId> {
    Ok(digest(&mut File::open(path)?)?.0)
}

struct Contents {
    id: BookId,
    format: Format,
    size: u64,
}

fn read(path: &Path) -> Result<Contents, IngestError> {
    let mut file = File::open(path)?;
    let format = Format::from_path(path).ok_or(IngestError::UnsupportedFormat)?;
    if path.to_str().is_none() {
        // The queue is saved as text, so it could not remember this book.
        return Err(IngestError::InvalidName);
    }
    let (id, size) = digest(&mut file)?;
    if size == 0 {
        return Err(IngestError::Empty);
    }
    Ok(Contents { id, format, size })
}

fn digest(file: &mut File) -> io::Result<(BookId, u64)> {
    let mut hasher = Sha1::new();
    let size = io::copy(file, &mut hasher)?;
    Ok((BookId::from_sha1(hasher.finalize().into()), size))
}

fn read_metadata(path: &Path, format: Format) -> Metadata {
    let mut metadata = match format {
        Format::Epub => epub::read_metadata(path).unwrap_or_else(|error| {
            warn!(path = %path.display(), %error, "unreadable EPUB metadata");
            Metadata::default()
        }),
        _ => Metadata::default(),
    };
    if metadata.title.is_empty() {
        metadata.title = title_from_file_name(path);
    }
    metadata
}

fn title_from_file_name(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .replace('_', " ")
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn identity_depends_on_content_and_not_on_name() {
        let folder = tempfile::tempdir().unwrap();
        let load_with = |name: &str, content: &str| {
            let path = folder.path().join(name);
            fs::write(&path, content).unwrap();
            load(path).unwrap()
        };

        let original = load_with("the_book.txt", "content");
        let renamed = load_with("copy.txt", "content");
        let other = load_with("other.txt", "another");

        assert_eq!(original.metadata.title, "the book");
        assert_eq!(original.size, 7);
        assert_eq!(original.id, renamed.id);
        assert_ne!(original.id, other.id);
    }

    #[test]
    fn a_damaged_epub_is_still_a_book() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("damaged.epub");
        fs::write(&path, "not a zip").unwrap();

        assert_eq!(load(path).unwrap().metadata.title, "damaged");
    }

    #[test]
    fn rejects_what_cannot_be_sent() {
        let folder = tempfile::tempdir().unwrap();
        let reason_for = |name: &str| load(folder.path().join(name)).unwrap_err().reason;
        fs::write(folder.path().join("empty.epub"), "").unwrap();
        fs::write(folder.path().join("photo.jpg"), "photo").unwrap();

        assert!(matches!(reason_for("empty.epub"), IngestError::Empty));
        assert!(matches!(
            reason_for("photo.jpg"),
            IngestError::UnsupportedFormat
        ));
        assert!(matches!(reason_for("missing.epub"), IngestError::Io(_)));
    }
}
