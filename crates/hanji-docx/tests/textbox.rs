use std::collections::BTreeMap;

use hanji_core::edit::{edit_in, rewrite_in, Reanchored};
use hanji_core::{Capabilities, DocumentModel, Engine, ImportOptions, Kind, Part, Remainder};
use hanji_docx::{DocxEngine, ExportOptions, History, Reviewer};
use hanji_package::package;

const CAPS: Capabilities = Capabilities::DOCUMENT;
const LINE: &str =
    "**<textbox>Словарь<p/>dictionary<p/>Луғат<p/></textbox>Hyperlink Ссылка юбоқриш** {size=20pt}";
const BODY: &str = "<textbox>Словарь<p/>dictionary<p/>Луғат<p/></textbox>";

fn corpus(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/../../prototype/remainder/corpus/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn open(pkg: &[u8]) -> (String, Remainder) {
    let i = DocxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"));
    (i.text, i.remainder)
}

struct Written {
    text: String,
    parts: Vec<Part>,
    removed: Vec<String>,
}

fn attempt(text: &str, rem: &Remainder, old: &str, new: &str) -> Result<Written, String> {
    let r = edit_in(&DocumentModel, rem, text, old, new, CAPS).map_err(|e| e.to_string())?;
    finish(r)
}

fn write(text: &str, rem: &Remainder, old: &str, new: &str) -> Written {
    attempt(text, rem, old, new).unwrap_or_else(|e| panic!("{e}"))
}

fn finish(mut r: Reanchored) -> Result<Written, String> {
    if !r.report.refused.is_empty() {
        return Err(format!("{:?}", r.report.refused));
    }
    let removed = r
        .report
        .removed
        .iter()
        .filter(|x| x.1 == Kind::Wrap)
        .map(|x| x.2.clone())
        .collect();
    DocxEngine::complete(&mut r.new, &mut r.remainder);
    let canon = DocxEngine::text_of(r.new.clone(), &r.remainder, None);
    let out = DocxEngine
        .export_with_files(&canon, &r.remainder, &BTreeMap::new())
        .map_err(|e| e.to_string())?;
    let (back, _) = open(&out);
    assert_eq!(back, canon, "PutGet");
    Ok(Written {
        text: canon,
        parts: package::read(&out).unwrap(),
        removed,
    })
}

fn document(parts: &[Part]) -> String {
    String::from_utf8(package::get(parts, "word/document.xml").unwrap().to_vec()).unwrap()
}

fn baseline(text: &str, rem: &Remainder) -> String {
    let w = finish(rewrite_in(&DocumentModel, rem, text, text, CAPS).unwrap()).unwrap();
    assert_eq!(w.text, text);
    document(&w.parts)
}

fn pict(doc: &str) -> &str {
    let at = doc.find("editas=\"canvas\"").unwrap();
    let a = doc[..at].rfind("<w:pict>").unwrap();
    &doc[a..a + doc[a..].find("</w:pict>").unwrap() + 9]
}

fn canvas(doc: &str) -> &str {
    let a = doc
        .find("<w:txbxContent>")
        .filter(|&a| doc[a..].contains("Луғат"))
        .unwrap_or_else(|| panic!("no canvas box in {doc}"));
    let a = a + doc[a..].find("Луғат").unwrap();
    let a = doc[..a].rfind("<w:txbxContent>").unwrap();
    let b = a + doc[a..].find("</w:txbxContent>").unwrap() + 16;
    &doc[a..b]
}

fn paras(txbx: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut rest = txbx;
    while let Some(a) = rest.find("<w:p ").or_else(|| rest.find("<w:p>")) {
        let tail = &rest[a..];
        let b = match (tail.find("/>"), tail.find('>')) {
            (Some(s), Some(g)) if s + 1 == g => s + 2,
            _ => tail.find("</w:p>").unwrap() + 6,
        };
        out.push(&tail[..b]);
        rest = &tail[b..];
    }
    out
}

#[test]
fn the_corpus_canvas_box_shows_its_paragraphs() {
    let (text, _) = open(&corpus("WordWithAttachments.docx"));
    assert!(text.lines().any(|l| l == LINE), "{text}");
    assert!(!text.contains("vml shape"), "{text}");
}

#[test]
fn an_unchanged_canvas_box_is_written_back_byte_for_byte() {
    let pkg = corpus("WordWithAttachments.docx");
    let source = document(&package::read(&pkg).unwrap());
    let (text, rem) = open(&pkg);
    let doc = baseline(&text, &rem);
    assert_eq!(pict(&doc), pict(&source));
    let w = finish(rewrite_in(&DocumentModel, &rem, &text, &text, CAPS).unwrap()).unwrap();
    assert_eq!(document(&w.parts), doc);
}

#[test]
fn editing_a_paragraph_rewrites_that_paragraph_only() {
    let pkg = corpus("WordWithAttachments.docx");
    let source = document(&package::read(&pkg).unwrap());
    let (text, rem) = open(&pkg);
    let w = write(&text, &rem, "<p/>dictionary<p/>", "<p/>사전 & \\<dict><p/>");
    assert!(
        w.text
            .contains("**<textbox>Словарь<p/>사전 & \\<dict><p/>Луғат<p/></textbox>Hyperlink"),
        "{}",
        w.text
    );
    assert!(w.removed.is_empty(), "{:?}", w.removed);
    let doc = document(&w.parts);
    let (before, after) = (paras(canvas(&source)), paras(canvas(&doc)));
    assert_eq!(after.len(), 4);
    assert_eq!(
        after[1],
        before[1].replace(">dictionary<", ">사전 &amp; &lt;dict&gt;<")
    );
    assert_eq!(
        [after[0], after[2], after[3]],
        [before[0], before[2], before[3]]
    );
    let base = baseline(&text, &rem);
    assert_eq!(
        doc.replace(canvas(&doc), ""),
        base.replace(canvas(&base), "")
    );
}

#[test]
fn an_unescaped_tag_inside_a_box_is_refused() {
    let (text, rem) = open(&corpus("WordWithAttachments.docx"));
    let e = attempt(&text, &rem, "<p/>dictionary<p/>", "<p/>사전 & <dict><p/>")
        .err()
        .unwrap();
    assert!(e.contains("<dict> is not a tag"), "{e}");
}

#[test]
fn a_new_paragraph_takes_the_last_paragraphs_properties() {
    let pkg = corpus("WordWithAttachments.docx");
    let source = document(&package::read(&pkg).unwrap());
    let (text, rem) = open(&pkg);
    let w = write(
        &text,
        &rem,
        "Луғат<p/></textbox>",
        "Луғат<p/><p/> Lexicon</textbox>",
    );
    assert!(
        w.text
            .contains("<textbox>Словарь<p/>dictionary<p/>Луғат<p/><p/> Lexicon</textbox>"),
        "{}",
        w.text
    );
    let doc = document(&w.parts);
    let (before, after) = (paras(canvas(&source)), paras(canvas(&doc)));
    assert_eq!(after.len(), 5);
    assert_eq!(after[..4], before[..]);
    assert_eq!(
        after[4],
        "<w:p><w:r><w:t xml:space=\"preserve\"> Lexicon</w:t></w:r></w:p>"
    );
}

#[test]
fn deleting_the_empty_last_paragraph_drops_it() {
    let pkg = corpus("WordWithAttachments.docx");
    let source = document(&package::read(&pkg).unwrap());
    let (text, rem) = open(&pkg);
    let w = write(&text, &rem, "Луғат<p/></textbox>", "Луғат</textbox>");
    assert!(
        w.text
            .contains("**<textbox>Словарь<p/>dictionary<p/>Луғат</textbox>Hyperlink"),
        "{}",
        w.text
    );
    let doc = document(&w.parts);
    let (before, after) = (paras(canvas(&source)), paras(canvas(&doc)));
    assert_eq!(after[..], before[..3]);
}

#[test]
fn a_box_edited_to_one_paragraph_reads_back_undelimited() {
    let pkg = corpus("WordWithAttachments.docx");
    let (text, rem) = open(&pkg);
    let w = write(&text, &rem, BODY, "<textbox>Словарь и Луғат</textbox>");
    assert!(
        w.text
            .contains("\n**Словарь и Луғат[Hyperlink Ссылка юбоқриш**]{size=20pt}\n"),
        "{}",
        w.text
    );
    let doc = document(&w.parts);
    let txbx = &doc[doc.find("<w:txbxContent>").unwrap()..];
    let txbx = &txbx[..txbx.find("</w:txbxContent>").unwrap()];
    assert_eq!(paras(txbx).len(), 1, "{txbx}");
    assert!(txbx.contains(">Словарь и Луғат</w:t>"), "{txbx}");
    let (again, rem) = open(&package::write(&w.parts).unwrap());
    let w = write(&again, &rem, "Словарь и Луғат", "Словарь");
    assert!(w.text.contains("\n**Словарь[Hyperlink"), "{}", w.text);
}

#[test]
fn deleting_the_tag_removes_the_object_and_reports_it() {
    let pkg = corpus("WordWithAttachments.docx");
    let (text, rem) = open(&pkg);
    let w = write(&text, &rem, BODY, "");
    assert!(
        w.text
            .contains("\n**Hyperlink Ссылка юбоқриш** {size=20pt}\n"),
        "{}",
        w.text
    );
    assert!(!w.removed.is_empty(), "{:?}", w.removed);
    let doc = document(&w.parts);
    assert!(!doc.contains("editas=\"canvas\""), "{doc}");
    assert!(!doc.contains("Луғат"), "{doc}");
}

#[test]
fn moving_the_tag_moves_the_object() {
    let pkg = corpus("WordWithAttachments.docx");
    let source = document(&package::read(&pkg).unwrap());
    let (text, rem) = open(&pkg);
    let moved = text
        .replace(BODY, "")
        .replacen("My Text Here", &format!("My Text Here{BODY}"), 1);
    let w = finish(rewrite_in(&DocumentModel, &rem, &text, &moved, CAPS).unwrap()).unwrap();
    assert!(w.removed.is_empty(), "{:?}", w.removed);
    assert!(
        w.text.contains(&format!("My Text Here{BODY}")),
        "{}",
        w.text
    );
    let doc = document(&w.parts);
    let at = |d: &str| d.find("editas=\"canvas\"").unwrap();
    assert!(doc.find("My Text Here").unwrap() < at(&doc), "{doc}");
    let group = |d: &str| {
        let a = d[..at(d)].rfind("<w:pict>").unwrap();
        d[a..a + d[a..].find("</w:pict>").unwrap()].to_string()
    };
    assert_eq!(group(&doc), group(&source));
}

#[test]
fn refusals_name_what_to_write_instead() {
    let (text, rem) = open(&corpus("WordWithAttachments.docx"));
    let cases = [
        (BODY, "<textbox></textbox>", "delete the tag"),
        (BODY, "<textbox><p/></textbox>", "delete the tag"),
        (
            "<p/>dictionary<p/>",
            "<p/>dic<br/>tionary<p/>",
            "plain text separated by <p/>",
        ),
        (
            "<p/>dictionary<p/>",
            "<p/>**dictionary**<p/>",
            "plain text separated by <p/>",
        ),
        (
            "<p/>dictionary<p/>",
            "<p style=\"Title\"/>dictionary<p/>",
            "plain text separated by <p/>",
        ),
        (
            "<p/>dictionary<p/>",
            "<p/><textbox>a<p/>b</textbox><p/>",
            "cannot hold another",
        ),
        (
            "Луғат<p/></textbox>",
            "Луғат<p/>",
            "not closed by </textbox>",
        ),
    ];
    for (old, new, why) in cases {
        let e = attempt(&text, &rem, old, new)
            .err()
            .unwrap_or_else(|| panic!("{new}"));
        assert!(e.contains(why), "{new}: {e}");
    }
}

#[test]
fn a_new_textbox_is_refused() {
    let (text, rem) = open(&corpus("WordWithAttachments.docx"));
    for new in [
        format!("My Text Here{BODY}"),
        "My Text Here<textbox>a<p/>b</textbox>".to_string(),
    ] {
        let e = attempt(&text, &rem, "My Text Here", &new).err().unwrap();
        assert!(e.contains("cannot add a text box"), "{new}: {e}");
    }
}

#[test]
fn a_tracked_export_deletes_a_box_and_refuses_an_edited_one() {
    let (text, rem) = open(&corpus("WordWithAttachments.docx"));
    let reviewer = || ExportOptions::tracked(Reviewer::new("Reviewer", "2026-12-05T00:00:00Z"));
    let tracked = |new: &str| {
        let mut h = History::new(&text, &rem).unwrap();
        h.push_text(new).unwrap();
        DocxEngine
            .export_with(h.text(), h.remainder(), &reviewer(), Some(&h))
            .map(|out| document(&package::read(&out).unwrap()))
            .map_err(|e| e.to_string())
    };
    let doc = tracked(&text.replace("Hyperlink Ссылка", "Hyperlink Ссылки")).unwrap();
    assert!(doc.contains(">Луғат</w:t>"), "{doc}");
    let doc = tracked(&text.replace(BODY, "")).unwrap();
    let at = doc.find("editas=\"canvas\"").unwrap();
    let del = doc[..at].rfind("<w:del ").unwrap();
    assert!(!doc[del..at].contains("</w:del>"), "{doc}");
    for new in [
        text.replace("<p/>dictionary<p/>", "<p/>lexicon<p/>"),
        text.replace("Луғат<p/></textbox>", "Луғат</textbox>"),
    ] {
        let e = tracked(&new).err().unwrap();
        assert!(e.contains("text box's paragraphs"), "{e}");
    }
}

fn drawingml(inner: &str) -> String {
    format!(
        r#"<mc:AlternateContent><mc:Choice Requires="wps"><w:drawing><wp:anchor><wp:docPr id="1" name="Text Box 1"/><a:graphic><a:graphicData><wps:wsp><wps:spPr/><wps:txbx><w:txbxContent>{inner}</w:txbxContent></wps:txbx></wps:wsp></a:graphicData></a:graphic></wp:anchor></w:drawing></mc:Choice><mc:Fallback><w:pict><v:shape id="tb1" style="width:100pt;height:50pt"><v:textbox><w:txbxContent>{inner}</w:txbxContent></v:textbox></v:shape></w:pict></mc:Fallback></mc:AlternateContent>"#
    )
}

fn group(inner: &str) -> String {
    format!(
        r#"<w:drawing><wp:anchor><wp:docPr id="2" name="Group 2"/><a:graphic><a:graphicData><wpg:wgp><wpg:cNvGrpSpPr/><wpg:grpSpPr/><wps:wsp><wps:spPr><a:prstGeom prst="rect"/></wps:spPr><wps:bodyPr/></wps:wsp><wps:wsp><wps:spPr/><wps:txbx><w:txbxContent>{inner}</w:txbxContent></wps:txbx><wps:bodyPr/></wps:wsp></wpg:wgp></a:graphicData></a:graphic></wp:anchor></w:drawing>"#
    )
}

fn para(ppr: &str, rpr: &str, text: &str) -> String {
    format!(r#"<w:p w14:paraId="1A2B3C4D">{ppr}<w:r>{rpr}<w:t>{text}</w:t></w:r></w:p>"#)
}

fn synthetic(drawing: &str) -> Vec<u8> {
    let pkg = corpus("WordWithAttachments.docx");
    let mut parts = package::read(&pkg).unwrap();
    let doc = document(&parts);
    let a = doc.find("<w:body>").unwrap() + 8;
    let body = format!(
        "<w:p><w:r><w:t xml:space=\"preserve\">before </w:t></w:r><w:r>{drawing}</w:r><w:r><w:t xml:space=\"preserve\"> after</w:t></w:r></w:p>"
    );
    let b = doc.rfind("<w:sectPr").unwrap();
    let doc = format!("{}{body}{}", &doc[..a], &doc[b..]);
    for p in &mut parts {
        if p.name == "word/document.xml" {
            p.data = doc.clone().into_bytes();
        }
    }
    package::write(&parts).unwrap()
}

#[test]
fn a_drawingml_box_with_a_vml_fallback_is_edited_in_both() {
    let ppr = "<w:pPr><w:jc w:val=\"center\"/></w:pPr>";
    let rpr = "<w:rPr><w:b/></w:rPr>";
    let inner = format!(
        "{}{}{}",
        para(ppr, rpr, "one"),
        para("", "", "two"),
        para(ppr, rpr, "three")
    );
    let pkg = synthetic(&drawingml(&inner));
    let source = document(&package::read(&pkg).unwrap());
    let (text, rem) = open(&pkg);
    assert!(
        text.contains("\nbefore <textbox>one<p/>two<p/>three</textbox> after\n"),
        "{text}"
    );
    let same = finish(rewrite_in(&DocumentModel, &rem, &text, &text, CAPS).unwrap()).unwrap();
    assert_eq!(document(&same.parts), source);

    let w = write(
        &text,
        &rem,
        "<p/>three</textbox>",
        "<p/>3<p/>four</textbox>",
    );
    let doc = document(&w.parts);
    let boxes: Vec<&str> = doc.split("<w:txbxContent>").skip(1).collect();
    assert_eq!(boxes.len(), 2);
    let new = format!(
        "{}{}{}<w:p>{ppr}<w:r>{rpr}<w:t>four</w:t></w:r></w:p></w:txbxContent>",
        para(ppr, rpr, "one"),
        para("", "", "two"),
        para(ppr, rpr, "3"),
    );
    for b in boxes {
        assert!(b.starts_with(&new), "{b}");
    }
    assert!(doc.contains("name=\"Text Box 1\"") && doc.contains("id=\"tb1\""));

    let w = write(&text, &rem, "<textbox>one<p/>two<p/>three</textbox>", "");
    assert!(!w.removed.is_empty(), "{:?}", w.removed);
    assert!(!document(&w.parts).contains("AlternateContent"));
}

#[test]
fn the_one_text_box_of_a_drawingml_group_is_shown() {
    let inner = format!("{}{}", para("", "", "a"), para("", "", "b"));
    let pkg = synthetic(&group(&inner));
    let (text, rem) = open(&pkg);
    assert!(
        text.contains("\nbefore <textbox>a<p/>b</textbox> after\n"),
        "{text}"
    );
    let w = write(&text, &rem, "<p/>b</textbox>", "<p/>B</textbox>");
    let doc = document(&w.parts);
    assert!(doc.contains("<wps:spPr><a:prstGeom prst=\"rect\"/></wps:spPr>"));
    assert!(doc.contains(">B</w:t>") && doc.contains("wpg:wgp"), "{doc}");

    let one = synthetic(&group(&para("", "", "only")));
    let (text, _) = open(&one);
    assert!(text.contains("\nbefore only after\n"), "{text}");
}

#[test]
fn a_group_with_two_boxes_or_a_picture_stays_a_placeholder() {
    let inner = format!("{}{}", para("", "", "a"), para("", "", "b"));
    let two = group(&inner).replace(
        "<wps:bodyPr/></wps:wsp><wps:wsp>",
        "<wps:txbx><w:txbxContent><w:p><w:r><w:t>c</w:t></w:r></w:p></w:txbxContent></wps:txbx><wps:bodyPr/></wps:wsp><wps:wsp>",
    );
    let pic = group(&inner).replace(
        "<wpg:grpSpPr/>",
        "<wpg:grpSpPr/><pic:pic><pic:blipFill><a:blip r:embed=\"rId1\"/></pic:blipFill></pic:pic>",
    );
    for x in [two, pic] {
        let (text, _) = open(&synthetic(&x));
        assert!(text.contains("kind=\"drawing\""), "{text}");
        assert!(!text.contains("<textbox>"), "{text}");
    }
}

#[test]
fn a_box_in_a_table_cell_keeps_the_cells_own_paragraphs() {
    let inner = format!("{}{}", para("", "", "a"), para("", "", "b"));
    let cell = format!(
        "<w:tbl><w:tblPr/><w:tblGrid><w:gridCol/></w:tblGrid><w:tr><w:tc><w:p><w:r><w:t>x</w:t></w:r><w:r>{}</w:r></w:p><w:p><w:r><w:t>y</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p/>",
        drawingml(&inner)
    );
    let pkg = synthetic("");
    let mut parts = package::read(&pkg).unwrap();
    let doc = document(&parts);
    let a = doc.find("<w:body>").unwrap() + 8;
    let doc = format!("{}{cell}{}", &doc[..a], &doc[a..]);
    for p in &mut parts {
        if p.name == "word/document.xml" {
            p.data = doc.clone().into_bytes();
        }
    }
    let (text, rem) = open(&package::write(&parts).unwrap());
    assert!(
        text.contains("| x<textbox>a<p/>b</textbox><p/>y |"),
        "{text}"
    );
    let w = write(
        &text,
        &rem,
        "<textbox>a<p/>b</textbox><p/>y",
        "<textbox>a<p/>c</textbox><p/>y",
    );
    assert!(
        w.text.contains("| x<textbox>a<p/>c</textbox><p/>y |"),
        "{}",
        w.text
    );
}
