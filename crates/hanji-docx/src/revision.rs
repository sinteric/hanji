//! DOCX tracked insertions and deletions whose inner text the model can
//! edit: shown as `<ins>…</ins>` / `<del>…</del>`. Author, date, id and the
//! original run XML stay in the wrap; revisions that wrap paragraphs or
//! tables, and inner content the tags cannot hold, stay `<keep/>`. A
//! tracked move shows its `w:moveTo` half as `<ins>` and its `w:moveFrom`
//! half as `<del>`; once either half's text changes or a half is deleted,
//! [`settle`] makes both halves a plain insertion and deletion.

use std::collections::{BTreeMap, HashSet};

use hanji_core::edit::Report;
use hanji_core::model::paras;
use hanji_core::{Block, Entry, Kind, Remainder};
use hanji_format::Atom;
use hanji_package::xml::{self, Element, Node, Scope};

/// Locals a shown revision may hold besides the `w:ins` / `w:del` itself.
/// Nested revisions, drawings, notes, math and content controls stay
/// placeholders.
const SHOWN: &[&str] = &[
    "ins",
    "del",
    "moveTo",
    "moveFrom",
    "r",
    "rPr",
    "t",
    "delText",
    "tab",
    "br",
    "proofErr",
    "rStyle",
    "rFonts",
    "sz",
    "szCs",
    "lang",
    "b",
    "bCs",
    "i",
    "iCs",
    "u",
    "color",
    "shd",
    "spacing",
    "ind",
    "jc",
    "kern",
    "highlight",
    "vertAlign",
    "w",
    "position",
    "em",
    "vanish",
    "noProof",
    "snapToGrid",
    "smallCaps",
    "caps",
    "strike",
    "dstrike",
    "rtl",
    "cs",
    "fldChar",
    "instrText",
    "delInstrText",
    "rPrChange",
    "hyperlink",
    "bookmarkStart",
    "bookmarkEnd",
    "lastRenderedPageBreak",
];

/// `(is_insert, body)` when `el` is an inline `w:ins` / `w:del`, or a
/// `w:moveTo` / `w:moveFrom` half of a tracked move, the text can show.
/// Property marks (empty) and anything else stay `None`.
pub fn shown(el: &Element) -> Option<(bool, String)> {
    let ins = match el.local() {
        "ins" | "moveTo" => true,
        "del" | "moveFrom" => false,
        _ => return None,
    };
    el.elements().next()?;
    let mut outer = true;
    let mut ok = true;
    el.walk(&mut |e| {
        if !outer && matches!(e.local(), "ins" | "del" | "moveFrom" | "moveTo") {
            ok = false;
        }
        outer = false;
        if !SHOWN.contains(&e.local()) {
            ok = false;
        }
    });
    if !ok {
        return None;
    }
    let body = el.text_of(&["w:t", "w:delText"]);
    if body.contains('\n') || body.contains('\r') {
        return None;
    }
    let close = if ins { "</ins>" } else { "</del>" };
    if body.contains(close) {
        return None;
    }
    Some((ins, body))
}

/// `xml` of a stored `w:ins` / `w:del`, with its `w:t` / `w:delText` set to
/// `body`. Unchanged text keeps the original fragment.
pub fn with_body(xml: &str, body: &str) -> String {
    let mut e = xml::fragment(xml);
    if e.text_of(&["w:t", "w:delText"]) == body {
        return xml.to_string();
    }
    set_body(&mut e, body);
    e.to_xml()
}

fn set_body(e: &mut Element, body: &str) {
    let mut used = false;
    set_t(e, body, &mut used);
    if used {
        return;
    }
    let tag = if e.local() == "del" {
        "w:delText"
    } else {
        "w:t"
    };
    let mut t = Element::new(tag);
    if needs_preserve(body) {
        t.set("xml:space", "preserve");
    }
    t.children.push(Node::Text(xml::escape_text(body)));
    let mut r = Element::new("w:r");
    r.children.push(Node::El(t));
    e.children.push(Node::El(r));
}

fn set_t(e: &mut Element, body: &str, used: &mut bool) {
    if e.local() == "t" || e.local() == "delText" {
        if !*used {
            e.children = vec![Node::Text(xml::escape_text(body))];
            if needs_preserve(body) && e.attr("xml:space").is_none() {
                e.set("xml:space", "preserve");
            }
            *used = true;
        } else {
            e.children.clear();
        }
        return;
    }
    for c in e.elements_mut() {
        set_t(c, body, used);
    }
}

fn needs_preserve(s: &str) -> bool {
    s.trim() != s || s.contains("  ")
}

const REASON: &str = "its text was edited or one half deleted, so both halves are now a \
                      tracked insertion and deletion, without the move's range markers";

/// Make each tracked move whose text `new` changed, or one of whose halves
/// it deleted, a plain insertion and deletion in `after`, and report it.
/// `before` is the remainder the edit started from; `new` the edited
/// blocks.
pub fn settle(before: &Remainder, new: &[Block], after: &mut Remainder, report: &mut Report) {
    let live: HashSet<u64> = after.entries.iter().map(|e| e.id).collect();
    for m in moves(before) {
        let gone = m.wraps.iter().any(|id| !live.contains(id));
        if !gone && !edited(after, new, &m) {
            continue;
        }
        if let Some(id) = m.wraps.iter().copied().find(|id| live.contains(id)) {
            let what = if m.name.starts_with('#') {
                "tracked move".to_string()
            } else {
                format!("tracked move {}", m.name)
            };
            report.replaced.push((id, what, REASON.into()));
        }
        unmove(after, &m);
    }
}

/// [`settle`] for a remainder written without one: a move whose text
/// `blocks` changed, or which has lost a half, becomes an insertion and
/// deletion, so Word never reads half a move.
pub fn unpair(rem: &mut Remainder, blocks: &[Block]) {
    for m in moves(rem) {
        if m.orphan || edited(rem, blocks, &m) {
            unmove(rem, &m);
        }
    }
}

struct Move {
    name: String,
    wraps: Vec<u64>,
    marks: Vec<u64>,
    markers: Vec<u64>,
    orphan: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Half {
    From,
    To,
}

type Key = (Vec<usize>, u8, usize, u64);

struct Range {
    half: Half,
    name: String,
    from: Key,
    to: Option<Key>,
    ids: Vec<u64>,
}

fn key(e: &Entry) -> Key {
    match e.kind {
        Kind::Bmarker => (e.path.clone(), 0, 0, e.seq),
        Kind::Ppr => (e.path.clone(), 2, 0, e.seq),
        _ => (e.path.clone(), 1, e.start.unwrap_or(0), e.seq),
    }
}

fn half(local: &str) -> Option<Half> {
    match local {
        "moveFrom" => Some(Half::From),
        "moveTo" => Some(Half::To),
        _ => None,
    }
}

fn move_wrap(e: &Entry) -> Option<Half> {
    if !crate::ooxml::is_revision(e) {
        return None;
    }
    half(xml::fragment(e.xml.first()?).local())
}

fn ppr_mark(e: &Entry) -> Option<Half> {
    if e.kind != Kind::Ppr {
        return None;
    }
    let ppr = xml::fragment(e.xml.get(1)?);
    let h = ppr.child("w:rPr")?.elements().find_map(|c| half(c.local()));
    h
}

fn moves(rem: &Remainder) -> Vec<Move> {
    if !rem.entries.iter().any(|e| {
        e.xml
            .iter()
            .any(|x| x.contains("moveTo") || x.contains("moveFrom"))
    }) {
        return vec![];
    }
    let mut starts = vec![];
    let mut ends = BTreeMap::new();
    for e in &rem.entries {
        if !matches!(e.kind, Kind::Marker | Kind::Bmarker) {
            continue;
        }
        let Some(x) = e.xml.first().map(|x| xml::fragment(x)) else {
            continue;
        };
        let (h, start) = match x.local() {
            "moveFromRangeStart" => (Half::From, true),
            "moveToRangeStart" => (Half::To, true),
            "moveFromRangeEnd" => (Half::From, false),
            "moveToRangeEnd" => (Half::To, false),
            _ => continue,
        };
        let id = x.get("w:id").unwrap_or_default();
        if start {
            starts.push((h, id, x.get("w:name").unwrap_or_default(), key(e), e.id));
        } else {
            ends.insert((h, id), (key(e), e.id));
        }
    }
    let ranges: Vec<Range> = starts
        .into_iter()
        .map(|(half, id, name, from, sid)| match ends.get(&(half, id)) {
            Some((to, eid)) => Range {
                half,
                name,
                from,
                to: Some(to.clone()),
                ids: vec![sid, *eid],
            },
            None => Range {
                half,
                name,
                from,
                to: None,
                ids: vec![sid],
            },
        })
        .collect();
    let within = |h: Half, k: &Key| {
        ranges
            .iter()
            .find(|r| r.half == h && &r.from < k && r.to.as_ref().is_none_or(|e| k < e))
            .map(|r| r.name.clone())
    };
    let mut by: BTreeMap<String, Move> = BTreeMap::new();
    let mut halves: BTreeMap<String, (HashSet<Half>, HashSet<Half>)> = BTreeMap::new();
    for r in &ranges {
        group(&mut by, &r.name).markers.extend(&r.ids);
        halves.entry(r.name.clone()).or_default().0.insert(r.half);
    }
    for e in &rem.entries {
        if let Some(h) = move_wrap(e) {
            let name = within(h, &key(e)).unwrap_or_else(|| format!("#{}", e.id));
            let m = group(&mut by, &name);
            m.wraps.push(e.id);
            halves.entry(name).or_default().1.insert(h);
        } else if let Some(h) = ppr_mark(e) {
            if let Some(name) = within(h, &key(e)) {
                if let Some(m) = by.get_mut(&name) {
                    m.marks.push(e.id);
                }
            }
        }
    }
    by.into_values()
        .map(|mut m| {
            if let Some((ranged, wrapped)) = halves.get(&m.name) {
                m.orphan = ranged.len() == 2 && wrapped.len() == 1;
            }
            m
        })
        .collect()
}

fn group<'a>(by: &'a mut BTreeMap<String, Move>, name: &str) -> &'a mut Move {
    by.entry(name.into()).or_insert_with(|| Move {
        name: name.into(),
        wraps: vec![],
        marks: vec![],
        markers: vec![],
        orphan: false,
    })
}

fn edited(rem: &Remainder, blocks: &[Block], m: &Move) -> bool {
    let all = paras(blocks);
    rem.entries
        .iter()
        .filter(|e| m.wraps.contains(&e.id))
        .any(|e| {
            let now = all
                .iter()
                .find(|(p, _)| *p == e.path)
                .and_then(|(_, i)| i.as_ref())
                .and_then(|i| i.units.get(e.start?))
                .and_then(|u| match &u.atom {
                    Atom::Ins(s) | Atom::Del(s) => Some(s.as_str()),
                    _ => None,
                });
            let was = e.xml.first().and_then(|x| shown(&xml::fragment(x)));
            now.is_none() || was.is_none_or(|(_, b)| Some(b.as_str()) != now)
        })
}

fn unmove(rem: &mut Remainder, m: &Move) {
    let scope: Scope = rem.namespaces.iter().cloned().collect();
    rem.entries.retain(|e| !m.markers.contains(&e.id));
    for e in &mut rem.entries {
        if m.wraps.contains(&e.id) {
            let mut el = xml::fragment(&e.xml[0]);
            plain(&mut el);
            e.fp = xml::fp(&scope, &[Some(&el)]);
            e.xml[0] = el.to_xml();
        } else if m.marks.contains(&e.id) {
            let shell = xml::fragment(&e.xml[0]);
            let mut ppr = xml::fragment(&e.xml[1]);
            if let Some(r) = ppr.child_mut("w:rPr") {
                for c in r.elements_mut() {
                    rename(c);
                }
            }
            e.fp = crate::import::ppr_fp(&scope, &shell, Some(&ppr));
            e.xml[1] = ppr.to_xml();
        }
    }
}

fn rename(e: &mut Element) {
    let to = match e.local() {
        "moveTo" => "ins",
        "moveFrom" => "del",
        _ => return,
    };
    let prefix = e.name.split_once(':').map_or("", |(p, _)| p);
    e.name = if prefix.is_empty() {
        to.into()
    } else {
        format!("{prefix}:{to}")
    };
}

fn plain(e: &mut Element) {
    let del = e.local() == "moveFrom";
    rename(e);
    if del {
        e.walk_mut(&mut |x| {
            let to = match x.local() {
                "t" => "delText",
                "instrText" => "delInstrText",
                _ => return,
            };
            if let Some((p, _)) = x.name.split_once(':') {
                x.name = format!("{p}:{to}");
            }
        });
    }
}
