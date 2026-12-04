//! A DrawingML picture's crop (`a:srcRect`) and the preset shape it is cut
//! to (`a:prstGeom`), shared by the slide and sheet engines. Elements are
//! found by local name; `a` is the prefix new DrawingML elements take
//! (`a:`).

use crate::xml::{fragment, insert_ordered, Element, Node};

const SP_PR_ORDER: &[&str] = &[
    "xfrm",
    "custGeom",
    "prstGeom",
    "noFill",
    "solidFill",
    "gradFill",
    "blipFill",
    "pattFill",
    "grpFill",
    "ln",
    "effectLst",
    "effectDag",
    "scene3d",
    "sp3d",
    "extLst",
];

/// The crop an `a:srcRect` stores: left, top, right and bottom, in
/// thousandths of a percent (0 where it names none).
#[must_use]
pub fn src_rect(r: &Element) -> [i64; 4] {
    let v = |k: &str| r.get(k).and_then(|x| x.trim().parse().ok()).unwrap_or(0);
    [v("l"), v("t"), v("r"), v("b")]
}

/// The `a:srcRect` child of a blip fill `bf`, when it has one.
#[must_use]
pub fn src_rect_of(bf: &Element) -> Option<&Element> {
    bf.elements().find(|e| e.local() == "srcRect")
}

/// Write crop `c` (left, top, right, bottom in thousandths of a percent)
/// into blip fill `bf`'s `a:srcRect`, after its `a:blip` as the schema
/// orders it. Only the values that differ are set; an empty crop leaves no
/// `a:srcRect` unless it holds something else.
pub fn set_src_rect(bf: &mut Element, c: [i64; 4], a: &str) {
    if src_rect_of(bf).is_none() {
        if c == [0; 4] {
            return;
        }
        let at = bf
            .children
            .iter()
            .position(|n| matches!(n, Node::El(e) if e.local() == "blip"))
            .map_or(0, |k| k + 1);
        bf.children
            .insert(at, Node::El(Element::new(&format!("{a}srcRect"))));
    }
    let Some(r) = bf.elements_mut().find(|e| e.local() == "srcRect") else {
        return;
    };
    for (k, v) in ["l", "t", "r", "b"].into_iter().zip(c) {
        let had = r
            .get(k)
            .and_then(|x| x.trim().parse::<i64>().ok())
            .unwrap_or(0);
        if had != v || (v == 0 && r.get(k).is_some()) {
            if v == 0 {
                r.remove_attr(k);
            } else {
                r.set(k, &v.to_string());
            }
        }
    }
    if r.attrs.is_empty() && r.children.is_empty() {
        bf.children
            .retain(|n| !matches!(n, Node::El(e) if e.local() == "srcRect"));
    }
}

/// Make `prst` the preset shape of shape properties `sp`: its `a:prstGeom`
/// with the preset's own adjustments (an old preset's do not fit a new one).
pub fn set_preset(sp: &mut Element, prst: &str, a: &str) {
    if let Some(g) = sp.elements_mut().find(|e| e.local() == "prstGeom") {
        g.set("prst", prst);
        if let Some(av) = g.elements_mut().find(|e| e.local() == "avLst") {
            av.children.clear();
        }
        return;
    }
    insert_ordered(
        sp,
        fragment(&format!(
            "<{a}prstGeom prst=\"{prst}\"><{a}avLst/></{a}prstGeom>"
        )),
        SP_PR_ORDER,
    );
}
