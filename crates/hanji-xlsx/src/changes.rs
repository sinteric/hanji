//! What changed in a workbook, for a person to read: cells with what they
//! showed before and after and the names of their row and column. Range
//! operations report the cells `set` wrote and one entry for each row,
//! column, table or sheet operation. Two workbooks of which nothing more is
//! known, such as a file and a copy changed elsewhere, are compared cell by
//! cell ([`crate::XlsxEngine::changes_between`]), so there a row inserted at
//! the top changes every cell below it.

use std::collections::{BTreeMap, HashMap};

use hanji_core::cells::{CellRef, RowShift};
use hanji_core::{EngineError, Remainder};
use hanji_format::ops::RangeOp;

use crate::book::Book;
use crate::store::{Cell, Row};
use crate::value::CellValue;
use crate::{book_of, diff, pkg};

/// Most cells listed; every changed cell is still counted.
pub const MAX_CELLS: usize = 200;
/// Most characters of each text shown.
pub const MAX_SHOWN: usize = 200;
/// Most texts that name a row.
pub const MAX_ROW_NAMES: usize = 3;
/// Most rows looked through above a cell for the name of its column.
const MAX_ROWS_ABOVE: u32 = 200;

/// A cell that holds something else than before.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CellChange {
    pub sheet: String,
    /// Where the cell is after the change.
    pub at: CellRef,
    /// The texts in the cell's row, left of it (in its table, when it is in
    /// one), from the left; at most [`MAX_ROW_NAMES`].
    pub row_names: Vec<String>,
    /// The cell's table column, or for a cell that is not text the nearest
    /// text above it.
    pub column_name: Option<String>,
    /// What the cell showed; empty for an empty cell.
    pub before: String,
    pub after: String,
}

/// A row, column, table, sheet or format operation.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PartChange {
    RowsAdded { table: String, rows: usize },
    RowsRemoved { table: String, rows: usize },
    RowsSorted { table: String },
    ColumnAdded { table: String, column: String },
    ColumnFilled { table: String, column: String },
    ColumnTyped { table: String, column: String },
    TableAdded { sheet: String, table: String },
    SheetAdded { sheet: String },
    Formatted { range: String },
}

/// Everything that changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Changes {
    /// By sheet, then row, then column; at most [`MAX_CELLS`].
    pub cells: Vec<CellChange>,
    /// All changed cells, those not listed too.
    pub cell_count: usize,
    /// In the order of the operations; empty for two compared workbooks.
    pub parts: Vec<PartChange>,
}

struct Was {
    value: CellValue,
    formula: Option<String>,
    shown: String,
}

impl Was {
    fn of(book: &Book, cell: Option<&Cell>) -> Was {
        Was {
            value: cell.map_or(CellValue::Empty, |c| book.value(c)),
            formula: cell.and_then(Cell::formula),
            shown: cell.map(|c| clipped(&book.display(c))).unwrap_or_default(),
        }
    }
}

/// Follows the cells that `set` writes while later operations move them.
#[derive(Default)]
pub(crate) struct Recorder {
    cells: BTreeMap<(usize, u32, u32), Was>,
    parts: Vec<PartChange>,
}

impl Recorder {
    pub(crate) fn before_set(&mut self, book: &Book, sheet: usize, row: u32, col: u32) {
        self.cells.entry((sheet, row, col)).or_insert_with(|| {
            let held = book.store(sheet).row(row);
            Was::of(book, held.as_ref().and_then(|r| r.cell(col)))
        });
    }

    pub(crate) fn follow(&mut self, sheet: usize, shift: &RowShift) {
        self.moved(sheet, |row, col| shift.row(col, row));
    }

    pub(crate) fn sorted(&mut self, sheet: usize, cols: (u32, u32), to: &HashMap<u32, u32>) {
        self.moved(sheet, |row, col| {
            let inside = (cols.0..=cols.1).contains(&col);
            Some(to.get(&row).copied().filter(|_| inside).unwrap_or(row))
        });
    }

    fn moved(&mut self, sheet: usize, to: impl Fn(u32, u32) -> Option<u32>) {
        self.cells = std::mem::take(&mut self.cells)
            .into_iter()
            .filter_map(|((s, row, col), was)| {
                let row = if s == sheet { to(row, col)? } else { row };
                Some(((s, row, col), was))
            })
            .collect();
    }

    pub(crate) fn applied(&mut self, op: &RangeOp) {
        let table = |t: &String| t.clone();
        self.parts.push(match op {
            RangeOp::AppendRows { table: t, rows } | RangeOp::InsertRows { table: t, rows, .. } => {
                if rows.is_empty() {
                    return;
                }
                PartChange::RowsAdded {
                    table: table(t),
                    rows: rows.len(),
                }
            }
            RangeOp::DeleteRows {
                table: t,
                first,
                last,
            } => PartChange::RowsRemoved {
                table: table(t),
                rows: (last - first + 1) as usize,
            },
            RangeOp::Sort { table: t, .. } => PartChange::RowsSorted { table: table(t) },
            RangeOp::AddColumn { table: t, column } => PartChange::ColumnAdded {
                table: table(t),
                column: column.name.clone(),
            },
            RangeOp::FillFormula {
                table: t, column, ..
            } => PartChange::ColumnFilled {
                table: table(t),
                column: column.clone(),
            },
            RangeOp::SetType {
                table: t, column, ..
            } => PartChange::ColumnTyped {
                table: table(t),
                column: column.clone(),
            },
            RangeOp::AddTable { sheet, name, .. } => PartChange::TableAdded {
                sheet: sheet.clone(),
                table: name.clone(),
            },
            RangeOp::AddSheet { name } => PartChange::SheetAdded {
                sheet: name.clone(),
            },
            RangeOp::Format { range, .. } => PartChange::Formatted {
                range: range.clone(),
            },
            _ => return,
        });
    }

    pub(crate) fn finish(self, book: &Book) -> Changes {
        let mut out = Changes {
            parts: self.parts,
            ..Changes::default()
        };
        let mut above = Above::default();
        for ((sheet, row, col), was) in self.cells {
            let held = book.store(sheet).row(row);
            let now = Was::of(book, held.as_ref().and_then(|r| r.cell(col)));
            if now.value == was.value && now.formula == was.formula {
                continue;
            }
            out.cell_count += 1;
            if out.cells.len() == MAX_CELLS {
                continue;
            }
            let is_text = is_text(&was.value) || is_text(&now.value);
            let (row_names, column_name) =
                above.around(book, held.as_ref(), (sheet, row, col), is_text);
            out.cells.push(CellChange {
                sheet: book.sheets[sheet].name.clone(),
                at: CellRef::new(col, row),
                row_names,
                column_name,
                before: was.shown,
                after: now.shown,
            });
        }
        out
    }
}

/// The nearest text above a cell, remembered per column so that a column of
/// changed numbers is walked once.
#[derive(Default)]
struct Above(HashMap<(usize, u32), (u32, Option<String>)>);

impl Above {
    /// The names of a cell's row and column; `held` is its row.
    fn around(
        &mut self,
        book: &Book,
        held: Option<&Row>,
        (sheet, row, col): (usize, u32, u32),
        is_text: bool,
    ) -> (Vec<String>, Option<String>) {
        let at = CellRef::new(col, row);
        let table = book
            .tables
            .iter()
            .find(|t| t.sheet == sheet && t.range.contains(at));
        let from = table.map_or(0, |t| t.range.first.col);
        let row_names = held
            .iter()
            .flat_map(|r| &r.cells)
            .filter(|c| (from..col).contains(&c.col))
            .filter_map(|c| text_of(book, c))
            .take(MAX_ROW_NAMES)
            .collect();
        let column_name = match table {
            Some(t) => t.cols.get((col - from) as usize).map(|c| clipped(&c.name)),
            None if is_text => None,
            None => self.name(book, (sheet, row, col)),
        };
        (row_names, column_name)
    }

    fn name(&mut self, book: &Book, (sheet, row, col): (usize, u32, u32)) -> Option<String> {
        let known = self.0.get(&(sheet, col)).cloned();
        let store = book.store(sheet);
        let first = row.saturating_sub(MAX_ROWS_ABOVE).max(1);
        let mut found = None;
        for above in (first..row).rev() {
            if let Some((_, name)) = known.as_ref().filter(|(at, _)| *at == above) {
                found.clone_from(name);
                break;
            }
            let held = store.row(above);
            let cell = held.as_ref().and_then(|r| r.cell(col));
            if let Some(name) = cell.and_then(|c| text_of(book, c)) {
                found = Some(name);
                break;
            }
        }
        self.0.insert((sheet, col), (row, found.clone()));
        found
    }
}

/// A changed cell of two compared workbooks, before its row and column are
/// named.
struct Unnamed {
    is_text: bool,
    change: CellChange,
}

pub(crate) fn between(before: &Remainder, after: &Remainder) -> Result<Changes, EngineError> {
    let (mut old, mut new) = (book_of(before)?, book_of(after)?);
    let mut out = Changes::default();
    let mut found = Vec::new();
    diff::each_changed((&old, &new), &mut |cell| {
        if cell.old.is_written_as(&cell.new) {
            return;
        }
        let (was, now) = (Was::of(&old, cell.old_cell), Was::of(&new, cell.new_cell));
        let has_formula = cell.old.formula.is_some() || cell.new.formula.is_some();
        if !has_formula && was.value == now.value {
            return;
        }
        out.cell_count += 1;
        if found.len() < MAX_CELLS {
            found.push(Unnamed {
                is_text: is_text(&was.value) || is_text(&now.value),
                change: CellChange {
                    sheet: cell.sheet.to_owned(),
                    at: CellRef::new(cell.col, cell.row),
                    row_names: Vec::new(),
                    column_name: None,
                    before: was.shown,
                    after: now.shown,
                },
            });
        }
    })?;
    let (mut above_old, mut above_new) = (Above::default(), Above::default());
    for Unnamed {
        is_text,
        mut change,
    } in found
    {
        let CellRef { col, row, .. } = change.at;
        for (book, above) in [(&mut new, &mut above_new), (&mut old, &mut above_old)] {
            let Some(sheet) = book.sheet_index(&change.sheet) else {
                continue;
            };
            book.load_store(sheet).map_err(pkg)?;
            let held = book.store(sheet).row(row);
            let (rows, column) = above.around(book, held.as_ref(), (sheet, row, col), is_text);
            if change.row_names.is_empty() {
                change.row_names = rows;
            }
            change.column_name = change.column_name.or(column);
        }
        out.cells.push(change);
    }
    Ok(out)
}

fn is_text(value: &CellValue) -> bool {
    matches!(value, CellValue::Text(_))
}

fn text_of(book: &Book, cell: &Cell) -> Option<String> {
    match book.value(cell) {
        CellValue::Text(text) if !text.trim().is_empty() => Some(clipped(text.trim())),
        _ => None,
    }
}

fn clipped(text: &str) -> String {
    match text.char_indices().nth(MAX_SHOWN) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}
