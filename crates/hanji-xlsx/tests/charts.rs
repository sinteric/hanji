use hanji_core::{Engine, ImportOptions, Imported, Part};
use hanji_package::{chart, opc, package, xml};
use hanji_xlsx::XlsxEngine;

mod common;
use common::getput;

const SALES: &str = "<chart name=\"Chart 1\" anchor=\"H5:O19\" type=column title=\"지점별 매출\" categories=매출!$B$4:$B$18 series=\"매출!D3: 매출!$D$4:$D$18\"/>";
const BAR: &str = "<chart name=\"Chart 1\" anchor=\"E9:L23\" type=bar categories=Sheet1!$A$1:$A$5 series=\"Sheet1!$B$1:$B$5; Sheet1!$C$1:$C$5\"/>";

fn corpus(name: &str) -> Vec<u8> {
    let path = format!("{}/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn import(bytes: &[u8]) -> Imported {
    XlsxEngine
        .import(bytes, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"))
}

fn chart_lines(text: &str) -> Vec<&str> {
    text.lines().filter(|l| l.starts_with("<chart")).collect()
}

fn chart_keeps(text: &str) -> usize {
    text.lines()
        .filter(|l| l.starts_with("<keep") && l.contains("kind=\"chart\""))
        .count()
}

fn replaced(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old}");
    text.replace(old, new)
}

fn export(imp: &Imported, text: &str) -> Vec<u8> {
    XlsxEngine
        .export(text, &imp.remainder)
        .unwrap_or_else(|e| panic!("{e}"))
}

fn refusal(imp: &Imported, text: &str) -> String {
    match XlsxEngine.export(text, &imp.remainder) {
        Ok(_) => panic!("the edit was not refused"),
        Err(e) => e.to_string(),
    }
}

fn parts(bytes: &[u8]) -> Vec<Part> {
    package::read(bytes).unwrap()
}

fn part(parts: &[Part], name: &str) -> String {
    String::from_utf8(
        package::get(parts, name)
            .unwrap_or_else(|| panic!("no {name}"))
            .to_vec(),
    )
    .unwrap()
}

fn chart_of(parts: &[Part], name: &str) -> chart::Chart {
    let doc = xml::parse(package::get(parts, name).unwrap()).unwrap();
    chart::read(&doc.root).unwrap()
}

fn points(values: &[&str]) -> Vec<Option<String>> {
    values.iter().map(|v| Some(v.to_string())).collect()
}

#[test]
fn every_corpus_chart_reads_to_its_line_and_exports_unchanged() {
    for (name, lines, keeps) in [
        (
            "WithChart.xlsx",
            &["<chart name=\"Chart 1\" anchor=\"A1:I16\" type=line series=\"&quot;1st Column&quot;: Sheet1!$A$1:$A$6; &quot;2nd Column&quot;: Sheet1!$B$1:$B$6\"/>"][..],
            0,
        ),
        (
            "WithThreeCharts.xlsx",
            &[
                "<chart name=\"Chart 1\" anchor=\"A1:I16\" type=line series=\"&quot;1st Column&quot;: Sheet1!$A$1:$A$6; &quot;2nd Column&quot;: Sheet1!$B$1:$B$6\"/>",
                "<chart name=\"Chart 2\" anchor=\"A17:I31\" type=pie title=\"Pie Chart Title Thingy\" series=\"Sheet1!$B$1:$B$6\"/>",
                "<chart name=\"Chart 1\" anchor=\"A1:J15\" type=area title=\"Sheet 3 Chart with Title\" series=\"&quot;Squares&quot;: Sheet1!$E$1:$E$6; &quot;Base Numbers&quot;: Sheet1!$D$1:$D$6\"/>",
            ][..],
            0,
        ),
        ("korean-sales-lo.xlsx", &[SALES][..], 0),
        (
            "korean-sales.xlsx",
            &["<chart name=\"Chart 1\" anchor=\"H6\" type=column title=\"지점별 매출\" categories=\"'매출'!$B$4:$B$18\" series=\"'매출'!D3: '매출'!$D$4:$D$18\"/>"][..],
            0,
        ),
        ("rx_chart_bar01.xlsx", &[BAR][..], 0),
        ("simple-monthly-budget.xlsx", &[][..], 1),
    ] {
        let bytes = corpus(name);
        let imp = import(&bytes);
        assert_eq!(chart_lines(&imp.text), lines, "{name}");
        assert_eq!(chart_keeps(&imp.text), keeps, "{name}");
        let out = export(&imp, &imp.text);
        getput(&bytes, &out).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(import(&out).text, imp.text, "{name}");
    }
}

#[test]
fn a_literal_value_list_keeps_the_chart_a_placeholder() {
    let imp = import(&corpus("simple-monthly-budget.xlsx"));
    let keep = imp
        .text
        .lines()
        .find(|l| l.contains("kind=\"chart\""))
        .unwrap();
    assert!(keep.contains("column chart"), "{keep}");
}

#[test]
fn a_cell_edit_elsewhere_leaves_the_chart_part_as_it_was() {
    let bytes = corpus("korean-sales-lo.xlsx");
    let imp = import(&bytes);
    let a = XlsxEngine::apply(
        &imp.text,
        &imp.remainder,
        r#"[{"op": "set", "range": "매출!H4", "values": [["메모"]]}]"#,
    )
    .unwrap();
    let out = XlsxEngine.export(&a.text, &a.remainder).unwrap();
    for name in ["xl/charts/chart1.xml", "xl/drawings/drawing1.xml"] {
        assert_eq!(
            package::get(&parts(&bytes), name),
            package::get(&parts(&out), name),
            "{name}"
        );
    }
}

#[test]
fn a_changed_cell_rewrites_the_cache_as_excel_saves_it() {
    let bytes = corpus("korean-sales-lo.xlsx");
    let imp = import(&bytes);
    let a = XlsxEngine::apply(
        &imp.text,
        &imp.remainder,
        r#"[{"op": "set", "range": "매출!D4", "values": [[12345]]}]"#,
    )
    .unwrap();
    let out = XlsxEngine.export(&a.text, &a.remainder).unwrap();
    let before = chart_of(&parts(&bytes), "xl/charts/chart1.xml");
    let after = chart_of(&parts(&out), "xl/charts/chart1.xml");
    assert_eq!(after.series[0].values.points[0].as_deref(), Some("12345"));
    assert_eq!(
        after.series[0].values.points[1..],
        before.series[0].values.points[1..]
    );
    assert_eq!(after.series[0].categories, before.series[0].categories);
}

#[test]
fn a_type_change_rewrites_the_plot_and_nothing_else() {
    let bytes = corpus("korean-sales-lo.xlsx");
    let imp = import(&bytes);
    let out = export(
        &imp,
        &replaced(&imp.text, "type=column", "type=stacked-line"),
    );
    let (old, new) = (parts(&bytes), parts(&out));
    let was = chart_of(&old, "xl/charts/chart1.xml");
    let now = chart_of(&new, "xl/charts/chart1.xml");
    assert_eq!(now.ty, chart::ChartType::StackedLine);
    assert_eq!(now.series, was.series);
    assert_eq!(now.title, was.title);
    assert_eq!(
        package::get(&old, "xl/drawings/drawing1.xml"),
        package::get(&new, "xl/drawings/drawing1.xml")
    );
    assert_eq!(
        chart_lines(&import(&out).text),
        [SALES.replace("type=column", "type=stacked-line")]
    );
}

#[test]
fn a_title_is_added_and_removed() {
    let imp = import(&corpus("rx_chart_bar01.xlsx"));
    let line = BAR.replace("type=bar", "type=bar title=\"분기 매출\"");
    let out = export(&imp, &replaced(&imp.text, BAR, &line));
    assert_eq!(
        chart_of(&parts(&out), "xl/charts/chart1.xml")
            .title
            .as_deref(),
        Some("분기 매출")
    );
    assert_eq!(chart_lines(&import(&out).text), [line.as_str()]);

    let imp = import(&corpus("korean-sales-lo.xlsx"));
    let out = export(&imp, &replaced(&imp.text, " title=\"지점별 매출\"", ""));
    let new = parts(&out);
    assert_eq!(chart_of(&new, "xl/charts/chart1.xml").title, None);
    assert!(part(&new, "xl/charts/chart1.xml").contains("<c:autoTitleDeleted val=\"1\"/>"));
    assert_eq!(
        chart_lines(&import(&out).text),
        [SALES.replace(" title=\"지점별 매출\"", "")]
    );
}

#[test]
fn a_series_is_added_with_its_caches_read_from_the_cells() {
    let bytes = corpus("korean-sales-lo.xlsx");
    let imp = import(&bytes);
    let line = SALES.replace(
        "series=\"매출!D3: 매출!$D$4:$D$18\"",
        "series=\"매출!D3: 매출!$D$4:$D$18; 매출!E3: 매출!$E$4:$E$18; &quot;목표&quot;: 매출!$D$5:$D$19\"",
    );
    let out = export(&imp, &replaced(&imp.text, SALES, &line));
    let c = chart_of(&parts(&out), "xl/charts/chart1.xml");
    assert_eq!(c.series.len(), 3);
    assert_eq!(
        c.series[1].name,
        chart::Text::Ref {
            f: "매출!E3".into(),
            cached: "원가".into()
        }
    );
    assert_eq!(c.series[1].values.points.len(), 15);
    assert_eq!(c.series[1].values.points[0].as_deref(), Some("7410000"));
    assert_eq!(c.series[1].values.points[14].as_deref(), Some("12760000"));
    assert_eq!(c.series[2].name, chart::Text::Literal("목표".into()));
    assert_eq!(c.series[2].values.points[14].as_deref(), Some("4146000"));
    assert_eq!(c.series[1].categories, c.series[0].categories);
    assert_eq!(chart_lines(&import(&out).text), [line.as_str()]);
}

#[test]
fn a_series_is_removed() {
    let imp = import(&corpus("rx_chart_bar01.xlsx"));
    let line = BAR.replace("; Sheet1!$C$1:$C$5", "");
    let out = export(&imp, &replaced(&imp.text, BAR, &line));
    assert_eq!(
        chart_of(&parts(&out), "xl/charts/chart1.xml").series.len(),
        1
    );
    assert_eq!(chart_lines(&import(&out).text), [line.as_str()]);
}

#[test]
fn an_extended_range_caches_the_new_cells() {
    let bytes = corpus("korean-sales-lo.xlsx");
    let imp = import(&bytes);
    let line = SALES.replace("$B$18", "$B$20").replace("$D$18", "$D$20");
    let out = export(&imp, &replaced(&imp.text, SALES, &line));
    let c = chart_of(&parts(&out), "xl/charts/chart1.xml");
    let s = &c.series[0];
    assert_eq!(s.values.f.as_deref(), Some("매출!$D$4:$D$20"));
    assert_eq!(s.values.points.len(), 17);
    assert_eq!(s.values.points[15..], points(&["4146000", "17364000"]));
    let cats = s.categories.as_ref().unwrap();
    assert_eq!(cats.f.as_deref(), Some("매출!$B$4:$B$20"));
    assert_eq!(cats.points[15..], points(&["강남", "강남"]));
    assert!(
        part(&parts(&out), "xl/charts/chart1.xml").contains("<c:formatCode>#,##0</c:formatCode>")
    );
    assert_eq!(chart_lines(&import(&out).text), [line.as_str()]);
}

#[test]
fn a_moved_or_renamed_chart_changes_its_anchor_only() {
    let bytes = corpus("korean-sales-lo.xlsx");
    let imp = import(&bytes);
    let line = SALES
        .replace("H5:O19", "J2:Q16")
        .replace("Chart 1", "매출 차트");
    let out = export(&imp, &replaced(&imp.text, SALES, &line));
    let (old, new) = (parts(&bytes), parts(&out));
    assert_eq!(
        package::get(&old, "xl/charts/chart1.xml"),
        package::get(&new, "xl/charts/chart1.xml")
    );
    let drawing = part(&new, "xl/drawings/drawing1.xml");
    assert!(drawing.contains("name=\"매출 차트\""), "{drawing}");
    assert_eq!(chart_lines(&import(&out).text), [line.as_str()]);

    let one = SALES.replace("H5:O19", "J2");
    let out = export(&imp, &replaced(&imp.text, SALES, &one));
    assert_eq!(
        chart_lines(&import(&out).text),
        [SALES.replace("H5:O19", "J2:Q16")],
        "a one-cell anchor moves the chart and keeps its size"
    );
}

#[test]
fn a_one_cell_anchor_shows_its_cell_and_moves_there() {
    let imp = import(&corpus("korean-sales.xlsx"));
    let line = chart_lines(&imp.text)[0].to_string();
    let moved = line.replace("anchor=\"H6\"", "anchor=\"J8\"");
    let out = export(&imp, &replaced(&imp.text, &line, &moved));
    assert_eq!(chart_lines(&import(&out).text), [moved.as_str()]);
    let wide = line.replace("anchor=\"H6\"", "anchor=\"J8:P20\"");
    let out = export(&imp, &replaced(&imp.text, &line, &wide));
    assert_eq!(chart_lines(&import(&out).text), [wide.as_str()]);
}

#[test]
fn a_new_chart_on_a_sheet_with_a_drawing() {
    let bytes = corpus("korean-sales-lo.xlsx");
    let imp = import(&bytes);
    let line = "<chart name=\"차트 2\" anchor=\"J22:P36\" type=line title=\"지점별 원가\" categories=매출!$B$4:$B$18 series=\"매출!E3: 매출!$E$4:$E$18\"/>";
    let out = export(
        &imp,
        &replaced(&imp.text, SALES, &format!("{SALES}\n\n{line}")),
    );
    let new = parts(&out);
    assert_eq!(
        package::get(&parts(&bytes), "xl/charts/chart1.xml"),
        package::get(&new, "xl/charts/chart1.xml")
    );
    let c = chart_of(&new, "xl/charts/chart2.xml");
    assert_eq!(c.ty, chart::ChartType::Line);
    assert_eq!(c.title.as_deref(), Some("지점별 원가"));
    assert_eq!(c.series.len(), 1);
    assert_eq!(c.series[0].values.points[0].as_deref(), Some("7410000"));
    assert_eq!(
        c.series[0].categories.as_ref().unwrap().points[3].as_deref(),
        Some("서초")
    );
    assert!(part(&new, "[Content_Types].xml").contains("<Override PartName=\"/xl/charts/chart2.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.drawingml.chart+xml\"/>"));
    assert!(opc::rels_of(&new, "xl/drawings/drawing1.xml")
        .iter()
        .any(|r| r.target == "../charts/chart2.xml"));
    let drawing = part(&new, "xl/drawings/drawing1.xml");
    assert!(drawing.contains("<xdr:twoCellAnchor><xdr:from><xdr:col>9</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>21</xdr:row>"), "{drawing}");
    assert_eq!(chart_lines(&import(&out).text), [SALES, line]);
}

#[test]
fn a_new_chart_on_a_sheet_without_a_drawing() {
    let bytes = corpus("korean-sales-lo.xlsx");
    let imp = import(&bytes);
    let line = "<chart name=\"차트 1\" anchor=\"D2\" type=pie series=\"&quot;매출&quot;: 매출!$D$4:$D$8\"/>";
    let at = imp.text.find("<sheet name=\"요약\"").unwrap();
    let end = at + imp.text[at..].find("</sheet>").unwrap();
    let text = format!("{}{line}\n{}", &imp.text[..end], &imp.text[end..]);
    let out = export(&imp, &text);
    let new = parts(&out);
    let sheet = "xl/worksheets/sheet3.xml";
    let drawing = opc::rels_of(&new, sheet)
        .into_iter()
        .find(|r| r.short_type() == "drawing")
        .map(|r| opc::resolve_target(sheet, &r.target))
        .expect("the sheet has a drawing");
    assert!(part(&new, sheet).contains("<drawing r:id="));
    let d = part(&new, &drawing);
    assert!(d.contains("<xdr:oneCellAnchor>"), "{d}");
    assert!(
        d.contains("<xdr:ext cx=\"4572000\" cy=\"2743200\"/>"),
        "{d}"
    );
    let ct = part(&new, "[Content_Types].xml");
    assert!(ct.contains(&format!("/{drawing}")), "{ct}");
    assert!(ct.contains("/xl/charts/chart2.xml"), "{ct}");
    let c = chart_of(&new, "xl/charts/chart2.xml");
    assert_eq!(c.ty, chart::ChartType::Pie);
    assert_eq!(c.title, None);
    assert_eq!(
        c.series[0].values.points,
        points(&["10269000", "8761000", "6408000", "13825000", "17393000"])
    );
    assert_eq!(chart_lines(&import(&out).text), [SALES, line]);
}

#[test]
fn a_deleted_chart_takes_its_parts_with_it() {
    let bytes = corpus("rx_chart_bar01.xlsx");
    let imp = import(&bytes);
    let out = export(&imp, &replaced(&imp.text, &format!("{BAR}\n"), ""));
    let new = parts(&out);
    for gone in [
        "xl/charts/chart1.xml",
        "xl/drawings/drawing1.xml",
        "xl/drawings/_rels/drawing1.xml.rels",
    ] {
        assert!(package::get(&new, gone).is_none(), "{gone}");
    }
    let ct = part(&new, "[Content_Types].xml");
    assert!(
        !ct.contains("chart1.xml") && !ct.contains("drawing1.xml"),
        "{ct}"
    );
    assert!(!part(&new, "xl/worksheets/sheet1.xml").contains("<drawing"));
    assert!(chart_lines(&import(&out).text).is_empty());

    let bytes = corpus("WithThreeCharts.xlsx");
    let imp = import(&bytes);
    let pie = chart_lines(&imp.text)[1].to_string();
    let out = export(&imp, &replaced(&imp.text, &format!("{pie}\n"), ""));
    let new = parts(&out);
    assert!(package::get(&new, "xl/charts/chart2.xml").is_none());
    assert!(!part(&new, "[Content_Types].xml").contains("chart2.xml"));
    let rels = opc::rels_of(&new, "xl/drawings/drawing1.xml");
    assert_eq!(rels.len(), 1);
    assert_eq!(rels[0].target, "../charts/chart1.xml");
    assert_eq!(
        package::get(&parts(&bytes), "xl/charts/chart1.xml"),
        package::get(&new, "xl/charts/chart1.xml")
    );
    assert_eq!(chart_lines(&import(&out).text).len(), 2);
}

#[test]
fn ranges_that_cannot_be_read_are_refused() {
    let imp = import(&corpus("korean-sales-lo.xlsx"));
    let m = refusal(
        &imp,
        &replaced(&imp.text, "매출!$D$4:$D$18\"", "없는시트!$D$4:$D$18\""),
    );
    assert!(
        m.contains("series 1 (매출!D3)") && m.contains("없는시트"),
        "{m}"
    );
    let m = refusal(
        &imp,
        &replaced(&imp.text, "매출!$D$4:$D$18\"", "매출!$D$4:$E$18\""),
    );
    assert!(
        m.contains("series 1") && m.contains("one row or one column"),
        "{m}"
    );
    let m = refusal(
        &imp,
        &replaced(
            &imp.text,
            "categories=매출!$B$4:$B$18",
            "categories=매출!$A$4:$B$18",
        ),
    );
    assert!(m.contains("categories"), "{m}");
    let m = refusal(&imp, &replaced(&imp.text, "type=column", "type=radar"));
    assert!(m.contains("radar"), "{m}");
}

#[test]
fn inserted_and_deleted_rows_move_the_ranges_and_recache() {
    let bytes = corpus("korean-sales-lo.xlsx");
    let imp = import(&bytes);
    for (ops, end, first) in [
        (
            r#"[{"op": "insert_rows", "table": "Sales", "before": 5, "rows": [{"월": "2026-01", "지점": "강남", "제품군": "기타", "매출": 1000000, "원가": 500000}]}]"#,
            "19",
            &["10269000", "1000000", "8761000"][..],
        ),
        (
            r#"[{"op": "delete_rows", "table": "Sales", "rows": "5:6"}]"#,
            "16",
            &["10269000", "13825000", "17393000"][..],
        ),
    ] {
        let a = XlsxEngine::apply(&imp.text, &imp.remainder, ops).unwrap();
        let line = SALES
            .replace("$B$18", &format!("$B${end}"))
            .replace("$D$18", &format!("$D${end}"));
        assert_eq!(chart_lines(&a.text), [line.as_str()], "{ops}");
        let out = XlsxEngine.export(&a.text, &a.remainder).unwrap();
        let c = chart_of(&parts(&out), "xl/charts/chart1.xml");
        assert_eq!(c.series[0].values.points[..3], points(first), "{ops}");
        assert_eq!(
            c.series[0].values.points.len(),
            end.parse::<usize>().unwrap() - 3
        );
        assert_eq!(
            c.series[0].name,
            chart::Text::Ref {
                f: "매출!D3".into(),
                cached: "매출".into()
            }
        );
        assert_eq!(import(&out).text, a.text, "{ops}");
    }
}

#[test]
fn a_3d_type_is_refused() {
    let imp = import(&corpus("korean-sales-lo.xlsx"));
    let m = refusal(
        &imp,
        &replaced(
            &imp.text,
            SALES,
            &SALES.replace("type=column", "type=column-3d"),
        ),
    );
    assert!(m.contains("column-3d"), "{m}");
}
