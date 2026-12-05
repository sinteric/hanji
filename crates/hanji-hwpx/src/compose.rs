//! Overlaid characters (글자 겹치기, `hp:compose`): shown as the characters
//! of `composeText`, in a wrap that holds the element (DESIGN.md §5.2).

use std::collections::HashMap;

use hanji_core::model::content_at;
use hanji_core::{Block, Entry, Kind, Remainder, Report};
use hanji_format::{Atom, Unit};
use hanji_package::xml::{fragment, Element};

use crate::owpml::char_element;

/// The wrap's tag.
pub const TAG: &str = "hp:compose";

/// The most characters Hancom overlays in one 글자 겹치기 (HWP 5.0 `tcps`).
pub const MAX_CHARS: usize = 9;

const REPLACED: &str = "the text written in its place is plain text now: overlaid characters \
                        (글자 겹치기) hold 1 to 9 characters, with no tab, line break or object";

const DELETED: &str = "the overlaid characters (글자 겹치기) were deleted with their text";

/// Whether `text` can be a `composeText`: 1 to [`MAX_CHARS`] characters,
/// none a control or one that `hp:t` writes as its own element.
pub fn writable(text: &str) -> bool {
    let n = text.chars().count();
    (1..=MAX_CHARS).contains(&n)
        && text
            .chars()
            .all(|c| !c.is_control() && char_element(c).is_none())
}

/// The characters an `hp:compose` shows, when the text can hold them.
pub fn shown(el: &Element) -> Option<String> {
    if !el.is(TAG) {
        return None;
    }
    el.get("composeText").filter(|t| writable(t))
}

/// `xml` of a stored `hp:compose` with `body` as its characters: the
/// stored XML when they are unchanged, `composeText` set otherwise; `None`
/// when `body` cannot be a `composeText`. `charPrCnt` and the `hp:charPr`
/// list stay: Hancom writes ten slots whatever the length.
pub fn with_text(xml: &str, body: &str) -> Option<String> {
    let mut e = fragment(xml);
    if shown(&e)? == body {
        return Some(xml.to_string());
    }
    if !writable(body) {
        return None;
    }
    e.set("composeText", body);
    Some(e.to_xml())
}

/// A copy without `composeText`, so the wrap's fingerprint is its frame
/// and character shapes, not the characters.
pub fn fingerprint(el: &Element) -> Element {
    let mut x = el.clone();
    x.remove_attr("composeText");
    x
}

/// The characters of `units`, when every unit is one.
pub fn body_of(units: &[Unit]) -> Option<String> {
    units
        .iter()
        .map(|u| match u.atom {
            Atom::Char(c) => Some(c),
            _ => None,
        })
        .collect()
}

fn is_compose(e: &Entry) -> bool {
    e.kind == Kind::Wrap && e.meta.tag == TAG
}

fn units<'b>(blocks: &'b [Block], e: &Entry) -> &'b [Unit] {
    let (s, en) = (e.start.unwrap_or(0), e.end.unwrap_or(0));
    content_at(blocks, &e.path)
        .and_then(|i| i.units.get(s..en.min(i.units.len())))
        .unwrap_or(&[])
}

/// What Hancom does with an edit to overlaid characters: a body that is
/// still a `composeText` is written as one; any other is plain text in its
/// run, and the report says the overlay was replaced. Deleting all of it
/// removes the element, with its own reason.
pub fn settle(before: &Remainder, new: &[Block], after: &mut Remainder, report: &mut Report) {
    let was: HashMap<u64, &Entry> = before
        .entries
        .iter()
        .filter(|e| is_compose(e))
        .map(|e| (e.id, e))
        .collect();
    for (id, _, why) in &mut report.removed {
        if was.contains_key(id) && why == "all of its text was deleted" {
            *why = DELETED.into();
        }
    }
    let mut plain = vec![];
    for e in after.entries.iter().filter(|e| is_compose(e)) {
        if !was.contains_key(&e.id) {
            continue;
        }
        let now = units(new, e);
        if now.is_empty() || body_of(now).is_some_and(|b| writable(&b)) {
            continue;
        }
        plain.push(e.id);
        report.placed = report.placed.saturating_sub(1);
        report
            .replaced
            .push((e.id, "compose".into(), REPLACED.into()));
    }
    after.entries.retain(|e| !plain.contains(&e.id));
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<hp:compose circleType="CHAR" charSz="-3" composeType="OVERLAP" charPrCnt="10" composeText="&#xF02BA;&#xF02C3;"><hp:charPr prIDRef="37"/><hp:charPr prIDRef="4294967295"/></hp:compose>"#;

    #[test]
    fn the_characters_are_shown() {
        assert_eq!(shown(&fragment(XML)).as_deref(), Some("\u{F02BA}\u{F02C3}"));
    }

    #[test]
    fn empty_or_long_text_is_not_shown() {
        let empty = XML.replace("&#xF02BA;&#xF02C3;", "");
        assert!(shown(&fragment(&empty)).is_none());
        let long = XML.replace("&#xF02BA;&#xF02C3;", "0123456789");
        assert!(shown(&fragment(&long)).is_none());
    }

    #[test]
    fn unchanged_characters_keep_the_xml() {
        assert_eq!(with_text(XML, "\u{F02BA}\u{F02C3}").as_deref(), Some(XML));
    }

    #[test]
    fn new_characters_set_compose_text_only() {
        let out = with_text(XML, "10").expect("writable");
        let e = fragment(&out);
        assert_eq!(e.get("composeText").as_deref(), Some("10"));
        assert_eq!(e.get("charPrCnt").as_deref(), Some("10"));
        assert_eq!(
            fingerprint(&e).to_xml(),
            fingerprint(&fragment(XML)).to_xml()
        );
    }

    #[test]
    fn text_that_cannot_overlay_is_refused() {
        assert!(with_text(XML, "").is_none());
        assert!(with_text(XML, "0123456789").is_none());
        assert!(with_text(XML, "a\tb").is_none());
    }
}
