//! Pictures in a docx Document's text (DESIGN.md §5.2):
//! `![alt](src){width=… height=…}`, each value left as shown keeping the
//! stored XML, a changed one written into its own XML only, Word's aspect
//! lock kept, a new picture inline at its image's own size, and an image
//! no picture uses dropped, as Word does.

mod review;

use std::collections::BTreeMap;

use hanji_core::edit::{edit_in, rewrite_in};
use hanji_core::{
    Capabilities, DocumentModel, Engine, EngineError, ImportOptions, Part, Remainder,
};
use hanji_docx::{DocxEngine, ExportOptions, History, Reviewer};
use hanji_package::package;
use hanji_testkit::png;

const CAPS: Capabilities = Capabilities::DOCUMENT;
const PIC: &str = "![조직도, 상자 5개](media/image1.png){width=113.4pt height=56.7pt}";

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

/// The store's write: re-anchor, fill in what the text left out, export
/// (with the host's `files`), and check the export reads back as the
/// written text's canonical form (PutGet).
fn write(
    text: &str,
    rem: &Remainder,
    new_text: &str,
    files: &BTreeMap<String, Vec<u8>>,
) -> Result<(String, Vec<Part>), String> {
    let mut r = rewrite_in(&DocumentModel, rem, text, new_text, CAPS).map_err(|e| e.to_string())?;
    assert!(r.report.refused.is_empty(), "{:?}", r.report);
    DocxEngine::complete(&mut r.new, &mut r.remainder);
    let canon = DocxEngine::text_of(r.new.clone(), &r.remainder, None);
    let out = DocxEngine
        .export_with_files(&canon, &r.remainder, files)
        .map_err(|e| e.to_string())?;
    let (back, _) = open(&out);
    if back != canon {
        let d = back.lines().zip(canon.lines()).find(|(a, b)| a != b);
        panic!("PutGet: first difference (read back, written): {d:?}");
    }
    Ok((canon, package::read(&out).unwrap()))
}

fn replace(
    text: &str,
    rem: &Remainder,
    old: &str,
    new: &str,
) -> Result<(String, Vec<Part>), String> {
    assert_eq!(text.matches(old).count(), 1, "{old:?} is not unique");
    write(text, rem, &text.replacen(old, new, 1), &BTreeMap::new())
}

fn part(parts: &[Part], name: &str) -> String {
    String::from_utf8(
        package::get(parts, name)
            .unwrap_or_else(|| panic!("no {name}"))
            .to_vec(),
    )
    .unwrap()
}

fn document(parts: &[Part]) -> String {
    part(parts, "word/document.xml")
}

/// The `<w:drawing>…</w:drawing>` elements of `document.xml`.
fn drawings(doc: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut rest = doc;
    while let Some(a) = rest.find("<w:drawing>") {
        let b = a + rest[a..].find("</w:drawing>").unwrap() + 12;
        out.push(&rest[a..b]);
        rest = &rest[b..];
    }
    out
}

#[test]
fn a_picture_is_shown_and_kept_byte_for_byte() {
    let pkg = corpus("korean-report.docx");
    let (text, rem) = open(&pkg);
    assert!(text.contains(&format!("\n{PIC}\n")), "{text}");
    assert!(!text.contains("kind=\"drawing\""));
    let (_, parts) = replace(&text, &rem, "정리한 것이다.", "정리했다.").unwrap();
    let before = document(&package::read(&DocxEngine.export(&text, &rem).unwrap()).unwrap());
    assert_eq!(drawings(&document(&parts)), drawings(&before));
    assert!(package::get(&parts, "word/media/image1.png").is_some());
}

#[test]
fn a_resize_that_keeps_the_ratio_writes_both_sizes() {
    let (text, rem) = open(&corpus("korean-report.docx"));
    let (back, parts) = replace(
        &text,
        &rem,
        "{width=113.4pt height=56.7pt}",
        "{width=226.8pt height=113.4pt}",
    )
    .unwrap();
    assert!(back.contains("{width=226.8pt height=113.4pt}"));
    let d = document(&parts);
    let x = drawings(&d)[0];
    assert!(
        x.contains("<wp:extent cx=\"2880360\" cy=\"1440180\"/>"),
        "{x}"
    );
    assert!(x.contains("<a:ext cx=\"2880360\" cy=\"1440180\"/>"), "{x}");
    assert!(x.contains("name=\"조직도\""));
}

#[test]
fn a_resize_that_breaks_the_locked_ratio_is_refused_with_the_size_that_keeps_it() {
    let (text, rem) = open(&corpus("korean-report.docx"));
    let e = replace(
        &text,
        &rem,
        "{width=113.4pt height=56.7pt}",
        "{width=200pt height=200pt}",
    )
    .unwrap_err();
    assert!(e.contains("keeps its aspect ratio, as Word does"), "{e}");
    assert!(e.contains("{width=200pt height=100pt}"), "{e}");
    let e = replace(
        &text,
        &rem,
        "{width=113.4pt height=56.7pt}",
        "{width=200pt height=100.1pt}",
    );
    assert!(e.is_ok(), "{e:?}");
}

#[test]
fn alt_text_is_written_to_the_picture_only() {
    let (text, rem) = open(&corpus("korean-report.docx"));
    let (back, parts) = replace(
        &text,
        &rem,
        "![조직도, 상자 5개]",
        "![조직도: 본부 1개, 지점 4개&#10;2026년 3분기]",
    )
    .unwrap();
    assert!(back.contains("![조직도: 본부 1개, 지점 4개&#10;2026년 3분기](media/image1.png)"));
    let d = document(&parts);
    let x = drawings(&d)[0];
    assert_eq!(
        x.matches("descr=\"조직도: 본부 1개, 지점 4개&#10;2026년 3분기\"")
            .count(),
        2,
        "{x}"
    );
    let (back, parts) = replace(&text, &rem, "![조직도, 상자 5개]", "![]").unwrap();
    assert!(back.contains("![](media/image1.png){width=113.4pt"));
    assert!(!drawings(&document(&parts))[0].contains("descr="));
}

#[test]
fn deleting_the_last_picture_of_an_image_drops_the_image() {
    let (text, rem) = open(&corpus("korean-report.docx"));
    let (back, parts) = replace(&text, &rem, &format!("{PIC}\n\n"), "").unwrap();
    assert!(!back.contains("!["));
    assert!(package::get(&parts, "word/media/image1.png").is_none());
    let rels = part(&parts, "word/_rels/document.xml.rels");
    assert!(!rels.contains("media/image1.png"), "{rels}");
    assert!(rels.contains("Id=\"rId3\""));
}

#[test]
fn a_moved_picture_keeps_its_xml() {
    let (text, rem) = open(&corpus("korean-report.docx"));
    let moved = text.replacen(&format!("{PIC}\n\n"), "", 1).replacen(
        "4분기에는",
        &format!("{PIC} 4분기에는"),
        1,
    );
    let (back, parts) = write(&text, &rem, &moved, &BTreeMap::new()).unwrap();
    assert!(back.contains(&format!("{PIC} 4분기에는")));
    let before = document(&package::read(&DocxEngine.export(&text, &rem).unwrap()).unwrap());
    assert_eq!(drawings(&document(&parts)), drawings(&before));
}

#[test]
fn a_new_picture_of_the_files_image_is_inline_at_its_own_size() {
    let (text, rem) = open(&corpus("korean-report.docx"));
    let (back, parts) =
        replace(&text, &rem, "4분기에는", "![](media/image1.png) 4분기에는").unwrap();
    assert!(
        back.contains("![](media/image1.png){width=12pt height=6pt} 4분기에는"),
        "{back}"
    );
    let d = document(&parts);
    let x = drawings(&d)[1];
    assert!(x.contains("<wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\">"));
    assert!(x.contains("<wp:extent cx=\"152400\" cy=\"76200\"/>"), "{x}");
    assert!(x.contains("r:embed=\"rId2\""), "{x}");
    assert!(x.contains("noChangeAspect=\"1\""));
    assert!(!x.contains("descr="));
    let rels = part(&parts, "word/_rels/document.xml.rels");
    assert_eq!(rels.matches("relationships/image\"").count(), 1);
}

#[test]
fn a_new_picture_wider_than_the_text_is_shrunk_to_it() {
    let (text, rem) = open(&corpus("korean-report.docx"));
    let files = BTreeMap::from([("지도.png".to_string(), png(2000, 1000))]);
    let new = text.replacen("4분기에는", "![지역 지도](지도.png) 4분기에는", 1);
    let r = rewrite_in(&DocumentModel, &rem, &text, &new, CAPS).unwrap();
    let out = DocxEngine
        .export_with_files(&new, &r.remainder, &files)
        .unwrap_or_else(|e| panic!("{e}"));
    let (back, _) = open(&out);
    assert!(
        back.contains("![지역 지도](media/image2.png){width=481.9pt height=241pt} 4분기에는"),
        "{back}"
    );
    let parts = package::read(&out).unwrap();
    assert_eq!(
        package::get(&parts, "word/media/image2.png"),
        Some(&files["지도.png"][..])
    );
    let rels = part(&parts, "word/_rels/document.xml.rels");
    assert!(rels.contains("Target=\"media/image2.png\""), "{rels}");
    let x = drawings(&document(&parts))[1].to_string();
    assert!(x.contains("descr=\"지역 지도\""), "{x}");
}

#[test]
fn a_new_picture_keeps_its_images_ratio() {
    let (text, rem) = open(&corpus("korean-report.docx"));
    let e = replace(
        &text,
        &rem,
        "4분기에는",
        "![](media/image1.png){width=30pt height=30pt} 4분기에는",
    )
    .unwrap_err();
    assert!(
        e.contains("a new picture keeps its image's ratio (16 × 8 pixels)"),
        "{e}"
    );
    assert!(e.contains("{width=30pt height=15pt}"), "{e}");
}

#[test]
fn a_new_image_for_a_picture_keeps_its_place_and_size() {
    let (text, rem) = open(&corpus("korean-report.docx"));
    let files = BTreeMap::from([("새 조직도.png".to_string(), png(400, 200))]);
    let new = text.replacen("](media/image1.png)", "](새 조직도.png)", 1);
    let r = rewrite_in(&DocumentModel, &rem, &text, &new, CAPS).unwrap();
    let out = DocxEngine
        .export_with_files(&new, &r.remainder, &files)
        .unwrap_or_else(|e| panic!("{e}"));
    let (back, _) = open(&out);
    assert!(back.contains("![조직도, 상자 5개](media/image2.png){width=113.4pt height=56.7pt}"));
    let parts = package::read(&out).unwrap();
    let x = drawings(&document(&parts))[0].to_string();
    assert!(x.contains("name=\"조직도\""), "{x}");
    assert!(!x.contains("r:embed=\"rId2\""), "{x}");
    assert!(package::get(&parts, "word/media/image2.png").is_some());
    assert!(package::get(&parts, "word/media/image1.png").is_none());
}

#[test]
fn a_picture_from_a_file_nobody_handed_over_is_refused() {
    let (text, rem) = open(&corpus("korean-report.docx"));
    let e = replace(
        &text,
        &rem,
        "4분기에는",
        "![](없는.png){width=10pt height=10pt} 4분기에는",
    )
    .unwrap_err();
    assert!(e.contains("neither one of this file's"), "{e}");
}

#[test]
fn an_exact_edit_resizes_in_place() {
    let (text, rem) = open(&corpus("korean-report.docx"));
    let r = edit_in(
        &DocumentModel,
        &rem,
        &text,
        "{width=113.4pt height=56.7pt}",
        "{width=56.7pt height=28.4pt}",
        CAPS,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(r.report.removed.is_empty(), "{:?}", r.report);
    let out = DocxEngine.export(&r.text, &r.remainder).unwrap();
    let d = document(&package::read(&out).unwrap());
    let x = drawings(&d)[0];
    assert!(
        x.contains("<wp:extent cx=\"720090\" cy=\"360680\"/>"),
        "{x}"
    );
    assert!(x.contains("name=\"조직도\""));
}

#[test]
fn pictures_in_other_corpus_files_round_trip() {
    for name in [
        "sample-docx.docx",
        "docx4j-tables.docx",
        "fdo76098.docx",
        "loadAndSave.docx",
        "testWORD_2006ml.docx",
        "form_footnotes.docx",
    ] {
        let pkg = corpus(name);
        let (text, rem) = open(&pkg);
        assert!(text.contains("]("), "{name}: no picture shown");
        let out = DocxEngine
            .export(&text, &rem)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(open(&out).0, text, "{name}");
        let raw = DocxEngine.import(&pkg, &ImportOptions::RAW).unwrap();
        let out = DocxEngine.export(&raw.text, &raw.remainder).unwrap();
        let before = document(&package::read(&pkg).unwrap());
        let norm = |d: &str| -> Vec<String> {
            drawings(d)
                .into_iter()
                .map(|x| hanji_package::xml::fragment(x).to_xml())
                .collect()
        };
        assert_eq!(
            norm(&document(&package::read(&out).unwrap())),
            norm(&before),
            "{name}"
        );
    }
}

const OBJ: &str = "![](media/image4.emf){width=355.5pt height=124.5pt}";

fn objects(doc: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut rest = doc;
    while let Some(a) = rest.find("<w:object ") {
        let b = a + rest[a..].find("</w:object>").unwrap() + 11;
        out.push(&rest[a..b]);
        rest = &rest[b..];
    }
    out
}

fn without_ole(object: &str) -> String {
    let a = object.find("<o:OLEObject ").unwrap();
    let tail = &object[a..];
    let end = match (tail.find("/>"), tail.find('>')) {
        (Some(s), Some(g)) if s + 1 == g => s + 2,
        _ => tail.find("</o:OLEObject>").unwrap() + 14,
    };
    format!("{}{}", &object[..a], &tail[end..])
}

fn with_document(pkg: &[u8], edit: impl Fn(&str) -> String) -> Vec<u8> {
    let mut parts = package::read(pkg).unwrap();
    for p in &mut parts {
        if p.name == "word/document.xml" {
            p.data = edit(&String::from_utf8(p.data.clone()).unwrap()).into_bytes();
        }
    }
    package::write(&parts).unwrap()
}

#[test]
fn an_embedded_objects_preview_is_a_picture() {
    let (text, _) = open(&corpus("WordWithAttachments.docx"));
    assert!(!text.contains("kind=\"object\""), "{text}");
    for pic in [
        "**![](media/image1.wmf){width=54pt height=38.3pt}**",
        "![](media/image2.emf){width=468pt height=41.3pt}",
        "![](media/image3.emf){width=86.3pt height=55.5pt}",
        OBJ,
        "![](media/image5.emf){width=156pt height=44.3pt}",
    ] {
        assert!(text.contains(&format!("\n{pic}\n")), "{pic}\n{text}");
    }
    let (text, _) = open(&corpus("testWORD_2006ml.docx"));
    assert!(!text.contains("kind=\"object\""), "{text}");
    assert!(text.contains("shape![](media/image1.emf){width=87pt height=41.1pt}"));
    assert!(text.contains("\n![](media/image3.emf){width=74.1pt height=48.9pt}\n"));
    assert!(text.contains("\n![](media/image4.emf){width=74.1pt height=48.9pt}\n"));
}

#[test]
fn an_object_picture_left_as_shown_keeps_its_xml() {
    let pkg = corpus("WordWithAttachments.docx");
    let (text, rem) = open(&pkg);
    let out = DocxEngine.export(&text, &rem).unwrap();
    assert_eq!(open(&out).0, text);
    let after = document(&package::read(&out).unwrap());
    let before = document(&package::read(&pkg).unwrap());
    let norm = |x: &str| hanji_package::xml::fragment(x).to_xml();
    let want: Vec<String> = objects(&before)
        .into_iter()
        .map(|o| norm(&without_ole(o)))
        .collect();
    let got: Vec<String> = objects(&after).into_iter().map(norm).collect();
    assert_eq!(got, want);
    let (_, parts) = replace(&text, &rem, OBJ, &format!("{OBJ} ")).unwrap();
    assert_eq!(objects(&document(&parts)), objects(&after));
}

#[test]
fn a_resized_object_picture_writes_its_shape_style_and_keeps_the_original_size() {
    let (text, rem) = open(&corpus("WordWithAttachments.docx"));
    let (back, parts) = replace(
        &text,
        &rem,
        "{width=355.5pt height=124.5pt}",
        "{width=177.8pt height=62.3pt}",
    )
    .unwrap();
    assert!(back.contains("](media/image4.emf){width=177.8pt height=62.3pt}"));
    let d = document(&parts);
    let x = objects(&d)[3];
    assert!(x.contains("w:dxaOrig=\"7110\" w:dyaOrig=\"2488\""), "{x}");
    assert!(
        x.contains("type=\"#_x0000_t75\" style=\"width:177.8pt;height:62.3pt\" o:ole=\"\""),
        "{x}"
    );
    let e = replace(
        &text,
        &rem,
        "{width=355.5pt height=124.5pt}",
        "{width=100pt height=100pt}",
    )
    .unwrap_err();
    assert!(e.contains("keeps its aspect ratio, as Word does"), "{e}");
    assert!(e.contains("{width=100pt height=35pt}"), "{e}");
}

#[test]
fn a_resize_keeps_the_other_style_declarations() {
    let pkg = with_document(&corpus("WordWithAttachments.docx"), |d| {
        d.replacen(
            "style=\"width:355.5pt;height:124.5pt\"",
            "style=\"position:absolute; HEIGHT:124.5pt;margin-left:9pt;width:4.9375in\"",
            1,
        )
    });
    let (text, rem) = open(&pkg);
    assert!(text.contains(OBJ), "{text}");
    let (_, parts) = replace(
        &text,
        &rem,
        "{width=355.5pt height=124.5pt}",
        "{width=711pt height=249pt}",
    )
    .unwrap();
    let d = document(&parts);
    assert!(
        d.contains("style=\"position:absolute;height:249pt;margin-left:9pt;width:711pt\""),
        "{d}"
    );
}

#[test]
fn an_object_pictures_alt_text_is_its_shapes_alt() {
    let (text, rem) = open(&corpus("WordWithAttachments.docx"));
    let titled = OBJ.replacen("![]", "![매출 표 \"2026\"]", 1);
    let (back, parts) = replace(&text, &rem, OBJ, &titled).unwrap();
    assert!(back.contains(&titled));
    let d = document(&parts);
    let x = objects(&d)[3];
    assert!(x.contains("alt=\"매출 표 &quot;2026&quot;\""), "{x}");
    assert!(
        x.contains("<v:imagedata r:id=\"rId18\" o:title=\"\"/>"),
        "{x}"
    );
    let (text2, rem2) = open(&package::write(&parts).unwrap());
    let (back, parts) = replace(&text2, &rem2, &titled, OBJ).unwrap();
    assert!(back.contains(OBJ));
    assert!(!objects(&document(&parts))[3].contains("alt="));
}

#[test]
fn an_object_picture_takes_another_of_the_files_images_and_drops_the_unused_one() {
    let (text, rem) = open(&corpus("WordWithAttachments.docx"));
    let (back, parts) = replace(&text, &rem, "](media/image4.emf)", "](media/image5.emf)").unwrap();
    assert!(back.contains("![](media/image5.emf){width=355.5pt height=124.5pt}"));
    let d = document(&parts);
    let x = objects(&d)[3];
    assert!(x.contains("<v:imagedata r:id=\"rId20\""), "{x}");
    assert!(x.contains("style=\"width:355.5pt;height:124.5pt\""), "{x}");
    assert!(package::get(&parts, "word/media/image4.emf").is_none());
    assert!(package::get(&parts, "word/media/image5.emf").is_some());
    let rels = part(&parts, "word/_rels/document.xml.rels");
    assert!(!rels.contains("Id=\"rId18\""), "{rels}");
    assert!(rels.contains("Id=\"rId20\""), "{rels}");
}

#[test]
fn deleting_an_object_picture_drops_it_and_its_image() {
    let (text, rem) = open(&corpus("WordWithAttachments.docx"));
    let (back, parts) = replace(&text, &rem, &format!("{OBJ}\n"), "").unwrap();
    assert!(!back.contains("image4.emf"));
    let d = document(&parts);
    assert_eq!(objects(&d).len(), 4);
    assert!(!d.contains("\"rId18\""));
    assert!(package::get(&parts, "word/media/image4.emf").is_none());
    let rels = part(&parts, "word/_rels/document.xml.rels");
    assert!(!rels.contains("media/image4.emf"), "{rels}");
}

#[test]
fn a_new_picture_beside_object_pictures_is_a_drawing() {
    let (text, rem) = open(&corpus("WordWithAttachments.docx"));
    let (back, parts) = replace(
        &text,
        &rem,
        OBJ,
        &format!("{OBJ} ![](media/image5.emf){{width=156pt height=44.3pt}}"),
    )
    .unwrap();
    assert_eq!(back.matches("](media/image5.emf)").count(), 2);
    let d = document(&parts);
    assert_eq!(objects(&d).len(), 5);
    assert_eq!(drawings(&d).len(), 1);
    assert!(drawings(&d)[0].contains("r:embed=\"rId20\""), "{d}");
}

struct Tracked {
    imported: String,
    edited: String,
    accepted: String,
    rejected: String,
    document: String,
    revisions: usize,
}

fn tracked(name: &str, old: &str, new: &str) -> Tracked {
    let (text, rem) = open(&corpus(name));
    let mut h = History::new(&text, &rem).unwrap();
    let r = edit_in(&DocumentModel, &rem, &text, old, new, CAPS).unwrap_or_else(|e| panic!("{e}"));
    h.push(&r).unwrap();
    let options = ExportOptions::tracked(Reviewer::new("hanji", "2026-12-05T00:00:00Z"));
    let out = DocxEngine
        .export_with(&r.text, &r.remainder, &options, Some(&h))
        .unwrap_or_else(|e| panic!("{e}"));
    Tracked {
        edited: DocxEngine::text_of(r.new.clone(), &r.remainder, None),
        imported: text,
        accepted: open(&review::resolve(&out, "hanji", true).unwrap()).0,
        rejected: open(&review::resolve(&out, "hanji", false).unwrap()).0,
        document: document(&package::read(&out).unwrap()),
        revisions: review::count(&out, "hanji"),
    }
}

#[test]
fn a_tracked_export_treats_an_object_picture_as_a_picture() {
    let t = tracked("WordWithAttachments.docx", &format!("{OBJ}\n\n"), "");
    assert!(
        t.document.contains(
            "w:author=\"hanji\" w:date=\"2026-12-05T00:00:00Z\"><w:r><w:object w:dxaOrig=\"7110\""
        ),
        "{}",
        t.document
    );
    assert_eq!(t.accepted, t.edited, "accept all");
    assert_eq!(t.rejected, t.imported, "reject all");
    let p = tracked("korean-report.docx", &format!("{PIC}\n\n"), "");
    assert!(p.document.contains("<w:del "));
    assert_eq!(t.revisions, p.revisions);
    assert_eq!((p.accepted, p.rejected), (p.edited, p.imported));
    let t = tracked(
        "WordWithAttachments.docx",
        "{width=355.5pt height=124.5pt}",
        "{width=177.8pt height=62.3pt}",
    );
    assert!(t.document.contains("style=\"width:177.8pt;height:62.3pt\""));
    let p = tracked(
        "korean-report.docx",
        "{width=113.4pt height=56.7pt}",
        "{width=226.8pt height=113.4pt}",
    );
    assert!(p
        .document
        .contains("<wp:extent cx=\"2880360\" cy=\"1440180\"/>"));
    for x in [t, p] {
        assert_eq!(x.accepted, x.edited);
        assert_eq!(x.rejected, x.edited, "a new size is written, not tracked");
    }
}

#[test]
fn an_object_that_is_not_only_a_picture_stays_a_placeholder() {
    let pkg = corpus("WordWithAttachments.docx");
    let raw = DocxEngine.import(&pkg, &ImportOptions::RAW).unwrap();
    assert_eq!(
        raw.text.matches("kind=\"object\"").count(),
        5,
        "{}",
        raw.text
    );
    let shape = "<v:imagedata r:id=\"rId18\" o:title=\"\"/></v:shape>";
    for (what, to) in [
        ("extra VML", format!("{shape}<v:rect/>")),
        (
            "a fill",
            "<v:imagedata r:id=\"rId18\" o:title=\"\"/><v:fill/></v:shape>".to_string(),
        ),
        (
            "no image",
            "<v:imagedata o:title=\"\"/></v:shape>".to_string(),
        ),
        (
            "a linked image",
            "<v:imagedata r:id=\"rId18\" r:href=\"rId10\" o:title=\"\"/></v:shape>".to_string(),
        ),
        (
            "an image not in the package",
            "<v:imagedata r:id=\"rId99\" o:title=\"\"/></v:shape>".to_string(),
        ),
        ("no height", shape.to_string()),
    ] {
        let pkg = with_document(&pkg, |d| {
            let d = d.replacen(shape, &to, 1);
            if what == "no height" {
                d.replacen(";height:124.5pt\"", "\"", 1)
            } else {
                d
            }
        });
        let (text, rem) = open(&pkg);
        assert_eq!(text.matches("kind=\"object\"").count(), 1, "{what}");
        assert!(!text.contains("image4.emf"), "{what}");
        let out = DocxEngine.export(&text, &rem).unwrap();
        assert_eq!(open(&out).0, text, "{what}");
    }
}

#[test]
fn a_new_picture_from_a_host_file_shows_its_size_before_export() {
    let (text, rem) = open(&corpus("korean-report.docx"));
    for (image, size) in [
        (png(400, 100), "{width=300pt height=75pt}"),
        (png(2000, 1000), "{width=481.9pt height=241pt}"),
    ] {
        let files = BTreeMap::from([("로고.png".to_string(), image)]);
        let new = text.replacen("4분기에는", "![로고](로고.png) 4분기에는", 1);
        let mut r = rewrite_in(&DocumentModel, &rem, &text, &new, CAPS).unwrap();
        DocxEngine::complete_with_files(&mut r.new, &mut r.remainder, &files);
        let stored = DocxEngine::text_of(r.new.clone(), &r.remainder, None);
        let shown = format!("![로고](로고.png){size} 4분기에는");
        let out = DocxEngine
            .export_with_files(&new, &r.remainder, &files)
            .unwrap_or_else(|e| panic!("{e}"));
        let (back, _) = open(&out);
        let back = back.replacen("](media/image2.png)", "](로고.png)", 1);
        assert!(
            back.contains(&shown),
            "{shown} not in the export's text\n{back}"
        );
        assert!(
            stored.contains(&shown),
            "{shown} not in the stored text\n{stored}"
        );
        assert_eq!(back, stored, "PutGet on the stored text");
        let again = DocxEngine
            .export_with_files(&stored, &r.remainder, &files)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(again, out, "the stored size is the size the write gave");
    }

    let new = text.replacen("4분기에는", "![로고](로고.png) 4분기에는", 1);
    let not_an_image = BTreeMap::from([("로고.png".to_string(), b"<svg/>".to_vec())]);
    for (files, refusal) in [
        (
            &not_an_image,
            "로고.png is not a PNG, JPEG, GIF or BMP image",
        ),
        (&BTreeMap::new(), "neither one of this file's"),
    ] {
        let mut r = rewrite_in(&DocumentModel, &rem, &text, &new, CAPS).unwrap();
        DocxEngine::complete_with_files(&mut r.new, &mut r.remainder, files);
        let stored = DocxEngine::text_of(r.new.clone(), &r.remainder, None);
        assert!(
            stored.contains("![로고](로고.png) 4분기에는"),
            "no image, no size: {stored}"
        );
        match DocxEngine.export_with_files(&stored, &r.remainder, files) {
            Err(EngineError::Refused(m)) => assert!(m.contains(refusal), "{m}"),
            other => panic!("expected a refusal, got {:?}", other.map(|_| ())),
        }
    }
}
