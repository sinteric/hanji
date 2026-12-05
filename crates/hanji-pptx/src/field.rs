use std::collections::HashMap;

use hanji_core::model::content_at;
use hanji_core::presentation::{kind, HeadKind};
use hanji_core::remainder::fnv1a;
use hanji_core::{Block, Entry, Kind, Remainder, Report};
use hanji_format::{Atom, Unit};
use hanji_package::xml::{self, fragment, Element, Node, Scope};

use crate::pml::MARK_ATTRS;

const REPLACED: &str =
    "the text written in its place is plain text, as PowerPoint makes it, and no longer updates";

const DELETED: &str = "the field was deleted with its text";

pub(crate) fn new_id(seed: &str) -> String {
    let a = fnv1a(seed.bytes());
    let b = fnv1a(seed.bytes().chain(*b"\x00field"));
    let hex = format!("{a:016X}{b:016X}");
    let v4 = format!(
        "{}4{}{:X}{}{}",
        &hex[..12],
        &hex[13..16],
        8 | (u8::from_str_radix(&hex[16..17], 16).unwrap_or(0) & 3),
        &hex[17..20],
        &hex[20..32]
    );
    format!(
        "{{{}-{}-{}-{}-{}}}",
        &v4[..8],
        &v4[8..12],
        &v4[12..16],
        &v4[16..20],
        &v4[20..32]
    )
}

pub(crate) fn new(id: &str, ty: &str, rpr: Option<Element>) -> Element {
    let mut f = Element::new("a:fld")
        .with_attr("id", id)
        .with_attr("type", ty);
    if let Some(r) = rpr {
        f.children.push(Node::El(r));
    }
    f.children.push(Node::El(Element::new("a:t")));
    f
}

pub(crate) fn retyped(stored: &Element, ty: &str, rpr: Option<Element>) -> Element {
    let mut f = stored.clone();
    f.set("type", ty);
    match (f.child_mut("a:rPr"), rpr) {
        (Some(had), Some(new)) => *had = new,
        (None, Some(new)) => f.children.insert(0, Node::El(new)),
        _ => {}
    }
    if let Some(t) = f
        .child_mut("a:t")
        .filter(|t| !t.text_of(&["a:t"]).trim().is_empty())
    {
        *t = Element::new("a:t");
    }
    f
}

pub(crate) fn settle(
    before: &Remainder,
    old: &[Block],
    new: &[Block],
    after: &mut Remainder,
    report: &mut Report,
) {
    let was: HashMap<u64, &Entry> = before
        .entries
        .iter()
        .filter(|e| is_field(e))
        .map(|e| (e.id, e))
        .collect();
    for (id, _, why) in &mut report.removed {
        if was.contains_key(id) && why == "all of its text was deleted" {
            *why = DELETED.into();
        }
    }
    let scope: Scope = after.namespaces.iter().cloned().collect();
    let mut plain: Vec<(u64, Vec<usize>, usize, usize)> = vec![];
    for e in after.entries.iter_mut().filter(|e| is_field(e)) {
        let Some(o) = was.get(&e.id) else { continue };
        let stored = fragment(&e.xml[0]);
        if !stored.is("a:fld") {
            continue;
        }
        let then = units(old, o);
        let now = units(new, e);
        let atoms = |u: &[Unit]| u.iter().map(|x| x.atom.clone()).collect::<Vec<Atom>>();
        if now.is_empty()
            || atoms(then) == atoms(now)
            || matches!(now, [u] if matches!(u.atom, Atom::TextField(_)))
        {
            continue;
        }
        let rpr = stored.child("a:rPr").cloned();
        let shell = Element::new("a:r");
        let mut rest = rpr.clone();
        if let Some(x) = &mut rest {
            for a in MARK_ATTRS {
                x.remove_attr(a);
            }
            if !in_notes(new, e.path.first().copied().unwrap_or(0)) {
                crate::text::without_shown(x);
            }
        }
        let trivial = rest
            .as_ref()
            .is_none_or(|x| x.attrs.is_empty() && x.children.is_empty());
        e.fp = if trivial {
            String::new()
        } else {
            xml::fp(&scope, &[Some(&shell), rest.as_ref()])
        };
        e.xml = std::iter::once(shell.to_xml())
            .chain(rpr.as_ref().map(Element::to_xml))
            .collect();
        e.kind = Kind::Run;
        e.meta.tag = "a:r".into();
        e.meta.seq_close = 0;
        let (s, en) = (e.start.unwrap_or(0), e.end.unwrap_or(0));
        plain.push((e.id, e.path.clone(), s, en));
        report.placed = report.placed.saturating_sub(1);
        let what = match stored.get("type") {
            Some(ty) => format!("field type={ty}"),
            None => "field".into(),
        };
        report.replaced.push((e.id, what, REPLACED.into()));
    }
    for (id, path, s, en) in plain {
        let mut split = vec![];
        after.entries.retain_mut(|r| {
            if r.id == id || r.kind != Kind::Run || r.path != path {
                return true;
            }
            let (a, b) = (r.start.unwrap_or(0), r.end.unwrap_or(0));
            if a == b || b <= s || en <= a {
                return true;
            }
            if a < s && en < b {
                let mut tail = r.clone();
                tail.start = Some(en);
                split.push(tail);
                r.end = Some(s);
                return true;
            }
            if a < s {
                r.end = Some(s);
                return true;
            }
            if en < b {
                r.start = Some(en);
                return true;
            }
            false
        });
        for mut t in split {
            t.id = after.next_id;
            after.next_id += 1;
            after.entries.push(t);
        }
    }
}

fn is_field(e: &Entry) -> bool {
    e.kind == Kind::Wrap && e.meta.tag == "a:fld"
}

fn units<'b>(blocks: &'b [Block], e: &Entry) -> &'b [Unit] {
    let (s, en) = (e.start.unwrap_or(0), e.end.unwrap_or(0));
    content_at(blocks, &e.path)
        .and_then(|i| i.units.get(s..en.min(i.units.len())))
        .unwrap_or(&[])
}

fn in_notes(blocks: &[Block], bi: usize) -> bool {
    blocks
        .get(..=bi)
        .unwrap_or(blocks)
        .iter()
        .rev()
        .find_map(|b| match b {
            Block::Head(h) => Some(h),
            _ => None,
        })
        .is_some_and(|h| matches!(kind(h), HeadKind::Slot { name: "notes" }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_ids_are_guids_in_upper_case() {
        let id = new_id("ppt/slides/slide1.xml 3 0 slidenum");
        assert_eq!(id.len(), 38, "{id}");
        assert!(id.starts_with('{') && id.ends_with('}'), "{id}");
        let parts: Vec<&str> = id[1..37].split('-').collect();
        assert_eq!(
            parts.iter().map(|p| p.len()).collect::<Vec<_>>(),
            [8, 4, 4, 4, 12],
            "{id}"
        );
        assert!(parts[2].starts_with('4'), "{id}");
        assert!(
            id[1..37]
                .chars()
                .all(|c| c == '-' || c.is_ascii_digit() || c.is_ascii_uppercase()),
            "{id}"
        );
        assert_ne!(id, new_id("ppt/slides/slide1.xml 3 1 slidenum"));
    }
}
