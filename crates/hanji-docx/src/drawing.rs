//! DOCX drawings whose inner text the model can edit: a text box
//! (`w:txbxContent` / VML `v:textbox`) whose content is ordinary text in
//! one paragraph is that text, and so is a VML WordArt's one-line
//! `v:textpath string`; geometry, anchoring, styling and the original XML
//! stay as a `Wrap`. Pictures, charts, groups, OLE previews, empty shapes,
//! multi-line WordArt, and boxes that hold more than one paragraph, a table
//! or nested objects stay `<keep kind="drawing"/>`.

use hanji_core::{Entry, Kind};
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
    if compound(primary) {
        return None;
    }
    match txbx_content(primary) {
        Some(txbx) => para_text(one_para(txbx)?),
        None => wordart_text(primary),
    }
}

/// `xml` of a stored drawing, with every text box's `w:t` and every
/// `v:textpath string` set to `body`. Unchanged text keeps the original
/// fragment (Choice and Fallback stay as stored).
pub fn with_body(xml: &str, body: &str) -> String {
    let mut e = xml::fragment(xml);
    if shown(&e).as_deref() == Some(body) {
        return xml.to_string();
    }
    set_all_txbx(&mut e, body);
    set_all_textpaths(&mut e, body);
    e.to_xml()
}

/// A copy whose text-box runs and `v:textpath string` are empty, so the
/// wrap's fingerprint is the object, not the words.
pub fn fingerprint_el(el: &Element) -> Element {
    let mut x = el.clone();
    x.walk_mut(&mut |e| {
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
    if body.is_empty() || body.contains('\n') || body.contains('\r') {
        return None;
    }
    Some(body)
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
}
