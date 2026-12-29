use std::path::{Path, PathBuf};

use inkferry_core::Format;
use walkdir::{DirEntry, WalkDir};

use crate::{IngestError, Rejected};

/// Replaces every folder with the books inside it, sorted by name. Files are
/// kept as they are, even unsupported ones, so [`crate::load()`] can report them.
pub fn scan(paths: Vec<PathBuf>) -> impl Iterator<Item = Result<PathBuf, Rejected>> {
    paths.into_iter().flat_map(|path| {
        if path.is_dir() {
            books_in(&path)
        } else {
            vec![Ok(path)]
        }
    })
}

fn books_in(folder: &Path) -> Vec<Result<PathBuf, Rejected>> {
    let reject = |path: &Path, reason| {
        Err(Rejected {
            path: path.to_owned(),
            reason,
        })
    };
    let books: Vec<_> = WalkDir::new(folder)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|entry| entry.depth() == 0 || !is_hidden(entry))
        .filter_map(|entry| match entry {
            Ok(entry) => is_book(entry.path()).then(|| Ok(entry.into_path())),
            Err(error) => {
                let path = error.path().unwrap_or(folder).to_owned();
                Some(reject(&path, IngestError::Io(error.into())))
            }
        })
        .collect();
    if books.is_empty() {
        return vec![reject(folder, IngestError::NoBooks)];
    }
    books
}

fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name().to_string_lossy().starts_with('.')
}

fn is_book(path: &Path) -> bool {
    Format::from_path(path).is_some() && path.is_file()
}

#[cfg(test)]
mod tests {
    use std::fs;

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

        let found: Vec<_> = scan(vec![loose_file.clone(), root.to_owned()])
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

        let found: Vec<_> = scan(vec![folder.path().to_owned()]).collect();

        assert!(matches!(
            found.as_slice(),
            [Err(Rejected { path, reason: IngestError::NoBooks })] if path == folder.path()
        ));
    }

    #[cfg(unix)]
    #[test]
    fn linked_books_count() {
        let folder = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::NamedTempFile::new().unwrap();
        let link = folder.path().join("link.epub");
        std::os::unix::fs::symlink(elsewhere.path(), &link).unwrap();

        let found: Vec<_> = scan(vec![folder.path().to_owned()])
            .map(Result::unwrap)
            .collect();

        assert_eq!(found, [link]);
    }
}
