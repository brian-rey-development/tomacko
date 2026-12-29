//! A tolerant XML reader. It compares local names, so wrong or undeclared
//! prefixes are not a problem.

use encoding_rs::{Encoding, UTF_8};
use quick_xml::{
    XmlVersion,
    escape::resolve_predefined_entity,
    events::{BytesRef, BytesStart, Event},
    reader::Reader,
};

/// Far more than any real book has.
const MAX_CHILDREN: usize = 2_000;
const MAX_TEXT_CHARS: usize = 1_000;

pub(super) struct Element {
    pub(super) name: String,
    attributes: Vec<(String, String)>,
    text: String,
}

impl Element {
    pub(super) fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(candidate, _)| candidate == name)
            .map(|(_, value)| value.as_str())
    }

    /// The start of the text with its whitespace collapsed, unless there is none.
    pub(super) fn text(&self) -> Option<String> {
        let words = self.text.split_whitespace().collect::<Vec<_>>().join(" ");
        let text: String = words.chars().take(MAX_TEXT_CHARS).collect();
        (!text.is_empty()).then_some(text)
    }

    fn new(tag: &BytesStart<'_>) -> Self {
        let attributes = tag.attributes().flatten().map(|attribute| {
            let value = attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .unwrap_or_else(|_| attribute.value.clone());
            let name = attribute.key.local_name();
            (name.into_inner().to_owned(), value.into_owned())
        });
        Self {
            name: tag.local_name().into_inner().to_owned(),
            attributes: attributes.collect(),
            text: String::new(),
        }
    }
}

/// The elements directly inside `parent`, each with all the text it contains.
pub(super) fn children_of(parent: &str, document: &str) -> Result<Vec<Element>, quick_xml::Error> {
    let mut reader = Reader::from_str(document);
    let config = reader.config_mut();
    config.allow_dangling_amp = true;
    config.check_end_names = false;
    config.expand_empty_elements = true;

    let mut children: Vec<Element> = Vec::new();
    // Zero outside the parent, one inside it and more inside its children.
    let mut depth = 0_usize;
    loop {
        let event = reader.read_event()?;
        let text = match &event {
            Event::Start(tag) if depth > 0 => {
                if depth == 1 {
                    children.push(Element::new(tag));
                }
                depth += 1;
                continue;
            }
            Event::Start(tag) => {
                depth = usize::from(tag.local_name().into_inner() == parent);
                continue;
            }
            Event::End(_) if depth == 1 => return Ok(children),
            _ if children.len() == MAX_CHILDREN => return Ok(children),
            Event::Eof => return Ok(children),
            Event::End(_) => {
                depth = depth.saturating_sub(1);
                continue;
            }
            Event::Text(text) => text.xml10_content(),
            Event::CData(text) => text.xml10_content(),
            Event::GeneralRef(entity) => resolve(entity).into(),
            _ => continue,
        };
        if depth > 1
            && let Some(child) = children.last_mut()
        {
            child.text.push_str(&text);
        }
    }
}

/// Decodes a document from the encoding that it says it uses.
pub(super) fn decode(bytes: &[u8]) -> String {
    let encoding = declared_encoding(bytes).unwrap_or(UTF_8);
    // A byte order mark takes precedence over `encoding`.
    encoding.decode(bytes).0.into_owned()
}

fn declared_encoding(bytes: &[u8]) -> Option<&'static Encoding> {
    let end = bytes.windows(2).position(|pair| pair == b"?>")? + 2;
    let declaration = str::from_utf8(&bytes[..end]).ok()?;
    let Ok(Event::Decl(declaration)) = Reader::from_str(declaration).read_event() else {
        return None;
    };
    let label = declaration.encoding()?.ok()?;
    // If the label could be read byte by byte, the document is not UTF-16.
    Encoding::for_label(label.as_bytes()).map(Encoding::output_encoding)
}

fn resolve(entity: &BytesRef<'_>) -> String {
    match entity.resolve_char_ref() {
        Ok(Some(character)) => character.to_string(),
        _ => resolve_predefined_entity(entity)
            .map_or_else(|| format!("&{};", &**entity), str::to_owned),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(content: &str) -> Vec<Option<String>> {
        children_of("metadata", &format!("<p><metadata>{content}</metadata><p>"))
            .unwrap()
            .iter()
            .map(Element::text)
            .collect()
    }

    #[test]
    fn a_document_cannot_ask_for_endless_work() {
        let found = texts(&"<a>text</a>".repeat(MAX_CHILDREN + 1));
        assert_eq!(found.len(), MAX_CHILDREN);

        let found = texts(&format!("<a>{}</a>", "x".repeat(MAX_TEXT_CHARS + 1)));
        assert_eq!(found[0].as_ref().map(String::len), Some(MAX_TEXT_CHARS));
    }

    #[test]
    fn text_is_read_from_malformed_xml() {
        for (content, expected) in [
            ("<a>Tom & Jerry</a>", "Tom & Jerry"),
            ("<a>Tom &amp; Jerry</a>", "Tom & Jerry"),
            ("<a>Caf&eacute;&nbsp;&#33;</a>", "Café !"),
            ("<a>The <i>Great</i> Book</a>", "The Great Book"),
            ("<a><![CDATA[1 < 2]]></a>", "1 < 2"),
            ("<a>\n  A  title\n</a>", "A title"),
            ("<a>A <!-- not really --> title</a>", "A title"),
            ("<x:a>Title</a>", "Title"),
        ] {
            assert_eq!(texts(content), [Some(expected.to_owned())], "{content}");
        }
    }

    #[test]
    fn only_direct_children_count() {
        assert_eq!(
            texts("<a/><b>1<c>2</c></b> stray"),
            [None, Some("12".to_owned())]
        );
    }

    #[test]
    fn attributes_lose_their_prefix() {
        let children = children_of("m", r#"<m><a opf:role="aut" name="A & B"/></m>"#).unwrap();

        assert_eq!(children[0].attribute("role"), Some("aut"));
        assert_eq!(children[0].attribute("name"), Some("A & B"));
        assert_eq!(children[0].attribute("id"), None);
    }
}
