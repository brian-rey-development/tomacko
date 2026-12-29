use std::{
    iter, mem,
    path::{Path, PathBuf},
};

use tomacko_core::Format;
use walkdir::{DirEntry, WalkDir};

use crate::{IngestError, Rejected};

type Found = Result<PathBuf, Rejected>;

/// Replaces every folder with the books inside it, sorted by name. Files are
/// kept as they are, even unsupported ones, so [`crate::load()`] can report them.
///
/// Folders are read as the books are asked for, and `is_stopped` is checked all
/// the time, because one with few books can take minutes.
pub fn scan(paths: Vec<PathBuf>, is_stopped: impl Fn() -> bool) -> impl Iterator<Item = Found> {
    let mut paths = paths.into_iter();
    let mut folder = None;
    iter::from_fn(move || {
        loop {
            if is_stopped() {
                return None;
            }
            if let Some(found) = folder
                .as_mut()
                .and_then(|folder: &mut Folder| folder.next(&is_stopped))
            {
                return Some(found);
            }
            let path = paths.next()?;
            if !path.is_dir() {
                return Some(Ok(path));
            }
            folder = Some(Folder::new(path));
        }
    })
}

struct Folder {
    path: PathBuf,
    entries: walkdir::IntoIter,
    is_empty: bool,
}

impl Folder {
    fn new(path: PathBuf) -> Self {
        Self {
            entries: WalkDir::new(&path)
                .follow_links(true)
                .sort_by_file_name()
                .into_iter(),
            path,
            is_empty: true,
        }
    }

    fn next(&mut self, is_stopped: impl Fn() -> bool) -> Option<Found> {
        while !is_stopped() {
            let Some(entry) = self.entries.next() else {
                // Only once: the next call finds it is no longer empty.
                return mem::take(&mut self.is_empty)
                    .then(|| reject(self.path.clone(), IngestError::NoBooks));
            };
            let found = match entry {
                Ok(entry) => self.visit(entry),
                Err(error) => self.report(error),
            };
            if found.is_some() {
                self.is_empty = false;
                return found;
            }
        }
        None
    }

    fn visit(&mut self, entry: DirEntry) -> Option<Found> {
        let kind = entry.file_type();
        let is_skipped = entry.depth() > 0 && is_hidden(&entry);
        let is_unpacked = kind.is_dir() && is_unpacked_epub(entry.path());
        if kind.is_dir() && (is_skipped || is_unpacked) {
            self.entries.skip_current_dir();
        }
        if is_skipped {
            None
        } else if is_unpacked {
            Some(reject(entry.into_path(), IngestError::UnsupportedFormat))
        } else {
            let is_book = kind.is_file() && Format::from_path(entry.path()).is_some();
            is_book.then(|| Ok(entry.into_path()))
        }
    }

    /// Links that lead nowhere or back to a folder above are not a problem.
    fn report(&self, error: walkdir::Error) -> Option<Found> {
        let path = error.path().unwrap_or(&self.path).to_owned();
        let matters = error.loop_ancestor().is_none() && path.exists();
        matters.then(|| reject(path, IngestError::Io(error.into())))
    }
}

fn reject(path: PathBuf, reason: IngestError) -> Found {
    Err(Rejected { path, reason })
}

fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name().to_string_lossy().starts_with('.')
}

/// Its chapters would look like books. Some apps store EPUB files like this.
fn is_unpacked_epub(folder: &Path) -> bool {
    folder.join("META-INF/container.xml").is_file()
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, fs};

    use super::*;

    #[test]
    fn folders_become_their_visible_books() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        fs::create_dir(root.join("series")).unwrap();
        fs::create_dir(root.join(".trash")).unwrap();
        for name in ["b.epub", "cover.jpg", "series/a.pdf", ".trash/c.epub"] {
            fs::write(root.join(name), "content").unwrap();
        }
        let loose_file = PathBuf::from("loose.xyz");

        let found: Vec<_> = scan(vec![loose_file.clone(), root.to_owned()], || false)
            .map(Result::unwrap)
            .collect();

        assert_eq!(
            found,
            [loose_file, root.join("b.epub"), root.join("series/a.pdf")]
        );
    }

    #[test]
    fn a_folder_without_books_is_reported() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("cover.jpg"), "content").unwrap();

        let found: Vec<_> = scan(vec![folder.path().to_owned()], || false).collect();

        assert!(matches!(
            found.as_slice(),
            [Err(Rejected { path, reason: IngestError::NoBooks })] if path == folder.path()
        ));
    }

    #[cfg(unix)]
    #[test]
    fn links_are_followed_unless_they_lead_nowhere() {
        use std::os::unix::fs::symlink;

        let folder = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        fs::write(elsewhere.path().join("a.epub"), "content").unwrap();
        let root = folder.path();
        symlink(elsewhere.path().join("a.epub"), root.join("book.epub")).unwrap();
        symlink(elsewhere.path(), root.join("folder")).unwrap();
        symlink(root, root.join("loop")).unwrap();
        symlink("missing", root.join("missing.epub")).unwrap();

        let found: Vec<_> = scan(vec![root.to_owned()], || false)
            .map(Result::unwrap)
            .collect();

        assert_eq!(found, [root.join("book.epub"), root.join("folder/a.epub")]);
    }

    #[test]
    fn an_unpacked_epub_is_not_a_book_per_chapter() {
        let folder = tempfile::tempdir().unwrap();
        let book = folder.path().join("book.epub");
        fs::create_dir_all(book.join("META-INF")).unwrap();
        fs::write(book.join("META-INF/container.xml"), "content").unwrap();
        fs::write(book.join("chapter.xhtml"), "content").unwrap();

        for path in [folder.path(), &book] {
            let found: Vec<_> = scan(vec![path.to_owned()], || false).collect();
            assert!(matches!(
                found.as_slice(),
                [Err(Rejected { path, reason: IngestError::UnsupportedFormat })] if *path == book
            ));
        }
    }

    #[test]
    fn a_folder_can_be_left_halfway() {
        let folder = tempfile::tempdir().unwrap();
        for name in ["a.jpg", "b.jpg", "c.epub"] {
            fs::write(folder.path().join(name), "content").unwrap();
        }
        let checks = Cell::new(0);

        let found = scan(vec![folder.path().to_owned()], || {
            checks.replace(checks.get() + 1) > 3
        });

        assert_eq!(found.count(), 0);
    }
}
