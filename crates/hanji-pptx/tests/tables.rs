use hanji_core::edit::edit_in;
use hanji_core::{Capabilities, Engine, EngineError, ImportOptions, Imported, Part, Remainder};
use hanji_package::package;
use hanji_pptx::{PptxEngine, PptxModel};

const CAPS: Capabilities = Capabilities::NONE;

const SLIDE: &str = "ppt/slides/slide4.xml";

const TAG: &str = "<table id=\"s3\" name=\"Table 2\" box=\"72 144 576 144\" cols=\"192 192 192\" style=\"Medium Style 2 - Accent 1\" look=\"header-row banded-rows\">";

fn deck(name: &str) -> Vec<u8> {
    let path = format!("{}/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn import(pkg: &[u8]) -> Imported {
    PptxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"))
}

fn korean() -> Imported {
    import(&deck("korean-deck.pptx"))
}

fn exact(imp: &Imported, old: &str, new: &str) -> (String, Remainder) {
    let r = edit_in(&PptxModel, &imp.remainder, &imp.text, old, new, CAPS)
        .unwrap_or_else(|e| panic!("{old:?}: {e}"));
    assert!(
        r.report.refused.is_empty() && r.report.removed.is_empty(),
        "{:?}",
        r.report
    );
    (r.text, r.remainder)
}

fn export(text: &str, rem: &Remainder) -> (Vec<Part>, String) {
    let out = PptxEngine
        .export(text, rem)
        .unwrap_or_else(|e| panic!("{e}"));
    let back = import(&out).text;
    (package::read(&out).unwrap(), back)
}

fn xml(parts: &[Part], name: &str) -> String {
    String::from_utf8(package::get(parts, name).unwrap().to_vec()).unwrap()
}

fn table(text: &str) -> &str {
    let a = text.find("<table").unwrap();
    let b = text[a..].find("</table>").unwrap() + a + "</table>".len();
    &text[a..b]
}

fn frame(x: &str) -> &str {
    let a = x.find("<p:graphicFrame>").unwrap();
    let b = x[a..].find("</p:graphicFrame>").unwrap() + a;
    &x[a..b]
}

#[test]
fn a_table_reads_as_its_box_columns_style_and_rows() {
    let imp = korean();
    assert_eq!(
        table(&imp.text),
        format!("{TAG}\n| 분기 | 매출 | 증감 |\n|---|---|---|\n| 1분기 | 1,120 | +3% |\n| 2분기 | 1,180 | +5% |\n| 3분기 | 1,204 | +12% |\n</table>")
    );
    let (parts, back) = export(&imp.text, &imp.remainder);
    let before = package::read(&deck("korean-deck.pptx")).unwrap();
    assert_eq!(frame(&xml(&parts, SLIDE)), frame(&xml(&before, SLIDE)));
    assert_eq!(back, imp.text);
}

#[test]
fn an_added_row_copies_the_last_and_the_frame_grows() {
    let imp = korean();
    let (text, rem) = exact(
        &imp,
        "| 3분기 | 1,204 | +12% |\n",
        "| 3분기 | 1,204 | +12% |\n| 4분기 | 1,300 | +8% |\n",
    );
    let (parts, back) = export(&text, &rem);
    let f = frame(&xml(&parts, SLIDE)).to_string();
    assert_eq!(f.matches("<a:tr h=\"457200\">").count(), 5, "{f}");
    assert!(f.contains("<a:ext cx=\"7315200\" cy=\"2286000\"/>"), "{f}");
    assert!(
        f.contains("<a:t>4분기</a:t>") && f.contains("<a:t>+8%</a:t>"),
        "{f}"
    );
    assert!(back.contains("box=\"72 144 576 180\""), "{back}");
    assert!(back.contains("| 4분기 | 1,300 | +8% |\n</table>"), "{back}");
    let imp2 = import(&PptxEngine.export(&text, &rem).unwrap());
    let r = edit_in(
        &PptxModel,
        &imp2.remainder,
        &imp2.text,
        "| 4분기 | 1,300 | +8% |\n",
        "",
        CAPS,
    )
    .unwrap();
    let (parts, _) = export(&r.text, &r.remainder);
    assert!(frame(&xml(&parts, SLIDE)).contains("cy=\"1828800\""));
}

#[test]
fn an_added_column_copies_its_neighbour_and_the_frame_takes_the_columns_width() {
    let imp = korean();
    let t = table(&imp.text);
    let wider = t
        .replace(
            "box=\"72 144 576 144\" cols=\"192 192 192\"",
            "box=\"72 144 672 144\" cols=\"192 192 192 96\"",
        )
        .replace(
            "| 분기 | 매출 | 증감 |\n|---|---|---|",
            "| 분기 | 매출 | 증감 | 비고 |\n|---|---|---|---|",
        )
        .replace("| +3% |", "| +3% | 신규 |")
        .replace("| +5% |", "| +5% |  |")
        .replace("| +12% |", "| +12% | 최고 |");
    let (text, rem) = exact(&imp, t, &wider);
    let (parts, back) = export(&text, &rem);
    let f = frame(&xml(&parts, SLIDE)).to_string();
    assert!(f.contains("<a:gridCol w=\"2438400\"/><a:gridCol w=\"2438400\"/><a:gridCol w=\"2438400\"/><a:gridCol w=\"1219200\"/>"), "{f}");
    assert!(f.contains("<a:ext cx=\"8534400\" cy=\"1828800\"/>"), "{f}");
    assert!(f.contains("<a:t>비고</a:t>"), "{f}");
    assert_eq!(table(&back), wider);
    let imp2 = import(&PptxEngine.export(&text, &rem).unwrap());
    let r = edit_in(&PptxModel, &imp2.remainder, &imp2.text, &wider, t, CAPS).unwrap();
    let (parts, back) = export(&r.text, &r.remainder);
    assert!(frame(&xml(&parts, SLIDE)).contains("<a:ext cx=\"7315200\""));
    assert_eq!(table(&back), t);
}

#[test]
fn merges_style_options_and_cell_boxes_are_written() {
    let imp = korean();
    let t = table(&imp.text);
    let new = t
        .replace(
            "style=\"Medium Style 2 - Accent 1\" look=\"header-row banded-rows\"",
            "style=\"No Style, Table Grid\" look=\"header-row first-column\"",
        )
        .replace(
            "| 3분기 | 1,204 | +12% |",
            "| {fill=#FFF2CC} 합계 || {border-bottom=\"2pt solid #C00000\" valign=middle} +8% |",
        );
    let (text, rem) = exact(&imp, t, &new);
    let (parts, back) = export(&text, &rem);
    let f = frame(&xml(&parts, SLIDE)).to_string();
    assert!(f.contains("<a:tblPr firstRow=\"1\" firstCol=\"1\"><a:tableStyleId>{5940675A-B579-460E-94D1-54222C63F5DA}</a:tableStyleId>"), "{f}");
    assert!(f.contains("<a:tc gridSpan=\"2\">"), "{f}");
    assert!(f.contains("<a:tc hMerge=\"1\">"), "{f}");
    assert!(
        f.contains("<a:solidFill><a:srgbClr val=\"FFF2CC\"/></a:solidFill>"),
        "{f}"
    );
    assert!(f.contains("<a:tcPr anchor=\"ctr\"><a:lnB w=\"25400\" cap=\"flat\" cmpd=\"sng\" algn=\"ctr\"><a:solidFill><a:srgbClr val=\"C00000\"/></a:solidFill><a:prstDash val=\"solid\"/></a:lnB></a:tcPr>"), "{f}");
    assert_eq!(table(&back), new);
}

#[test]
fn cell_text_keeps_its_runs_and_takes_new_formatting() {
    let imp = korean();
    let (text, rem) = exact(
        &imp,
        "| 2분기 | 1,180 | +5% |",
        "| 2분기 | **1,180** | [+5%]{color=#C00000}<p/>전년 대비 |",
    );
    let (parts, back) = export(&text, &rem);
    let f = frame(&xml(&parts, SLIDE)).to_string();
    assert!(f.contains("<a:rPr b=\"1\"/><a:t>1,180</a:t>"), "{f}");
    assert!(f.contains("<a:srgbClr val=\"C00000\"/>"), "{f}");
    assert!(f.contains("<a:t>전년 대비</a:t>"), "{f}");
    assert!(
        back.contains("| 2분기 | **1,180** | +5% {color=#C00000}<p/>전년 대비 |"),
        "{back}"
    );
}

#[test]
fn a_new_table_takes_the_decks_default_style_and_a_name() {
    let imp = korean();
    let new = "<table box=\"72 360 288 60\" cols=\"144 144\" style=\"Medium Style 2 - Accent 1\" look=\"header-row\">\n| 항목 | 값 |\n|---|---|\n| 목표 | 1,500 |\n</table>\n";
    let at = format!("{}\n", table(&imp.text));
    let (text, rem) = exact(&imp, &at, &format!("{at}{new}"));
    let (parts, back) = export(&text, &rem);
    let x = xml(&parts, SLIDE);
    let second = &x[x.rfind("<p:graphicFrame>").unwrap()..];
    assert!(second.contains("name=\"Table "), "{second}");
    assert!(second.contains("<a:tblPr firstRow=\"1\"><a:tableStyleId>{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}</a:tableStyleId></a:tblPr><a:tblGrid><a:gridCol w=\"1828800\"/><a:gridCol w=\"1828800\"/></a:tblGrid><a:tr h=\"381000\">"), "{second}");
    assert!(second.contains("<a:t>1,500</a:t>"), "{second}");
    let k = back
        .find("</table>\n<table id=\"s")
        .expect("the new table follows the first");
    let rest = &back[k + "</table>\n".len()..];
    assert!(rest.contains("box=\"72 360 288 60\" cols=\"144 144\" style=\"Medium Style 2 - Accent 1\" look=\"header-row\">\n| 항목 | 값 |"), "{rest}");
}

#[test]
fn a_table_moves_and_is_deleted_whole() {
    let imp = korean();
    let (text, rem) = exact(&imp, "box=\"72 144 576 144\"", "box=\"36 180 576 144\"");
    let (parts, _) = export(&text, &rem);
    assert!(frame(&xml(&parts, SLIDE))
        .contains("<a:off x=\"457200\" y=\"2286000\"/><a:ext cx=\"7315200\" cy=\"1828800\"/>"));
    let whole = format!("{}\n", table(&imp.text));
    let r = edit_in(&PptxModel, &imp.remainder, &imp.text, &whole, "", CAPS).unwrap();
    assert!(r.report.refused.is_empty(), "{:?}", r.report);
    let (parts, back) = export(&r.text, &r.remainder);
    assert!(!xml(&parts, SLIDE).contains("<p:graphicFrame>"));
    assert!(!back.contains("<table"));
}

#[test]
fn what_a_table_cannot_be_is_refused() {
    let imp = korean();
    let t = table(&imp.text);
    let refused = |new: String| {
        let text = imp.text.replace(t, &new);
        match PptxEngine.export(&text, &imp.remainder) {
            Err(EngineError::Invalid(d)) => d
                .iter()
                .map(|x| x.message.clone())
                .collect::<Vec<_>>()
                .join("\n"),
            Err(e) => e.to_string(),
            Ok(_) => panic!("accepted: {new}"),
        }
    };
    let m = refused(t.replace("Medium Style 2 - Accent 1", "Medium 4"));
    assert!(m.contains("not a table style of this file"), "{m}");
    let m = refused(t.replace("id=\"s3\"", "id=\"s9\""));
    assert!(m.contains("not a table of this file"), "{m}");
    let m = refused(t.replace("cols=\"192 192 192\"", "cols=\"192 192 96\""));
    assert!(m.contains("the columns add up to"), "{m}");
    let m = refused(t.replace("| 1분기 |", "| {fill=gradient} 1분기 |"));
    assert!(!m.is_empty(), "{m}");
}
