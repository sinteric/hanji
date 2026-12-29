//! New links (DESIGN.md §5.2): `[text](address)` becomes a `w:hyperlink`
//! around the text's runs and an external relationship. The text shows only
//! the words, as a read of the written file does.

use hanji_core::links::{already_a_link, cuts, in_a_box, place, NewLink};
use hanji_core::{Block, Entry, Kind, Meta, Remainder};
use hanji_package::opc;

use crate::ooxml::{
    is_chart, is_comment, is_drawing, is_form_field, is_line, is_note, is_picture, is_revision,
    is_symbol, DOC_PART, W_NS_STRICT,
};
use crate::xml::{self, Element, Scope};

const RELS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const RELS_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships";
const HYPERLINK: &str = "w:hyperlink";

/// Writes the links of `blocks` into `rem` and takes them out of the
/// blocks. The ones that cannot be written stay, and their reasons come back.
pub(crate) fn apply(blocks: &mut [Block], rem: &mut Remainder) -> Vec<String> {
    place(blocks, &mut |link| write(rem, link))
}

/// A link of the file's body: the units `start..end` of the paragraph at
/// `path`, and where it goes (nothing for a place in the document).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub struct Link {
    pub path: Vec<usize>,
    pub start: usize,
    pub end: usize,
    pub address: Option<String>,
}

/// The links of the file's body, in the order of the text.
pub fn links(rem: &Remainder) -> Vec<Link> {
    let rels = opc::rels_of(&rem.parts, DOC_PART);
    let mut out: Vec<Link> = rem
        .entries
        .iter()
        .filter(|e| is_hyperlink(e))
        .filter_map(|e| {
            Some(Link {
                path: e.path.clone(),
                start: e.start?,
                end: e.end?,
                address: address(rem, &rels, e),
            })
        })
        .collect();
    out.sort();
    out
}

fn write(rem: &mut Remainder, link: &NewLink<'_>) -> Result<(), String> {
    let rels = opc::rels_of(&rem.parts, DOC_PART);
    let covered = covered_by(rem, link)?;
    if let Some(i) = covered {
        if address(rem, &rels, &rem.entries[i]).as_deref() == Some(link.address) {
            return Ok(());
        }
    }
    let strict = rem.namespaces.iter().any(|(_, uri)| uri == W_NS_STRICT);
    let ns = if strict { RELS_STRICT } else { RELS };
    let ty = format!("{ns}/hyperlink");
    let known = rels
        .iter()
        .find(|r| r.external && r.ty == ty && r.target == link.address)
        .map(|r| r.id.clone());
    let rid = match known {
        Some(id) => id,
        None => opc::add_rel(&mut rem.parts, DOC_PART, &ty, link.address, true)?,
    };
    let scope: Scope = rem.namespaces.iter().cloned().collect();
    let prefix = rem
        .namespaces
        .iter()
        .find(|(_, uri)| uri == ns)
        .map(|(p, _)| p.as_str());
    let id_attr = format!("{}:id", prefix.unwrap_or("r"));
    if let Some(i) = covered {
        let e = &mut rem.entries[i];
        let mut el = xml::fragment(&e.xml[0]);
        for k in ["w:anchor", "w:docLocation"] {
            el.remove_attr(k);
        }
        if prefix.is_none() {
            el.set("xmlns:r", ns);
        }
        el.set(&id_attr, &rid);
        e.fp = xml::fp(&scope, &[Some(&el)]);
        e.xml[0] = el.to_xml();
        return Ok(());
    }
    let mut el = Element::new(HYPERLINK);
    if prefix.is_none() {
        el.set("xmlns:r", ns);
    }
    el.set(&id_attr, &rid);
    el.set("w:history", "1");
    let last = rem
        .entries
        .iter()
        .map(|e| e.seq.max(e.meta.seq_close))
        .max()
        .unwrap_or(0);
    rem.entries.push(Entry {
        id: rem.next_id,
        kind: Kind::Wrap,
        fp: xml::fp(&scope, &[Some(&el)]),
        xml: vec![el.to_xml()],
        path: link.path.to_vec(),
        start: Some(link.start),
        end: Some(link.end),
        seq: last + 1,
        meta: Meta::default(),
    });
    rem.next_id += 1;
    Ok(())
}

/// The entry of a link the file already has over exactly these words.
fn covered_by(rem: &Remainder, link: &NewLink<'_>) -> Result<Option<usize>, String> {
    let mut exact = None;
    for (i, e) in rem.entries.iter().enumerate() {
        let Some((start, end)) = reach(e, link.path) else {
            continue;
        };
        if end <= link.start || link.end <= start || is_one_thing(e) {
            continue;
        }
        let inside = start <= link.start && link.end <= end;
        if is_hyperlink(e) && (start, end) == (link.start, link.end) {
            exact = Some(i);
        } else if is_hyperlink(e) || e.xml.iter().any(|x| x.contains("HYPERLINK")) {
            return Err(already_a_link(link.address));
        } else if is_drawing(e) {
            if inside {
                return Err(in_a_box(link.address));
            }
            if start < link.start || link.end < end {
                return Err(cuts(link.address, "a text box"));
            }
        } else if !inside {
            return Err(cuts(link.address, "a field or a content control"));
        }
    }
    Ok(exact)
}

/// The units of the paragraph at `path` that the wrapper `e` covers.
fn reach(e: &Entry, path: &[usize]) -> Option<(usize, usize)> {
    if e.kind != Kind::Wrap {
        return None;
    }
    let last = e.meta.end_path.as_ref().unwrap_or(&e.path);
    let start = if e.path == path { e.start? } else { 0 };
    let end = if last == path { e.end? } else { usize::MAX };
    (e.path == path || last == path).then_some((start, end))
}

fn is_one_thing(e: &Entry) -> bool {
    is_picture(e)
        || is_chart(e)
        || is_line(e)
        || is_symbol(e)
        || is_note(e)
        || is_comment(e)
        || is_revision(e)
        || is_form_field(e)
        || crate::math::is_math(e)
}

fn is_hyperlink(e: &Entry) -> bool {
    e.kind == Kind::Wrap
        && e.meta.tag.is_empty()
        && e.xml
            .first()
            .is_some_and(|x| xml::fragment(x).is(HYPERLINK))
}

/// Where the link `e` goes: nothing for one to a place in the document.
fn address(rem: &Remainder, rels: &[opc::Rel], e: &Entry) -> Option<String> {
    let el = xml::fragment(e.xml.first()?);
    if el.get("w:anchor").is_some() {
        return None;
    }
    let id = rem
        .namespaces
        .iter()
        .filter(|(_, uri)| uri == RELS || uri == RELS_STRICT)
        .map(|(p, _)| format!("{p}:id"))
        .chain(["r:id".to_string()])
        .find_map(|k| el.get(&k))?;
    rels.iter().find(|r| r.id == id).map(|r| r.target.clone())
}
