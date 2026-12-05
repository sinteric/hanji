//! Pictures in an hwpx Document's text (DESIGN.md §5.2):
//! `![alt](src){width=… height=…}` at the picture's anchor, as a character
//! or floating; each value left as shown keeping the stored XML, a changed
//! one written as Hancom writes it, 크기 고정 kept, a new picture a
//! character at its image's own size, and an image no picture shows
//! dropped, as Hancom does.

use std::collections::BTreeMap;

use hanji_core::edit::rewrite_in;
use hanji_core::{
    Capabilities, DocumentModel, Engine, EngineError, ImportOptions, Part, Remainder,
};
use hanji_hwpx::HwpxEngine;
use hanji_package::package;
use hanji_testkit::png;

const CAPS: Capabilities = Capabilities::DOCUMENT;
const SIZE: &str = "{width=203.1pt height=166.5pt}";
/// Hancom's 개체 설명문 for a new picture of `BinData/image1.png`.
const AUTO: &str =
    "그림입니다.&#10;원본 그림의 이름: image1.png&#10;원본 그림의 크기: 가로 579pixel, 세로 338pixel";

fn corpus(name: &str) -> Vec<u8> {
    let path = format!("{}/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn open(pkg: &[u8]) -> (String, Remainder) {
    let i = HwpxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"));
    (i.text, i.remainder)
}

/// The store's write: re-anchor, fill in what the text left out, export
/// (with the host's `files`), and check the export reads back as the
/// written text's canonical form (PutGet) and leaves no layout cache past
/// its paragraph.
fn write(
    text: &str,
    rem: &Remainder,
    new_text: &str,
    files: &BTreeMap<String, Vec<u8>>,
) -> Result<(String, Vec<Part>), String> {
    let mut r = rewrite_in(&DocumentModel, rem, text, new_text, CAPS).map_err(|e| e.to_string())?;
    assert!(r.report.refused.is_empty(), "{:?}", r.report);
    HwpxEngine::complete(&mut r.new, &mut r.remainder);
    let canon = HwpxEngine::text_of(r.new.clone(), &r.remainder, None);
    let out = HwpxEngine
        .export_with_files(&canon, &r.remainder, files)
        .map_err(|e| e.to_string())?;
    assert_eq!(
        hanji_hwpx::layout_problems(&out).unwrap(),
        Vec::<String>::new()
    );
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

/// The `<hp:pic …>…</hp:pic>` elements of section 0.
fn pics(parts: &[Part]) -> Vec<String> {
    let s = part(parts, "Contents/section0.xml");
    let mut out = vec![];
    let mut rest = s.as_str();
    while let Some(a) = rest.find("<hp:pic ") {
        let b = a + rest[a..].find("</hp:pic>").unwrap() + 9;
        out.push(rest[a..b].to_string());
        rest = &rest[b..];
    }
    out
}

/// Keep an export of `tb-img-03.hwpx` next to the corpus exports, so the
/// rhwp check (`validate/`) re-opens it too.
fn save(what: &str, parts: &[Part]) {
    let d = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("hwpx-corpus-out")
        .join("pictures-tb-img-03");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("ORIGINAL.hwpx"), corpus("tb-img-03.hwpx")).unwrap();
    std::fs::write(
        d.join(format!("{what}.hwpx")),
        package::write(parts).unwrap(),
    )
    .unwrap();
}

/// `tb-img-03.hwpx` with its picture's size fixed (크기 고정).
fn fixed_size() -> Vec<u8> {
    let mut parts = package::read(&corpus("tb-img-03.hwpx")).unwrap();
    let p = parts
        .iter_mut()
        .find(|p| p.name == "Contents/section0.xml")
        .unwrap();
    let s = String::from_utf8(p.data.clone()).unwrap();
    let at = s.find("<hp:pic ").unwrap();
    let (head, s) = s.split_at(at);
    let s = head.to_string()
        + &s.replacen(
            "heightRelTo=\"ABSOLUTE\" protect=\"0\"/>",
            "heightRelTo=\"ABSOLUTE\" protect=\"1\"/>",
            1,
        );
    p.data = s.into_bytes();
    package::write(&parts).unwrap()
}

#[test]
fn a_floating_picture_is_shown_at_its_anchor_and_kept() {
    let (text, rem) = open(&corpus("tb-img-03.hwpx"));
    assert!(
        text.contains("| ![그림입니다.&#13;&#10;원본 그림의 이름: 스크린샷 2026-03-20 155850.png&#13;&#10;원본 그림의 크기: 가로 579pixel, 세로 338pixel](BinData/image1.png){width=203.1pt height=166.5pt} |"),
        "{text}"
    );
    let (_, parts) = replace(&text, &rem, "\n<p/>\n", "\n표 아래 문단.\n").unwrap();
    let before = package::read(&HwpxEngine.export(&text, &rem).unwrap()).unwrap();
    assert_eq!(pics(&parts), pics(&before));
    assert!(package::get(&parts, "BinData/image1.png").is_some());
}

#[test]
fn a_resize_is_written_as_hancom_writes_it() {
    let (text, rem) = open(&corpus("tb-img-03.hwpx"));
    let (back, parts) = replace(&text, &rem, SIZE, "{width=283.5pt height=166.5pt}").unwrap();
    assert!(back.contains("{width=283.5pt height=166.5pt}"));
    save("resize", &parts);
    let x = &pics(&parts)[0];
    assert!(
        x.contains("<hp:sz width=\"28350\" widthRelTo=\"ABSOLUTE\" height=\"16650\""),
        "{x}"
    );
    assert!(
        x.contains("<hc:scaMatrix e1=\"0.652624\" e2=\"0\" e3=\"0\" e4=\"0\" e5=\"0.656028\""),
        "{x}"
    );
    assert!(
        x.contains("<hp:curSz width=\"28349\" height=\"16649\"/>"),
        "{x}"
    );
    assert!(x.contains("centerX=\"14175\" centerY=\"8325\""), "{x}");
    assert!(
        x.contains("<hp:orgSz width=\"43440\" height=\"25380\"/>"),
        "{x}"
    );
    assert!(x.contains("treatAsChar=\"0\""), "{x}");
}

#[test]
fn any_size_is_taken_as_hancom_has_no_ratio_lock() {
    let (text, rem) = open(&corpus("tb-img-03.hwpx"));
    let (back, _) = replace(&text, &rem, SIZE, "{width=100pt height=300pt}").unwrap();
    assert!(back.contains("{width=100pt height=300pt}"));
}

#[test]
fn a_fixed_size_is_refused_as_hancom_refuses_it() {
    let (text, rem) = open(&fixed_size());
    let e = replace(&text, &rem, SIZE, "{width=100pt height=100pt}").unwrap_err();
    assert!(e.contains("크기 고정"), "{e}");
    assert!(e.contains(SIZE), "{e}");
    let (back, _) = replace(&text, &rem, "\n<p/>\n", "\n표 아래 문단.\n").unwrap();
    assert!(back.contains(SIZE));
}

#[test]
fn alt_text_is_the_shape_comment() {
    let (text, rem) = open(&corpus("tb-img-03.hwpx"));
    let old = "![그림입니다.&#13;&#10;원본 그림의 이름: 스크린샷 2026-03-20 155850.png&#13;&#10;원본 그림의 크기: 가로 579pixel, 세로 338pixel]";
    let (back, parts) = replace(&text, &rem, old, "![분기별 매출 표 & 그래프&#10;2026년]").unwrap();
    save("alt", &parts);
    assert!(
        back.contains("![분기별 매출 표 & 그래프&#10;2026년](BinData/image1.png)"),
        "{back}"
    );
    let x = &pics(&parts)[0];
    assert!(
        x.contains("<hp:shapeComment>분기별 매출 표 &amp; 그래프\n2026년</hp:shapeComment>"),
        "{x}"
    );
    let (back, parts) = replace(&text, &rem, old, "![]").unwrap();
    assert!(back.contains("| ![](BinData/image1.png){width=203.1pt"));
    assert!(!pics(&parts)[0].contains("shapeComment"));
}

#[test]
fn deleting_the_last_picture_of_an_image_drops_the_image_and_its_item() {
    let (text, rem) = open(&corpus("tb-img-03.hwpx"));
    let line = text.lines().find(|l| l.contains("![")).unwrap();
    let pic = &line[2..line.len() - 5];
    assert!(pic.starts_with("![") && pic.ends_with(SIZE), "{pic}");
    let (back, parts) = replace(&text, &rem, pic, "").unwrap();
    assert!(!back.contains("!["));
    save("delete", &parts);
    assert!(package::get(&parts, "BinData/image1.png").is_none());
    let hpf = part(&parts, "Contents/content.hpf");
    assert!(!hpf.contains("image1"), "{hpf}");
    assert!(hpf.contains("<opf:item id=\"section0\""));
}

#[test]
fn a_new_picture_is_a_character_at_its_images_own_size_shrunk_to_the_text() {
    let (text, rem) = open(&corpus("tb-img-03.hwpx"));
    let (back, parts) = replace(&text, &rem, "\n<p/>\n", "\n![](BinData/image1.png)\n").unwrap();
    assert!(
        back.contains(&format!(
            "\n![{AUTO}](BinData/image1.png){{width=425.2pt height=248.4pt}}"
        )),
        "{back}"
    );
    save("new-in-line", &parts);
    let ps = pics(&parts);
    assert_eq!(ps.len(), 2);
    let x = &ps[1];
    assert!(x.contains("treatAsChar=\"1\""), "{x}");
    assert!(x.contains("binaryItemIDRef=\"image1\""), "{x}");
    assert!(
        x.contains("<hp:orgSz width=\"43440\" height=\"25380\"/>"),
        "{x}"
    );
    assert!(
        x.contains("<hp:sz width=\"42520\" widthRelTo=\"ABSOLUTE\" height=\"24840\""),
        "{x}"
    );
    assert!(
        x.contains("<hp:shapeComment>그림입니다.\n원본 그림의 이름: image1.png\n원본 그림의 크기: 가로 579pixel, 세로 338pixel</hp:shapeComment>"),
        "{x}"
    );
    let id = |x: &str| {
        x.split("id=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap()
            .to_string()
    };
    assert_ne!(id(&ps[0]), id(x));
    let hpf = part(&parts, "Contents/content.hpf");
    assert_eq!(hpf.matches("BinData/").count(), 1, "{hpf}");
}

#[test]
fn a_new_picture_in_a_cell_is_shrunk_to_the_cell() {
    let (text, rem) = open(&corpus("tb-img-03.hwpx"));
    let (back, _) = replace(
        &text,
        &rem,
        "pt} |  |\n|---|---|",
        "pt} | ![](BinData/image1.png) |\n|---|---|",
    )
    .unwrap();
    assert!(
        back.contains(&format!(
            "| ![{AUTO}](BinData/image1.png){{width=199.6pt height=116.6pt}} |"
        )),
        "{back}"
    );
}

#[test]
fn a_new_picture_from_a_host_file_adds_the_image_and_its_item() {
    let (text, rem) = open(&corpus("tb-img-03.hwpx"));
    let files = BTreeMap::from([("로고.png".to_string(), png(400, 200))]);
    let new = text.replacen("\n<p/>\n", "\n![회사 로고](로고.png)\n", 1);
    let r = rewrite_in(&DocumentModel, &rem, &text, &new, CAPS).unwrap();
    let out = HwpxEngine
        .export_with_files(&new, &r.remainder, &files)
        .unwrap_or_else(|e| panic!("{e}"));
    let (back, _) = open(&out);
    assert!(
        back.contains("![회사 로고](BinData/image2.png){width=300pt height=150pt}"),
        "{back}"
    );
    let parts = package::read(&out).unwrap();
    save("new-from-file", &parts);
    assert_eq!(
        package::get(&parts, "BinData/image2.png"),
        Some(&files["로고.png"][..])
    );
    let hpf = part(&parts, "Contents/content.hpf");
    assert!(
        hpf.contains("<opf:item id=\"image2\" href=\"BinData/image2.png\" media-type=\"image/png\" isEmbeded=\"1\"/>"),
        "{hpf}"
    );
    let x = &pics(&parts)[1];
    assert!(
        x.contains("<hp:shapeComment>회사 로고</hp:shapeComment>"),
        "{x}"
    );
    assert!(x.contains("binaryItemIDRef=\"image2\""), "{x}");
}

#[test]
fn the_same_bytes_reuse_the_image() {
    let (text, rem) = open(&corpus("tb-img-03.hwpx"));
    let same = package::get(&rem.parts, "BinData/image1.png")
        .unwrap()
        .to_vec();
    let files = BTreeMap::from([("again.png".to_string(), same)]);
    let new = text.replacen(
        "\n<p/>\n",
        "\n![](again.png){width=100pt height=58.4pt}\n",
        1,
    );
    let r = rewrite_in(&DocumentModel, &rem, &text, &new, CAPS).unwrap();
    let out = HwpxEngine
        .export_with_files(&new, &r.remainder, &files)
        .unwrap();
    let (back, _) = open(&out);
    assert!(
        back.contains("원본 그림의 이름: again.png&#10;원본 그림의 크기: 가로 579pixel, 세로 338pixel](BinData/image1.png){width=100pt height=58.4pt}"),
        "{back}"
    );
    assert!(package::get(&package::read(&out).unwrap(), "BinData/image2.png").is_none());
}

#[test]
fn a_new_picture_keeps_its_images_ratio() {
    let (text, rem) = open(&corpus("tb-img-03.hwpx"));
    let e = replace(
        &text,
        &rem,
        "\n<p/>\n",
        "\n![](BinData/image1.png){width=100pt height=100pt}\n",
    )
    .unwrap_err();
    assert!(
        e.contains("a new picture keeps its image's ratio (579 × 338 pixels)"),
        "{e}"
    );
    assert!(e.contains("{width=100pt height=58.4pt}"), "{e}");
}

#[test]
fn a_picture_from_a_file_nobody_handed_over_is_refused() {
    let (text, rem) = open(&corpus("tb-img-03.hwpx"));
    let e = replace(
        &text,
        &rem,
        "\n<p/>\n",
        "\n![](없는.png){width=10pt height=10pt}\n",
    )
    .unwrap_err();
    assert!(e.contains("neither one of this file's"), "{e}");
}

#[test]
fn a_new_image_for_a_picture_keeps_its_place_and_size() {
    let (text, rem) = open(&corpus("tb-img-03.hwpx"));
    let files = BTreeMap::from([("새 표.png".to_string(), png(400, 200))]);
    let new = text.replacen("](BinData/image1.png)", "](새 표.png)", 1);
    let r = rewrite_in(&DocumentModel, &rem, &text, &new, CAPS).unwrap();
    assert!(r.report.removed.is_empty(), "{:?}", r.report);
    let out = HwpxEngine
        .export_with_files(&new, &r.remainder, &files)
        .unwrap_or_else(|e| panic!("{e}"));
    let (back, _) = open(&out);
    assert!(
        back.contains(&format!("](BinData/image2.png){SIZE}")),
        "{back}"
    );
    let parts = package::read(&out).unwrap();
    save("new-image", &parts);
    let x = &pics(&parts)[0];
    assert!(x.contains("treatAsChar=\"0\""), "{x}");
    assert!(
        x.contains("<hp:orgSz width=\"30000\" height=\"15000\"/>"),
        "{x}"
    );
    assert!(
        x.contains("<hp:imgClip left=\"0\" right=\"30000\" top=\"0\" bottom=\"15000\"/>"),
        "{x}"
    );
    assert!(package::get(&parts, "BinData/image1.png").is_none());
    assert!(package::get(&parts, "BinData/image2.png").is_some());
}

#[test]
fn a_moved_picture_keeps_its_xml() {
    let (text, rem) = open(&corpus("fdi-2025q2.hwpx"));
    let line = text.lines().find(|l| l.contains("![")).unwrap();
    let a = line.find("![").unwrap();
    let b = a + line[a..].find("pt}").unwrap() + 3;
    let pic = &line[a..b];
    let anchor = "보도자료 {size=14pt}";
    assert_eq!(text.matches(anchor).count(), 1);
    let moved =
        text.replacen(pic, "", 1)
            .replacen(anchor, &format!("{pic}보도자료 {{size=14pt}}"), 1);
    let (back, parts) = write(&text, &rem, &moved, &BTreeMap::new()).unwrap();
    assert!(back.contains(&format!("{pic}보도자료")), "{back}");
    let before = package::read(&HwpxEngine.export(&text, &rem).unwrap()).unwrap();
    assert_eq!(pics(&parts)[0], pics(&before)[0]);
}

#[test]
fn pictures_in_other_corpus_files_round_trip() {
    for name in [
        "fdi-2025q2.hwpx",
        "field-multipara-clickhere.hwpx",
        "hy-002.hwpx",
        "issue1948_cross_para_fieldend.hwpx",
        "mel-001.hwpx",
    ] {
        let pkg = corpus(name);
        let raw = HwpxEngine.import(&pkg, &ImportOptions::RAW).unwrap();
        assert!(raw.text.contains("]("), "{name}: no picture shown");
        let out = HwpxEngine
            .export(&raw.text, &raw.remainder)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            HwpxEngine.import(&out, &ImportOptions::RAW).unwrap().text,
            raw.text,
            "{name}"
        );
        let norm = |parts: &[Part]| -> Vec<String> {
            pics(parts)
                .iter()
                .map(|x| hanji_package::xml::fragment(x).to_xml())
                .collect()
        };
        assert_eq!(
            norm(&package::read(&out).unwrap()),
            norm(&package::read(&pkg).unwrap()),
            "{name}"
        );
    }
}

#[test]
fn a_new_picture_from_a_host_file_shows_its_size_and_comment_before_export() {
    let (text, rem) = open(&corpus("tb-img-03.hwpx"));
    let comment = |w: u32, h: u32| {
        format!("그림입니다.&#10;원본 그림의 이름: 로고.png&#10;원본 그림의 크기: 가로 {w}pixel, 세로 {h}pixel")
    };
    for (w, h, size) in [
        (400, 100, "{width=300pt height=75pt}"),
        (2000, 1000, "{width=425.2pt height=212.6pt}"),
    ] {
        let files = BTreeMap::from([("로고.png".to_string(), png(w, h))]);
        let new = text.replacen("\n<p/>\n", "\n![](로고.png)\n", 1);
        let mut r = rewrite_in(&DocumentModel, &rem, &text, &new, CAPS).unwrap();
        HwpxEngine::complete_with_files(&mut r.new, &mut r.remainder, &files);
        let stored = HwpxEngine::text_of(r.new.clone(), &r.remainder, None);
        let shown = format!("\n![{}](로고.png){size}\n", comment(w, h));
        let out = HwpxEngine
            .export_with_files(&new, &r.remainder, &files)
            .unwrap_or_else(|e| panic!("{e}"));
        let (back, _) = open(&out);
        let back = back.replacen("](BinData/image2.png)", "](로고.png)", 1);
        assert!(
            back.contains(&shown),
            "{shown} not in the export's text\n{back}"
        );
        assert!(
            stored.contains(&shown),
            "{shown} not in the stored text\n{stored}"
        );
        assert_eq!(back, stored, "PutGet on the stored text");
        let again = HwpxEngine
            .export_with_files(&stored, &r.remainder, &files)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(again, out, "the stored size is the size the write gave");
    }

    let new = text.replacen("\n<p/>\n", "\n![](로고.png)\n", 1);
    let not_an_image = BTreeMap::from([("로고.png".to_string(), b"<svg/>".to_vec())]);
    for (files, refusal) in [
        (
            &not_an_image,
            "로고.png is not a PNG, JPEG, GIF or BMP image",
        ),
        (&BTreeMap::new(), "neither one of this file's"),
    ] {
        let mut r = rewrite_in(&DocumentModel, &rem, &text, &new, CAPS).unwrap();
        HwpxEngine::complete_with_files(&mut r.new, &mut r.remainder, files);
        let stored = HwpxEngine::text_of(r.new.clone(), &r.remainder, None);
        assert!(
            stored.contains("\n![](로고.png)\n"),
            "no image, no size: {stored}"
        );
        match HwpxEngine.export_with_files(&stored, &r.remainder, files) {
            Err(EngineError::Refused(m)) => assert!(m.contains(refusal), "{m}"),
            other => panic!("expected a refusal, got {:?}", other.map(|_| ())),
        }
    }
}
