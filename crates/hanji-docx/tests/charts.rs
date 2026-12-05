use hanji_core::edit::rewrite_in;
use hanji_core::{edit, Capabilities, DocumentModel, Engine, ImportOptions, Part, Remainder};
use hanji_docx::{DocxEngine, ExportOptions, History, Reviewer};
use hanji_package::{chart, opc, package, xml};

const CAPS: Capabilities = Capabilities::DOCUMENT;

const LOAD: &str = "<chart width=347.6pt height=202.8pt type=pie title=\"A Chart\" categories=\"1st Qtr|2nd Qtr|3rd Qtr|4th Qtr\" series=\"Sales: 8.1999999999999993|3.2|1.4|1.2\"/>";
const WORD: &str = "<chart width=432pt height=252pt type=column title=\"This is the chart title\" categories=\"Category 1|Category 2|Category 3|Category 4\" series=\"Series 1: 4.3|2.5|3.5|4.5; Series 2: 2.4|4.4000000000000004|1.8|2.8; Series 3: 2|2|3|5\"/>";
const CHART: &str = "word/charts/chart1.xml";
const BOOK: &str = "word/embeddings/Microsoft_Excel_Worksheet.xlsx";
const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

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

fn write(text: &str, rem: &Remainder, new_text: &str) -> Result<(String, Vec<Part>), String> {
    let mut r = rewrite_in(&DocumentModel, rem, text, new_text, CAPS).map_err(|e| e.to_string())?;
    assert!(r.report.refused.is_empty(), "{:?}", r.report);
    DocxEngine::complete(&mut r.new, &mut r.remainder);
    let canon = DocxEngine::text_of(r.new.clone(), &r.remainder, None);
    let out = DocxEngine
        .export(&canon, &r.remainder)
        .map_err(|e| e.to_string())?;
    let (back, _) = open(&out);
    assert_eq!(back, canon, "PutGet");
    Ok((canon, package::read(&out).unwrap()))
}

fn replace(text: &str, rem: &Remainder, old: &str, new: &str) -> (String, Vec<Part>) {
    assert_eq!(text.matches(old).count(), 1, "{old:?} is not unique");
    write(text, rem, &text.replacen(old, new, 1)).unwrap_or_else(|e| panic!("{e}"))
}

fn refusal(text: &str, rem: &Remainder, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old:?} is not unique");
    match write(text, rem, &text.replacen(old, new, 1)) {
        Ok(_) => panic!("{new:?} was not refused"),
        Err(e) => e,
    }
}

fn get<'a>(parts: &'a [Part], name: &str) -> &'a [u8] {
    package::get(parts, name).unwrap_or_else(|| panic!("no {name}"))
}

fn text_of(parts: &[Part], name: &str) -> String {
    String::from_utf8(get(parts, name).to_vec()).unwrap()
}

fn chart_of(parts: &[Part], name: &str) -> chart::Chart {
    chart::read(&xml::parse(get(parts, name)).unwrap().root).unwrap()
}

fn sheet(parts: &[Part], book: &str) -> String {
    let inner = package::read(get(parts, book)).unwrap();
    text_of(&inner, "xl/worksheets/sheet1.xml")
}

fn chart_line(text: &str) -> &str {
    text.lines().find(|l| l.starts_with("<chart")).unwrap()
}

fn with_document(pkg: &[u8], f: impl Fn(&str) -> String) -> Vec<u8> {
    let mut parts = package::read(pkg).unwrap();
    for p in &mut parts {
        if p.name == "word/document.xml" {
            p.data = f(&String::from_utf8(p.data.clone()).unwrap()).into_bytes();
        }
    }
    package::write(&parts).unwrap()
}

fn part(name: &str, data: &str) -> Part {
    Part {
        name: name.into(),
        data: data.as_bytes().to_vec(),
        dos_time: 0x5b21_0000,
        external_attr: 0,
        deflate: true,
    }
}

fn plain_docx() -> Vec<u8> {
    package::write(&[
        part(
            "[Content_Types].xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#,
        ),
        part(
            "_rels/.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#,
        ),
        part(
            "word/document.xml",
            &format!(
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="{W}"><w:body><w:p><w:r><w:t>Sales</w:t></w:r></w:p><w:sectPr/></w:body></w:document>"#
            ),
        ),
    ])
    .unwrap()
}

#[test]
fn corpus_charts_show_their_cache_and_export_unchanged() {
    for (name, line) in [
        ("loadAndSave.docx", Some(LOAD)),
        ("testWORD_2006ml.docx", Some(WORD)),
        ("fdo76098.docx", None),
    ] {
        let pkg = corpus(name);
        let (text, rem) = open(&pkg);
        match line {
            Some(l) => {
                assert_eq!(chart_line(&text), l, "{name}");
                assert_eq!(text.matches("<chart").count(), 1, "{name}");
            }
            None => assert!(!text.contains("<chart"), "{name}: {text}"),
        }
        let out = package::read(&DocxEngine.export(&text, &rem).unwrap()).unwrap();
        let src = package::read(&pkg).unwrap();
        for p in rem.parts.iter().filter(|p| p.name != "word/document.xml") {
            assert_eq!(get(&out, &p.name), p.data.as_slice(), "{name}: {}", p.name);
        }
        let drawing = |parts: &[Part]| {
            let d = text_of(parts, "word/document.xml");
            let k = d.find("drawingml/2006/chart\"").unwrap();
            let a = d[..k].rfind("<w:drawing>").unwrap();
            let b = k + d[k..].find("</w:drawing>").unwrap();
            d[a..b].to_string()
        };
        assert_eq!(drawing(&out), drawing(&src), "{name}");
    }
}

#[test]
fn a_chart_in_text_or_floating_stays_a_placeholder() {
    for change in [
        (
            "</w:drawing></w:r>",
            "</w:drawing></w:r><w:r><w:t>beside</w:t></w:r>",
        ),
        ("wp:inline", "wp:anchor"),
    ] {
        let pkg = with_document(&corpus("loadAndSave.docx"), |d| {
            let k = d.find("drawingml/2006/chart\"").unwrap();
            let a = d[..k].rfind("<w:p ").unwrap();
            let b = k + d[k..].find("</w:p>").unwrap();
            format!(
                "{}{}{}",
                &d[..a],
                d[a..b].replace(change.0, change.1),
                &d[b..]
            )
        });
        let (text, _) = open(&pkg);
        assert!(!text.contains("<chart"), "{change:?}: {text}");
        assert!(
            text.contains("kind=\"drawing\" summary=\"chart: pie &quot;A Chart&quot;\""),
            "{change:?}: {text}"
        );
    }
}

#[test]
fn a_value_writes_the_cache_and_the_workbook() {
    let (text, rem) = open(&corpus("loadAndSave.docx"));
    let (back, parts) = replace(&text, &rem, "8.1999999999999993|", "9.5|");
    assert_eq!(chart_line(&back), LOAD.replace("8.1999999999999993", "9.5"));
    let c = chart_of(&parts, CHART);
    assert_eq!(c.series[0].values.points[0].as_deref(), Some("9.5"));
    assert!(sheet(&parts, BOOK).contains("<v>9.5</v>"));
    let src = package::read(&corpus("loadAndSave.docx")).unwrap();
    assert_eq!(
        get(&parts, "word/charts/style1.xml"),
        get(&src, "word/charts/style1.xml")
    );
    assert_eq!(
        text_of(&parts, "word/document.xml"),
        text_of(
            &package::read(&DocxEngine.export(&text, &rem).unwrap()).unwrap(),
            "word/document.xml"
        )
    );
}

#[test]
fn categories_and_series_are_added_and_removed() {
    let (text, rem) = open(&corpus("testWORD_2006ml.docx"));
    let line = WORD
        .replace("Category 4\"", "Category 4|Category 5\"")
        .replace("4.3|2.5|3.5|4.5;", "4.3|2.5|3.5|4.5|5;")
        .replace("1.8|2.8;", "1.8|2.8|3;")
        .replace("2|2|3|5\"", "2|2|3|5|1; 계열 4: 1|2|3|4|5\"");
    let (back, parts) = replace(&text, &rem, WORD, &line);
    assert_eq!(chart_line(&back), line);
    let c = chart_of(&parts, CHART);
    assert_eq!(c.series.len(), 4);
    assert_eq!(c.series[3].values.points.len(), 5);
    assert!(sheet(&parts, BOOK).contains("계열 4") || sheet(&parts, BOOK).contains("<c r=\"E1\""));
    let fewer = WORD.replace("; Series 3: 2|2|3|5", "");
    let (back, parts) = replace(&text, &rem, WORD, &fewer);
    assert_eq!(chart_line(&back), fewer);
    assert_eq!(chart_of(&parts, CHART).series.len(), 2);
}

#[test]
fn type_and_title_are_written() {
    let (text, rem) = open(&corpus("loadAndSave.docx"));
    let line = LOAD
        .replace("type=pie", "type=bar")
        .replace("title=\"A Chart\"", "title=\"분기 매출\"");
    let (back, parts) = replace(&text, &rem, LOAD, &line);
    assert_eq!(chart_line(&back), line);
    let c = chart_of(&parts, CHART);
    assert_eq!(c.ty, chart::ChartType::Bar);
    assert_eq!(c.title.as_deref(), Some("분기 매출"));
    let untitled = LOAD.replace(" title=\"A Chart\"", "");
    let (back, parts) = replace(&text, &rem, LOAD, &untitled);
    assert_eq!(chart_line(&back), untitled);
    assert_eq!(chart_of(&parts, CHART).title, None);
    assert!(text_of(&parts, CHART).contains("<c:autoTitleDeleted val=\"1\"/>"));
}

#[test]
fn a_size_is_written_into_the_extent() {
    let (text, rem) = open(&corpus("loadAndSave.docx"));
    let (back, parts) = replace(
        &text,
        &rem,
        "width=347.6pt height=202.8pt",
        "width=400pt height=250pt",
    );
    assert!(chart_line(&back).starts_with("<chart width=400pt height=250pt type=pie"));
    let d = text_of(&parts, "word/document.xml");
    assert!(
        d.contains("<wp:extent cx=\"5080000\" cy=\"3175000\"/>"),
        "{d}"
    );
    let src = package::read(&corpus("loadAndSave.docx")).unwrap();
    assert_eq!(get(&parts, CHART), get(&src, CHART));
}

#[test]
fn a_new_chart_is_inline_with_word_s_parts() {
    let (text, rem) = open(&plain_docx());
    let line = "<chart type=column title=\"매출\" categories=\"1분기|2분기|3분기\" series=\"매출: 8.2|3.2|1.4; 비용: 1|2|\"/>";
    let (back, parts) = replace(&text, &rem, "Sales\n", &format!("Sales\n\n{line}\n"));
    assert_eq!(
        chart_line(&back),
        line.replace("<chart ", "<chart width=432pt height=252pt ")
    );
    let d = text_of(&parts, "word/document.xml");
    assert!(
        d.contains("<w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\"><wp:extent cx=\"5486400\" cy=\"3200400\"/>"),
        "{d}"
    );
    assert!(d.contains("name=\"Chart 1\""), "{d}");
    let rels = opc::rels_of(&parts, "word/document.xml");
    let rel = rels
        .iter()
        .find(|r| r.short_type() == "chart")
        .expect("a chart relationship");
    assert_eq!(rel.target, "charts/chart1.xml");
    let c = chart_of(&parts, CHART);
    assert_eq!(c.ty, chart::ChartType::Column);
    assert_eq!(c.series.len(), 2);
    for name in [
        "word/charts/_rels/chart1.xml.rels",
        "word/charts/style1.xml",
        "word/charts/colors1.xml",
        BOOK,
    ] {
        get(&parts, name);
    }
    assert!(sheet(&parts, BOOK).contains("<v>8.2</v>"));
    let ct = text_of(&parts, "[Content_Types].xml");
    for o in [
        "<Override PartName=\"/word/charts/chart1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.drawingml.chart+xml\"/>",
        "<Override PartName=\"/word/charts/style1.xml\" ContentType=\"application/vnd.ms-office.chartstyle+xml\"/>",
        "<Override PartName=\"/word/charts/colors1.xml\" ContentType=\"application/vnd.ms-office.chartcolorstyle+xml\"/>",
        "<Default Extension=\"xlsx\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet\"/>",
    ] {
        assert!(ct.contains(o), "{ct}");
    }
}

#[test]
fn a_new_chart_beside_others_takes_the_next_names() {
    let (text, rem) = open(&corpus("loadAndSave.docx"));
    let line = "<chart width=300pt height=200pt type=line categories=\"a|b\" series=\"x: 1|2\"/>";
    let (back, parts) = replace(&text, &rem, LOAD, &format!("{LOAD}\n\n{line}"));
    assert!(back.ends_with(&format!("{LOAD}\n\n{line}\n")), "{back}");
    assert_eq!(
        chart_of(&parts, "word/charts/chart2.xml").ty,
        chart::ChartType::Line
    );
    get(&parts, "word/charts/style2.xml");
    get(&parts, "word/embeddings/Microsoft_Excel_Worksheet1.xlsx");
    let src = package::read(&corpus("loadAndSave.docx")).unwrap();
    assert_eq!(get(&parts, CHART), get(&src, CHART));
    assert_eq!(get(&parts, BOOK), get(&src, BOOK));
}

#[test]
fn a_deleted_chart_takes_its_parts_along() {
    let (text, rem) = open(&corpus("loadAndSave.docx"));
    let (back, parts) = replace(&text, &rem, &format!("\n{LOAD}"), "");
    assert!(!back.contains("<chart"));
    for name in [
        CHART,
        "word/charts/_rels/chart1.xml.rels",
        "word/charts/style1.xml",
        "word/charts/colors1.xml",
        BOOK,
    ] {
        assert!(
            package::get(&parts, name).is_none(),
            "{name} is still there"
        );
    }
    assert!(!opc::rels_of(&parts, "word/document.xml")
        .iter()
        .any(|r| r.short_type() == "chart"));
    assert!(!text_of(&parts, "[Content_Types].xml").contains("chart1.xml"));
}

#[test]
fn a_moved_chart_keeps_its_parts() {
    let (text, rem) = open(&corpus("loadAndSave.docx"));
    let moved = text.replacen(&format!("\n{LOAD}"), "", 1).replacen(
        "# Section 2\n",
        &format!("# Section 2\n\n{LOAD}\n"),
        1,
    );
    let (back, parts) = write(&text, &rem, &moved).unwrap();
    assert!(back.contains(&format!("# Section 2\n\n{LOAD}\n")), "{back}");
    let src = package::read(&corpus("loadAndSave.docx")).unwrap();
    assert_eq!(get(&parts, CHART), get(&src, CHART));
    assert_eq!(
        text_of(&parts, "word/document.xml")
            .matches("<c:chart ")
            .count(),
        1
    );
}

#[test]
fn refusals_say_what_to_write() {
    let (text, rem) = open(&corpus("loadAndSave.docx"));
    let e = refusal(&text, &rem, "3.2|1.4", "3.2|많음");
    assert!(e.contains("not a number"), "{e}");
    let e = refusal(&text, &rem, "1.4|1.2\"", "1.4\"");
    assert!(e.contains("3 values for 4 categories"), "{e}");
    let e = refusal(&text, &rem, "type=pie", "type=radar");
    assert!(e.contains("not a chart type"), "{e}");
    let e = refusal(&text, &rem, "width=347.6pt ", "");
    assert!(e.contains("both width and height"), "{e}");
    let e = refusal(&text, &rem, "<chart width", "<chart id=\"s1\" width");
    assert!(e.contains("has no id"), "{e}");
    let e = refusal(&text, &rem, "# Section 3", &format!("# Section 3 {LOAD}"));
    assert!(e.contains("a line of its own"), "{e}");
    let e = refusal(
        &text,
        &rem,
        "# Section 3\n",
        "# Section 3\n\n| a |\n|---|\n| <chart type=pie categories=\"a\" series=\"x: 1\"/> |\n",
    );
    assert!(e.contains("a line of its own"), "{e}");
}

fn tracked(text: &str, rem: &Remainder, old: &str, new: &str) -> Result<Vec<u8>, String> {
    let mut h = History::new(text, rem).unwrap();
    let r = edit(rem, text, old, new, CAPS).map_err(|e| e.to_string())?;
    h.push(&r).map_err(|e| e.to_string())?;
    DocxEngine
        .export_with(
            &r.text,
            &r.remainder,
            &ExportOptions::tracked(Reviewer::new("hanji", "2026-12-04T00:00:00Z")),
            Some(&h),
        )
        .map_err(|e| e.to_string())
}

#[test]
fn a_chart_change_is_not_a_tracked_change() {
    let (text, rem) = open(&corpus("loadAndSave.docx"));
    for (old, new) in [
        ("8.1999999999999993|", "9|"),
        ("type=pie", "type=column"),
        ("width=347.6pt", "width=300pt"),
    ] {
        let e = tracked(&text, &rem, old, new).unwrap_err();
        assert!(e.contains("cannot be a tracked change"), "{e}");
    }
    let out = tracked(&text, &rem, "# Section 3", "# Section 3 (rev)").unwrap();
    let parts = package::read(&out).unwrap();
    let src = package::read(&corpus("loadAndSave.docx")).unwrap();
    assert_eq!(get(&parts, CHART), get(&src, CHART));
    assert!(text_of(&parts, "word/document.xml").contains("<w:ins "));
}

#[test]
fn a_deleted_or_new_chart_is_a_tracked_change() {
    let (text, rem) = open(&corpus("loadAndSave.docx"));
    let out = tracked(&text, &rem, &format!("\n{LOAD}"), "").unwrap();
    let d = text_of(&package::read(&out).unwrap(), "word/document.xml");
    let at = d
        .find("<c:chart ")
        .expect("the deleted chart is still there");
    let del = d[..at].rfind("<w:del ").expect("in a w:del");
    assert!(!d[del..at].contains("</w:del>"), "{d}");
    let line = "<chart type=pie categories=\"a|b\" series=\"x: 1|2\"/>";
    let out = tracked(&text, &rem, LOAD, &format!("{LOAD}\n\n{line}")).unwrap();
    let parts = package::read(&out).unwrap();
    let d = text_of(&parts, "word/document.xml");
    let at = d.rfind("<c:chart ").unwrap();
    let ins = d[..at].rfind("<w:ins ").expect("in a w:ins");
    assert!(!d[ins..at].contains("</w:ins>"), "{d}");
    get(&parts, "word/charts/chart2.xml");
}
