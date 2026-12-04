//! Tables on slides (DESIGN.md §5.3): a `<table …>` line, its pipe rows,
//! and `</table>`.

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
            ("s3".into(), "Table 2".into()),
            ("s4".into(), "Picture 3".into()),
        ]),
        table_styles: Some(vec![
            "Medium Style 2 - Accent 1".into(),
            "Medium Style 4".into(),
        ]),
        ..Default::default()
    }
}

const SLIDE: &str = "layout: Title Only\n::title::\n분기별 매출\n<table id=\"s3\" name=\"Table 2\" box=\"72 144 576 144\" cols=\"192 192 192\" style=\"Medium Style 2 - Accent 1\" look=\"header-row banded-rows\" size=18pt>\n| 분기 | 매출 | 증감 |\n|---|---|---|\n| 1분기 | 1,120 | +3% {color=#C00000} |\n| {fill=#FFF2CC} 합계 || **+8%**<p/>잠정 |\n</table>\n<picture id=\"s4\" name=\"Picture 3\" box=\"576 396 72 36\" src=\"media/image1.png\"/>\n";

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

fn table(p: &ParsedPresentation) -> &TableItem {
    p.pres.slides[0]
        .items
        .iter()
        .find_map(|it| match it {
            SlideItem::Table(t) => Some(t),
            _ => None,
        })
        .expect("a table")
}

#[test]
fn a_table_reads_and_writes_back_as_written() {
    let p = parse(SLIDE).unwrap_or_else(|e| panic!("{}", diag::render(&e)));
    let t = table(&p);
    assert_eq!(t.id, "s3");
    assert_eq!(t.cols, vec![192 * 12_700; 3]);
    assert_eq!(t.style.as_deref(), Some("Medium Style 2 - Accent 1"));
    assert_eq!(t.look, vec!["header-row", "banded-rows"]);
    assert_eq!(t.table.rows.len(), 3);
    assert_eq!(t.table.rows[2][1], Cell::Left);
    assert_eq!(p.pres.slides[0].items.len(), 3);
    let s = serialize_presentation(&p.pres);
    assert_eq!(s, format!("{FM}{SLIDE}"));
}

#[test]
fn look_and_cell_formatting_are_canonical() {
    let body = SLIDE
        .replace(
            "look=\"header-row banded-rows\"",
            "look=\"banded-rows header-row\"",
        )
        .replace(
            "| 1분기 | 1,120 | +3% {color=#C00000} |",
            "| 1분기 | 1,120 | [+3%]{color=#C00000} | {valign=middle}",
        );
    let p = parse(&body).unwrap_or_else(|e| panic!("{}", diag::render(&e)));
    let s = serialize_presentation(&p.pres);
    assert!(s.contains("look=\"header-row banded-rows\""), "{s}");
    assert!(
        s.contains("| {valign=middle} 1분기 | {valign=middle} 1,120 | {valign=middle} +3% {color=#C00000} |"),
        "{s}"
    );
}

#[test]
fn a_new_table_has_no_id() {
    let body = "layout: Title Only\n<table box=\"72 144 480 120\" cols=\"240 240\">\n| 지점 | 실적 |\n|---|---|\n| 강남 | 120 |\n</table>\n";
    let p = parse(body).unwrap_or_else(|e| panic!("{}", diag::render(&e)));
    assert_eq!(table(&p).id, "");
    assert_eq!(table(&p).style, None);
    assert_eq!(serialize_presentation(&p.pres), format!("{FM}{body}"));
}

#[test]
fn a_malformed_table_is_refused_with_its_reason() {
    let unclosed = SLIDE.replace("</table>\n", "");
    assert!(
        errors(&unclosed).contains("not closed"),
        "{}",
        errors(&unclosed)
    );
    let self_closed = SLIDE.replace("size=18pt>", "size=18pt/>");
    assert!(
        errors(&self_closed).contains("not closed by />"),
        "{}",
        errors(&self_closed)
    );
    let stray = SLIDE.replace("</table>\n", "</table>\n| 4분기 | 1,300 | +8% |\n");
    assert!(!errors(&stray).is_empty());
    let sum = SLIDE.replace("cols=\"192 192 192\"", "cols=\"192 192 100\"");
    assert!(errors(&sum).contains("add up to 484pt"), "{}", errors(&sum));
    let count = SLIDE.replace("cols=\"192 192 192\"", "cols=\"288 288\"");
    assert!(
        errors(&count).contains("2 widths but the table has 3 columns"),
        "{}",
        errors(&count)
    );
    let style = SLIDE.replace("Medium Style 2 - Accent 1", "Medium 9");
    assert!(
        errors(&style).contains("not a table style of this file"),
        "{}",
        errors(&style)
    );
    let look = SLIDE.replace("banded-rows\"", "zebra\"");
    assert!(
        errors(&look).contains("\"zebra\" is not one"),
        "{}",
        errors(&look)
    );
    let invented = SLIDE.replace("id=\"s3\" name=\"Table 2\"", "id=\"s9\" name=\"Table 9\"");
    assert!(
        errors(&invented).contains("not a table of this file"),
        "{}",
        errors(&invented)
    );
    let rot = SLIDE.replace(
        "box=\"72 144 576 144\"",
        "box=\"72 144 576 144\" rot=\"90\"",
    );
    assert!(
        errors(&rot).contains("cannot be rotated"),
        "{}",
        errors(&rot)
    );
    let fill = SLIDE.replace("size=18pt>", "size=18pt fill=accent1>");
    assert!(
        errors(&fill).contains("no fill, border or effects of its own"),
        "{}",
        errors(&fill)
    );
    let row = SLIDE.replace("| 1분기 | 1,120 |", "| 1분기 |");
    assert!(
        errors(&row).contains("cells but the header row has 3"),
        "{}",
        errors(&row)
    );
}
