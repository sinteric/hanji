//! What the operations report says they did (`OpReport::changes`).

use hanji_core::{Engine, ImportOptions, Remainder};
use hanji_xlsx::changes::{Changes, PartChange, MAX_CELLS, MAX_SHOWN};
use hanji_xlsx::{Applied, XlsxEngine};

fn opened(file: &str) -> (String, Remainder) {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("corpus")
        .join(file);
    let bytes = std::fs::read(path).expect("the corpus holds the file");
    let imported = XlsxEngine
        .import(&bytes, &ImportOptions::default())
        .expect("the corpus file opens");
    (imported.text, imported.remainder)
}

fn applied(from: &(String, Remainder), ops: &str) -> Applied {
    XlsxEngine::apply(&from.0, &from.1, ops).expect("the operations apply")
}

fn changes(file: &str, ops: &str) -> Changes {
    applied(&opened(file), ops).report.changes
}

fn told(changes: &Changes) -> Vec<String> {
    changes
        .cells
        .iter()
        .map(|c| {
            format!(
                "{}!{} {}|{}: {} -> {}",
                c.sheet,
                c.at,
                c.row_names.join(" "),
                c.column_name.as_deref().unwrap_or("-"),
                c.before,
                c.after
            )
        })
        .collect()
}

const SALES: &str = "korean-sales.xlsx";

#[test]
fn a_set_cell_is_told_as_it_shows_and_a_recalculated_one_is_not() {
    let changes = changes(
        SALES,
        r#"[{"op": "set", "range": "매출!D5", "values": [[18420000]]}]"#,
    );
    assert_eq!(
        told(&changes),
        ["매출!D5 강남 모바일|매출: 8,761,000 -> 18,420,000"]
    );
    assert_eq!(changes.cell_count, 1, "the profit formula beside it is not");
    assert!(changes.parts.is_empty(), "no other operation ran");
}

#[test]
fn a_cell_set_twice_is_one_change_and_one_set_back_is_none() {
    let twice = r#"[{"op": "set", "range": "매출!D5", "values": [[1]]},
                    {"op": "set", "range": "매출!D5", "values": [[2]]}]"#;
    assert_eq!(
        told(&changes(SALES, twice)),
        ["매출!D5 강남 모바일|매출: 8,761,000 -> 2"]
    );
    let back = r#"[{"op": "set", "range": "매출!D5", "values": [[1]]},
                   {"op": "set", "range": "매출!D5", "values": [[8761000]]}]"#;
    assert_eq!(changes(SALES, back), Changes::default());
}

#[test]
fn a_set_cell_is_followed_when_rows_move() {
    let set = r#"{"op": "set", "range": "매출!D5", "values": [[18420000]]}"#;
    for (then, at, part) in [
        (
            r#"{"op": "insert_rows", "table": "Sales", "before": 5, "rows": [{"월": "2026-01"}]}"#,
            "D6",
            PartChange::RowsAdded {
                table: "Sales".into(),
                rows: 1,
            },
        ),
        (
            r#"{"op": "delete_rows", "table": "Sales", "rows": "4"}"#,
            "D4",
            PartChange::RowsRemoved {
                table: "Sales".into(),
                rows: 1,
            },
        ),
        (
            r#"{"op": "sort", "table": "Sales", "keys": [{"column": "매출", "order": "desc"}]}"#,
            "D7",
            PartChange::RowsSorted {
                table: "Sales".into(),
            },
        ),
    ] {
        let changes = changes(SALES, &format!("[{set}, {then}]"));
        assert_eq!(
            told(&changes),
            [format!(
                "매출!{at} 강남 모바일|매출: 8,761,000 -> 18,420,000"
            )],
            "after {then}"
        );
        assert_eq!(changes.parts, [part]);
    }
    let gone = format!(r#"[{set}, {{"op": "delete_rows", "table": "Sales", "rows": "5"}}]"#);
    assert_eq!(changes(SALES, &gone).cell_count, 0, "its row is gone");
}

#[test]
fn every_other_operation_is_one_change() {
    let changes = changes(
        SALES,
        r#"[{"op": "add_column", "table": "Sales", "column": {"name": "비고", "type": "text"}},
            {"op": "fill_formula", "table": "Sales", "column": "이익", "formula": "=[@매출]"},
            {"op": "set_type", "table": "Staff", "column": "입사일", "type": "text"},
            {"op": "add_sheet", "name": "계획"},
            {"op": "add_table", "sheet": "계획", "name": "Plan", "anchor": "A1",
             "columns": [{"name": "일", "type": "text"}], "rows": [{"일": "견적"}]},
            {"op": "format", "range": "매출!A1", "set": {"bold": true}}]"#,
    );
    let table = || "Sales".to_owned();
    assert_eq!(
        changes.parts,
        [
            PartChange::ColumnAdded {
                table: table(),
                column: "비고".into()
            },
            PartChange::ColumnFilled {
                table: table(),
                column: "이익".into()
            },
            PartChange::ColumnTyped {
                table: "Staff".into(),
                column: "입사일".into()
            },
            PartChange::SheetAdded {
                sheet: "계획".into()
            },
            PartChange::TableAdded {
                sheet: "계획".into(),
                table: "Plan".into()
            },
            PartChange::Formatted {
                range: "매출!A1".into()
            },
        ]
    );
    assert_eq!(changes.cell_count, 0, "no `set` ran");
}

#[test]
fn a_cell_outside_a_table_takes_its_names_from_the_sheet() {
    let start = applied(
        &opened(SALES),
        r#"[{"op": "add_sheet", "name": "견적"},
            {"op": "set", "range": "견적!A1:C3", "values":
             [["품명", "규격", "단가"], ["바닥석", "300x600", 76000], ["안내대", "주문", 78000]]}]"#,
    );
    let made = &start.report.changes;
    assert_eq!(made.cell_count, 9, "every cell of the new sheet");
    assert_eq!(told(made)[0], "견적!A1 |-:  -> 품명");
    let then = applied(
        &(start.text, start.remainder),
        r#"[{"op": "set", "range": "견적!C2:C3", "values": [[84000], [84000]]}]"#,
    );
    assert_eq!(
        told(&then.report.changes),
        [
            "견적!C2 바닥석 300x600|단가: 76000 -> 84000",
            "견적!C3 안내대 주문|단가: 78000 -> 84000"
        ]
    );
}

#[test]
fn a_long_list_and_a_long_text_are_cut_and_still_counted() {
    let rows: Vec<String> = (0..=MAX_CELLS).map(|n| format!("[{}]", n + 1)).collect();
    let many = format!(
        r#"[{{"op": "set", "range": "요약!D1:D{}", "values": [{}]}}]"#,
        rows.len(),
        rows.join(",")
    );
    let changes_of_many = changes(SALES, &many);
    assert_eq!(changes_of_many.cells.len(), MAX_CELLS);
    assert_eq!(changes_of_many.cell_count, MAX_CELLS + 1);
    let long = "가".repeat(MAX_SHOWN + 1);
    let one = format!(r#"[{{"op": "set", "range": "요약!D1", "values": [["{long}"]]}}]"#);
    let after = &changes(SALES, &one).cells[0].after;
    assert_eq!(
        after.chars().count(),
        MAX_SHOWN + 1,
        "cut, with an ellipsis"
    );
    assert!(after.ends_with('…'), "{after}");
}

fn between(before: &Remainder, after: &Remainder) -> Changes {
    XlsxEngine::changes_between(before, after).expect("both workbooks read")
}

#[test]
fn two_workbooks_are_told_apart_like_the_operations_between_them() {
    let first = opened(SALES);
    let ops = r#"[{"op": "set", "range": "매출!D5", "values": [[18420000]]},
                  {"op": "set", "range": "매출!B6", "values": [["서초"]]}]"#;
    let done = applied(&first, ops);
    let compared = between(&first.1, &done.remainder);
    assert_eq!(
        compared.cell_count, 2,
        "recalculated formulas are not in it"
    );
    assert_eq!(compared, done.report.changes);
    assert_eq!(between(&first.1, &first.1), Changes::default());
}

fn rewritten(from: &Remainder, was: &str, now: &str) -> Remainder {
    let mut out = from.clone();
    let mut count = 0;
    for part in &mut out.parts {
        let Ok(text) = std::str::from_utf8(&part.data) else {
            continue;
        };
        if text.contains(was) {
            count += 1;
            part.data = text.replace(was, now).into_bytes();
        }
    }
    assert_eq!(count, 1, "one part holds {was}");
    out
}

#[test]
fn a_formula_put_over_a_value_is_a_change_even_with_the_same_result() {
    let first = opened(SALES).1;
    let now = "<f>8761000</f><v>8761000</v>";
    let computed = rewritten(&first, "<v>8761000</v>", now);
    assert_eq!(
        told(&between(&first, &computed)),
        ["매출!D5 강남 모바일|매출: 8,761,000 -> 8,761,000"]
    );
}

#[test]
fn a_file_saved_by_another_program_with_other_digits_is_unchanged() {
    let first = opened(SALES).1;
    let resaved = rewritten(&first, "<v>8761000</v>", "<v>8761000.0</v>");
    assert_eq!(between(&first, &resaved), Changes::default());
}

#[test]
fn a_removed_row_keeps_its_name() {
    let first = opened(SALES);
    let ops = r#"[{"op": "add_sheet", "name": "계획"},
                  {"op": "set", "range": "계획!A1:B1", "values": [["타일", "가격"]]},
                  {"op": "set", "range": "계획!A2:B2", "values": [["석영", 98000]]}]"#;
    let planned = applied(&first, ops);
    let planned = (planned.text, planned.remainder);
    let emptied = applied(
        &planned,
        r#"[{"op": "set", "range": "계획!A2:B2", "values": [[null, null]]}]"#,
    );
    assert_eq!(
        told(&between(&planned.1, &emptied.remainder)),
        ["계획!A2 |-: 석영 -> ", "계획!B2 석영|가격: 98000 -> "]
    );
}

#[test]
fn a_long_comparison_counts_the_cells_it_leaves_out() {
    let first = opened(SALES);
    let sheet = applied(&first, r#"[{"op": "add_sheet", "name": "계획"}]"#);
    let sheet = (sheet.text, sheet.remainder);
    let rows = vec!["[1]"; MAX_CELLS + 5].join(", ");
    let filled = applied(
        &sheet,
        &format!(
            r#"[{{"op": "set", "range": "계획!A1:A{}", "values": [{rows}]}}]"#,
            MAX_CELLS + 5
        ),
    );
    let compared = between(&sheet.1, &filled.remainder);
    assert_eq!(compared.cells.len(), MAX_CELLS);
    assert_eq!(compared.cell_count, MAX_CELLS + 5);
}
