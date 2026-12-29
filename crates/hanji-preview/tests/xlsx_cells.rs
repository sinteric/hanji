//! A worksheet read as data: its shape, and a window's cells with their look.
#[path = "fixtures/xlsx_grid.rs"]
mod fixture;

use hanji_core::cells::{CellRange, CellRef};
use hanji_preview::xlsx::grid::{Align, GridCell, SheetCells, VerticalAlign};
use hanji_preview::xlsx::{open_xlsx, FormulaResult, Workbook, XlsxOptions};

fn open(sheet: &str) -> Workbook {
    open_xlsx(
        &fixture::build(sheet, "", fixture::STYLES, &[]),
        XlsxOptions::default(),
    )
    .unwrap()
}

fn range(s: &str) -> CellRange {
    CellRange::parse(s).unwrap()
}

fn cell<'a>(cells: &'a SheetCells, at: &str) -> &'a GridCell {
    let at = CellRef::parse(at).unwrap();
    cells.cells.iter().find(|c| c.at == at).unwrap()
}

fn sheet(rows: &str, rest: &str) -> String {
    format!(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><cols><col min="2" max="3" width="10" style="1"/></cols><sheetData>{rows}</sheetData>{rest}</worksheet>"#
    )
}

#[test]
fn the_shape_gives_the_reach_and_the_sizes_that_are_not_the_default() {
    let shape = open(fixture::GRID).shape(0).unwrap();
    assert_eq!((shape.rows, shape.columns), (1_048_576, 16_384));
    assert_eq!(shape.default_row_height, 15.0);
    let heights: Vec<(u32, f64)> = shape
        .row_heights
        .iter()
        .map(|r| (r.row, r.height))
        .collect();
    assert_eq!(heights, [(1, 30.0), (5, 0.0)], "the hidden row is 0 high");
    let widths: Vec<(u32, u32, f64)> = shape
        .column_widths
        .iter()
        .map(|c| (c.first, c.last, c.width))
        .collect();
    assert_eq!(widths, [(0, 0, 108.75), (1, 1, 56.25), (2, 2, 0.0)]);
}

#[test]
fn an_empty_sheet_has_no_rows_and_a_merge_reaches_past_the_last_cell() {
    let mut empty = open(fixture::GRID);
    let shape = empty.shape(1).unwrap();
    assert_eq!((shape.rows, shape.columns), (0, 0));
    let merged = sheet(
        r#"<row r="1"><c r="A1"><v>1</v></c></row>"#,
        r#"<mergeCells><mergeCell ref="A1:D6"/></mergeCells>"#,
    );
    let shape = open(&merged).shape(0).unwrap();
    assert_eq!((shape.rows, shape.columns), (6, 4));
}

#[test]
fn a_window_gives_the_text_the_place_and_the_look_of_each_cell() {
    let cells = open(fixture::GRID).cells(0, range("A1:C5")).unwrap();
    let head = cell(&cells, "A1");
    assert_eq!(head.text, "매출 & 売上");
    assert_eq!(head.align, Align::Center);
    let look = &cells.styles[head.style];
    assert!(look.bold && look.wrap);
    assert_eq!((look.family.as_str(), look.size), ("Calibri", 14.0));
    assert_eq!(look.vertical, VerticalAlign::Center);
    let fill = look.fill.unwrap();
    assert_eq!((fill.r * 255.0).round(), 204.0);
    assert_eq!(look.bottom.unwrap().width, 1.0);
    assert!(look.left.is_none(), "a side without a line has none");

    let amount = cell(&cells, "B2");
    assert_eq!(
        (amount.text.as_str(), amount.align),
        ("1,234.50", Align::Right)
    );
    assert_eq!(cell(&cells, "A2").align, Align::Left);
    assert_eq!(cell(&cells, "B3").formula_result, FormulaResult::Missing);
    assert_eq!(cell(&cells, "A3").formula.as_deref(), Some("SUM(B2,1)"));
    let texts: Vec<&str> = cells.cells.iter().map(|c| c.text.as_str()).collect();
    assert!(
        !texts.contains(&"HIDDEN") && !texts.contains(&"999"),
        "{texts:?}"
    );
    assert_eq!(cells.merges, [range("A1:B1")]);
}

#[test]
fn a_merged_range_that_starts_outside_brings_its_first_cell_along() {
    let text = sheet(
        r#"<row r="1"><c r="A1" t="inlineStr"><is><t>wide</t></is></c></row><row r="3"><c r="B3"><v>7</v></c></row>"#,
        r#"<mergeCells><mergeCell ref="A1:B3"/></mergeCells>"#,
    );
    let cells = open(&text).cells(0, range("B2:D4")).unwrap();
    assert_eq!(cells.merges, [range("A1:B3")]);
    assert_eq!(cells.cells[0].at, CellRef::new(0, 1));
    assert_eq!(cells.cells[0].text, "wide");
    assert!(
        !cells.cells.iter().any(|c| c.at == CellRef::new(1, 3)),
        "a cell that the merged range covers is not shown"
    );
}

#[test]
fn an_empty_cell_with_the_look_of_its_row_or_column_is_there() {
    let text = sheet(
        r#"<row r="1" s="2" customFormat="1"><c r="A1"><v>2</v></c></row><row r="2"/>"#,
        "",
    );
    let cells = open(&text).cells(0, range("A1:D2")).unwrap();
    let at: Vec<String> = cells.cells.iter().map(|c| c.at.to_string()).collect();
    assert_eq!(at, ["A1", "B1", "C1", "D1", "B2", "C2"]);
    assert_eq!(cell(&cells, "A1").text, "2.00");
    assert_eq!(cells.styles.len(), 2);
}

#[test]
fn booleans_and_errors_stand_in_the_middle() {
    let text = sheet(
        r##"<row r="1"><c r="A1" t="b"><v>1</v></c><c r="D1" t="e"><v>#DIV/0!</v></c></row>"##,
        "",
    );
    let cells = open(&text).cells(0, range("A1:D1")).unwrap();
    for (at, shown) in [("A1", "TRUE"), ("D1", "#DIV/0!")] {
        let cell = cell(&cells, at);
        assert_eq!((cell.text.as_str(), cell.align), (shown, Align::Center));
    }
}

#[test]
fn a_window_past_the_budget_and_a_sheet_that_is_not_there_are_refused() {
    let mut book = open(fixture::GRID);
    assert!(book.cells(0, range("A1:A513")).is_err());
    assert!(book.cells(7, range("A1")).is_err());
    assert!(book.shape(7).is_err());
}
