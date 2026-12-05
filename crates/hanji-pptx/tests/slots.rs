use std::collections::BTreeMap;

use hanji_core::edit::{edit_in, rewrite_in};
use hanji_core::{
    Capabilities, Engine, EngineError, ImportOptions, Imported, Part, Remainder, TextModel,
};
use hanji_package::package;
use hanji_pptx::{PptxEngine, PptxModel};

const CAPS: Capabilities = Capabilities::NONE;
const POPULATED: &str = "ph-populated-placeholders.pptx";

fn deck(name: &str) -> Vec<u8> {
    let path = format!("{}/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn import(pkg: &[u8]) -> Imported {
    PptxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"))
}

fn canonical(text: &str, rem: &Remainder) -> String {
    let blocks = PptxModel
        .resolve(text, rem, CAPS)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .blocks;
    PptxEngine::text_of(blocks, rem, None)
}

fn rewrite(imp: &Imported, from: &str, to: &str) -> (String, Remainder) {
    assert!(imp.text.contains(from), "{from:?} not in\n{}", imp.text);
    let text = imp.text.replacen(from, to, 1);
    let r = rewrite_in(&PptxModel, &imp.remainder, &imp.text, &text, CAPS)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(r.report.refused.is_empty(), "{:?}", r.report);
    (r.text, r.remainder)
}

fn export(text: &str, rem: &Remainder) -> (Vec<Part>, String) {
    let out = PptxEngine
        .export(text, rem)
        .unwrap_or_else(|e| panic!("{e}"));
    (package::read(&out).unwrap(), import(&out).text)
}

fn putget(text: &str, rem: &Remainder) -> Vec<Part> {
    let (parts, back) = export(text, rem);
    let want = canonical(text, rem);
    if back != want {
        let d = back.lines().zip(want.lines()).find(|(a, b)| a != b);
        panic!("PutGet: first difference (read back, canonical): {d:?}");
    }
    parts
}

fn xml(parts: &[Part], name: &str) -> String {
    String::from_utf8(
        package::get(parts, name)
            .unwrap_or_else(|| panic!("no {name}"))
            .to_vec(),
    )
    .unwrap()
}

fn tree(parts: &[Part], name: &str) -> String {
    let x = xml(parts, name);
    let a = x.find("<p:spTree>").unwrap();
    let b = x.find("</p:spTree>").unwrap();
    x[a..b].to_string()
}

fn refused(imp: &Imported, from: &str, to: &str) -> String {
    assert!(imp.text.contains(from), "{from:?} not in\n{}", imp.text);
    let text = imp.text.replacen(from, to, 1);
    match PptxEngine.export(&text, &imp.remainder) {
        Err(EngineError::Invalid(d)) => d
            .iter()
            .map(|x| x.message.clone())
            .collect::<Vec<_>>()
            .join("\n"),
        Err(e) => e.to_string(),
        Ok(_) => panic!("accepted:\n{to}"),
    }
}

fn appended(imp: &Imported, slide: &str) -> String {
    format!("{}\n---\n\n{slide}", imp.text)
}

const PICTURE: &str =
    "::picture box=\"216 162 288 216\"::\n<picture src=\"media/image1.png\" crop=\"0 23.7 0 23.7\" alt=\"monty-truth.png\"/>\n";
const CLIPART: &str =
    "::clipart box=\"216 162 288 216\"::\n<picture src=\"media/image2.png\" crop=\"23.3 0 23.3 0\" alt=\"python-powered.png\"/>\n";
const TABLE: &str = "::table box=\"216 162 288 88\"::\n<table cols=\"144 144\" style=\"Medium Style 2 - Accent 1\" look=\"header-row banded-rows\">\n|  |  |\n|---|---|\n|  |  |\n|  |  |\n</table>\n";
const CHART: &str = "::chart box=\"216 162 288 216\"::\n<chart type=pie categories=\"1st Qtr|2nd Qtr|3rd Qtr|4th Qtr\" series=\"Sales: 8.2|3.2|1.4|1.2\"/>\n";

#[test]
fn a_slot_holding_a_picture_table_or_chart_shows_its_line_and_getput_holds() {
    for name in [POPULATED, "layouts.pptx"] {
        let pkg = deck(name);
        let imp = import(&pkg);
        assert_eq!(canonical(&imp.text, &imp.remainder), imp.text, "{name}");
        let out = PptxEngine.export(&imp.text, &imp.remainder).unwrap();
        let out = package::read(&out).unwrap();
        for p in package::read(&pkg).unwrap() {
            assert_eq!(
                package::get(&out, &p.name),
                Some(&p.data[..]),
                "{name}: {} changed",
                p.name
            );
        }
    }
    let imp = import(&deck(POPULATED));
    for form in [PICTURE, CLIPART, TABLE, CHART] {
        assert!(imp.text.contains(form), "{form}\n{}", imp.text);
    }
    assert!(
        imp.text.contains(
            "::diagram box=\"216 162 288 216\"::\n<diagram layout=AlternatingHexagons>\n-\n  -\n"
        ),
        "{}",
        imp.text
    );
    let layouts = import(&deck("layouts.pptx"));
    assert!(
        layouts
            .text
            .contains("::picture box=\"141 48 432 324\"::\n<picture src=\"media/"),
        "{}",
        layouts.text
    );
    assert!(!layouts.text.contains("<keep"), "{}", layouts.text);
}

#[test]
fn the_markers_box_moves_the_object_and_a_layout_box_stores_none() {
    let imp = import(&deck(POPULATED));
    let (text, rem) = rewrite(
        &imp,
        "::picture box=\"216 162 288 216\"::",
        "::picture box=\"216 162 144 108\"::",
    );
    let parts = putget(&text, &rem);
    let s1 = tree(&parts, "ppt/slides/slide1.xml");
    assert!(
        s1.contains("<p:spPr><a:xfrm><a:off x=\"2743200\" y=\"2057400\"/><a:ext cx=\"1828800\" cy=\"1371600\"/></a:xfrm></p:spPr>"),
        "{s1}"
    );
    assert!(
        s1.contains("<p:ph type=\"pic\" sz=\"quarter\" idx=\"10\"/>"),
        "{s1}"
    );
    let moved = import(&package::write(&parts).unwrap());
    let (text, rem) = rewrite(
        &moved,
        "::picture box=\"216 162 144 108\"::",
        "::picture box=\"216 162 288 216\"::",
    );
    let (parts, _) = export(&text, &rem);
    assert!(tree(&parts, "ppt/slides/slide1.xml").contains("<p:spPr/>"));

    let (text, rem) = rewrite(
        &imp,
        "::chart box=\"216 162 288 216\"::",
        "::chart box=\"72 162 288 216\"::",
    );
    let parts = putget(&text, &rem);
    assert!(tree(&parts, "ppt/slides/slide4.xml")
        .contains("<p:xfrm><a:off x=\"914400\" y=\"2057400\"/><a:ext cx=\"3657600\" cy=\"2743200\"/></p:xfrm>"));

    let (text, rem) = rewrite(
        &imp,
        "::table box=\"216 162 288 88\"::",
        "::table box=\"36 162 288 88\"::",
    );
    let parts = putget(&text, &rem);
    let s3 = tree(&parts, "ppt/slides/slide3.xml");
    assert!(
        s3.contains("<p:xfrm><a:off x=\"457200\" y=\"2057400\"/><a:ext cx=\"3657600\" cy=\"1112520\"/></p:xfrm>"),
        "{s3}"
    );
}

#[test]
fn a_slot_pictures_src_alt_crop_and_mask_are_written_as_a_free_pictures() {
    let imp = import(&deck(POPULATED));
    let (text, rem) = rewrite(
        &imp,
        "<picture src=\"media/image2.png\" crop=\"23.3 0 23.3 0\" alt=\"python-powered.png\"/>",
        "<picture src=\"media/image1.png\" crop=\"10 0 10 0\" mask=\"ellipse\" alt=\"파이썬\"/>",
    );
    let parts = putget(&text, &rem);
    let s2 = tree(&parts, "ppt/slides/slide2.xml");
    for want in [
        "descr=\"파이썬\"",
        "<a:srcRect l=\"10000\" r=\"10000\"/>",
        "<p:spPr><a:prstGeom prst=\"ellipse\"><a:avLst/></a:prstGeom></p:spPr>",
        "<p:ph type=\"clipArt\" sz=\"quarter\" idx=\"10\"/>",
    ] {
        assert!(s2.contains(want), "{want}\n{s2}");
    }
    let rels = xml(&parts, "ppt/slides/_rels/slide2.xml.rels");
    assert!(
        rels.contains("../media/image1.png") && !rels.contains("image2.png"),
        "{rels}"
    );
    assert!(package::get(&parts, "ppt/media/image2.png").is_none());
}

#[test]
fn a_slot_tables_cells_and_rows_and_a_slot_charts_data_are_written_as_free_ones() {
    let imp = import(&deck(POPULATED));
    let (text, rem) = rewrite(
        &imp,
        "|  |  |\n|---|---|\n|  |  |\n|  |  |\n</table>",
        "| 지역 | 매출 |\n|---|---|\n| 서울 | 120 |\n| 부산 | 95 |\n| 대구 | 80 |\n</table>",
    );
    let (parts, back) = export(&text, &rem);
    assert!(
        back.contains("::table box=\"216 162 288 117\"::\n<table cols=\"144 144\""),
        "{back}"
    );
    let s3 = tree(&parts, "ppt/slides/slide3.xml");
    assert!(
        s3.contains("<a:t>부산</a:t>") && s3.contains("<a:t>80</a:t>"),
        "{s3}"
    );
    assert_eq!(s3.matches("<a:tr ").count(), 4, "{s3}");
    assert!(
        s3.contains("<p:ph type=\"tbl\" sz=\"quarter\" idx=\"10\"/>"),
        "{s3}"
    );
    assert!(
        s3.contains("<a:ext cx=\"3657600\" cy=\"1483360\"/>"),
        "the frame grows by the row: {s3}"
    );

    let (text, rem) = rewrite(
        &imp,
        "<chart type=pie categories=\"1st Qtr|2nd Qtr|3rd Qtr|4th Qtr\" series=\"Sales: 8.2|3.2|1.4|1.2\"/>",
        "<chart type=doughnut title=\"분기별 매출\" categories=\"1st Qtr|2nd Qtr|3rd Qtr|4th Qtr\" series=\"Sales: 9.5|3.2|1.4|1.2\"/>",
    );
    let parts = putget(&text, &rem);
    let c = xml(&parts, "ppt/charts/chart1.xml");
    assert!(
        c.contains("<c:doughnutChart>") && c.contains("<c:v>9.5</c:v>"),
        "{c}"
    );
    assert!(c.contains("분기별 매출"), "{c}");
    assert!(tree(&parts, "ppt/slides/slide4.xml")
        .contains("<p:ph type=\"chart\" sz=\"quarter\" idx=\"10\"/>"));
}

#[test]
fn deleting_a_slot_object_leaves_its_empty_placeholder_last_as_powerpoint_does() {
    let imp = import(&deck(POPULATED));
    let (text, rem) = rewrite(&imp, PICTURE, "");
    let parts = putget(&text, &rem);
    let s1 = tree(&parts, "ppt/slides/slide1.xml");
    assert!(!s1.contains("<p:pic>"), "{s1}");
    assert!(
        s1.ends_with("<p:sp><p:nvSpPr><p:cNvPr id=\"4\" name=\"Picture Placeholder 3\"/><p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr><p:nvPr><p:ph type=\"pic\" sz=\"quarter\" idx=\"10\"/></p:nvPr></p:nvSpPr><p:spPr/></p:sp>"),
        "{s1}"
    );
    assert!(package::get(&parts, "ppt/media/image1.png").is_none());
    assert!(!xml(&parts, "ppt/slides/_rels/slide1.xml.rels").contains("image"));

    let emptied = import(&package::write(&parts).unwrap());
    assert!(!emptied.text.contains("::picture"), "{}", emptied.text);
    let (text, rem) = rewrite(
        &emptied,
        "layout: 7_Custom Layout\n",
        "layout: 7_Custom Layout\n::picture::\n<picture src=\"media/image2.png\"/>\n",
    );
    let (parts, back) = export(&text, &rem);
    let s1 = tree(&parts, "ppt/slides/slide1.xml");
    assert_eq!(
        s1.matches("<p:ph ").count(),
        1,
        "the picture fills the placeholder: {s1}"
    );
    assert!(
        s1.contains("<p:pic><p:nvPicPr><p:cNvPr id=\"5\" name=\"Picture Placeholder 4\"/><p:cNvPicPr><a:picLocks noGrp=\"1\"/></p:cNvPicPr><p:nvPr><p:ph type=\"pic\" sz=\"quarter\" idx=\"10\"/></p:nvPr></p:nvPicPr>"),
        "{s1}"
    );
    assert!(
        back.contains("::picture box=\"216 162 288 216\"::\n<picture src=\"media/image2.png\" crop=\"23.3 0 23.3 0\"/>"),
        "{back}"
    );

    let (text, rem) = rewrite(&imp, TABLE, "");
    let parts = putget(&text, &rem);
    let s3 = tree(&parts, "ppt/slides/slide3.xml");
    assert!(
        s3.ends_with("<p:nvPr><p:ph type=\"tbl\" sz=\"quarter\" idx=\"10\"/></p:nvPr></p:nvSpPr><p:spPr/></p:sp>"),
        "{s3}"
    );
    assert!(s3.contains("name=\"Table Placeholder 3\""), "{s3}");

    let (text, rem) = rewrite(&imp, CHART, "");
    let parts = putget(&text, &rem);
    assert!(tree(&parts, "ppt/slides/slide4.xml").contains("name=\"Chart Placeholder 3\""));
    assert!(package::get(&parts, "ppt/charts/chart1.xml").is_none());
}

#[test]
fn a_picture_in_a_content_slot_comes_in_at_its_size_centred_and_leaves_an_empty_text_body() {
    let imp = import(&deck(POPULATED));
    let body = "::body box=\"216 162 288 216\" font=Calibri size=32pt color=tx1::\n- Content\n";
    let (text, rem) = rewrite(
        &imp,
        body,
        "::body::\n<picture src=\"media/image1.png\" alt=\"몬티\"/>\n",
    );
    let (parts, back) = export(&text, &rem);
    let s6 = tree(&parts, "ppt/slides/slide6.xml");
    assert!(
        !s6.contains("<p:sp>"),
        "the picture takes the placeholder's place: {s6}"
    );
    assert!(
        s6.contains("<p:cNvPr id=\"3\" name=\"Content Placeholder 2\" descr=\"몬티\"/><p:cNvPicPr><a:picLocks noGrp=\"1\"/></p:cNvPicPr><p:nvPr><p:ph sz=\"quarter\" idx=\"10\"/></p:nvPr>"),
        "{s6}"
    );
    assert!(
        s6.contains("<p:spPr><a:xfrm><a:off x=\"3857625\" y=\"2409825\"/><a:ext cx=\"1428750\" cy=\"2038350\"/></a:xfrm></p:spPr>"),
        "150 × 214 px at 96 dpi, centred in the slot: {s6}"
    );
    assert!(
        back.contains("<picture src=\"media/image1.png\" alt=\"몬티\"/>"),
        "{back}"
    );

    let filled = import(&package::write(&parts).unwrap());
    let at = filled.text.find("::body box=").unwrap();
    let marker = &filled.text[at..at + filled.text[at..].find('\n').unwrap() + 1];
    let (text, rem) = rewrite(
        &filled,
        &format!("{marker}<picture src=\"media/image1.png\" alt=\"몬티\"/>\n"),
        "",
    );
    let (parts, _) = export(&text, &rem);
    let s6 = tree(&parts, "ppt/slides/slide6.xml");
    assert!(
        s6.ends_with("<p:nvPr><p:ph sz=\"quarter\" idx=\"10\"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr/></a:p></p:txBody></p:sp>"),
        "{s6}"
    );
    assert!(s6.contains("name=\"Content Placeholder 3\""), "{s6}");
}

#[test]
fn a_new_object_fills_an_empty_slot_of_its_kind() {
    let imp = import(&deck(POPULATED));
    let text = appended(
        &imp,
        "layout: 7_Custom Layout\n::picture::\n<picture src=\"media/image2.png\" alt=\"로고\"/>\n\n---\n\nlayout: 3_Custom Layout\n::table::\n<table cols=\"144 144\" style=\"Medium Style 2 - Accent 1\" look=\"header-row\">\n| 항목 | 값 |\n|---|---|\n| 목표 | 1,500 |\n</table>\n\n---\n\nlayout: 2_Custom Layout\n::chart box=\"216 162 288 216\"::\n<chart type=column title=\"분기별 매출\" categories=\"1분기|2분기\" series=\"국내: 12.4|13.1\"/>\n",
    );
    let r = rewrite_in(&PptxModel, &imp.remainder, &imp.text, &text, CAPS).unwrap();
    let (parts, back) = export(&r.text, &r.remainder);
    let s10 = tree(&parts, "ppt/slides/slide10.xml");
    assert!(
        s10.contains("<p:pic><p:nvPicPr><p:cNvPr id=\"2\" name=\"Picture Placeholder 1\" descr=\"로고\"/><p:cNvPicPr><a:picLocks noGrp=\"1\"/></p:cNvPicPr><p:nvPr><p:ph type=\"pic\" sz=\"quarter\" idx=\"10\"/></p:nvPr></p:nvPicPr>"),
        "{s10}"
    );
    assert!(
        s10.contains("<a:srcRect l=\"23333\" r=\"23333\"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr/></p:pic>"),
        "cropped to fill the slot, no box of its own: {s10}"
    );
    assert!(
        back.contains("layout: 7_Custom Layout\n::picture box=\"216 162 288 216\"::\n<picture src=\"media/image2.png\" crop=\"23.3 0 23.3 0\" alt=\"로고\"/>"),
        "{back}"
    );
    let s11 = tree(&parts, "ppt/slides/slide11.xml");
    assert!(
        s11.contains("<p:cNvPr id=\"2\" name=\"Table Placeholder 1\"/><p:cNvGraphicFramePr><a:graphicFrameLocks noGrp=\"1\"/></p:cNvGraphicFramePr><p:nvPr><p:ph type=\"tbl\" sz=\"quarter\" idx=\"10\"/></p:nvPr>"),
        "{s11}"
    );
    assert!(
        s11.contains("<p:xfrm><a:off x=\"2743200\" y=\"2057400\"/><a:ext cx=\"3657600\" cy=\"741680\"/></p:xfrm>"),
        "the slot's place, the columns' width, PowerPoint's rows: {s11}"
    );
    assert!(
        back.contains("::table box=\"216 162 288 58\"::\n<table cols=\"144 144\""),
        "{back}"
    );
    let s12 = tree(&parts, "ppt/slides/slide12.xml");
    assert!(
        s12.contains("name=\"Chart Placeholder 1\"/><p:cNvGraphicFramePr><a:graphicFrameLocks noGrp=\"1\"/></p:cNvGraphicFramePr><p:nvPr><p:ph type=\"chart\" sz=\"quarter\" idx=\"10\"/></p:nvPr>"),
        "{s12}"
    );
    assert!(package::get(&parts, "ppt/charts/chart2.xml").is_some());
    assert!(
        back.contains("::chart box=\"216 162 288 216\"::\n<chart type=column title=\"분기별 매출\" categories=\"1분기|2분기\" series=\"국내: 12.4|13.1\"/>"),
        "{back}"
    );
}

#[test]
fn an_object_written_into_an_empty_slot_reads_back_with_its_box_before_export() {
    let imp = import(&deck(POPULATED));
    let text = appended(
        &imp,
        "layout: 7_Custom Layout\n::picture::\n<picture src=\"media/image2.png\" alt=\"로고\"/>\n\n---\n\nlayout: 3_Custom Layout\n::table::\n<table cols=\"144 144\" style=\"Medium Style 2 - Accent 1\" look=\"header-row\">\n| 항목 | 값 |\n|---|---|\n| 목표 | 1,500 |\n</table>\n\n---\n\nlayout: 2_Custom Layout\n::chart::\n<chart type=column categories=\"1분기|2분기\" series=\"국내: 12.4|13.1\"/>\n",
    );
    let r = rewrite_in(&PptxModel, &imp.remainder, &imp.text, &text, CAPS).unwrap();
    let stored = PptxEngine::text_of(r.new.clone(), &r.remainder, None);
    for shown in [
        "::picture box=\"216 162 288 216\"::\n<picture src=\"media/image2.png\" crop=\"23.3 0 23.3 0\" alt=\"로고\"/>",
        "::table box=\"216 162 288 58\"::\n<table cols=\"144 144\"",
        "::chart box=\"216 162 288 216\"::\n<chart type=column",
    ] {
        assert!(stored.contains(shown), "{shown:?} not in\n{stored}");
    }
    let (parts, back) = export(&stored, &r.remainder);
    assert_eq!(back, stored, "PutGet on the stored text");
    assert!(
        tree(&parts, "ppt/slides/slide10.xml").contains("<a:srcRect l=\"23333\" r=\"23333\"/>"),
        "the crop the write gives, not the one the text rounds"
    );
    assert!(
        tree(&parts, "ppt/slides/slide11.xml")
            .contains("<a:off x=\"2743200\" y=\"2057400\"/><a:ext cx=\"3657600\" cy=\"741680\"/>"),
        "PowerPoint's rows"
    );

    let imp = import(&deck("korean-deck.pptx"));
    let from = "감사합니다";
    let to = "감사합니다\n::body::\n<chart type=pie categories=\"국내|해외\" series=\"매출: 12.4|4.1\"/>";
    let r = edit_in(&PptxModel, &imp.remainder, &imp.text, from, to, CAPS).unwrap();
    let stored = PptxEngine::text_of(r.new.clone(), &r.remainder, None);
    assert!(
        stored.contains("::body box=\"36 126 648 356\"::\n<chart type=pie"),
        "{stored}"
    );
    assert_eq!(export(&stored, &r.remainder).1, stored, "PutGet");

    let body = "::body box=\"216 162 288 216\" font=Calibri size=32pt color=tx1::\n- Content\n";
    let imp = import(&deck(POPULATED));
    let text = imp.text.replacen(
        body,
        "::body::\n<picture src=\"media/image1.png\" alt=\"몬티\"/>\n",
        1,
    );
    let r = rewrite_in(&PptxModel, &imp.remainder, &imp.text, &text, CAPS).unwrap();
    let stored = PptxEngine::text_of(r.new.clone(), &r.remainder, None);
    assert!(
        stored.contains("<picture src=\"media/image1.png\" alt=\"몬티\"/>"),
        "{stored}"
    );
    let (parts, back) = export(&stored, &r.remainder);
    assert_eq!(back, stored, "PutGet");
    assert!(
        tree(&parts, "ppt/slides/slide6.xml")
            .contains("<a:off x=\"3857625\" y=\"2409825\"/><a:ext cx=\"1428750\" cy=\"2038350\"/>"),
        "centred exactly"
    );
}

/// A 4 × 1 PNG.
const WIDE_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0xf9, 0x3c, 0x0f,
    0xcd, 0x00, 0x00, 0x00, 0x0f, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
    0x1f, 0x19, 0x03, 0x00, 0x43, 0xcd, 0x07, 0xf9, 0x5f, 0x10, 0xfc, 0x5c, 0x00, 0x00, 0x00, 0x00,
    0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

#[test]
fn a_picture_from_a_host_file_in_an_empty_slot_reads_back_with_its_box_and_crop_before_export() {
    let files = BTreeMap::from([("logo.png".to_string(), WIDE_PNG.to_vec())]);
    let model = PptxModel::with_files(&files);
    let cases = [
        (
            import(&deck("korean-deck.pptx")),
            None,
            "::body box=\"359 304 3 1\"::\n<picture src=\"logo.png\" alt=\"로고\"/>",
            "<a:off x=\"4552950\" y=\"3858419\"/><a:ext cx=\"38100\" cy=\"9525\"/>",
            "media/image2.png",
        ),
        (
            import(&deck(POPULATED)),
            Some("layout: 7_Custom Layout\n::picture::\n<picture src=\"logo.png\" alt=\"로고\"/>\n"),
            "::picture box=\"216 162 288 216\"::\n<picture src=\"logo.png\" crop=\"33.3 0 33.3 0\" alt=\"로고\"/>",
            "<a:srcRect l=\"33333\" r=\"33333\"/>",
            "media/image3.png",
        ),
    ];
    for (imp, slide, shown, exact, media) in cases {
        let text = match slide {
            Some(s) => appended(&imp, s),
            None => imp.text.replacen(
                "감사합니다",
                "감사합니다\n::body::\n<picture src=\"logo.png\" alt=\"로고\"/>",
                1,
            ),
        };
        let r = rewrite_in(&model, &imp.remainder, &imp.text, &text, CAPS).unwrap();
        let stored = PptxEngine::text_of(r.new.clone(), &r.remainder, None);
        let out = PptxEngine
            .export_with_files(&r.text, &r.remainder, &files)
            .unwrap_or_else(|e| panic!("{e}"));
        let back = import(&out)
            .text
            .replacen(&format!("src=\"{media}\""), "src=\"logo.png\"", 1);
        assert!(
            back.contains(shown),
            "{shown:?} not in the export's text\n{back}"
        );
        assert!(
            package::read(&out)
                .unwrap()
                .iter()
                .any(|p| String::from_utf8_lossy(&p.data).contains(exact)),
            "{exact:?} not written"
        );
        assert!(
            stored.contains(shown),
            "{shown:?} not in the stored text\n{stored}"
        );
        assert_eq!(back, stored, "PutGet on the stored text");
        let again = PptxEngine
            .export_with_files(&stored, &r.remainder, &files)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            again, out,
            "the stored text keeps the write's exact box and crop"
        );
    }

    let imp = import(&deck("korean-deck.pptx"));
    let text = imp.text.replacen(
        "감사합니다",
        "감사합니다\n::body::\n<picture src=\"logo.png\"/>",
        1,
    );
    let not_an_image = BTreeMap::from([("logo.png".to_string(), b"<svg/>".to_vec())]);
    for (files, refusal) in [
        (
            &not_an_image,
            "logo.png is not a PNG, JPEG, GIF or BMP image",
        ),
        (
            &BTreeMap::new(),
            "src=\"logo.png\" is neither an image of this file",
        ),
    ] {
        let model = PptxModel::with_files(files);
        let r = rewrite_in(&model, &imp.remainder, &imp.text, &text, CAPS).unwrap();
        let stored = PptxEngine::text_of(r.new.clone(), &r.remainder, None);
        assert!(
            stored.contains("::body::\n<picture src=\"logo.png\"/>"),
            "no image, no box: {stored}"
        );
        match PptxEngine.export_with_files(&stored, &r.remainder, files) {
            Err(EngineError::Refused(m)) => assert!(m.contains(refusal), "{m}"),
            other => panic!("expected a refusal, got {:?}", other.map(|_| ())),
        }
    }
}

#[test]
fn what_powerpoint_refuses_in_a_slot_is_refused_with_the_reason() {
    let imp = import(&deck(POPULATED));
    let end = imp.text.clone();
    let new_slide = |slide: &str| appended(&imp, slide);
    let cases = [
        (
            new_slide("layout: 2_Custom Layout\n::chart::\n<picture src=\"media/image1.png\"/>\n"),
            "::chart:: is a chart slot, which does not take a picture",
        ),
        (
            new_slide("layout: 7_Custom Layout\n::picture::\n<table cols=\"144\">\n| a |\n|---|\n</table>\n"),
            "::picture:: is a picture slot, which does not take a table",
        ),
        (
            new_slide("layout: 3_Custom Layout\n::table::\n<chart type=pie categories=\"a\" series=\"s: 1\"/>\n"),
            "::table:: is a table slot, which does not take a chart",
        ),
        (
            new_slide("layout: 1_Custom Layout\n::body::\n<picture src=\"media/image1.png\"/>\n"),
            "::body:: is a text slot, which does not take a picture",
        ),
        (
            new_slide("layout: 7_Custom Layout\n::picture::\n<picture src=\"/Users/me/photo.png\"/>\n"),
            "is neither an image of this file",
        ),
        (
            new_slide("layout: 7_Custom Layout\n::picture::\n사진 설명\n"),
            "::picture:: is a picture slot, which takes no text",
        ),
    ];
    for (text, want) in cases {
        let got = match PptxEngine.export(&text, &imp.remainder) {
            Err(e) => e.to_string(),
            Ok(_) => panic!("accepted: {want}"),
        };
        assert!(got.contains(want), "{want}\n{got}");
    }
    let line =
        "<picture src=\"media/image1.png\" crop=\"0 23.7 0 23.7\" alt=\"monty-truth.png\"/>\n";
    for (to, want) in [
        (
            format!("{line}사진 설명\n"),
            "::picture:: holds a picture, so it has no text",
        ),
        (
            format!("{line}<picture src=\"media/image2.png\"/>\n"),
            "::picture:: already holds a picture, and a slot holds one object",
        ),
        (
            line.replace(
                "<picture ",
                "<picture id=\"s3\" name=\"Picture Placeholder 2\" ",
            ),
            "the picture in ::picture:: has no id or name",
        ),
        (
            line.replace("<picture ", "<picture box=\"216 162 288 216\" "),
            "the picture in ::picture:: takes its slot's box",
        ),
    ] {
        let m = refused(&imp, line, &to);
        assert!(m.contains(want), "{want}\n{m}");
    }
    let m = refused(
        &imp,
        "- Body text\n",
        "- Body text\n<picture src=\"media/image1.png\"/>\n",
    );
    assert!(
        m.contains("::body:: holds text, and a slot holds its text or one object, not both"),
        "{m}"
    );
    assert_eq!(end, imp.text);
}

#[test]
fn what_the_free_forms_keep_stays_a_slot_holding_its_keep() {
    let pkg = deck(POPULATED);
    let mut parts = package::read(&pkg).unwrap();
    let p = parts
        .iter_mut()
        .find(|p| p.name == "ppt/slides/slide1.xml")
        .unwrap();
    let x = String::from_utf8(p.data.clone()).unwrap().replacen(
        "<a:ext uri=\"{28A0092B-C50C-407E-A947-70E740481C1C}\">",
        "<a:ext uri=\"{BEBA8EAE-BF5A-486C-A8C5-ECC9F3942E4B}\"><a14:imgProps xmlns:a14=\"http://schemas.microsoft.com/office/drawing/2010/main\"><a14:imgLayer r:embed=\"rId2\"/></a14:imgProps></a:ext><a:ext uri=\"{28A0092B-C50C-407E-A947-70E740481C1C}\">",
        1,
    );
    p.data = x.into_bytes();
    let pkg = package::write(&parts).unwrap();
    let imp = import(&pkg);
    assert!(
        imp.text
            .contains("::picture box=\"216 162 288 216\"::\n<keep id=\"k"),
        "{}",
        imp.text
    );
    let out = PptxEngine.export(&imp.text, &imp.remainder).unwrap();
    assert_eq!(
        xml(&package::read(&out).unwrap(), "ppt/slides/slide1.xml"),
        xml(&package::read(&pkg).unwrap(), "ppt/slides/slide1.xml")
    );
}
