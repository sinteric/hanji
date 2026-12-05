//! DOCX drawings whose inner text the model can edit: a text box
//! (`w:txbxContent` / VML `v:textbox`) whose content is ordinary text in
//! one paragraph is that text, and so is a VML WordArt's one-line
//! `v:textpath string`; a box of several such paragraphs is
//! `<textbox>…</textbox>`. The box may be the one text-bearing member of a
//! group or canvas. Geometry, anchoring, styling and the original XML stay
//! as a `Wrap`. Pictures, charts, OLE previews, empty shapes, multi-line
//! WordArt, boxes that hold a table or nested objects, and groups with
//! more than one text or a picture stay `<keep kind="drawing"/>`.

use hanji_core::{Block, Entry, Kind, Remainder};
use hanji_format::{Atom, Cell, Inline, Unit};
use hanji_package::xml::{self, is_blank, Element, Node};

/// Locals a shown text-box paragraph may hold. Nested drawings, tables,
/// fields, notes, content controls and breaks stay placeholders.
const SHOWN: &[&str] = &[
    "p",
    "pPr",
    "r",
    "rPr",
    "t",
    "pStyle",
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
    "keepNext",
    "keepLines",
    "widowControl",
    "autoSpaceDE",
    "autoSpaceDN",
    "adjustRightInd",
    "contextualSpacing",
    "overflowPunct",
    "bidi",
    "textAlignment",
    "outlineLvl",
    "framePr",
    "tabs",
    "wordWrap",
    "kinsoku",
    "topLinePunct",
    "fitText",
];

pub(crate) const NO_NEW_TEXTBOX: &str = "a <textbox> that was not in the file cannot be created: hanji cannot add a text box. Edit the text of a box the file has, or write the text as ordinary paragraphs";

/// Compound drawings the text cannot show as one span of characters.
const COMPOUND: &[&str] = &["grpSp", "wgp", "group", "wpc", "lockedCanvas"];

/// A wrap whose XML is a drawing, a VML picture or an AlternateContent
/// that holds a text box.
pub(crate) fn is_drawing(e: &Entry) -> bool {
    e.kind == Kind::Wrap
        && matches!(
            e.meta.tag.as_str(),
            "w:drawing" | "w:pict" | "mc:AlternateContent"
        )
}

/// The body a drawing's text box or VML WordArt can show, when that is
/// ordinary one-line text in a single paragraph or `v:textpath string`.
pub fn shown(el: &Element) -> Option<String> {
    if !matches!(el.local(), "drawing" | "pict" | "AlternateContent") {
        return None;
    }
    let primary = primary(el);
    if let Some(txbx) = lone_box(primary) {
        return para_text(one_para(txbx)?);
    }
    if compound(primary) || txbx_content(primary).is_some() {
        return None;
    }
    wordart_text(primary)
}

/// The paragraphs a drawing's text box shows as `<textbox>…</textbox>`:
/// two or more, each ordinary one-line text or empty, not all empty.
pub fn shown_paras(el: &Element) -> Option<Vec<String>> {
    if !matches!(el.local(), "drawing" | "pict" | "AlternateContent") {
        return None;
    }
    let ps = box_paras(lone_box(primary(el))?)?;
    if ps.len() < 2 {
        return None;
    }
    let texts = ps
        .into_iter()
        .map(plain_text)
        .collect::<Option<Vec<String>>>()?;
    if texts.iter().all(String::is_empty) {
        return None;
    }
    Some(texts)
}

/// `xml` of a stored drawing, its text boxes holding `paras`: paragraph i
/// keeps its own properties and its first run's, a new one takes the last
/// paragraph's, and one past the end is dropped. Unchanged paragraphs keep
/// their XML, and unchanged text the original fragment.
pub fn with_paras(xml: &str, paras: &[String]) -> String {
    let mut e = xml::fragment(xml);
    if shown_paras(&e).as_deref() == Some(paras) {
        return xml.to_string();
    }
    set_all_paras(&mut e, paras);
    e.to_xml()
}

/// `xml` of a stored drawing, with every text box's `w:t` and every
/// `v:textpath string` set to `body`. Unchanged text keeps the original
/// fragment (Choice and Fallback stay as stored).
pub fn with_body(xml: &str, body: &str) -> String {
    let mut e = xml::fragment(xml);
    if shown(&e).as_deref() == Some(body) {
        return xml.to_string();
    }
    if shown_paras(&e).is_some() {
        return with_paras(xml, &[body.to_string()]);
    }
    set_all_txbx(&mut e, body);
    set_all_textpaths(&mut e, body);
    e.to_xml()
}

/// A copy whose text boxes keep only their first paragraph, and whose
/// text-box runs and `v:textpath string` are empty, so the wrap's
/// fingerprint is the object, not the words.
pub fn fingerprint_el(el: &Element) -> Element {
    let mut x = el.clone();
    x.walk_mut(&mut |e| {
        if e.local() == "txbxContent" {
            let mut first = true;
            e.children.retain(|n| match n {
                Node::El(p) if p.is("w:p") => std::mem::take(&mut first),
                n => !is_blank(n),
            });
        }
        if e.local() == "t" {
            e.children.clear();
        }
        if e.is("v:textpath") && e.attr("string").is_some() {
            e.set("string", "");
        }
    });
    x
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ShapeIds {
    vml: u64,
    doc_pr: u64,
}

const PER_ELEMENT_IDS: &[&str] = &["anchorId", "editId", "paraId", "textId"];

impl ShapeIds {
    pub(crate) fn scan(&mut self, s: &str) {
        let mut rest = s;
        while let Some(k) = rest.find("_x0000_") {
            rest = &rest[k + 7..];
            let mut cs = rest.chars();
            if cs.next().is_some_and(|c| c.is_ascii_alphabetic()) {
                let n: String = cs.take_while(char::is_ascii_digit).collect();
                self.vml = self.vml.max(n.parse().unwrap_or(0));
            }
        }
        let mut rest = s;
        while let Some(k) = rest.find("docPr ") {
            rest = &rest[k + 6..];
            let tag = &rest[..rest.find('>').unwrap_or(rest.len())];
            let Some(a) = tag
                .find(" id=\"")
                .or_else(|| tag.starts_with("id=\"").then_some(0))
            else {
                continue;
            };
            let v = tag[a..].trim_start().trim_start_matches("id=\"");
            let n: String = v.chars().take_while(char::is_ascii_digit).collect();
            self.doc_pr = self.doc_pr.max(n.parse().unwrap_or(0));
        }
    }

    pub(crate) fn fresh(&mut self, xml: &str) -> String {
        let mut e = xml::fragment(xml);
        e.walk_mut(&mut |x| {
            x.attrs
                .retain(|(k, _)| !PER_ELEMENT_IDS.contains(&xml::local_name(k)));
            if x.local() == "docPr" && x.attr("id").is_some() {
                self.doc_pr += 1;
                x.set("id", &self.doc_pr.to_string());
            }
            if x.name.starts_with("v:") && x.name != "v:shapetype" {
                for k in ["id", "o:spid"] {
                    let Some(letter) = x.attr(k).and_then(vml_letter) else {
                        continue;
                    };
                    self.vml += 1;
                    x.set(k, &format!("_x0000_{letter}{}", self.vml));
                }
            }
        });
        e.to_xml()
    }
}

fn vml_letter(id: &str) -> Option<char> {
    let rest = id.strip_prefix("_x0000_")?;
    let mut cs = rest.chars();
    let letter = cs.next().filter(char::is_ascii_alphabetic)?;
    let digits = cs.as_str();
    (!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())).then_some(letter)
}

pub(crate) fn canonicalize(blocks: &mut [Block], rem: &mut Remainder) {
    for (bi, b) in blocks.iter_mut().enumerate() {
        match b {
            Block::Para(p) => one_para_boxes(&mut p.content, &[bi], rem),
            Block::Table(t) => {
                for (ri, row) in t.rows.iter_mut().enumerate() {
                    for (ci, c) in row.iter_mut().enumerate() {
                        if let Cell::Text(ps) = c {
                            for (k, p) in ps.iter_mut().enumerate() {
                                one_para_boxes(&mut p.content, &[bi, ri, ci, k], rem);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn one_para_boxes(inl: &mut Inline, path: &[usize], rem: &mut Remainder) {
    let mut at = 0;
    while at < inl.units.len() {
        let body = match &inl.units[at].atom {
            Atom::TextBox(ps) if ps.len() == 1 => ps[0].clone(),
            _ => {
                at += 1;
                continue;
            }
        };
        let u = inl.units[at].clone();
        let chars: Vec<Unit> = body
            .chars()
            .map(|c| Unit {
                atom: Atom::Char(c),
                ..u.clone()
            })
            .collect();
        let n = chars.len();
        inl.units.splice(at..at + 1, chars);
        let grow = |x: usize| if x > at { x + n - 1 } else { x };
        for sp in &mut inl.spans {
            (sp.start, sp.end) = (grow(sp.start), grow(sp.end));
        }
        for e in &mut rem.entries {
            if e.path == path {
                e.start = e.start.map(grow);
                if e.meta.end_path.is_none() {
                    e.end = e.end.map(grow);
                }
            }
            if e.meta.end_path.as_deref() == Some(path) {
                e.end = e.end.map(grow);
            }
        }
        at += n;
    }
}

/// Whether a run's drawing is a single straight line with no text and no
/// picture, outside any group or canvas: a VML `w:pict` holding one
/// `v:line`, or a DrawingML `wps:wsp` / `wps:cxnSp` whose preset is `line`
/// or `straightConnector1` (in an `mc:AlternateContent`, its Choice). It is
/// shown as `<line/>`; all of its XML stays in the remainder.
pub fn is_line(el: &Element) -> bool {
    if !matches!(el.local(), "drawing" | "pict" | "AlternateContent") {
        return false;
    }
    let primary = primary(el);
    if compound(primary) {
        return false;
    }
    if primary.is("w:pict") {
        return vml_line(primary);
    }
    primary.is("w:drawing") && dml_line(primary)
}

fn vml_line(pict: &Element) -> bool {
    let mut line = None;
    for n in &pict.children {
        match n {
            Node::El(e) if e.is("v:line") && line.is_none() => line = Some(e),
            n if is_blank(n) => {}
            _ => return false,
        }
    }
    line.is_some_and(|l| !holds_content(l))
}

fn dml_line(drawing: &Element) -> bool {
    let mut data = None;
    drawing.walk(&mut |e| {
        if data.is_none() && e.local() == "graphicData" {
            data = Some(e);
        }
    });
    let Some(data) = data else {
        return false;
    };
    let mut shapes = data.elements();
    let (Some(shape), None) = (shapes.next(), shapes.next()) else {
        return false;
    };
    if !(shape.is("wps:wsp") || shape.is("wps:cxnSp")) || holds_content(shape) {
        return false;
    }
    let mut presets = vec![];
    shape.walk(&mut |e| {
        if e.local() == "prstGeom" {
            presets.push(e.get("prst").unwrap_or_default());
        }
    });
    matches!(&presets[..], [p] if p == "line" || p == "straightConnector1")
}

fn holds_content(shape: &Element) -> bool {
    let mut found = false;
    let mut outer = true;
    shape.walk(&mut |e| {
        if outer {
            outer = false;
            return;
        }
        if matches!(
            e.local(),
            "textbox"
                | "textpath"
                | "imagedata"
                | "txbx"
                | "linkedTxbx"
                | "txbxContent"
                | "blipFill"
                | "blip"
                | "OLEObject"
                | "shape"
                | "line"
        ) {
            found = true;
        }
        if e.local() == "fill"
            && ["r:id", "o:relid", "src"]
                .iter()
                .any(|k| e.attr(k).is_some())
        {
            found = true;
        }
    });
    found
}

fn wordart_text(pict: &Element) -> Option<String> {
    if !pict.is("w:pict") {
        return None;
    }
    let mut shape = None;
    for n in &pict.children {
        match n {
            Node::El(e) if e.is("v:shapetype") => {}
            Node::El(e) if e.is("v:shape") && shape.is_none() => shape = Some(e),
            n if is_blank(n) => {}
            _ => return None,
        }
    }
    let shape = shape?;
    let mut plain = true;
    let mut outer = true;
    shape.walk(&mut |e| {
        if outer {
            outer = false;
            return;
        }
        if matches!(
            e.local(),
            "imagedata" | "textbox" | "txbxContent" | "shape" | "OLEObject"
        ) {
            plain = false;
        }
        if e.local() == "fill"
            && ["r:id", "o:relid", "src"]
                .iter()
                .any(|k| e.attr(k).is_some())
        {
            plain = false;
        }
    });
    if !plain {
        return None;
    }
    let mut paths = shape.elements().filter(|e| e.is("v:textpath"));
    let path = paths.next()?;
    if paths.next().is_some() {
        return None;
    }
    let body = path.get("string")?;
    if body.is_empty() || body.contains('\n') || body.contains('\r') {
        return None;
    }
    Some(body)
}

fn set_all_textpaths(e: &mut Element, body: &str) {
    if e.is("v:textpath") && e.attr("string").is_some() {
        e.set("string", body);
        return;
    }
    for c in e.elements_mut() {
        set_all_textpaths(c, body);
    }
}

fn primary(el: &Element) -> &Element {
    if el.local() != "AlternateContent" {
        return el;
    }
    el.elements()
        .find(|e| e.local() == "Choice")
        .and_then(|c| c.elements().next())
        .unwrap_or(el)
}

fn lone_box(primary: &Element) -> Option<&Element> {
    let mut boxes = vec![];
    primary.walk(&mut |e| {
        if e.local() == "txbxContent" {
            boxes.push(e);
        }
    });
    let [txbx] = boxes[..] else {
        return None;
    };
    if !compound(primary) {
        return Some(txbx);
    }
    let mut groups = 0;
    let mut plain = true;
    primary.walk(&mut |e| {
        let local = e.local();
        if COMPOUND.contains(&local) {
            groups += 1;
        }
        if matches!(
            local,
            "imagedata" | "blip" | "pic" | "OLEObject" | "chart" | "txBody" | "txSp"
        ) || (local == "textpath" && e.attr("string").is_some())
            || (local == "fill"
                && ["r:id", "o:relid", "src"]
                    .iter()
                    .any(|k| e.attr(k).is_some()))
        {
            plain = false;
        }
    });
    (groups == 1 && plain).then_some(txbx)
}

fn box_paras(txbx: &Element) -> Option<Vec<&Element>> {
    let mut out = vec![];
    for n in &txbx.children {
        match n {
            Node::El(e) if e.is("w:p") => out.push(e),
            n if is_blank(n) => {}
            _ => return None,
        }
    }
    Some(out)
}

fn compound(el: &Element) -> bool {
    let mut found = false;
    el.walk(&mut |e| {
        if COMPOUND.contains(&e.local()) {
            found = true;
        }
    });
    found
}

fn txbx_content(el: &Element) -> Option<&Element> {
    let mut found = None;
    el.walk(&mut |e| {
        if found.is_none() && e.local() == "txbxContent" {
            found = Some(e);
        }
    });
    found
}

fn one_para(txbx: &Element) -> Option<&Element> {
    let mut para = None;
    for n in &txbx.children {
        match n {
            Node::El(e) if e.is("w:p") => {
                if para.is_some() {
                    return None;
                }
                para = Some(e);
            }
            n if is_blank(n) => {}
            _ => return None,
        }
    }
    para
}

fn para_text(p: &Element) -> Option<String> {
    plain_text(p).filter(|body| !body.is_empty())
}

fn plain_text(p: &Element) -> Option<String> {
    let mut outer = true;
    let mut ok = true;
    p.walk(&mut |e| {
        if outer {
            outer = false;
            return;
        }
        if !SHOWN.contains(&e.local()) {
            ok = false;
        }
    });
    if !ok {
        return None;
    }
    let body = p.text_of(&["w:t"]);
    if body.contains('\n') || body.contains('\r') {
        return None;
    }
    Some(body)
}

fn set_all_paras(e: &mut Element, paras: &[String]) {
    if e.local() == "txbxContent" {
        set_paras(e, paras);
        return;
    }
    for c in e.elements_mut() {
        set_all_paras(c, paras);
    }
}

fn set_paras(txbx: &mut Element, paras: &[String]) {
    let old: Vec<Element> = txbx.elements().filter(|e| e.is("w:p")).cloned().collect();
    let mut new = vec![];
    for (i, text) in paras.iter().enumerate() {
        let p = match old.get(i) {
            Some(p) if plain_text(p).as_deref() == Some(text.as_str()) => p.clone(),
            Some(p) => {
                let mut p = p.clone();
                set_para_text(&mut p, text);
                p
            }
            None => {
                let mut p = fresh_para(old.last());
                set_para_text(&mut p, text);
                p
            }
        };
        new.push(Node::El(p));
    }
    let mut out = vec![];
    for n in std::mem::take(&mut txbx.children) {
        match n {
            Node::El(e) if e.is("w:p") => out.append(&mut new),
            n => out.push(n),
        }
    }
    out.append(&mut new);
    txbx.children = out;
}

fn fresh_para(like: Option<&Element>) -> Element {
    let mut p = Element::new("w:p");
    let Some(like) = like else {
        return p;
    };
    if let Some(ppr) = like.child("w:pPr") {
        p.children.push(Node::El(ppr.clone()));
    }
    let rpr = like
        .elements()
        .find(|e| e.is("w:r"))
        .and_then(|r| r.child("w:rPr"));
    let mut r = Element::new("w:r");
    if let Some(rpr) = rpr {
        r.children.push(Node::El(rpr.clone()));
    }
    p.children.push(Node::El(r));
    p
}

fn set_para_text(p: &mut Element, text: &str) {
    let mut used = false;
    set_t(p, text, &mut used);
    if used || text.is_empty() {
        return;
    }
    let mut t = Element::new("w:t");
    if needs_preserve(text) {
        t.set("xml:space", "preserve");
    }
    t.children.push(Node::Text(xml::escape_text(text)));
    if !p.elements().any(|e| e.is("w:r")) {
        p.children.push(Node::El(Element::new("w:r")));
    }
    if let Some(r) = p.elements_mut().find(|e| e.is("w:r")) {
        r.children.push(Node::El(t));
    }
}

fn set_all_txbx(e: &mut Element, body: &str) {
    if e.local() == "txbxContent" {
        set_txbx_text(e, body);
        return;
    }
    for c in e.elements_mut() {
        set_all_txbx(c, body);
    }
}

fn set_txbx_text(txbx: &mut Element, body: &str) {
    let mut used = false;
    set_t(txbx, body, &mut used);
    if used {
        return;
    }
    let mut t = Element::new("w:t");
    if needs_preserve(body) {
        t.set("xml:space", "preserve");
    }
    t.children.push(Node::Text(xml::escape_text(body)));
    let mut r = Element::new("w:r");
    r.children.push(Node::El(t));
    let mut p = Element::new("w:p");
    p.children.push(Node::El(r));
    txbx.children.push(Node::El(p));
}

fn set_t(e: &mut Element, body: &str, used: &mut bool) {
    if e.local() == "t" {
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

#[cfg(test)]
mod tests {
    use super::*;
    use hanji_package::xml::fragment;

    fn box_xml(inner: &str) -> String {
        format!(
            r#"<mc:AlternateContent><mc:Choice Requires="wps"><w:drawing><wp:inline><wp:docPr id="1" name="Text Box 1"/><a:graphic><a:graphicData><wps:wsp><wps:txbx><w:txbxContent>{inner}</w:txbxContent></wps:txbx></wps:wsp></a:graphicData></a:graphic></wp:inline></w:drawing></mc:Choice><mc:Fallback><w:pict><v:shape><v:textbox><w:txbxContent>{inner}</w:txbxContent></v:textbox></v:shape></w:pict></mc:Fallback></mc:AlternateContent>"#
        )
    }

    fn p(text: &str) -> String {
        format!("<w:p><w:r><w:t>{text}</w:t></w:r></w:p>")
    }

    #[test]
    fn a_one_paragraph_text_box_is_shown() {
        let e = fragment(&box_xml(&p("Hello world")));
        assert_eq!(shown(&e).as_deref(), Some("Hello world"));
    }

    #[test]
    fn two_paragraphs_stay_unshown() {
        let e = fragment(&box_xml(&format!("{}{}", p("a"), p("b"))));
        assert!(shown(&e).is_none());
    }

    #[test]
    fn an_empty_box_stays_unshown() {
        let e = fragment(&box_xml("<w:p/>"));
        assert!(shown(&e).is_none());
    }

    #[test]
    fn a_table_inside_stays_unshown() {
        let e = fragment(&box_xml(
            "<w:tbl><w:tr><w:tc><w:p><w:r><w:t>x</w:t></w:r></w:p></w:tc></w:tr></w:tbl>",
        ));
        assert!(shown(&e).is_none());
    }

    #[test]
    fn a_picture_drawing_stays_unshown() {
        let e = fragment(
            r#"<w:drawing><wp:inline><wp:docPr id="1" name="Picture 1"/><a:graphic><a:graphicData><pic:pic><pic:blipFill><a:blip r:embed="rId1"/></pic:blipFill></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing>"#,
        );
        assert!(shown(&e).is_none());
    }

    #[test]
    fn with_body_keeps_the_fragment_when_the_text_is_unchanged() {
        let xml = box_xml(&p("Hello world"));
        assert_eq!(with_body(&xml, "Hello world"), xml);
    }

    #[test]
    fn with_body_rewrites_choice_and_fallback() {
        let xml = box_xml(&p("Hello world"));
        let out = with_body(&xml, "Hi");
        let e = fragment(&out);
        assert_eq!(shown(&e).as_deref(), Some("Hi"));
        assert_eq!(e.text_of(&["w:t"]).matches("Hi").count(), 2, "{out}");
        assert!(!out.contains("Hello world"), "{out}");
    }

    #[test]
    fn a_vml_textbox_is_shown() {
        let e = fragment(
            r#"<w:pict><v:shape><v:textbox><w:txbxContent><w:p><w:r><w:t>VML</w:t></w:r></w:p></w:txbxContent></v:textbox></v:shape></w:pict>"#,
        );
        assert_eq!(shown(&e).as_deref(), Some("VML"));
    }

    #[test]
    fn a_paragraph_with_ppr_is_shown() {
        let inner = concat!(
            "<w:p><w:pPr><w:pStyle w:val=\"Normal\"/><w:spacing w:before=\"0\"/></w:pPr>",
            "<w:r><w:rPr><w:sz w:val=\"24\"/></w:rPr><w:t>Here is a text box</w:t></w:r></w:p>",
        );
        let e = fragment(&box_xml(inner));
        assert_eq!(shown(&e).as_deref(), Some("Here is a text box"));
    }

    #[test]
    fn a_content_control_inside_stays_unshown() {
        let inner = concat!(
            "<w:p><w:sdt><w:sdtPr/><w:sdtContent>",
            "<w:r><w:t>x</w:t></w:r></w:sdtContent></w:sdt></w:p>",
        );
        assert!(shown(&fragment(&box_xml(inner))).is_none());
    }

    const SHAPETYPE: &str = r#"<v:shapetype id="_x0000_t136" coordsize="21600,21600" o:spt="136"><v:path textpathok="t" o:connecttype="custom"/><v:textpath on="t" fitshape="t"/><o:lock v:ext="edit" text="t" shapetype="t"/></v:shapetype>"#;

    fn wordart(string: &str) -> String {
        format!(
            r##"<w:pict>{SHAPETYPE}<v:shape id="_x0000_i1027" type="#_x0000_t136" style="width:154.5pt;height:28.5pt"><v:fill color2="#aaa" type="gradient"/><v:shadow on="t" color="#4d4d4d"/><v:textpath style="font-family:&quot;Arial Black&quot;;font-size:20pt;v-text-kern:t" trim="t" fitpath="t" string="{string}"/></v:shape></w:pict>"##
        )
    }

    #[test]
    fn a_vml_wordart_is_shown() {
        assert_eq!(
            shown(&fragment(&wordart("My Text Here"))).as_deref(),
            Some("My Text Here")
        );
        assert_eq!(
            shown(&fragment(&wordart(" шу ерўда"))).as_deref(),
            Some(" шу ерўда")
        );
        assert_eq!(
            shown(&fragment(&wordart("a &amp; &lt;b&gt; &quot;c&quot;"))).as_deref(),
            Some("a & <b> \"c\"")
        );
    }

    #[test]
    fn a_wordart_without_its_shapetype_is_shown() {
        let xml = wordart("x").replace(SHAPETYPE, "");
        assert_eq!(shown(&fragment(&xml)).as_deref(), Some("x"));
    }

    #[test]
    fn an_empty_or_multi_line_wordart_stays_unshown() {
        for s in ["", "a&#10;b", "a&#xA;b", "a&#13;b", "a&#xd;b", "a\nb"] {
            assert!(shown(&fragment(&wordart(s))).is_none(), "{s:?}");
        }
    }

    #[test]
    fn a_textpath_without_a_string_stays_unshown() {
        let xml = wordart("x").replace(r#" string="x""#, "");
        assert!(shown(&fragment(&xml)).is_none());
    }

    #[test]
    fn a_wordart_with_a_picture_or_a_text_box_stays_unshown() {
        let fill = r##"<v:fill color2="#aaa" type="gradient"/>"##;
        let pic = wordart("x").replace(fill, r#"<v:imagedata r:id="rId5" o:title=""/>"#);
        assert!(shown(&fragment(&pic)).is_none());
        let filled = wordart("x").replace(fill, r#"<v:fill r:id="rId5" o:title="" type="frame"/>"#);
        assert!(shown(&fragment(&filled)).is_none());
        let boxed = wordart("x").replace(
            fill,
            "<v:textbox><w:txbxContent><w:p/><w:p/></w:txbxContent></v:textbox>",
        );
        assert!(shown(&fragment(&boxed)).is_none());
    }

    #[test]
    fn a_wordart_inside_a_group_stays_unshown() {
        let inner = wordart("x")
            .replace("<w:pict>", "<w:pict><v:group id=\"g\">")
            .replace("</w:pict>", "</v:group></w:pict>");
        assert!(shown(&fragment(&inner)).is_none());
        let two = wordart("x").replace("</w:pict>", r#"<v:shape id="s2"/></w:pict>"#);
        assert!(shown(&fragment(&two)).is_none());
    }

    #[test]
    fn with_body_keeps_a_wordart_fragment_when_the_text_is_unchanged() {
        let xml = wordart(" a &amp; b");
        assert_eq!(with_body(&xml, " a & b"), xml);
    }

    #[test]
    fn with_body_rewrites_only_the_wordart_string_escaped() {
        let xml = wordart("My Text Here");
        let out = with_body(&xml, "새 \"문구\" & <test>");
        assert_eq!(
            out,
            xml.replace(
                "string=\"My Text Here\"",
                "string=\"새 &quot;문구&quot; &amp; &lt;test>\""
            )
        );
        assert_eq!(
            shown(&fragment(&out)).as_deref(),
            Some("새 \"문구\" & <test>")
        );
    }

    #[test]
    fn with_body_rewrites_a_text_box_choice_and_its_wordart_fallback() {
        let inner = p("Hello world");
        let xml = format!(
            r#"<mc:AlternateContent><mc:Choice Requires="wps"><w:drawing><wp:inline><wp:docPr id="1" name="WordArt 1"/><a:graphic><a:graphicData><wps:wsp><wps:txbx><w:txbxContent>{inner}</w:txbxContent></wps:txbx></wps:wsp></a:graphicData></a:graphic></wp:inline></w:drawing></mc:Choice><mc:Fallback>{}</mc:Fallback></mc:AlternateContent>"#,
            wordart("Hello world")
        );
        assert_eq!(shown(&fragment(&xml)).as_deref(), Some("Hello world"));
        let out = with_body(&xml, "Hi");
        assert!(out.contains(">Hi</w:t>"), "{out}");
        assert!(out.contains("string=\"Hi\""), "{out}");
        assert!(!out.contains("Hello world"), "{out}");
    }

    #[test]
    fn a_vml_wordart_in_a_vml_choice_is_shown() {
        let xml = format!(
            r#"<mc:AlternateContent><mc:Choice Requires="v">{}</mc:Choice><mc:Fallback/></mc:AlternateContent>"#,
            wordart("x")
        );
        assert_eq!(shown(&fragment(&xml)).as_deref(), Some("x"));
    }

    #[test]
    fn the_fingerprint_leaves_the_wordart_string_out() {
        let a = fingerprint_el(&fragment(&wordart("My Text Here")));
        let b = fingerprint_el(&fragment(&wordart("Other")));
        assert_eq!(a, b);
        let c = fingerprint_el(&fragment(&wordart("x").replace("154.5pt", "99pt")));
        assert_ne!(a, c);
    }

    fn ps(xs: &[&str]) -> Option<Vec<String>> {
        Some(xs.iter().map(|x| x.to_string()).collect())
    }

    const CANVAS: &str = r##"<w:pict><v:group id="g" editas="canvas" style="width:126pt;height:99pt"><o:lock v:ext="edit" aspectratio="t"/><v:shape id="bg" type="#_x0000_t75" style="position:absolute"><v:fill o:detectmouseclick="t"/><v:path o:extrusionok="t" o:connecttype="none"/><o:lock v:ext="edit" text="t"/></v:shape><v:shapetype id="_x0000_t202" o:spt="202"><v:stroke joinstyle="miter"/></v:shapetype><v:shape id="tb" type="#_x0000_t202" style="position:absolute"><v:textbox><w:txbxContent>INNER</w:txbxContent></v:textbox></v:shape><w10:wrap type="none"/><w10:anchorlock/></v:group></w:pict>"##;

    fn canvas(inner: &str) -> String {
        CANVAS.replace("INNER", inner)
    }

    #[test]
    fn several_paragraphs_are_shown_as_paragraphs() {
        let inner = format!("{}{}<w:p/>", p("a"), p("b"));
        let e = fragment(&box_xml(&inner));
        assert_eq!(shown_paras(&e), ps(&["a", "b", ""]));
        assert!(shown(&e).is_none());
        let e = fragment(&box_xml(&format!("<w:p/>{}", p("x"))));
        assert_eq!(shown_paras(&e), ps(&["", "x"]));
    }

    #[test]
    fn a_one_paragraph_or_all_empty_box_has_no_paragraphs() {
        assert!(shown_paras(&fragment(&box_xml(&p("a")))).is_none());
        assert!(shown_paras(&fragment(&box_xml("<w:p/><w:p/>"))).is_none());
    }

    #[test]
    fn a_paragraph_that_is_not_ordinary_text_keeps_the_box_unshown() {
        let tab = "<w:p><w:r><w:t>a</w:t><w:tab/><w:t>b</w:t></w:r></w:p>";
        let e = fragment(&box_xml(&format!("{}{tab}", p("x"))));
        assert!(shown_paras(&e).is_none());
        let table = "<w:tbl><w:tr><w:tc><w:p/></w:tc></w:tr></w:tbl>";
        let e = fragment(&box_xml(&format!("{}{}{table}", p("x"), p("y"))));
        assert!(shown_paras(&e).is_none());
    }

    #[test]
    fn the_one_box_of_a_canvas_is_shown() {
        let e = fragment(&canvas(&format!("{}{}", p("a"), p("b"))));
        assert_eq!(shown_paras(&e), ps(&["a", "b"]));
        let e = fragment(&canvas(&p("one")));
        assert_eq!(shown(&e).as_deref(), Some("one"));
        assert!(shown_paras(&e).is_none());
    }

    #[test]
    fn a_canvas_with_a_picture_a_second_text_or_a_nested_group_stays_unshown() {
        let inner = format!("{}{}", p("a"), p("b"));
        let fill = r#"<v:fill o:detectmouseclick="t"/>"#;
        for other in [
            r#"<v:imagedata r:id="rId5" o:title=""/>"#,
            r#"<v:fill r:id="rId5" type="frame"/>"#,
            r#"<v:textpath on="t" string="Art"/>"#,
            r#"<v:textbox><w:txbxContent><w:p><w:r><w:t>c</w:t></w:r></w:p></w:txbxContent></v:textbox>"#,
            r#"<v:group id="inner"><v:shape id="s"/></v:group>"#,
            r#"<o:OLEObject Type="Embed" ProgID="Excel.Sheet.8"/>"#,
        ] {
            let xml = canvas(&inner).replace(fill, other);
            assert!(shown_paras(&fragment(&xml)).is_none(), "{other}");
            let xml = canvas(&p("one")).replace(fill, other);
            assert!(shown(&fragment(&xml)).is_none(), "{other}");
        }
    }

    #[test]
    fn with_paras_keeps_the_fragment_when_unchanged() {
        let xml = canvas(&format!("{}{}<w:p/>", p("a &amp; b"), p("c")));
        assert_eq!(with_paras(&xml, &ps(&["a & b", "c", ""]).unwrap()), xml);
    }

    #[test]
    fn with_paras_rewrites_changed_paragraphs_in_choice_and_fallback() {
        let first = "<w:p w14:paraId=\"1\"><w:pPr><w:jc w:val=\"center\"/></w:pPr><w:r><w:rPr><w:b/></w:rPr><w:t>one</w:t></w:r></w:p>";
        let xml = box_xml(&format!("{first}{}", p("two")));
        let out = with_paras(&xml, &ps(&["one", "2 & <3>", " four", ""]).unwrap());
        let e = fragment(&out);
        assert_eq!(shown_paras(&e), ps(&["one", "2 & <3>", " four", ""]));
        let want = format!(
            "<w:txbxContent>{first}{}{}{}</w:txbxContent>",
            p("2 &amp; &lt;3&gt;"),
            "<w:p><w:r><w:t xml:space=\"preserve\"> four</w:t></w:r></w:p>",
            "<w:p><w:r/></w:p>",
        );
        assert_eq!(out.matches(&want).count(), 2, "{out}");
    }

    #[test]
    fn a_new_paragraph_copies_the_last_paragraphs_properties() {
        let last = "<w:p w:rsidR=\"00A1\"><w:pPr><w:jc w:val=\"right\"/></w:pPr><w:r w:rsidRPr=\"00B2\"><w:rPr><w:i/></w:rPr><w:t>b</w:t></w:r></w:p>";
        let xml = canvas(&format!("{}{last}", p("a")));
        let out = with_paras(&xml, &ps(&["a", "b", "c"]).unwrap());
        assert!(
            out.contains(&format!(
                "{last}<w:p><w:pPr><w:jc w:val=\"right\"/></w:pPr><w:r><w:rPr><w:i/></w:rPr><w:t>c</w:t></w:r></w:p></w:txbxContent>"
            )),
            "{out}"
        );
    }

    #[test]
    fn with_paras_drops_paragraphs_past_the_end_and_with_body_writes_one() {
        let xml = canvas(&format!("{}{}<w:p/>", p("a"), p("b")));
        let out = with_paras(&xml, &ps(&["a", "b"]).unwrap());
        assert!(
            out.contains(&format!("{}{}</w:txbxContent>", p("a"), p("b"))),
            "{out}"
        );
        let out = with_body(&xml, "x");
        assert!(
            out.contains(&format!("<w:txbxContent>{}</w:txbxContent>", p("x"))),
            "{out}"
        );
        assert_eq!(shown(&fragment(&out)).as_deref(), Some("x"));
    }

    #[test]
    fn the_fingerprint_leaves_the_paragraphs_out() {
        let a = fingerprint_el(&fragment(&canvas(&format!("{}{}<w:p/>", p("a"), p("b")))));
        let b = fingerprint_el(&fragment(&canvas(&p("other"))));
        assert_eq!(a, b);
        let c = fingerprint_el(&fragment(&canvas(&p("x")).replace("126pt", "99pt")));
        assert_ne!(a, c);
    }

    const VML_LINE: &str = r#"<w:pict><v:line id="_x0000_s1037" style="position:absolute;z-index:251659264" from="252pt,146.8pt" to="525.6pt,146.8pt" o:allowincell="f"/></w:pict>"#;

    fn wps(shape: &str) -> String {
        format!(
            r#"<w:drawing><wp:anchor><wp:docPr id="3" name="Straight Connector 3"/><a:graphic><a:graphicData uri="http://schemas.microsoft.com/office/word/2010/wordprocessingShape">{shape}</a:graphicData></a:graphic></wp:anchor></w:drawing>"#
        )
    }

    fn wsp(prst: &str, extra: &str) -> String {
        wps(&format!(
            r#"<wps:wsp><wps:cNvCnPr/><wps:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="914400" cy="0"/></a:xfrm><a:prstGeom prst="{prst}"><a:avLst/></a:prstGeom><a:ln w="9525"/></wps:spPr>{extra}<wps:bodyPr/></wps:wsp>"#
        ))
    }

    #[test]
    fn a_vml_line_is_a_line() {
        assert!(is_line(&fragment(VML_LINE)));
        let styled = VML_LINE.replace(
            "o:allowincell=\"f\"/>",
            "o:allowincell=\"f\"><v:stroke dashstyle=\"dash\"/><o:lock v:ext=\"edit\"/><w10:wrap anchorx=\"page\"/></v:line>",
        );
        assert!(is_line(&fragment(&styled)));
        assert!(shown(&fragment(VML_LINE)).is_none());
    }

    #[test]
    fn a_vml_line_with_text_or_a_picture_or_beside_another_shape_is_not_a_line() {
        let close = "o:allowincell=\"f\"/>";
        for inner in [
            "<v:textbox><w:txbxContent><w:p/></w:txbxContent></v:textbox>",
            "<v:textpath string=\"x\"/>",
            "<v:imagedata r:id=\"rId5\"/>",
            "<v:fill r:id=\"rId5\" type=\"frame\"/>",
        ] {
            let xml = VML_LINE.replace(close, &format!("o:allowincell=\"f\">{inner}</v:line>"));
            assert!(!is_line(&fragment(&xml)), "{inner}");
        }
        let two = VML_LINE.replace("</w:pict>", "<v:rect id=\"r\"/></w:pict>");
        assert!(!is_line(&fragment(&two)));
        let grouped = VML_LINE
            .replace("<w:pict>", "<w:pict><v:group id=\"g\">")
            .replace("</w:pict>", "</v:group></w:pict>");
        assert!(!is_line(&fragment(&grouped)));
        let rect = "<w:pict><v:rect id=\"r\" style=\"width:10pt\"/></w:pict>";
        assert!(!is_line(&fragment(rect)));
    }

    #[test]
    fn a_line_in_a_canvas_stays_part_of_the_canvas() {
        let line = r#"<v:line id="l" from="0,0" to="10pt,0"/><w10:wrap type="none"/>"#;
        let xml =
            canvas(&format!("{}{}", p("a"), p("b"))).replace(r#"<w10:wrap type="none"/>"#, line);
        let e = fragment(&xml);
        assert!(!is_line(&e));
        assert_eq!(shown_paras(&e), ps(&["a", "b"]));
        let e = fragment(&canvas(&p("one")).replace(r#"<w10:wrap type="none"/>"#, line));
        assert!(!is_line(&e));
        assert_eq!(shown(&e).as_deref(), Some("one"));
    }

    #[test]
    fn a_drawingml_line_or_straight_connector_is_a_line() {
        assert!(is_line(&fragment(&wsp("line", ""))));
        assert!(is_line(&fragment(&wsp("straightConnector1", ""))));
        let cxn = wps(
            r#"<wps:cxnSp><wps:spPr><a:prstGeom prst="straightConnector1"><a:avLst/></a:prstGeom></wps:spPr></wps:cxnSp>"#,
        );
        assert!(is_line(&fragment(&cxn)));
        let alt = format!(
            r#"<mc:AlternateContent><mc:Choice Requires="wps">{}</mc:Choice><mc:Fallback>{VML_LINE}</mc:Fallback></mc:AlternateContent>"#,
            wsp("line", "")
        );
        assert!(is_line(&fragment(&alt)));
    }

    #[test]
    fn other_drawingml_shapes_are_not_lines() {
        for prst in ["rect", "ellipse", "bentConnector3", "curvedConnector3"] {
            assert!(!is_line(&fragment(&wsp(prst, ""))), "{prst}");
        }
        let boxed = wsp(
            "line",
            "<wps:txbx><w:txbxContent><w:p/></w:txbxContent></wps:txbx>",
        );
        assert!(!is_line(&fragment(&boxed)));
        let linked = wsp("line", "<wps:linkedTxbx id=\"1\" seq=\"1\"/>");
        assert!(!is_line(&fragment(&linked)));
        let filled = wsp("line", "").replace(
            "<a:ln w=",
            "<a:blipFill><a:blip r:embed=\"rId4\"/></a:blipFill><a:ln w=",
        );
        assert!(!is_line(&fragment(&filled)));
        let group = wps(&format!(
            "<wpg:wgp><wpg:grpSpPr/>{}</wpg:wgp>",
            r#"<wps:wsp><wps:spPr><a:prstGeom prst="line"/></wps:spPr></wps:wsp>"#
        ));
        assert!(!is_line(&fragment(&group)));
        let pic = r#"<w:drawing><wp:inline><a:graphic><a:graphicData><pic:pic><pic:spPr><a:prstGeom prst="line"/></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing>"#;
        assert!(!is_line(&fragment(pic)));
    }
}
