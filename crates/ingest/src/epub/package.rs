//! What each element of a package document means, in EPUB 2 and in EPUB 3.

use inkferry_core::{Metadata, Series};

use super::xml::Element;

pub(super) fn metadata(elements: &[Element]) -> Metadata {
    Metadata {
        title: title(elements).unwrap_or_default(),
        authors: authors(elements),
        series: calibre_series(elements).or_else(|| collection(elements)),
        tags: named(elements, "subject")
            .filter_map(Element::text)
            .collect(),
    }
}

/// The main title or, if none claims to be it, the first one.
fn title(elements: &[Element]) -> Option<String> {
    let has_text = |element: &&Element| element.text().is_some();
    named(elements, "title")
        .filter(has_text)
        .find(|title| refinement(elements, title, "title-type").as_deref() == Some("main"))
        .or_else(|| named(elements, "title").find(has_text))?
        .text()
}

/// Everybody who wrote the book. If nobody claims to have, everybody listed.
fn authors(elements: &[Element]) -> Vec<String> {
    let is_author = |creator: &&Element| {
        creator
            .attribute("role")
            .map(str::to_owned)
            .or_else(|| refinement(elements, creator, "role"))
            .is_none_or(|role| role == "aut")
    };
    let authors: Vec<_> = named(elements, "creator")
        .filter(is_author)
        .filter_map(Element::text)
        .collect();
    if authors.is_empty() {
        return named(elements, "creator")
            .filter_map(Element::text)
            .collect();
    }
    authors
}

/// The series as calibre writes it.
fn calibre_series(elements: &[Element]) -> Option<Series> {
    let content_of = |name| {
        named(elements, "meta")
            .find(|meta| meta.attribute("name") == Some(name))?
            .attribute("content")
    };
    series(
        content_of("calibre:series")?,
        content_of("calibre:series_index"),
    )
}

/// The series as EPUB 3 defines it. Other kinds of collections, such as a box
/// set, only count if there is no series.
fn collection(elements: &[Element]) -> Option<Series> {
    let collections = || properties(elements, "belongs-to-collection");
    let collection = collections()
        .find(|collection| {
            refinement(elements, collection, "collection-type").as_deref() == Some("series")
        })
        .or_else(|| collections().next())?;
    let position = refinement(elements, collection, "group-position");
    series(&collection.text()?, position.as_deref())
}

fn series(name: &str, index: Option<&str>) -> Option<Series> {
    let name = name.trim();
    (!name.is_empty()).then(|| Series {
        name: name.to_owned(),
        index: index
            .and_then(|index| index.trim().parse().ok())
            .filter(|index: &f64| index.is_finite()),
    })
}

fn named<'a>(elements: &'a [Element], name: &str) -> impl Iterator<Item = &'a Element> {
    elements.iter().filter(move |element| element.name == name)
}

fn properties<'a>(elements: &'a [Element], property: &str) -> impl Iterator<Item = &'a Element> {
    named(elements, "meta").filter(move |meta| meta.attribute("property") == Some(property))
}

/// What another element says about this one, which is how EPUB 3 adds detail.
fn refinement(elements: &[Element], element: &Element, property: &str) -> Option<String> {
    let id = element.attribute("id")?;
    properties(elements, property)
        .find(|meta| {
            let target = meta.attribute("refines");
            target.and_then(|target| target.strip_prefix('#')) == Some(id)
        })?
        .text()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::epub::xml::children_of;

    fn metadata_of(content: &str) -> Metadata {
        let document = format!("<package><metadata>{content}</metadata></package>");
        metadata(&children_of("metadata", &document).unwrap())
    }

    fn series(name: &str, index: Option<f64>) -> Series {
        Series {
            name: name.to_owned(),
            index,
        }
    }

    #[test]
    fn reads_an_epub_2_made_with_calibre() {
        let metadata = metadata_of(
            r#"<dc:title id="t">Pride &amp; Prejudice</dc:title>
            <dc:creator opf:role="ill">Hugh Thomson</dc:creator>
            <dc:creator opf:role="aut">Jane Austen</dc:creator>
            <dc:creator>Someone Else</dc:creator>
            <dc:subject>Romance</dc:subject>
            <opf:meta name="calibre:series" content="Classics"/>
            <meta name="calibre:series_index" content="2.5"/>"#,
        );

        assert_eq!(
            metadata,
            Metadata {
                title: "Pride & Prejudice".to_owned(),
                authors: vec!["Jane Austen".to_owned(), "Someone Else".to_owned()],
                series: Some(series("Classics", Some(2.5))),
                tags: vec!["Romance".to_owned()],
            }
        );
    }

    #[test]
    fn reads_an_epub_3_with_its_refinements() {
        let metadata = metadata_of(
            r##"<dc:title id="sub">A novel</dc:title>
            <meta refines="#sub" property="title-type">subtitle</meta>
            <dc:title id="main">The title</dc:title>
            <meta refines="#main" property="title-type">main</meta>
            <dc:creator id="ed">An editor</dc:creator>
            <meta refines="#ed" property="role">edt</meta>
            <dc:creator>An author</dc:creator>
            <meta property="belongs-to-collection" id="box">Box</meta>
            <meta refines="#box" property="collection-type">set</meta>
            <meta refines="#box" property="group-position">9</meta>
            <meta property="belongs-to-collection" id="saga">Saga</meta>
            <meta refines="#saga" property="collection-type">series</meta>
            <meta refines="#saga" property="group-position">3</meta>"##,
        );

        assert_eq!(metadata.title, "The title");
        assert_eq!(metadata.authors, ["An author"]);
        assert_eq!(metadata.series, Some(series("Saga", Some(3.0))));
    }

    #[test]
    fn without_an_author_everybody_is_one() {
        let metadata = metadata_of(r#"<dc:creator role="edt">An editor</dc:creator>"#);

        assert_eq!(metadata.authors, ["An editor"]);
    }

    #[test]
    fn an_index_that_is_not_a_number_is_ignored() {
        let metadata = metadata_of(
            r#"<meta name="calibre:series" content="Saga"/>
            <meta name="calibre:series_index" content="NaN"/>"#,
        );

        assert_eq!(metadata.series, Some(series("Saga", None)));
    }

    #[test]
    fn missing_metadata_is_left_empty() {
        assert_eq!(metadata_of("<dc:title> </dc:title>"), Metadata::default());
    }
}
