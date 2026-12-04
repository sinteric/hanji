//! Pictures in a docx Document's text (DESIGN.md §5.2):
//! `![alt](src){width=… height=…}`, each value left as shown keeping the
//! stored XML, a changed one written into its own XML only, Word's aspect
//! lock kept, a new picture inline at its image's own size, and an image
//! no picture uses dropped, as Word does.

use std::collections::BTreeMap;

use hanji_core::edit::{edit_in, rewrite_in};
use hanji_core::{Capabilities, DocumentModel, Engine, ImportOptions, Part, Remainder};
use hanji_docx::DocxEngine;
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
