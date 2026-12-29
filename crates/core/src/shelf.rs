use std::collections::HashMap;

use crate::{Book, BookId};

/// Together they leave room for the copy number and the extension in the 255
/// bytes most file systems allow.
const MAX_TITLE_BYTES: usize = 130;
const MAX_AUTHORS_BYTES: usize = 80;

/// The books the device already has, used to name the ones it receives.
#[derive(Debug, Default)]
pub struct Shelf {
    /// Keyed by lowercase path: e-readers use case-insensitive file systems.
    books: HashMap<String, ShelvedPath>,
}

impl Shelf {
    pub fn insert(&mut self, path: String, id: Option<BookId>) {
        self.books
            .insert(path.to_lowercase(), ShelvedPath { path, id });
    }

    /// The path for a book: the one it already has on the device or, for a new
    /// book, one that does not overwrite anything.
    pub fn path_for(&self, book: &Book) -> String {
        let current = self
            .books
            .values()
            .find(|shelved| shelved.id == Some(book.id));
        if let Some(shelved) = current {
            return shelved.path.clone();
        }
        let stem = stem(book);
        let extension = book.format.extension();
        let mut path = format!("{stem}.{extension}");
        let mut copy = 2;
        while self.books.contains_key(&path.to_lowercase()) {
            path = format!("{stem} ({copy}).{extension}");
            copy += 1;
        }
        path
    }
}

#[derive(Debug)]
struct ShelvedPath {
    path: String,
    id: Option<BookId>,
}

fn stem(book: &Book) -> String {
    let title = safe_name(&book.metadata.title, MAX_TITLE_BYTES);
    let authors = safe_name(&book.metadata.authors.join(", "), MAX_AUTHORS_BYTES);
    match (title.as_str(), authors.as_str()) {
        ("", _) => book.id.to_string(),
        (_, "") => title,
        _ => format!("{title} - {authors}"),
    }
}

/// Keeps as many whole words as fit, without what a file system would reject.
fn safe_name(text: &str, max_bytes: usize) -> String {
    let safe = text.replace(is_unsafe, " ");
    let words = safe.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut = words.floor_char_boundary(max_bytes);
    let is_inside_word = !matches!(words.as_bytes().get(cut), None | Some(b' '));
    let end = if is_inside_word {
        words[..cut].rfind(' ').unwrap_or(cut)
    } else {
        cut
    };
    words[..end].trim_matches(['.', ',', ' ']).to_owned()
}

fn is_unsafe(character: char) -> bool {
    character.is_control() || r#"<>:"/\|?*"#.contains(character)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::fixtures::book;

    #[test]
    fn name_has_title_and_authors() {
        let mut book = book(0, "Rayuela");
        book.metadata.authors = vec!["Julio Cortázar".to_owned()];

        assert_eq!(
            Shelf::default().path_for(&book),
            "Rayuela - Julio Cortázar.epub"
        );
    }

    #[test]
    fn name_cannot_leave_the_inbox_or_break_the_file_system() {
        let path_for = |title| Shelf::default().path_for(&book(0, title));

        assert_eq!(path_for("../../etc/passwd"), "etc passwd.epub");
        assert_eq!(path_for("What?\n A: B"), "What A B.epub");
        assert_eq!(path_for("..."), format!("{}.epub", book(0, "").id));
    }

    #[test]
    fn long_names_keep_whole_words_and_the_authors() {
        let mut book = book(0, &"palabra ".repeat(50));
        book.metadata.authors = vec!["ñ".repeat(200)];

        let path = Shelf::default().path_for(&book);

        assert!(path.starts_with("palabra palabra"));
        assert!(path.contains("palabra - ñ"));
        assert!(path.ends_with("ñ.epub"));
        assert!(path.len() < 230);
    }

    #[test]
    fn a_word_that_fits_exactly_is_kept() {
        assert_eq!(safe_name("one two three", 7), "one two");
        assert_eq!(safe_name("one two three", 6), "one");
        assert_eq!(safe_name("one two", 7), "one two");
    }

    #[test]
    fn a_new_book_never_overwrites_another() {
        let mut shelf = Shelf::default();
        shelf.insert("rayuela.epub".to_owned(), None);
        shelf.insert("Rayuela (2).epub".to_owned(), None);

        assert_eq!(shelf.path_for(&book(0, "Rayuela")), "Rayuela (3).epub");
    }

    #[test]
    fn a_known_book_keeps_its_path() {
        let book = book(0, "Rayuela");
        let mut shelf = Shelf::default();
        shelf.insert("Novels/Hopscotch.epub".to_owned(), Some(book.id));

        assert_eq!(shelf.path_for(&book), "Novels/Hopscotch.epub");
    }
}
