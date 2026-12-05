mod review;

use std::collections::BTreeMap;

use hanji_core::edit::{edit_in, rewrite_in, Reanchored};
use hanji_core::{Capabilities, DocumentModel, Engine, ImportOptions, Kind, Part, Remainder};
use hanji_docx::{DocxEngine, ExportOptions, History, Reviewer};
use hanji_package::package;

const CAPS: Capabilities = Capabilities::DOCUMENT;
const FORM: &str = "form_footnotes.docx";
const CELL: &str = "<line/><line/><line/><line/>11 – Highest level of education";
const LEFT: &str = "{border-left=\"0.75pt double #000000\"} ";
const IDS: [&str; 4] = [
    "_x0000_s1037",
    "_x0000_s1036",
    "_x0000_s1035",
    "_x0000_s1032",
];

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

fn rewrite(text: &str, rem: &Remainder, new_text: &str) -> Result<Exported, String> {
    let r = rewrite_in(&DocumentModel, rem, text, new_text, CAPS).map_err(|e| e.to_string())?;
    finish(r)
}

fn edit(text: &str, rem: &Remainder, old: &str, new: &str) -> Result<Exported, String> {
    let r = edit_in(&DocumentModel, rem, text, old, new, CAPS).map_err(|e| e.to_string())?;
    finish(r)
}

struct Exported {
    text: String,
    parts: Vec<Part>,
    removed: Vec<String>,
}

fn finish(mut r: Reanchored) -> Result<Exported, String> {
    assert!(r.report.refused.is_empty(), "{:?}", r.report);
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
    Ok(Exported {
        text: canon,
        parts: package::read(&out).unwrap(),
        removed,
    })
}

fn document(parts: &[Part]) -> String {
    String::from_utf8(package::get(parts, "word/document.xml").unwrap().to_vec()).unwrap()
}

fn cell_para(doc: &str) -> &str {
    let at = doc.find("11 – Highest level").unwrap();
    let a = doc[..at].rfind("<w:p ").unwrap();
    let b = at + doc[at..].find("</w:p>").unwrap() + 6;
    &doc[a..b]
}

fn line_runs(para: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut rest = para;
    while let Some(a) = rest.find("<w:r><w:rPr><w:noProof/></w:rPr><w:pict><v:line ") {
        let b = a + rest[a..].find("</w:pict></w:r>").unwrap() + 15;
        out.push(&rest[a..b]);
        rest = &rest[b..];
    }
    out
}

fn run_of<'a>(source: &'a str, id: &str) -> &'a str {
    line_runs(cell_para(source))
        .into_iter()
        .find(|r| r.contains(id))
        .unwrap()
}

fn source() -> String {
    document(&package::read(&corpus(FORM)).unwrap())
}

#[test]
fn the_corpus_lines_read_as_line_tags() {
    let (text, _) = open(&corpus(FORM));
    assert!(text.contains(CELL), "{text}");
    assert!(!text.contains("vml shape"), "{text}");
    assert_eq!(text.matches("<line/>").count(), 4);
}

#[test]
fn an_unchanged_write_back_is_byte_identical() {
    let pkg = corpus(FORM);
    let (text, rem) = open(&pkg);
    let out = rewrite(&text, &rem, &text).unwrap();
    assert_eq!(document(&out.parts), source());
    let plain = DocxEngine.export(&text, &rem).unwrap();
    assert_eq!(document(&package::read(&plain).unwrap()), source());
}

#[test]
fn deleting_the_second_line_removes_its_run_and_reports_it() {
    let (text, rem) = open(&corpus(FORM));
    let first_two = format!("{LEFT}<line/><line/>");
    assert_eq!(text.matches(&first_two).count(), 1);
    let out = edit(&text, &rem, &first_two, &format!("{LEFT}<line/>")).unwrap();
    assert_eq!(out.removed, ["the line was deleted"], "{:?}", out.removed);
    assert!(out
        .text
        .contains("<line/><line/><line/>11 – Highest level of education"));
    let src = source();
    let doc = document(&out.parts);
    assert!(!doc.contains(IDS[1]), "{}", cell_para(&doc));
    assert_eq!(
        line_runs(cell_para(&doc)),
        [
            run_of(&src, IDS[0]),
            run_of(&src, IDS[2]),
            run_of(&src, IDS[3])
        ]
    );
    assert_eq!(doc, src.replacen(run_of(&src, IDS[1]), "", 1));
}

#[test]
fn deleting_one_of_the_lines_in_a_rewrite_removes_one_and_reports_it() {
    let (text, rem) = open(&corpus(FORM));
    let new = text.replacen(
        CELL,
        "<line/><line/><line/>11 – Highest level of education",
        1,
    );
    let out = rewrite(&text, &rem, &new).unwrap();
    assert_eq!(out.removed, ["the line was deleted"], "{:?}", out.removed);
    let doc = document(&out.parts);
    assert_eq!(line_runs(cell_para(&doc)).len(), 3);
    assert_eq!(doc.matches("<v:line ").count(), 3);
}

fn assert_moved_to_the_end(out: &Exported) {
    assert!(out.removed.is_empty(), "{:?}", out.removed);
    assert!(out.text.contains(
        "<line/><line/><line/>11 – Highest level of education (check only one box)<line/>"
    ));
    let src = source();
    let doc = document(&out.parts);
    let para = cell_para(&doc);
    let runs = line_runs(para);
    assert_eq!(runs.len(), 4, "{para}");
    let words = para.find("11 – Highest").unwrap();
    let last = para.find(runs[3]).unwrap();
    assert!(last > words, "{para}");
    let mut was: Vec<&str> = IDS.iter().map(|id| run_of(&src, id)).collect();
    let mut now = runs.clone();
    was.sort();
    now.sort();
    assert_eq!(now, was, "each line keeps its own run, written once");
}

#[test]
fn a_line_moved_to_the_end_of_its_cell_text_moves_its_run() {
    let (text, rem) = open(&corpus(FORM));
    let moved = text.replacen(
        "<line/><line/><line/><line/>11 – Highest level of education (check only one box)",
        "<line/><line/><line/>11 – Highest level of education (check only one box)<line/>",
        1,
    );
    let out = rewrite(&text, &rem, &moved).unwrap();
    assert_moved_to_the_end(&out);
    let doc = document(&out.parts);
    let para = cell_para(&doc);
    assert!(
        para.contains("<w:r w:rsidR=\"0080307E\"><w:t>11 – Highest level of education (check only one box)</w:t></w:r>"),
        "{para}"
    );
}

#[test]
fn a_line_moved_by_an_exact_edit_moves_its_run() {
    let (text, rem) = open(&corpus(FORM));
    let out = edit(
        &text,
        &rem,
        "<line/><line/><line/><line/>11 – Highest level of education (check only one box)",
        "<line/><line/><line/>11 – Highest level of education (check only one box)<line/>",
    )
    .unwrap();
    assert_moved_to_the_end(&out);
}

#[test]
fn a_line_moved_to_another_paragraph_moves_its_run() {
    let (text, rem) = open(&corpus(FORM));
    let edited = text
        .replacen(
            CELL,
            "<line/><line/><line/>11 – Highest level of education",
            1,
        )
        .replacen("Protocol number", "Protocol number<line/>", 1);
    assert_ne!(edited, text);
    let out = rewrite(&text, &rem, &edited).unwrap();
    assert!(out.removed.is_empty(), "{:?}", out.removed);
    let doc = document(&out.parts);
    assert_eq!(line_runs(cell_para(&doc)).len(), 3);
    assert_eq!(doc.matches("<v:line ").count(), 4);
    let at = doc.find("Protocol number").unwrap();
    let next = at + doc[at..].find("</w:p>").unwrap();
    assert!(doc[at..next].contains("<v:line "), "{}", &doc[at..next]);
}

#[test]
fn a_new_line_is_refused() {
    let (text, rem) = open(&corpus(FORM));
    let e = edit(&text, &rem, CELL, &format!("<line/>{CELL}"))
        .err()
        .expect("a fifth line is refused");
    assert!(
        e.contains("a line cannot be added in a document; hanji can keep, move or delete the file's own lines"),
        "{e}"
    );
    let e = edit(&text, &rem, "Protocol number", "Protocol number <line/>")
        .err()
        .expect("a new line is refused");
    assert!(e.contains("a line cannot be added"), "{e}");
}

#[test]
fn a_line_with_attributes_is_refused_naming_the_bare_form() {
    let (text, rem) = open(&corpus(FORM));
    for tag in [
        "<line type=rect/>",
        "<line from=\"1 2\" to=\"3 4\"/>",
        "<line id=\"s1\"/>",
        "<line>",
        "</line>",
    ] {
        let new = CELL.replacen("<line/>", tag, 1);
        let e = edit(&text, &rem, CELL, &new)
            .err()
            .unwrap_or_else(|| panic!("{tag} is refused"));
        assert!(
            e.contains("in a Document a line is <line/> with no attributes"),
            "{tag}: {e}"
        );
    }
}

struct Tracked {
    imported: String,
    edited: String,
    accepted: String,
    rejected: String,
    document: String,
    revisions: usize,
}

fn tracked(old: &str, new: &str) -> Result<Tracked, String> {
    tracked_with(|text, rem| edit_in(&DocumentModel, rem, text, old, new, CAPS))
}

fn tracked_with(
    write: impl Fn(&str, &Remainder) -> Result<Reanchored, hanji_core::edit::Refusal>,
) -> Result<Tracked, String> {
    let (text, rem) = open(&corpus(FORM));
    let mut h = History::new(&text, &rem).unwrap();
    let r = write(&text, &rem).unwrap_or_else(|e| panic!("{e}"));
    h.push(&r).unwrap();
    let options = ExportOptions::tracked(Reviewer::new("hanji", "2026-12-05T00:00:00Z"));
    let out = DocxEngine
        .export_with(&r.text, &r.remainder, &options, Some(&h))
        .map_err(|e| e.to_string())?;
    Ok(Tracked {
        edited: DocxEngine::text_of(r.new.clone(), &r.remainder, None),
        imported: text,
        accepted: open(&review::resolve(&out, "hanji", true).unwrap()).0,
        rejected: open(&review::resolve(&out, "hanji", false).unwrap()).0,
        document: document(&package::read(&out).unwrap()),
        revisions: review::count(&out, "hanji"),
    })
}

#[test]
fn a_tracked_deletion_of_a_line_is_a_tracked_deletion() {
    let t = tracked(&format!("{LEFT}<line/><line/>"), &format!("{LEFT}<line/>")).unwrap();
    let at = t.document.find(IDS[1]).unwrap();
    let del = t.document[..at].rfind("<w:del ").unwrap();
    assert!(
        t.document[del..at].contains("w:author=\"hanji\""),
        "{}",
        &t.document[del..at]
    );
    assert_eq!(t.revisions, 1);
    assert_eq!(t.accepted, t.edited, "accept all");
    assert_eq!(t.rejected, t.imported, "reject all");
}

#[test]
fn a_tracked_move_of_a_line_is_a_deletion_and_an_insertion() {
    let t = tracked_with(|text, rem| {
        let moved = text.replacen(
            "<line/><line/><line/><line/>11 – Highest level of education (check only one box)",
            "<line/><line/><line/>11 – Highest level of education (check only one box)<line/>",
            1,
        );
        rewrite_in(&DocumentModel, rem, text, &moved, CAPS)
    })
    .unwrap();
    let para = cell_para(&t.document);
    assert_eq!(para.matches("<v:line ").count(), 5, "{para}");
    let (del, ins) = (para.find("<w:del ").unwrap(), para.find("<w:ins ").unwrap());
    let words = para.find("11 – Highest").unwrap();
    assert!(del < words && words < ins, "{para}");
    assert!(para[ins..].contains("<v:line "), "{para}");
    assert_eq!(t.revisions, 2, "{para}");
    assert_eq!(t.accepted, t.edited, "accept all");
    assert_eq!(t.rejected, t.imported, "reject all");
}

const WPS_LINE: &str = r##"<mc:AlternateContent><mc:Choice Requires="wps"><w:drawing><wp:anchor distT="0" distB="0" distL="114300" distR="114300" simplePos="0" relativeHeight="251659264" behindDoc="0" locked="0" layoutInCell="1" allowOverlap="1"><wp:simplePos x="0" y="0"/><wp:positionH relativeFrom="column"><wp:posOffset>0</wp:posOffset></wp:positionH><wp:positionV relativeFrom="paragraph"><wp:posOffset>101600</wp:posOffset></wp:positionV><wp:extent cx="5486400" cy="0"/><wp:effectExtent l="0" t="0" r="19050" b="19050"/><wp:wrapNone/><wp:docPr id="901" name="Straight Connector 901"/><wp:cNvGraphicFramePr/><a:graphic xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:graphicData uri="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"><wps:wsp><wps:cNvCnPr/><wps:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="5486400" cy="0"/></a:xfrm><a:prstGeom prst="line"><a:avLst/></a:prstGeom><a:ln w="12700"><a:solidFill><a:srgbClr val="1F3864"/></a:solidFill></a:ln></wps:spPr><wps:bodyPr/></wps:wsp></a:graphicData></a:graphic></wp:anchor></w:drawing></mc:Choice><mc:Fallback><w:pict><v:line id="Straight Connector 901" style="position:absolute;z-index:251659264" from="0,8pt" to="6in,8pt" strokecolor="#1f3864" strokeweight="1pt"/></w:pict></mc:Fallback></mc:AlternateContent>"##;

fn with_wps_line() -> Vec<u8> {
    let mut parts = package::read(&corpus(FORM)).unwrap();
    for p in &mut parts {
        if p.name == "word/document.xml" {
            let doc = String::from_utf8(p.data.clone()).unwrap();
            let at = doc.find("<w:body>").unwrap() + 8;
            let para = format!("<w:p><w:r><w:t>Rule below</w:t></w:r><w:r>{WPS_LINE}</w:r></w:p>");
            p.data = format!("{}{para}{}", &doc[..at], &doc[at..]).into_bytes();
        }
    }
    package::write(&parts).unwrap()
}

#[test]
fn a_drawingml_line_is_a_line_tag_kept_whole() {
    let pkg = with_wps_line();
    let (text, rem) = open(&pkg);
    assert!(text.contains("Rule below<line/>\n"), "{text}");
    let unchanged = rewrite(&text, &rem, &text).unwrap();
    assert!(document(&unchanged.parts).contains(&format!("<w:r>{WPS_LINE}</w:r></w:p>")));
    let out = edit(&text, &rem, "Rule below<line/>", "Rule below").unwrap();
    assert_eq!(out.removed, ["the line was deleted"]);
    let doc = document(&out.parts);
    assert!(!doc.contains("Straight Connector 901"));
    assert!(doc.contains("<w:t>Rule below</w:t>"));
    let out = edit(&text, &rem, "Rule below<line/>", "<line/>Rule below").unwrap();
    let doc = document(&out.parts);
    let at = doc.find(WPS_LINE).unwrap();
    assert!(at < doc.find("Rule below").unwrap());
}
