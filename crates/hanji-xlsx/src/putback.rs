//! Taking back what some revisions did to cells while keeping what others
//! did since: each cell that still holds what those revisions wrote gets back
//! what it held before them, and a cell that holds something else stays.
//!
//! Cells are matched by address, so it is for revisions between which no rows
//! moved. Tables that say otherwise refuse the whole; rows moved outside
//! tables are for the caller to know (`OpReport::changes` names them).

use std::collections::BTreeMap;

use hanji_core::cells::{col_letters, CellRef};
use hanji_core::{EngineError, Remainder};
use hanji_format::sheet::parse_spreadsheet;

use crate::book::{Book, SheetKind};
use crate::diff::{content, each_changed, masters, Content};
use crate::ops::{self, check_merge, prepare_cell, refused, settle, Ctx};
use crate::shift::f_element;
use crate::store::Cell;
use crate::{book_of, pkg, Applied, XlsxEngine};

/// Attributes that belong to a cell's content, not to its look.
const CONTENT_ATTRS: [&str; 3] = ["t", "cm", "vm"];

/// The revisions one stretch of work went from and to.
#[derive(Clone, Copy, Debug)]
pub struct Stretch<'a> {
    pub before: &'a Remainder,
    pub after: &'a Remainder,
}

/// A cell of a sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CellAt {
    pub sheet: String,
    pub at: CellRef,
}

/// The new revision, and the cells that kept what they hold.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct PutBack {
    /// Its report's `changes` are the cells that were put back.
    pub applied: Applied,
    /// By sheet, then row, then column.
    pub stayed: Vec<CellAt>,
}

/// What a cell held, with the cell as it was written then.
struct Held {
    content: Content,
    cell: Option<Cell>,
}

struct Wrote {
    was: Held,
    now: Content,
}

type At = (usize, u32, u32);

fn wrote_in(
    current: &Book,
    stretch: &Stretch<'_>,
    cells: &mut BTreeMap<At, Vec<Wrote>>,
    gone: &mut Vec<CellAt>,
) -> Result<(), EngineError> {
    let (before, after) = (book_of(stretch.before)?, book_of(stretch.after)?);
    same_rows(&before, &after)?;
    same_rows(&after, current)?;
    each_changed((&before, &after), &mut |cell| {
        if cell.old.is_written_as(&cell.new) {
            return;
        }
        let Some(sheet) = current.sheet_index(cell.sheet) else {
            gone.push(CellAt {
                sheet: cell.sheet.to_owned(),
                at: CellRef::new(cell.col, cell.row),
            });
            return;
        };
        let at = (sheet, cell.row, cell.col);
        cells.entry(at).or_default().push(Wrote {
            was: Held {
                content: cell.old,
                cell: cell.old_cell.cloned(),
            },
            now: cell.new,
        });
    })
}

fn same_rows(one: &Book, other: &Book) -> Result<(), EngineError> {
    let place = |book: &Book, k: usize| {
        let t = &book.tables[k];
        (
            book.sheets[t.sheet].name.clone(),
            t.range.first,
            t.range.last.row,
        )
    };
    for (k, table) in one.tables.iter().enumerate() {
        let same = other.table_index(&table.name);
        if same.is_some_and(|j| place(one, k) != place(other, j)) {
            return Err(refused(format!(
                "table {} has moved or has other rows since, so its cells cannot be matched",
                table.name
            )));
        }
    }
    Ok(())
}

fn held_now(
    book: &mut Book,
    sheets: &[usize],
) -> Result<BTreeMap<usize, crate::diff::Masters>, String> {
    let mut out = BTreeMap::new();
    for &i in sheets {
        book.load_store(i)?;
        out.insert(i, masters(book.store(i))?);
    }
    Ok(out)
}

fn write_back(book: &mut Book, (i, row, col): At, held: &Held, cx: &mut Ctx) -> Result<(), String> {
    let at = format!("{}!{}{row}", book.sheets[i].name, col_letters(col));
    if held
        .content
        .formula
        .as_ref()
        .is_some_and(|f| !f.attributes.is_empty())
    {
        return Err(format!("{at} held a formula the engine does not model"));
    }
    check_merge(book, i, col, row, &at)?;
    prepare_cell(book, i, row, col, &at, cx)?;
    cx.changes.before_set(book, i, row, col);
    let text = held.content.text().map(|text| {
        let kept = held
            .cell
            .as_ref()
            .and_then(|c| c.v.as_deref()?.trim().parse().ok());
        let same = kept.filter(|k| book.sst_mut().get(*k as usize) == Some(text));
        same.unwrap_or_else(|| book.sst_mut().intern(text))
    });
    let st = book.store_mut(i)?;
    let prefix = st.prefix.clone();
    let cell = st.row_mut(row).cell_mut(col);
    let was_string = cell.ty() == "s";
    cell.clear_value();
    if let Some(from) = &held.cell {
        for name in CONTENT_ATTRS {
            if let Some(value) = from.get(name) {
                cell.set(name, value);
            }
        }
        cell.v.clone_from(&from.v);
        cell.is.clone_from(&from.is);
    }
    let is_string = cell.ty() == "s";
    if let Some(index) = text.filter(|_| is_string) {
        cell.v = Some(index.to_string());
    }
    if let Some(formula) = &held.content.formula {
        let text = formula.text.strip_prefix('=').unwrap_or(&formula.text);
        cell.f = Some(f_element(&prefix, text));
        cx.changed.formulas.insert((i, row, col));
    }
    let delta = i64::from(is_string) - i64::from(was_string);
    if delta != 0 {
        book.sst_mut().refs_delta += delta;
    }
    cx.changed.cells.insert((i, row, col));
    Ok(())
}

pub(crate) fn put_back(
    text: &str,
    rem: &Remainder,
    stretches: &[Stretch<'_>],
) -> Result<PutBack, EngineError> {
    let parsed = parse_spreadsheet(text, &XlsxEngine::names(rem)).map_err(EngineError::Invalid)?;
    let mut book = book_of(rem)?;
    let mut cells = BTreeMap::new();
    let mut stayed = Vec::new();
    for stretch in stretches {
        wrote_in(&book, stretch, &mut cells, &mut stayed)?;
    }
    let mut sheets: Vec<usize> = cells.keys().map(|(i, _, _)| *i).collect();
    sheets.dedup();
    sheets.retain(|i| book.sheets[*i].kind == SheetKind::Work);
    let shared = held_now(&mut book, &sheets).map_err(pkg)?;
    let before = ops::ranges_of(&book);
    let mut cx = Ctx::default();
    let mut back = 0;
    let mut targets = Vec::new();
    for ((i, row, col), wrote) in &cells {
        let at = CellAt {
            sheet: book.sheets[*i].name.clone(),
            at: CellRef::new(*col, *row),
        };
        let Some(masters) = shared.get(i) else {
            stayed.push(at);
            continue;
        };
        let held = book.store(*i).try_row(*row).map_err(pkg)?;
        let cell = held.as_ref().and_then(|r| r.cell(*col));
        let now = content(&book, masters, *row, cell).map_err(pkg)?;
        let mut to: Option<&Held> = None;
        for step in wrote.iter().rev() {
            if to
                .map_or(&now, |held| &held.content)
                .is_written_as(&step.now)
            {
                to = Some(&step.was);
            }
        }
        let first = &wrote[0].was.content;
        let is_back = to.map_or(&now, |held| &held.content).is_written_as(first);
        targets.push(((*i, *row, *col), at, to, is_back));
    }
    for (place, at, to, is_back) in targets {
        let written = match to {
            Some(held) => write_back(&mut book, place, held, &mut cx).is_ok(),
            None => true,
        };
        back += usize::from(written && to.is_some());
        if !written || !is_back {
            stayed.push(at);
        }
    }
    let template = parsed.front.template.as_deref();
    let applied = settle(book, cx, (&before, back), (template, rem.next_id))?;
    Ok(PutBack { applied, stayed })
}
