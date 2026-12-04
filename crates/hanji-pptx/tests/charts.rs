use hanji_core::edit::edit_in;
use hanji_core::{Capabilities, Engine, ImportOptions, Imported, Part, Remainder};
use hanji_package::{chart, package, xml};
use hanji_pptx::{PptxEngine, PptxModel};

const CAPS: Capabilities = Capabilities::NONE;

const LINE: &str = "<chart id=\"s3\" name=\"Chart 2\" box=\"64 120 480 340\" type=column categories=\"Q1|Q2|Q3|Q4\" series=\"Revenue: 1.2|2.1|3.3|4.8; Cost: 1.8|2.0|2.4|2.9\"/>";

const CHART: &str = "ppt/charts/chart1.xml";
const BOOK: &str = "ppt/embeddings/Microsoft_Excel_Sheet1.xlsx";

fn deck(name: &str) -> Vec<u8> {
    let path = format!("{}/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn import(pkg: &[u8]) -> Imported {
    PptxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"))
}

fn pitch() -> Imported {
    import(&deck("audit/synth-modern-pitch.pptx"))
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

fn chart_of(parts: &[Part], name: &str) -> chart::Chart {
    let doc = xml::parse(package::get(parts, name).unwrap()).unwrap();
    chart::read(&doc.root).unwrap()
}

fn cells(parts: &[Part], book: &str) -> String {
    let inner = package::read(package::get(parts, book).unwrap()).unwrap();
    String::from_utf8(
        package::get(&inner, "xl/worksheets/sheet1.xml")
            .unwrap()
            .to_vec(),
    )
    .unwrap()
}

fn chart_line(text: &str) -> &str {
    text.lines().find(|l| l.starts_with("<chart")).unwrap()
}

#[test]
fn every_corpus_chart_shows_its_data_and_exports_unchanged() {
    for (name, line) in [
        ("audit/synth-modern-pitch.pptx", LINE),
        (
            "audit/synth-korean-report.pptx",
            "<chart id=\"s3\" name=\"Chart 2\" box=\"60 130 360 360\" type=doughnut categories=\"구독|라이선스|서비스\" series=\"비중: 0.55|0.3|0.15\"/>",
        ),
        (
            "shp-shapes.pptx",
            "<chart id=\"s3\" name=\"Chart 2\" box=\"37 276 301 154\" type=pie title=\"shapes[4]\" categories=\"1st Qtr|2nd Qtr|3rd Qtr|4th Qtr\" series=\"Sales: 8.2|3.2|1.4|1.2\"/>",
        ),
    ] {
        let bytes = deck(name);
        let imp = import(&bytes);
        assert_eq!(chart_line(&imp.text), line, "{name}");
        let (parts, back) = export(&imp.text, &imp.remainder);
        assert_eq!(back, imp.text, "{name}");
        let before = package::read(&bytes).unwrap();
        for p in parts.iter().filter(|p| p.name.contains("chart") || p.name.contains("embeddings")) {
            assert_eq!(Some(p.data.as_slice()), package::get(&before, &p.name), "{name}: {}", p.name);
        }
    }
}

#[test]
fn a_changed_value_writes_the_cache_and_the_embedded_cell() {
    let imp = pitch();
    let (text, rem) = exact(&imp, "Revenue: 1.2|2.1|", "Revenue: 1.2|9.75|");
    let (parts, back) = export(&text, &rem);
    assert_eq!(back, text);
    let c = chart_of(&parts, CHART);
    assert_eq!(c.series[0].values.points[1].as_deref(), Some("9.75"));
    assert!(cells(&parts, BOOK).contains("<c r=\"B3\" s=\"1\"><v>9.75</v></c>"));
}

#[test]
fn a_category_and_a_series_extend_the_references_and_the_sheet() {
    let imp = pitch();
    let (text, rem) = exact(
        &imp,
        "categories=\"Q1|Q2|Q3|Q4\" series=\"Revenue: 1.2|2.1|3.3|4.8; Cost: 1.8|2.0|2.4|2.9\"",
        "categories=\"Q1|Q2|Q3|Q4|Q5\" series=\"Revenue: 1.2|2.1|3.3|4.8|5.5; Cost: 1.8|2.0|2.4|2.9|3.1; 이익 (억): 0.1||0.3|0.4|0.5\"",
    );
    let (parts, back) = export(&text, &rem);
    assert_eq!(back, text);
    let c = chart_of(&parts, CHART);
    assert_eq!(c.series.len(), 3);
    assert_eq!(c.series[2].values.f.as_deref(), Some("Sheet1!$D$2:$D$6"));
    assert_eq!(
        c.series[0].categories.as_ref().unwrap().f.as_deref(),
        Some("Sheet1!$A$2:$A$6")
    );
    let sheet = cells(&parts, BOOK);
    assert!(sheet.contains("<dimension ref=\"A1:D6\"/>"), "{sheet}");
    assert!(!sheet.contains("r=\"D3\""), "a gap is no cell: {sheet}");
}

#[test]
fn a_deleted_series_shrinks_the_chart_and_the_sheet() {
    let imp = pitch();
    let (text, rem) = exact(&imp, "; Cost: 1.8|2.0|2.4|2.9", "");
    let (parts, back) = export(&text, &rem);
    assert_eq!(back, text);
    assert_eq!(chart_of(&parts, CHART).series.len(), 1);
    assert!(!cells(&parts, BOOK).contains("r=\"C2\""));
}

#[test]
fn type_title_and_box_change_as_written() {
    let imp = pitch();
    let (text, rem) = exact(
        &imp,
        "box=\"64 120 480 340\" type=column",
        "box=\"80 120 480 300\" type=stacked-bar title=\"분기별 실적\"",
    );
    let (parts, back) = export(&text, &rem);
    assert_eq!(back, text);
    let c = chart_of(&parts, CHART);
    assert_eq!(
        (c.ty.name(), c.title.as_deref()),
        ("stacked-bar", Some("분기별 실적"))
    );
    let (text, rem) = exact(
        &import(&package::write(&parts).unwrap()),
        " title=\"분기별 실적\"",
        "",
    );
    let (parts, _) = export(&text, &rem);
    assert_eq!(chart_of(&parts, CHART).title, None);
}

#[test]
fn a_new_chart_gets_its_parts_and_powerpoints_defaults() {
    let imp = pitch();
    let new = "<chart box=\"560 330 340 190\" type=pie title=\"지역별 비중\" categories=\"서울|부산, 대구|도쿄\" series=\"매출 비중: 55|30|15\"/>";
    let (text, rem) = exact(
        &imp,
        "<line id=\"s3\" name=\"Connector 2\"",
        &format!("{new}\n<line id=\"s3\" name=\"Connector 2\""),
    );
    let (parts, back) = export(&text, &rem);
    let shown = back
        .lines()
        .find(|l| l.contains("type=pie"))
        .expect("the new chart reads back");
    assert!(shown.ends_with(&new["<chart ".len()..]), "{shown}");
    assert!(shown.contains(" name=\"Chart "), "{shown}");
    let c = chart_of(&parts, "ppt/charts/chart2.xml");
    assert_eq!(c.series[0].values.points.len(), 3);
    for name in [
        "ppt/charts/_rels/chart2.xml.rels",
        "ppt/charts/style1.xml",
        "ppt/charts/colors1.xml",
    ] {
        assert!(package::get(&parts, name).is_some(), "{name}");
    }
    let sheet = cells(&parts, "ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx");
    assert!(sheet.contains("<dimension ref=\"A1:B4\"/>"), "{sheet}");
    let types = String::from_utf8(
        package::get(&parts, "[Content_Types].xml")
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(types.contains("/ppt/charts/chart2.xml"), "{types}");
    assert!(!types.contains(".rels\""), "{types}");
}

#[test]
fn a_chart_with_another_id_is_refused() {
    let imp = pitch();
    let r = edit_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        "<chart id=\"s3\" name=\"Chart 2\"",
        "<chart id=\"s9\" name=\"Chart 2\"",
        CAPS,
    );
    assert!(r.is_err() || !r.unwrap().report.refused.is_empty());
}
