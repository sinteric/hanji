use hanji_core::Part;
use hanji_package::chart::{self, Chart, ChartType, DataTable, Series, Text, Values};
use hanji_package::package;
use hanji_package::xml::{self, Element, Scope};

fn root_dir() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/tests/chart/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn chart_xml(name: &str) -> Element {
    xml::parse(&fixture(name)).unwrap().root
}

fn canon(e: &Element) -> String {
    xml::canon(e, &Scope::new())
}

fn corpus_charts(path: &str) -> Vec<(String, Element)> {
    let bytes = std::fs::read(format!("{}/{path}", root_dir())).unwrap();
    let mut out: Vec<(String, Element)> = package::read(&bytes)
        .unwrap()
        .into_iter()
        .filter(|p| {
            let file = p.name.rsplit('/').next().unwrap_or("");
            p.name.contains("/charts/") && file.starts_with("chart") && file.ends_with(".xml")
        })
        .map(|p| (p.name.clone(), xml::parse(&p.data).unwrap().root))
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn plot(root: &Element) -> &Element {
    let area = root
        .elements()
        .find(|e| e.local() == "chart")
        .and_then(|c| c.elements().find(|e| e.local() == "plotArea"))
        .unwrap();
    area.elements()
        .find(|e| e.local().ends_with("Chart"))
        .unwrap()
}

#[test]
fn every_corpus_chart_reads_with_its_type_title_and_series_count() {
    let expected: &[(&str, &str, ChartType, Option<&str>, usize)] = &[
        (
            "crates/hanji-pptx/corpus/audit/synth-modern-pitch.pptx",
            "ppt/charts/chart1.xml",
            ChartType::Column,
            None,
            2,
        ),
        (
            "crates/hanji-pptx/corpus/audit/synth-korean-report.pptx",
            "ppt/charts/chart1.xml",
            ChartType::Doughnut,
            None,
            1,
        ),
        (
            "crates/hanji-pptx/corpus/audit/onlyoffice-sample.pptx",
            "ppt/charts/chart1.xml",
            ChartType::StackedBar,
            None,
            3,
        ),
        (
            "crates/hanji-pptx/corpus/shp-shapes.pptx",
            "ppt/charts/chart1.xml",
            ChartType::Pie,
            Some("shapes[4]"),
            1,
        ),
        (
            "crates/hanji-xlsx/corpus/WithChart.xlsx",
            "xl/charts/chart1.xml",
            ChartType::Line,
            None,
            2,
        ),
        (
            "crates/hanji-xlsx/corpus/WithThreeCharts.xlsx",
            "xl/charts/chart1.xml",
            ChartType::Line,
            None,
            2,
        ),
        (
            "crates/hanji-xlsx/corpus/WithThreeCharts.xlsx",
            "xl/charts/chart2.xml",
            ChartType::Pie,
            Some("Pie Chart Title Thingy"),
            1,
        ),
        (
            "crates/hanji-xlsx/corpus/WithThreeCharts.xlsx",
            "xl/charts/chart3.xml",
            ChartType::Area,
            Some("Sheet 3 Chart with Title"),
            2,
        ),
        (
            "crates/hanji-xlsx/corpus/korean-sales-lo.xlsx",
            "xl/charts/chart1.xml",
            ChartType::Column,
            Some("지점별 매출"),
            1,
        ),
        (
            "crates/hanji-xlsx/corpus/korean-sales.xlsx",
            "xl/charts/chart1.xml",
            ChartType::Column,
            Some("지점별 매출"),
            1,
        ),
        (
            "crates/hanji-xlsx/corpus/rx_chart_bar01.xlsx",
            "xl/charts/chart1.xml",
            ChartType::Bar,
            None,
            2,
        ),
        (
            "crates/hanji-xlsx/corpus/simple-monthly-budget.xlsx",
            "xl/charts/chart1.xml",
            ChartType::Column,
            None,
            1,
        ),
        (
            "prototype/remainder/corpus/loadAndSave.docx",
            "word/charts/chart1.xml",
            ChartType::Pie,
            Some("A Chart"),
            1,
        ),
        (
            "prototype/remainder/corpus/fdo76098.docx",
            "word/charts/chart1.xml",
            ChartType::Pie,
            Some("Sales"),
            1,
        ),
        (
            "prototype/remainder/corpus/testWORD_2006ml.docx",
            "word/charts/chart1.xml",
            ChartType::Column,
            Some("This is the chart title"),
            3,
        ),
    ];
    for (file, part, ty, title, n) in expected {
        let charts = corpus_charts(file);
        let (_, root) = charts
            .iter()
            .find(|(name, _)| name == part)
            .unwrap_or_else(|| panic!("{file} has no {part}"));
        let c = chart::read(root).unwrap_or_else(|| panic!("{file} {part} does not read"));
        assert_eq!(c.ty, *ty, "{file} {part}");
        assert_eq!(c.title.as_deref(), *title, "{file} {part}");
        assert_eq!(c.series.len(), *n, "{file} {part}");
    }
}

#[test]
fn default_namespace_chart_reads_its_refs_without_caches() {
    let charts = corpus_charts("crates/hanji-xlsx/corpus/korean-sales.xlsx");
    let c = chart::read(&charts[0].1).unwrap();
    assert_eq!(
        c.series[0],
        Series {
            name: Text::Ref {
                f: "'매출'!D3".into(),
                cached: String::new()
            },
            categories: Some(Values {
                f: Some("'매출'!$B$4:$B$18".into()),
                points: vec![]
            }),
            values: Values {
                f: Some("'매출'!$D$4:$D$18".into()),
                points: vec![]
            },
        }
    );
}

#[test]
fn literal_series_names_and_values_read_as_literals() {
    let charts = corpus_charts("crates/hanji-xlsx/corpus/WithThreeCharts.xlsx");
    let area = chart::read(&charts[2].1).unwrap();
    assert_eq!(area.series[0].name, Text::Literal("Squares".into()));
    assert_eq!(area.series[0].categories, None);
    assert_eq!(area.series[0].values.points[5].as_deref(), Some("100"));
    let budget = corpus_charts("crates/hanji-xlsx/corpus/simple-monthly-budget.xlsx");
    let c = chart::read(&budget[0].1).unwrap();
    assert_eq!(c.series[0].name, Text::Literal("ChartData".into()));
}

#[test]
fn embedded_sheet_charts_in_the_usual_layout_give_a_table_and_others_do_not() {
    let usual = [
        (
            "crates/hanji-pptx/corpus/audit/synth-modern-pitch.pptx",
            4,
            2,
        ),
        (
            "crates/hanji-pptx/corpus/audit/synth-korean-report.pptx",
            3,
            1,
        ),
        (
            "crates/hanji-pptx/corpus/audit/onlyoffice-sample.pptx",
            6,
            3,
        ),
        ("crates/hanji-pptx/corpus/shp-shapes.pptx", 4, 1),
        ("prototype/remainder/corpus/loadAndSave.docx", 4, 1),
        ("prototype/remainder/corpus/testWORD_2006ml.docx", 4, 3),
    ];
    for (file, rows, cols) in usual {
        let c = chart::read(&corpus_charts(file)[0].1).unwrap();
        let (sheet, t) = chart::table_of(&c).unwrap_or_else(|| panic!("{file} has no table"));
        assert_eq!(sheet, "Sheet1", "{file}");
        assert_eq!((t.categories.len(), t.series.len()), (rows, cols), "{file}");
    }
    for file in [
        "prototype/remainder/corpus/fdo76098.docx",
        "crates/hanji-xlsx/corpus/WithChart.xlsx",
        "crates/hanji-xlsx/corpus/korean-sales.xlsx",
    ] {
        let c = chart::read(&corpus_charts(file)[0].1).unwrap();
        assert_eq!(chart::table_of(&c), None, "{file}");
    }
}

fn synthetic(plot_area: &str) -> Element {
    let s = format!(
        "<c:chartSpace xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\"><c:chart><c:plotArea>{plot_area}</c:plotArea></c:chart></c:chartSpace>"
    );
    xml::parse(s.as_bytes()).unwrap().root
}

const SER: &str = "<c:ser><c:idx val=\"0\"/><c:order val=\"0\"/><c:val><c:numLit><c:ptCount val=\"2\"/><c:pt idx=\"1\"><c:v>3</c:v></c:pt></c:numLit></c:val></c:ser>";

#[test]
fn combination_3d_other_and_multi_level_charts_read_as_none() {
    let cases = [
        format!("<c:bar3DChart><c:barDir val=\"col\"/><c:grouping val=\"clustered\"/>{SER}</c:bar3DChart>"),
        format!("<c:barChart><c:barDir val=\"col\"/>{SER}</c:barChart><c:lineChart>{SER}</c:lineChart>"),
        format!("<c:radarChart>{SER}</c:radarChart>"),
        format!("<c:ofPieChart>{SER}</c:ofPieChart>"),
        format!("<c:lineChart><c:grouping val=\"percentStacked\"/>{SER}</c:lineChart>"),
        format!("<c:areaChart><c:grouping val=\"percentStacked\"/>{SER}</c:areaChart>"),
        "<c:barChart><c:barDir val=\"col\"/><c:ser><c:idx val=\"0\"/><c:order val=\"0\"/><c:cat><c:multiLvlStrRef><c:f>S!$A$2:$B$3</c:f></c:multiLvlStrRef></c:cat><c:val><c:numLit/></c:val></c:ser></c:barChart>".to_string(),
        "<c:pieChart><c:ser><c:idx val=\"0\"/><c:order val=\"0\"/></c:ser></c:pieChart>".to_string(),
        "<c:pieChart><c:ser><c:idx val=\"0\"/><c:order val=\"0\"/><c:val><c:numLit><c:ptCount val=\"99999999999\"/></c:numLit></c:val></c:ser></c:pieChart>".to_string(),
    ];
    for case in cases {
        let root = synthetic(&case);
        assert_eq!(chart::read(&root), None, "{case}");
        assert!(
            chart::set_type(&mut root.clone(), ChartType::Line).is_err(),
            "{case}"
        );
        assert!(chart::set_series(&mut root.clone(), &[]).is_err(), "{case}");
    }
    let ok = synthetic(&format!(
        "<c:lineChart><c:grouping val=\"stacked\"/>{SER}</c:lineChart>"
    ));
    let c = chart::read(&ok).unwrap();
    assert_eq!(c.ty, ChartType::StackedLine);
    assert_eq!(c.series[0].values.points, vec![None, Some("3".to_string())]);
}

#[test]
fn chart_type_names_round_trip() {
    let names = [
        "column",
        "stacked-column",
        "percent-column",
        "bar",
        "stacked-bar",
        "percent-bar",
        "line",
        "stacked-line",
        "area",
        "stacked-area",
        "pie",
        "doughnut",
        "scatter",
    ];
    for n in names {
        assert_eq!(ChartType::from_name(n).map(ChartType::name), Some(n));
    }
    assert_eq!(ChartType::from_name("radar"), None);
}

#[test]
fn set_type_column_to_line_to_pie_to_column_reproduces_excels_whole_chart_parts() {
    let mut root = chart_xml("excel-new.xml");
    chart::set_type(&mut root, ChartType::Line).unwrap();
    assert_eq!(canon(&root), canon(&chart_xml("excel-line.xml")));
    chart::set_type(&mut root, ChartType::Pie).unwrap();
    assert_eq!(canon(&root), canon(&chart_xml("excel-pie.xml")));
    chart::set_type(&mut root, ChartType::Column).unwrap();
    assert_eq!(canon(&root), canon(&chart_xml("excel-new.xml")));
}

#[test]
fn set_type_to_the_same_type_changes_nothing() {
    let mut root = chart_xml("powerpoint-p1.xml");
    chart::set_type(&mut root, ChartType::Column).unwrap();
    assert_eq!(root.to_xml(), chart_xml("powerpoint-p1.xml").to_xml());
}

#[test]
fn set_type_through_every_type_reads_back_each_type_with_its_series() {
    let original = chart::read(&chart_xml("powerpoint-p1.xml")).unwrap();
    let mut root = chart_xml("powerpoint-p1.xml");
    let order = [
        ChartType::StackedColumn,
        ChartType::PercentBar,
        ChartType::Bar,
        ChartType::Line,
        ChartType::StackedLine,
        ChartType::Area,
        ChartType::StackedArea,
        ChartType::Scatter,
        ChartType::Doughnut,
        ChartType::Pie,
        ChartType::Scatter,
        ChartType::PercentColumn,
        ChartType::Column,
    ];
    for ty in order {
        chart::set_type(&mut root, ty).unwrap();
        let c = chart::read(&root).unwrap_or_else(|| panic!("{} does not read", ty.name()));
        assert_eq!(c.ty, ty);
        assert_eq!(c.series, original.series, "{}", ty.name());
        let area = root
            .elements()
            .find(|e| e.local() == "chart")
            .and_then(|c| c.elements().find(|e| e.local() == "plotArea"))
            .unwrap();
        let axes: Vec<&str> = area
            .elements()
            .filter(|e| e.local().ends_with("Ax"))
            .map(|e| e.local())
            .collect();
        let want: &[&str] = match ty {
            ChartType::Pie | ChartType::Doughnut => &[],
            ChartType::Scatter => &["valAx", "valAx"],
            _ => &["catAx", "valAx"],
        };
        assert_eq!(axes, want, "{}", ty.name());
    }
    let p = plot(&root);
    let bar = |local: &str| {
        p.elements()
            .find(|e| e.local() == local)
            .and_then(|e| e.get("val"))
    };
    assert_eq!(bar("gapWidth").as_deref(), Some("150"));
    assert_eq!(bar("overlap"), None);
}

#[test]
fn set_type_from_a_filled_series_to_a_line_strokes_it_in_its_colour() {
    let mut root = chart_xml("powerpoint-p1.xml");
    chart::set_type(&mut root, ChartType::Line).unwrap();
    let ser = plot(&root).elements().find(|e| e.local() == "ser").unwrap();
    let sp = ser.elements().find(|e| e.local() == "spPr").unwrap();
    assert_eq!(
        sp.to_xml(),
        "<c:spPr><a:ln w=\"28575\" cap=\"rnd\"><a:solidFill><a:schemeClr val=\"accent1\"/></a:solidFill><a:round/></a:ln><a:effectLst/></c:spPr>"
    );
}

#[test]
fn set_title_on_excels_new_chart_writes_excels_title() {
    let mut root = chart_xml("excel-new.xml");
    chart::set_title(&mut root, Some("분기별 실적")).unwrap();
    let chart_el = |r: &Element| r.elements().find(|e| e.local() == "chart").unwrap().clone();
    let got = chart_el(&root);
    let want = chart_el(&chart_xml("excel-value.xml"));
    let first_two =
        |c: &Element| -> Vec<String> { c.elements().take(2).map(|e| e.to_xml()).collect() };
    assert_eq!(first_two(&got), first_two(&want));
    assert_eq!(
        chart::read(&root).unwrap().title.as_deref(),
        Some("분기별 실적")
    );
}

#[test]
fn set_title_keeps_title_formatting_writes_lines_as_paragraphs_and_removes() {
    let charts = corpus_charts("prototype/remainder/corpus/testWORD_2006ml.docx");
    let mut root = charts[0].1.clone();
    chart::set_title(&mut root, Some("첫 줄\n둘째 줄")).unwrap();
    assert_eq!(
        chart::read(&root).unwrap().title.as_deref(),
        Some("첫 줄\n둘째 줄")
    );
    let xml_text = root.to_xml();
    assert!(xml_text.contains("<a:defRPr sz=\"1400\""), "{xml_text}");
    assert!(xml_text.contains("<a:r><a:rPr lang=\"en-US\"/><a:t>첫 줄</a:t></a:r>"));
    chart::set_title(&mut root, None).unwrap();
    assert_eq!(chart::read(&root).unwrap().title, None);
    assert!(root.to_xml().contains("<c:autoTitleDeleted val=\"1\"/>"));
}

#[test]
fn set_title_on_a_default_namespace_chart_declares_drawingml() {
    let charts = corpus_charts("crates/hanji-xlsx/corpus/korean-sales.xlsx");
    let mut root = charts[0].1.clone();
    chart::set_title(&mut root, Some("새 제목")).unwrap();
    let out = xml::write_doc(&xml::Doc {
        prolog: String::new(),
        root: root.clone(),
        epilog: String::new(),
    });
    let reparsed = xml::parse(&out).unwrap().root;
    assert_eq!(
        chart::read(&reparsed).unwrap().title.as_deref(),
        Some("새 제목")
    );
    assert!(xml::canon_part(&out)
        .unwrap()
        .contains("{http://schemas.openxmlformats.org/drawingml/2006/main}t>새 제목"));
}

#[test]
fn set_series_adding_a_row_reproduces_excels_addrow_part() {
    let mut root = chart_xml("excel-value.xml");
    let want = chart_xml("excel-addrow.xml");
    chart::set_series(&mut root, &chart::read(&want).unwrap().series).unwrap();
    assert_eq!(canon(&root), canon(&want));
}

#[test]
fn set_series_reproduces_powerpoints_row_and_new_series_parts() {
    let mut root = chart_xml("powerpoint-p1.xml");
    let p2 = chart_xml("powerpoint-p2.xml");
    chart::set_series(&mut root, &chart::read(&p2).unwrap().series).unwrap();
    assert_eq!(canon(&root), canon(&p2));
    let p3 = chart_xml("powerpoint-p3.xml");
    chart::set_series(&mut root, &chart::read(&p3).unwrap().series).unwrap();
    assert_eq!(canon(&root), canon(&p3));
    chart::set_series(&mut root, &chart::read(&p2).unwrap().series).unwrap();
    assert_eq!(canon(&root), canon(&p2));
}

#[test]
fn set_series_refuses_text_values_and_keeps_literals_literal() {
    let mut root = chart_xml("excel-new.xml");
    let mut series = chart::read(&root).unwrap().series;
    series[0].values.points[1] = Some("많이".into());
    let err = chart::set_series(&mut root, &series).unwrap_err();
    assert_eq!(err, "\"많이\" is not a number; a chart plots numbers");
    assert_eq!(canon(&root), canon(&chart_xml("excel-new.xml")));

    let charts = corpus_charts("crates/hanji-xlsx/corpus/simple-monthly-budget.xlsx");
    let mut budget = charts[0].1.clone();
    let mut series = chart::read(&budget).unwrap().series;
    series[0].values.points.push(Some(" 1e3 ".into()));
    chart::set_series(&mut budget, &series).unwrap();
    let back = chart::read(&budget).unwrap().series;
    assert_eq!(
        back[0].values.points.last().unwrap().as_deref(),
        Some("1e3")
    );
    assert_eq!(back[0].name, series[0].name);
    assert_eq!(back[0].categories, series[0].categories);
}

#[test]
fn set_series_on_a_scatter_writes_x_and_y_values() {
    let mut root = chart_xml("excel-new.xml");
    chart::set_type(&mut root, ChartType::Scatter).unwrap();
    let series = vec![Series {
        name: Text::Literal("점".into()),
        categories: Some(Values {
            f: None,
            points: vec![Some("1".into()), Some("2.5".into())],
        }),
        values: Values {
            f: None,
            points: vec![Some("-3".into()), None],
        },
    }];
    chart::set_series(&mut root, &series).unwrap();
    assert_eq!(chart::read(&root).unwrap().series, series);
    let ser = plot(&root).elements().find(|e| e.local() == "ser").unwrap();
    let locals: Vec<&str> = ser.elements().map(|e| e.local()).collect();
    assert_eq!(
        locals,
        ["idx", "order", "tx", "xVal", "yVal", "smooth", "extLst"]
    );
    assert!(ser.to_xml().contains("<c:xVal><c:numLit>"));
}

#[test]
fn refs_for_writes_absolute_references_and_quotes_sheets_that_need_it() {
    let t = DataTable {
        categories: vec!["1분기".into(), String::new()],
        series: vec![("매출".into(), vec![Some("1".into()), None])],
    };
    let s = chart::refs_for("Sheet1", &t);
    assert_eq!(
        s[0].name,
        Text::Ref {
            f: "Sheet1!$B$1".into(),
            cached: "매출".into()
        }
    );
    assert_eq!(
        s[0].categories.as_ref().unwrap().f.as_deref(),
        Some("Sheet1!$A$2:$A$3")
    );
    assert_eq!(
        s[0].categories.as_ref().unwrap().points,
        vec![Some("1분기".into()), None]
    );
    assert_eq!(s[0].values.f.as_deref(), Some("Sheet1!$B$2:$B$3"));
    let quoted = |sheet: &str| chart::refs_for(sheet, &t)[0].values.f.clone().unwrap();
    assert_eq!(quoted("My Sheet"), "'My Sheet'!$B$2:$B$3");
    assert_eq!(quoted("매출"), "매출!$B$2:$B$3");
    assert_eq!(quoted("A1"), "'A1'!$B$2:$B$3");
    assert_eq!(quoted("2024"), "'2024'!$B$2:$B$3");
    assert_eq!(quoted("Bob's"), "'Bob''s'!$B$2:$B$3");
    let back = Chart {
        ty: ChartType::Column,
        title: None,
        series: chart::refs_for("My Sheet", &t),
    };
    assert_eq!(chart::table_of(&back), Some(("My Sheet".into(), t)));
}

fn part_text(xlsx: &[u8], name: &str) -> String {
    let parts = package::read(xlsx).unwrap();
    String::from_utf8(package::get(&parts, name).unwrap().to_vec()).unwrap()
}

fn part_root(xlsx: &[u8], name: &str) -> Element {
    xml::parse(part_text(xlsx, name).as_bytes()).unwrap().root
}

fn cells(xlsx: &[u8]) -> Vec<(String, Option<String>, String)> {
    let sheet = part_root(xlsx, "xl/worksheets/sheet1.xml");
    let mut out = vec![];
    sheet.walk(&mut |e| {
        if e.local() == "c" {
            let v = e
                .elements()
                .find(|x| x.local() == "v")
                .map(|v| v.text_of(&["v"]));
            out.push((e.get("r").unwrap(), e.get("t"), v.unwrap_or_default()));
        }
    });
    out
}

fn without_column_uid(mut table: Element) -> String {
    table.walk_mut(&mut |e| {
        e.remove_attr("xr3:uid");
    });
    canon(&table)
}

#[test]
fn write_workbook_adding_a_row_and_a_column_reproduces_powerpoints_tables_and_strings() {
    let p1 = fixture("powerpoint-p1.xlsx");
    let (sheet, t1) =
        chart::table_of(&chart::read(&chart_xml("powerpoint-p1.xml")).unwrap()).unwrap();
    let (_, t2) = chart::table_of(&chart::read(&chart_xml("powerpoint-p2.xml")).unwrap()).unwrap();
    let (_, t3) = chart::table_of(&chart::read(&chart_xml("powerpoint-p3.xml")).unwrap()).unwrap();
    assert_eq!(sheet, "Sheet1");
    assert_eq!((t1.categories.len(), t1.series.len()), (4, 3));

    let w2 = chart::write_workbook(&p1, &sheet, &t1, &t2).unwrap();
    let p2 = fixture("powerpoint-p2.xlsx");
    for part in ["xl/tables/table1.xml", "xl/sharedStrings.xml"] {
        assert_eq!(
            canon(&part_root(&w2, part)),
            canon(&part_root(&p2, part)),
            "{part}"
        );
    }
    assert_eq!(cells(&w2), cells(&p2));

    let w3 = chart::write_workbook(&w2, &sheet, &t2, &t3).unwrap();
    let p3 = fixture("powerpoint-p3.xlsx");
    assert_eq!(
        without_column_uid(part_root(&w3, "xl/tables/table1.xml")),
        without_column_uid(part_root(&p3, "xl/tables/table1.xml"))
    );
    assert_eq!(
        canon(&part_root(&w3, "xl/sharedStrings.xml")),
        canon(&part_root(&p3, "xl/sharedStrings.xml"))
    );
    assert_eq!(cells(&w3), cells(&p3));
    let dims = |x: &[u8]| {
        part_root(x, "xl/worksheets/sheet1.xml")
            .elements()
            .find(|e| e.local() == "dimension")
            .unwrap()
            .get("ref")
    };
    assert_eq!(dims(&w3), dims(&p3));

    let untouched = |x: &[u8]| {
        package::read(x)
            .unwrap()
            .into_iter()
            .filter(|p| {
                !matches!(
                    p.name.as_str(),
                    "xl/worksheets/sheet1.xml" | "xl/sharedStrings.xml" | "xl/tables/table1.xml"
                )
            })
            .map(|p| (p.name, p.data))
            .collect::<Vec<_>>()
    };
    assert_eq!(untouched(&w3), untouched(&p1));
}

#[test]
fn write_workbook_new_cells_take_the_style_above_and_to_the_left() {
    let p1 = fixture("powerpoint-p1.xlsx");
    let (sheet, t1) =
        chart::table_of(&chart::read(&chart_xml("powerpoint-p1.xml")).unwrap()).unwrap();
    let (_, t3) = chart::table_of(&chart::read(&chart_xml("powerpoint-p3.xml")).unwrap()).unwrap();
    let w = chart::write_workbook(&p1, &sheet, &t1, &t3).unwrap();
    let text = part_text(&w, "xl/worksheets/sheet1.xml");
    assert!(
        text.contains("<c r=\"E1\" s=\"1\" t=\"s\"><v>8</v></c>"),
        "{text}"
    );
    assert!(
        text.contains("<c r=\"A6\" s=\"1\" t=\"s\"><v>9</v></c>"),
        "{text}"
    );
    assert!(text.contains("<c r=\"E6\" s=\"1\"><v>5</v></c>"), "{text}");
    assert!(text.contains("<row r=\"6\" spans=\"1:5\">"), "{text}");
}

#[test]
fn write_workbook_with_an_unchanged_table_returns_the_same_bytes() {
    let p1 = fixture("powerpoint-p1.xlsx");
    let (sheet, t1) =
        chart::table_of(&chart::read(&chart_xml("powerpoint-p1.xml")).unwrap()).unwrap();
    assert_eq!(chart::write_workbook(&p1, &sheet, &t1, &t1).unwrap(), p1);
}

#[test]
fn write_workbook_removing_rows_and_columns_shrinks_the_sheet_and_table() {
    let p3 = fixture("powerpoint-p3.xlsx");
    let (sheet, t3) =
        chart::table_of(&chart::read(&chart_xml("powerpoint-p3.xml")).unwrap()).unwrap();
    let mut small = t3.clone();
    small.categories.truncate(2);
    small.series.truncate(1);
    small.series[0].1.truncate(2);
    small.series[0].1[1] = None;
    let w = chart::write_workbook(&p3, &sheet, &t3, &small).unwrap();
    let names: Vec<String> = cells(&w).into_iter().map(|c| c.0).collect();
    assert_eq!(names, ["A1", "B1", "A2", "B2", "A3"]);
    let table = part_root(&w, "xl/tables/table1.xml");
    assert_eq!(table.get("ref").as_deref(), Some("A1:B3"));
    let cols = table
        .elements()
        .find(|e| e.local() == "tableColumns")
        .unwrap();
    assert_eq!(cols.get("count").as_deref(), Some("2"));
    let sst = part_root(&w, "xl/sharedStrings.xml");
    assert_eq!(sst.get("count").as_deref(), Some("4"));
    assert_eq!(sst.get("uniqueCount").as_deref(), Some("10"));
    let dim = part_root(&w, "xl/worksheets/sheet1.xml");
    let dim = dim.elements().find(|e| e.local() == "dimension").unwrap();
    assert_eq!(dim.get("ref").as_deref(), Some("A1:B3"));
}

#[test]
fn write_workbook_refuses_text_values_and_duplicate_table_headers() {
    let p1 = fixture("powerpoint-p1.xlsx");
    let (sheet, t1) =
        chart::table_of(&chart::read(&chart_xml("powerpoint-p1.xml")).unwrap()).unwrap();
    let mut bad = t1.clone();
    bad.series[0].1[0] = Some("n/a".into());
    assert_eq!(
        chart::write_workbook(&p1, &sheet, &t1, &bad).unwrap_err(),
        "\"n/a\" is not a number; a chart plots numbers"
    );
    let mut dup = t1.clone();
    dup.series[1].0 = "계열 1".into();
    assert!(chart::write_workbook(&p1, &sheet, &t1, &dup).is_err());
    assert!(chart::write_workbook(&p1, "Nope", &t1, &bad).is_err());
}

fn part(name: &str, data: &str) -> Part {
    Part {
        name: name.into(),
        data: data.as_bytes().to_vec(),
        dos_time: 0,
        external_attr: 0,
        deflate: true,
    }
}

#[test]
fn write_workbook_without_shared_strings_writes_inline_strings() {
    let rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let xlsx = package::write(&[
        part("[Content_Types].xml", "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"/>"),
        part("_rels/.rels", &format!("<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{rel}/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>")),
        part("xl/workbook.xml", &format!("<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"{rel}\"><sheets><sheet name=\"My Data\" sheetId=\"1\" r:id=\"rId7\"/></sheets></workbook>")),
        part("xl/_rels/workbook.xml.rels", &format!("<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId7\" Type=\"{rel}/worksheet\" Target=\"worksheets/sheet1.xml\"/></Relationships>")),
        part("xl/worksheets/sheet1.xml", "<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><dimension ref=\"A1:B2\"/><sheetData><row r=\"1\"><c r=\"B1\" t=\"inlineStr\"><is><t>a</t></is></c></row><row r=\"2\"><c r=\"A2\" t=\"inlineStr\"><is><t>x</t></is></c><c r=\"B2\" s=\"3\"><v>1</v></c></row></sheetData></worksheet>"),
    ])
    .unwrap();
    let old = DataTable {
        categories: vec!["x".into()],
        series: vec![("a".into(), vec![Some("1".into())])],
    };
    let new = DataTable {
        categories: vec!["x".into(), " y ".into()],
        series: vec![("a".into(), vec![Some("1".into()), Some("2".into())])],
    };
    let w = chart::write_workbook(&xlsx, "My Data", &old, &new).unwrap();
    let text = part_text(&w, "xl/worksheets/sheet1.xml");
    assert_eq!(
        text,
        "<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><dimension ref=\"A1:B3\"/><sheetData><row r=\"1\"><c r=\"B1\" t=\"inlineStr\"><is><t>a</t></is></c></row><row r=\"2\"><c r=\"A2\" t=\"inlineStr\"><is><t>x</t></is></c><c r=\"B2\" s=\"3\"><v>1</v></c></row><row r=\"3\"><c r=\"A3\" t=\"inlineStr\"><is><t xml:space=\"preserve\"> y </t></is></c><c r=\"B3\" s=\"3\"><v>2</v></c></row></sheetData></worksheet>"
    );
}

#[test]
fn a_label_names_the_type_and_the_title() {
    let root = |plots: &str, title: &str| {
        let s = format!(
            r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><c:chart>{title}<c:plotArea><c:layout/>{plots}</c:plotArea></c:chart></c:chartSpace>"#
        );
        xml::parse(s.as_bytes()).unwrap().root
    };
    let title = r#"<c:title><c:tx><c:rich><a:bodyPr/><a:p><a:r><a:t>Sales</a:t></a:r></a:p></c:rich></c:tx></c:title>"#;
    let bar = r#"<c:barChart><c:barDir val="bar"/><c:grouping val="stacked"/></c:barChart>"#;
    for (plots, title, label) in [
        ("<c:pieChart/>", title, r#"pie "Sales""#),
        (bar, "", "stacked-bar"),
        ("<c:bar3DChart/>", title, r#"bar3D "Sales""#),
        (&format!("{bar}<c:lineChart/>"), "", "combination"),
        ("", "", "chart"),
    ] {
        assert_eq!(chart::label(&root(plots, title)), label, "{plots}");
    }
}
