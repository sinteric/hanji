//! Taking back what some revisions did to cells (`XlsxEngine::put_back`).

use hanji_core::{Engine, EngineError, ImportOptions, Remainder};
use hanji_xlsx::putback::{PutBack, Stretch};
use hanji_xlsx::XlsxEngine;

type Revision = (String, Remainder);

const SALES: &str = "korean-sales.xlsx";

/// The workbook with every formula computed, as Excel saves it.
fn opened(file: &str) -> Revision {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("corpus")
        .join(file);
    let bytes = std::fs::read(path).expect("the corpus holds the file");
    let imported = XlsxEngine
        .import(&bytes, &ImportOptions::default())
        .expect("the corpus file opens");
    let (remainder, _) =
        XlsxEngine::recalculate(&imported.remainder).expect("the formulas compute");
    (imported.text, remainder)
}

fn applied(from: &Revision, ops: &str) -> Revision {
    let done = XlsxEngine::apply(&from.0, &from.1, ops).expect("the operations apply");
    (done.text, done.remainder)
}

fn set(from: &Revision, cell: &str, value: &str) -> Revision {
    applied(
        from,
        &format!(r#"[{{"op": "set", "range": "매출!{cell}", "values": [[{value}]]}}]"#),
    )
}

fn try_back(
    current: &Revision,
    stretches: &[(&Revision, &Revision)],
) -> Result<PutBack, EngineError> {
    let stretches: Vec<Stretch<'_>> = stretches
        .iter()
        .map(|(before, after)| Stretch {
            before: &before.1,
            after: &after.1,
        })
        .collect();
    XlsxEngine::put_back(&current.0, &current.1, &stretches)
}

fn back(current: &Revision, stretches: &[(&Revision, &Revision)]) -> PutBack {
    try_back(current, stretches).expect("the cells can be matched")
}

fn differs(one: &Revision, other: &PutBack) -> String {
    XlsxEngine::cell_diff(&one.1, &other.applied.remainder).expect("both revisions read")
}

fn stayed(done: &PutBack) -> Vec<String> {
    done.stayed
        .iter()
        .map(|c| format!("{}!{}", c.sheet, c.at))
        .collect()
}

#[test]
fn everything_goes_back_when_nothing_else_changed() {
    let first = opened(SALES);
    let after = set(&set(&first, "D5", "1"), "B5", "\"서초\"");
    let done = back(&after, &[(&first, &after)]);
    assert_eq!(differs(&first, &done), "", "formula caches too");
    assert!(done.stayed.is_empty(), "{:?}", stayed(&done));
    assert_eq!(done.applied.report.changes.cell_count, 2);
    assert_eq!(done.applied.text, first.0);
}

#[test]
fn a_cell_another_wrote_since_stays_and_the_rest_goes_back() {
    let first = opened(SALES);
    let after = set(&set(&first, "D5", "1"), "D6", "2");
    let current = set(&set(&after, "D6", "3"), "D7", "4");
    let done = back(&current, &[(&first, &after)]);
    assert_eq!(stayed(&done), ["매출!D6"]);
    let kept = set(&set(&first, "D6", "3"), "D7", "4");
    assert_eq!(differs(&kept, &done), "");
    let told: Vec<_> = done
        .applied
        .report
        .changes
        .cells
        .iter()
        .map(|c| (c.at.to_string(), c.before.as_str(), c.after.as_str()))
        .collect();
    assert_eq!(told, [("D5".to_owned(), "1", "8,761,000")]);
}

#[test]
fn what_another_wrote_between_two_stretches_stays() {
    let first = opened(SALES);
    let one = set(&first, "D5", "1");
    let theirs = set(&one, "D6", "2");
    let two = set(&theirs, "D7", "3");
    let done = back(&two, &[(&first, &one), (&theirs, &two)]);
    assert!(done.stayed.is_empty(), "{:?}", stayed(&done));
    assert_eq!(differs(&set(&first, "D6", "2"), &done), "");
}

#[test]
fn a_cell_written_twice_goes_all_the_way_back_even_from_between() {
    let first = opened(SALES);
    let one = set(&first, "D5", "1");
    let two = set(&one, "D5", "2");
    for current in [&two, &one, &first] {
        let done = back(current, &[(&first, &one), (&one, &two)]);
        assert!(done.stayed.is_empty(), "{:?}", stayed(&done));
        assert_eq!(differs(&first, &done), "");
    }
}

#[test]
fn a_formula_written_over_goes_back_with_its_value() {
    let first = opened(SALES);
    let after = applied(
        &first,
        r#"[{"op": "set", "range": "요약!B8", "values": [[1]]}]"#,
    );
    let current = set(&after, "D5", "1");
    let done = back(&current, &[(&first, &after)]);
    assert!(done.stayed.is_empty(), "{:?}", stayed(&done));
    assert_eq!(differs(&set(&first, "D5", "1"), &done), "");
}

#[test]
fn moved_rows_refuse_the_whole() {
    let first = opened(SALES);
    let after = set(&first, "D5", "1");
    let table = &XlsxEngine::structure(&first.1, None)
        .expect("the structure reads")
        .tables()
        .next()
        .expect("the workbook has a table")
        .1
        .name
        .clone();
    let current = applied(
        &after,
        &format!(r#"[{{"op": "delete_rows", "table": "{table}", "rows": "6"}}]"#),
    );
    let refused = try_back(&current, &[(&first, &after)]).expect_err("the rows moved");
    assert!(refused.to_string().contains(table), "{refused}");
}

#[test]
fn the_result_is_a_workbook_that_opens_again() {
    let first = opened(SALES);
    let after = set(&first, "B5", "\"서초\"");
    let current = set(&after, "B6", "\"송파\"");
    let done = back(&current, &[(&first, &after)]);
    let bytes = XlsxEngine
        .export(&done.applied.text, &done.applied.remainder)
        .expect("it exports");
    let again = XlsxEngine
        .import(&bytes, &ImportOptions::default())
        .expect("it opens");
    let kept = set(&first, "B6", "\"송파\"");
    let diff = XlsxEngine::cell_diff(&kept.1, &again.remainder).expect("both read");
    assert_eq!(diff, "");
}
