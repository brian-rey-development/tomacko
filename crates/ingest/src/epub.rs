//! Reads the metadata of an EPUB, which lives in its package document. Real
//! books break the standard in many ways, so this accepts all it can.

mod package;
mod xml;

use std::{
    borrow::Cow,
    fs::File,
    io::{self, BufReader, Read},
    path::Path,
};

use inkferry_core::Metadata;
use percent_encoding::percent_decode_str;
use thiserror::Error;
use zip::{ZipArchive, result::ZipError};

const CONTAINER_PATH: &str = "META-INF/container.xml";

/// Far beyond any real package document, it keeps a malicious one from
/// exhausting the memory.
const MAX_DOCUMENT_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Debug, Error)]
pub(crate) enum EpubError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Zip(#[from] ZipError),
    #[error(transparent)]
    Xml(#[from] quick_xml::Error),
    #[error("the container does not list a package document")]
    MissingPackage,
}

pub(crate) fn read_metadata(path: &Path) -> Result<Metadata, EpubError> {
    let mut archive = ZipArchive::new(BufReader::new(File::open(path)?))?;
    let container = read_document(&mut archive, CONTAINER_PATH)?;
    let root_files = xml::children_of("rootfiles", &container)?;
    let package_path = root_files
        .iter()
        .find_map(|file| file.attribute("full-path"))
        .ok_or(EpubError::MissingPackage)?;
    let package = read_document(&mut archive, package_path)?;
    Ok(package::metadata(&xml::children_of("metadata", &package)?))
}

fn read_document(
    archive: &mut ZipArchive<BufReader<File>>,
    path: &str,
) -> Result<String, EpubError> {
    let name = find_name(archive, path).unwrap_or_else(|| path.to_owned());
    let mut bytes = Vec::new();
    archive
        .by_name(&name)?
        .take(MAX_DOCUMENT_BYTES)
        .read_to_end(&mut bytes)?;
    Ok(xml::decode(&bytes))
}

/// Finds a file even if its path is encoded, relative or in another case.
fn find_name(archive: &ZipArchive<BufReader<File>>, path: &str) -> Option<String> {
    if archive.index_for_name(path).is_some() {
        return None;
    }
    let decoded = percent_decode_str(path).decode_utf8_lossy();
    let wanted = decoded.trim_start_matches(['.', '/']);
    archive
        .file_names()
        .flatten()
        .find(|name| name.eq_ignore_ascii_case(wanted))
        .map(Cow::into_owned)
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zip::{ZipWriter, write::SimpleFileOptions};

    use super::*;

    const PACKAGE: &str = "<package><metadata><title>Camión</title></metadata></package>";

    /// The title of an EPUB whose package is stored in one path and listed in
    /// the container as another.
    fn title_of(stored: &str, listed: &str, package: &[u8]) -> String {
        let container = format!(
            r#"<container><rootfiles><rootfile full-path="{listed}"/></rootfiles></container>"#
        );
        let file = tempfile::NamedTempFile::new().unwrap();
        let mut archive = ZipWriter::new(file.reopen().unwrap());
        for (name, content) in [(CONTAINER_PATH, container.as_bytes()), (stored, package)] {
            archive
                .start_file(name, SimpleFileOptions::default())
                .unwrap();
            archive.write_all(content).unwrap();
        }
        archive.finish().unwrap();
        read_metadata(file.path()).unwrap().title
    }

    #[test]
    fn finds_the_package_however_its_path_is_written() {
        for listed in [
            "OEBPS/My Book.opf",
            "OEBPS/My%20Book.opf",
            "oebps/my book.OPF",
            "./OEBPS/My Book.opf",
            "/OEBPS/My Book.opf",
        ] {
            let title = title_of("OEBPS/My Book.opf", listed, PACKAGE.as_bytes());
            assert_eq!(title, "Camión", "{listed}");
        }
    }

    #[test]
    fn reads_the_package_in_its_own_encoding() {
        let utf_16: Vec<_> = format!("\u{feff}{PACKAGE}")
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let mut latin_1 = br#"<?xml version="1.0" encoding="ISO-8859-1"?>"#.to_vec();
        latin_1.extend(PACKAGE.chars().map(|letter| u8::try_from(letter).unwrap()));

        assert_eq!(title_of("a.opf", "a.opf", &utf_16), "Camión");
        assert_eq!(title_of("a.opf", "a.opf", &latin_1), "Camión");
    }
}
