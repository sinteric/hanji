//! Charts (DESIGN.md §6 round 11 B): one `<chart …/>` line holding a
//! Presentation chart's data or a Spreadsheet chart's ranges.

use hanji_format::chart::{SeriesName, CHART_TYPES};
use hanji_format::sheet::SheetItem;
use hanji_format::*;

const FM: &str = "---\ntype: presentation\nformat: pptx\nschema: 1\n---\n\n";

fn names() -> Names {
    Names {
        layouts: Some(vec![Layout {
            name: "Title Only".into(),
            slots: vec!["title".into()],
            ty: None,
        }]),
        shapes: Some(vec![
            ("s3".into(), "Chart 2".into()),
            ("s4".into(), "TextBox 3".into()),
        ]),
        ..Default::default()
    }
}

const SLIDE: &str = "layout: Title Only\n::title::\n분기별 실적\n<chart id=\"s3\" name=\"Chart 2\" box=\"64 120 480 340\" type=column title=\"분기별 실적\" categories=\"2026/1분기|유지보수, 교육|3분기\" series=\"매출: 1.2|2.1|3.3; 해외 비용: 1.8||2.4\"/>\n<shape id=\"s4\" name=\"TextBox 3\" box=\"560 140 200 40\">단위: 억 원</shape>\n";

fn parse(body: &str) -> Result<ParsedPresentation, Vec<Diagnostic>> {
    parse_presentation(&format!("{FM}{body}"), &names())
}

fn errors(body: &str) -> String {
    match parse(body) {
        Ok(_) => String::new(),
        Err(e) => e
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn chart(p: &ParsedPresentation) -> &ChartItem {
    p.pres.slides[0]
        .items
        .iter()
        .find_map(|it| match it {
            SlideItem::Chart(c) => Some(c),
            _ => None,
        })
        .expect("a chart")
}

#[test]
fn a_slide_chart_reads_and_writes_back_as_written() {
    let p = parse(SLIDE).unwrap_or_else(|e| panic!("{}", diag::render(&e)));
    let c = chart(&p);
    assert_eq!((c.id.as_str(), c.ty.as_str()), ("s3", "column"));
    assert_eq!(c.title.as_deref(), Some("분기별 실적"));
    assert_eq!(c.data.categories[1], "유지보수, 교육");
    assert_eq!(c.data.series[1].name, "해외 비용");
    assert_eq!(c.data.series[1].values[1], None);
    assert_eq!(serialize_presentation(&p.pres), format!("{FM}{SLIDE}"));
}

#[test]
fn a_new_chart_has_no_id_and_needs_a_box() {
    let new = SLIDE.replace("id=\"s3\" name=\"Chart 2\" ", "");
    let p = parse(&new).unwrap_or_else(|e| panic!("{}", diag::render(&e)));
    assert!(chart(&p).id.is_empty());
    let e = errors(&new.replace("box=\"64 120 480 340\" ", ""));
    assert!(e.contains("a new chart needs its box"), "{e}");
}

#[test]
fn chart_errors_say_what_is_wrong() {
    for (from, to, want) in [
        ("1.8||2.4", "1.8|2.4", "2 values for 3 categories"),
        ("1.2|2.1", "1,200|2.1", "not a number"),
        ("type=column", "type=radar", "not a chart type"),
        ("type=column", "type=3d-pie", "not a chart type"),
        (
            "name=\"Chart 2\"",
            "name=\"Chart 9\"",
            "not a chart of this file",
        ),
        ("id=\"s3\" ", "", "both id and name"),
        ("\"/>\n<shape", "\">\n<shape", "closed by />"),
        (
            " title=\"분기별 실적\" categories",
            " colour=red categories",
            "no attribute",
        ),
    ] {
        let e = errors(&SLIDE.replace(from, to));
        assert!(e.contains(want), "{from} → {to}: {e}");
    }
}

#[test]
fn every_chart_type_parses() {
    for ty in CHART_TYPES {
        let body = SLIDE.replace("type=column", &format!("type={ty}"));
        assert_eq!(errors(&body), "", "{ty}");
    }
}

const SHEET: &str = "---\ntype: spreadsheet\nformat: xlsx\nschema: 1\n---\n\n<sheet name=\"매출\" range=\"A1:E18\">\n\n<chart name=\"차트 1\" anchor=\"H5:M20\" type=column title=\"지점별 매출\" categories=매출!$B$4:$B$18 series=\"매출!D3: 매출!$D$4:$D$18; &quot;목표&quot;: 'My Sheet'!$G$4:$G$18\"/>\n\n<shape name=\"안내\" anchor=\"H22:K24\">수치는 매출 시트에서 고칩니다.</shape>\n</sheet>\n";

#[test]
fn a_sheet_chart_reads_and_writes_back_as_written() {
    let s = parse_spreadsheet(SHEET, &Names::default())
        .unwrap_or_else(|e| panic!("{}", diag::render(&e)));
    let SheetItem::Chart(c) = &s.sheets[0].items[0] else {
        panic!("{:?}", s.sheets[0].items)
    };
    assert_eq!((c.name.as_str(), c.anchor.as_str()), ("차트 1", "H5:M20"));
    assert_eq!(c.categories.as_deref(), Some("매출!$B$4:$B$18"));
    assert_eq!(c.series[1].name, SeriesName::Text("목표".into()));
    assert_eq!(c.series[1].values, "'My Sheet'!$G$4:$G$18");
    assert_eq!(serialize_spreadsheet(&s), SHEET);
}

#[test]
fn sheet_chart_errors_say_what_is_wrong() {
    for (from, to, want) in [
        ("매출!$D$4:$D$18;", "매출!$D$4:D;", "is not a range"),
        (
            "categories=매출!$B$4:$B$18",
            "categories=$B$4:$B$18",
            "names its sheet",
        ),
        ("type=column", "type=radar", "not a chart type"),
        ("anchor=\"H5:M20\" ", "", "a name, an anchor"),
    ] {
        let e = match parse_spreadsheet(&SHEET.replace(from, to), &Names::default()) {
            Ok(_) => String::new(),
            Err(e) => diag::render(&e),
        };
        assert!(e.contains(want), "{from} → {to}: {e}");
    }
}

const DOC_FM: &str = "---\ntype: document\nformat: docx\nschema: 1\n---\n";
const DOC_LINE: &str = "<chart width=432pt height=252pt type=pie title=\"분기 매출\" categories=\"1분기|2분기|3분기\" series=\"매출: 8.2|3.2|1.4\"/>";

fn doc_errors(body: &str) -> String {
    match hanji_format::parse(&format!("{DOC_FM}{body}")) {
        Ok(_) => String::new(),
        Err(e) => diag::render(&e),
    }
}

#[test]
fn a_document_chart_reads_and_writes_back_as_written() {
    let text = format!(
        "{DOC_FM}앞 문단\n\n{DOC_LINE}\n\n<chart type=bar categories=\"a\" series=\"x: 1\"/>\n"
    );
    let d = hanji_format::parse(&text).unwrap_or_else(|e| panic!("{}", diag::render(&e)));
    let Block::Chart(c) = &d.blocks[1] else {
        panic!("{:?}", d.blocks[1]);
    };
    assert_eq!(c.size, Some((4320, 2520)));
    assert_eq!(c.ty, "pie");
    assert_eq!(c.title.as_deref(), Some("분기 매출"));
    assert_eq!(c.data.series[0].values[0].as_deref(), Some("8.2"));
    let Block::Chart(bare) = &d.blocks[2] else {
        panic!("{:?}", d.blocks[2]);
    };
    assert_eq!((bare.size, bare.title.as_deref()), (None, None));
    assert_eq!(serialize(&d), text);
}

#[test]
fn document_chart_errors_say_what_is_wrong() {
    for (line, want) in [
        (DOC_LINE.replace("width=432pt ", ""), "both"),
        (
            DOC_LINE.replace("<chart ", "<chart id=\"s3\" "),
            "has no id",
        ),
        (
            DOC_LINE.replace("<chart ", "<chart box=\"1 2 3 4\" "),
            "box",
        ),
        (
            DOC_LINE.replace("type=pie", "type=radar"),
            "not a chart type",
        ),
        (DOC_LINE.replace("|1.4\"", "\""), "values for 3 categories"),
        (DOC_LINE.replace("/>", "/> 뒤"), "a line of its own"),
        (format!("본문 {DOC_LINE}"), "a line of its own"),
    ] {
        let e = doc_errors(&format!("{line}\n"));
        assert!(e.contains(want), "{line}: {e}");
    }
}
