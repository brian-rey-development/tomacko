use std::path::Path;

use serde::{Deserialize, Serialize};

macro_rules! formats {
    ($($format:ident => $extension:literal),+ $(,)?) => {
        /// A file format `KOReader` can open.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "lowercase")]
        pub enum Format {
            $($format),+
        }

        impl Format {
            pub const ALL: &'static [Self] = &[$(Self::$format),+];

            pub const fn extension(self) -> &'static str {
                match self {
                    $(Self::$format => $extension),+
                }
            }
        }
    };
}

formats! {
    Epub => "epub",
    Pdf => "pdf",
    Mobi => "mobi",
    Azw => "azw",
    Azw3 => "azw3",
    Fb2 => "fb2",
    Cbz => "cbz",
    Djvu => "djvu",
    Djv => "djv",
    Docx => "docx",
    Doc => "doc",
    Rtf => "rtf",
    Txt => "txt",
    Md => "md",
    Html => "html",
    Htm => "htm",
    Xhtml => "xhtml",
    Chm => "chm",
    Pdb => "pdb",
    Prc => "prc",
    Xps => "xps",
    Zip => "zip",
}

impl Format {
    pub fn from_path(path: &Path) -> Option<Self> {
        let extension = path.extension()?;
        Self::ALL
            .iter()
            .copied()
            .find(|format| extension.eq_ignore_ascii_case(format.extension()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_is_matched_without_case() {
        assert_eq!(Format::from_path(Path::new("a/B.EPUB")), Some(Format::Epub));
        assert_eq!(Format::from_path(Path::new("a/b.exe")), None);
        assert_eq!(Format::from_path(Path::new("epub")), None);
    }
}
