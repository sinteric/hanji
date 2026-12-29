//! A worksheet as data, for a caller that draws the grid itself: its size,
//! and the cells of a window with their text and look. No font is needed.
use std::collections::BTreeMap;

use hanji_core::cells::{CellRange, CellRef, MAX_COL, MAX_ROW};
use hanji_xlsx::store::{Cell, Row, Store};
use hanji_xlsx::value::CellValue;

use super::{attr, diagnostic, size, styles, yes, FormulaResult, SheetInfo, Workbook};
use crate::page::{color_of, Color};
use crate::Diagnostic;

/// How far a worksheet reaches and how large its rows and columns are.
/// Sizes are in points; a hidden row or column has the size 0.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SheetShape {
    /// The last row that holds a cell or a merged range, 0 in an empty sheet.
    pub rows: u32,
    /// How many columns there are up to the last one that holds a cell or a
    /// merged range.
    pub columns: u32,
    pub default_row_height: f64,
    pub default_column_width: f64,
    /// The rows whose height is not the default, in order.
    pub row_heights: Vec<RowHeight>,
    /// The columns whose width is not the default. A later span wins where
    /// two meet.
    pub column_widths: Vec<ColumnWidth>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct RowHeight {
    /// 1-based, as in an address.
    pub row: u32,
    pub height: f64,
}

/// The width of the columns `first..=last` (0-based).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct ColumnWidth {
    pub first: u32,
    pub last: u32,
    pub width: f64,
}

/// The text of a worksheet's cells, for a caller that searches it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SheetTexts {
    /// The cells that show a text, row by row. Cells of hidden rows and
    /// columns are left out.
    pub cells: Vec<CellText>,
    /// Whether the sheet holds more than the limit let in.
    pub is_cut: bool,
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CellText {
    pub at: CellRef,
    /// The value as its number format shows it.
    pub text: String,
    pub formula: Option<String>,
    pub formula_result: FormulaResult,
}

/// The cells of one window of a worksheet.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SheetCells {
    pub range: CellRange,
    /// The cells that hold a value or a look of their own, row by row. Of a
    /// merged range only the first cell is here, also when it lies outside
    /// the window. Cells of hidden rows and columns are left out.
    pub cells: Vec<GridCell>,
    /// The merged ranges that reach into the window.
    pub merges: Vec<CellRange>,
    /// The looks that [`GridCell::style`] names.
    pub styles: Vec<CellStyle>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct GridCell {
    pub at: CellRef,
    /// The value as its number format shows it.
    pub text: String,
    /// Where the text stands, a value without an alignment of its own
    /// included: numbers right, booleans and errors in the middle, text left.
    pub align: Align,
    /// An index into [`SheetCells::styles`].
    pub style: usize,
    /// Stored text only; shared-formula follower expressions are not expanded.
    pub formula: Option<String>,
    pub formula_result: FormulaResult,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VerticalAlign {
    Top,
    Center,
    Bottom,
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CellStyle {
    pub family: String,
    /// In points.
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub color: Color,
    pub fill: Option<Color>,
    pub vertical: VerticalAlign,
    pub wrap: bool,
    /// Steps of indentation from the side the text stands at.
    pub indent: u32,
    pub left: Option<Border>,
    pub right: Option<Border>,
    pub top: Option<Border>,
    pub bottom: Option<Border>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Border {
    /// In points.
    pub width: f64,
    pub color: Color,
    /// The lengths of a dash and of the space after it, in points.
    pub dash: Option<(f64, f64)>,
}

impl CellStyle {
    fn of(style: &styles::Style) -> CellStyle {
        let [left, right, top, bottom] = &style.edges;
        let border = |edge: &Option<styles::Edge>| {
            edge.as_ref().map(|edge| Border {
                width: edge.width,
                color: color_of(edge.color),
                dash: edge.dash,
            })
        };
        CellStyle {
            family: style.family.clone(),
            size: style.size,
            bold: style.bold,
            italic: style.italic,
            color: color_of(style.color),
            fill: style.fill.map(color_of),
            vertical: match style.vertical.as_str() {
                "top" => VerticalAlign::Top,
                "center" => VerticalAlign::Center,
                _ => VerticalAlign::Bottom,
            },
            wrap: style.wrap,
            indent: style.indent,
            left: border(left),
            right: border(right),
            top: border(top),
            bottom: border(bottom),
        }
    }
}

/// The widths and looks that `<cols>` gives, over the sheet's default.
pub(super) struct Columns {
    pub(super) default: f64,
    spans: Vec<ColumnSpan>,
}

struct ColumnSpan {
    first: u32,
    last: u32,
    column: Column,
}

#[derive(Clone, Copy)]
pub(super) struct Column {
    pub(super) width: f64,
    pub(super) style: usize,
}

const fn points(characters: f64) -> f64 {
    (characters * 7.0 + 5.0) * 0.75
}

impl Columns {
    pub(super) fn try_new(store: &Store) -> Result<Columns, String> {
        let format = store.child("sheetFormatPr");
        let default = size(format.and_then(|f| f.get("defaultColWidth")), 8.43, 255.0)?;
        let mut spans = vec![];
        for c in store.child("cols").into_iter().flat_map(|c| c.elements()) {
            if c.local() != "col" {
                continue;
            }
            let end = |key: &str| c.get(key).and_then(|s| s.parse::<u32>().ok());
            let min = end("min").ok_or("invalid column min")?;
            let max = end("max").ok_or("invalid column max")?;
            if min == 0 || min > max || max > MAX_COL {
                return Err("invalid column span".into());
            }
            let width = size(c.get("width"), default, 255.0)?;
            spans.push(ColumnSpan {
                first: min - 1,
                last: max - 1,
                column: Column {
                    width: if yes(c.get("hidden")) || width == 0.0 {
                        0.0
                    } else {
                        points(width)
                    },
                    style: c.get("style").and_then(|s| s.parse().ok()).unwrap_or(0),
                },
            });
        }
        Ok(Columns {
            default: points(default),
            spans,
        })
    }

    pub(super) fn at(&self, col: u32) -> Column {
        self.spans
            .iter()
            .rev()
            .find(|s| (s.first..=s.last).contains(&col))
            .map_or(
                Column {
                    width: self.default,
                    style: 0,
                },
                |s| s.column,
            )
    }

    pub(super) fn window(&self, range: &CellRange) -> Vec<Column> {
        (range.first.col..=range.last.col)
            .map(|col| self.at(col))
            .collect()
    }
}

/// The heights that the rows give, over the sheet's default.
pub(super) struct Heights {
    written: f64,
    hidden: bool,
}

impl Heights {
    pub(super) fn try_new(store: &Store) -> Result<Heights, String> {
        let format = store.child("sheetFormatPr");
        Ok(Heights {
            written: size(format.and_then(|f| f.get("defaultRowHeight")), 15.0, 409.0)?,
            hidden: yes(format.and_then(|f| f.get("zeroHeight"))),
        })
    }

    pub(super) fn default_height(&self) -> f64 {
        if self.hidden {
            0.0
        } else {
            self.written
        }
    }

    pub(super) fn of(&self, attrs: &[(String, String)]) -> Result<f64, String> {
        if attr(attrs, "hidden").map_or(self.hidden, |v| v == "1" || v == "true") {
            return Ok(0.0);
        }
        size(attr(attrs, "ht"), self.written, 409.0)
    }
}

/// One cell's value as shown, with where it came from.
pub(super) struct Shown {
    pub(super) text: String,
    pub(super) formula: Option<String>,
    pub(super) formula_result: FormulaResult,
    pub(super) kind: ValueKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ValueKind {
    Text,
    Number,
    BooleanOrError,
}

/// The rows of a window that the sheet holds, by number.
pub(super) fn rows_of(
    store: &Store,
    range: &CellRange,
    prefix: &str,
) -> Result<BTreeMap<u32, Row>, String> {
    let mut rows = BTreeMap::new();
    for r in range.first.row..=range.last.row {
        let row = store
            .try_row(r)
            .map_err(|e| format!("{prefix}.rows[{r}]: {e}"))?;
        if let Some(row) = row {
            if r == 0 || r > MAX_ROW {
                return Err("invalid row address".into());
            }
            rows.insert(r, row);
        }
    }
    Ok(rows)
}

/// A row's cells by column.
pub(super) fn cells_of<'a>(
    row: Option<&'a Row>,
    r: u32,
    prefix: &str,
) -> Result<BTreeMap<u32, &'a Cell>, String> {
    let Some(row) = row else {
        return Ok(BTreeMap::new());
    };
    let cells: BTreeMap<u32, &Cell> = row.cells.iter().map(|c| (c.col, c)).collect();
    let misplaced = |c: &Cell| {
        c.col >= MAX_COL || c.get("r").and_then(CellRef::parse) != Some(CellRef::new(c.col, r))
    };
    if row.r != r || cells.len() != row.cells.len() || row.cells.iter().any(misplaced) {
        return Err(format!(
            "{prefix}.rows[{r}]: duplicate or invalid cell column"
        ));
    }
    Ok(cells)
}

/// The look a cell has: its own, its row's or its column's.
pub(super) fn style_index(cell: Option<&Cell>, row: Option<&Row>, column: usize) -> usize {
    cell.and_then(|c| c.get("s"))
        .and_then(|s| s.parse().ok())
        .or_else(|| {
            row.filter(|r| yes(attr(&r.attrs, "customFormat")))
                .and_then(|r| attr(&r.attrs, "s"))
                .and_then(|s| s.parse().ok())
        })
        .unwrap_or(column)
}

impl Workbook {
    /// How large a worksheet is, for a caller that draws it a window at a time.
    pub fn shape(&mut self, sheet: usize) -> Result<SheetShape, String> {
        self.load_worksheet(sheet)?;
        let store = self.book.store(sheet);
        let columns = Columns::try_new(store)?;
        let heights = Heights::try_new(store)?;
        let default_row_height = heights.default_height();
        let (mut rows, mut cols) = store
            .used()
            .map_or((0, 0), |(_, _, col, row)| (row, col + 1));
        if let Some(list) = store.child("mergeCells") {
            for e in list.elements().filter(|e| e.local() == "mergeCell") {
                let merge = merge_of(e)?;
                rows = rows.max(merge.last.row);
                cols = cols.max(merge.last.col + 1);
            }
        }
        let mut row_heights = vec![];
        for row in store.row_attrs() {
            let (row, attrs) = row?;
            let height = heights.of(&attrs)?;
            if height != default_row_height && row <= rows {
                row_heights.push(RowHeight { row, height });
            }
        }
        Ok(SheetShape {
            rows,
            columns: cols,
            default_row_height,
            default_column_width: columns.default,
            row_heights,
            column_widths: columns
                .spans
                .iter()
                .filter(|s| s.first < cols)
                .map(|s| ColumnWidth {
                    first: s.first,
                    last: s.last.min(cols - 1),
                    width: s.column.width,
                })
                .collect(),
        })
    }

    /// The cells of a window, with their text and look. The window budgets of
    /// [`super::XlsxOptions`] hold here too.
    pub fn cells(&mut self, sheet: usize, range: CellRange) -> Result<SheetCells, String> {
        self.check_window(&range)?;
        self.load_worksheet(sheet)?;
        let store = self.book.store(sheet);
        let prefix = format!("sheets[{sheet}]");
        let merges = self.merges_in(store, &range)?;
        let columns = Columns::try_new(store)?;
        let heights = Heights::try_new(store)?;
        let mut reading = Reading {
            book: self,
            prefix: &prefix,
            cells: vec![],
            styles: vec![],
            places: BTreeMap::new(),
            diagnostics: self.diagnostics.clone(),
            remaining_text: self.options.max_window_text_bytes,
        };
        for merge in merges.iter().filter(|m| !range.contains(m.first)) {
            let row = store
                .try_row(merge.first.row)
                .map_err(|e| format!("{prefix}.rows[{}]: {e}", merge.first.row))?;
            let cells = cells_of(row.as_ref(), merge.first.row, &prefix)?;
            let cell = cells.get(&merge.first.col).copied();
            let column = columns.at(merge.first.col).style;
            reading.take(merge.first, cell, row.as_ref(), column)?;
        }
        let rows = rows_of(store, &range, &prefix)?;
        let window = columns.window(&range);
        for r in range.first.row..=range.last.row {
            let row = rows.get(&r);
            let height = match row {
                Some(row) => heights.of(&row.attrs)?,
                None => heights.default_height(),
            };
            let cells = cells_of(row, r, &prefix)?;
            for (col, column) in (range.first.col..).zip(&window) {
                let at = CellRef::new(col, r);
                let taken = match merges.iter().find(|m| m.contains(at)) {
                    Some(merge) => merge.first == at,
                    None => height > 0.0 && column.width > 0.0,
                };
                if taken {
                    reading.take(at, cells.get(&col).copied(), row, column.style)?;
                }
            }
        }
        let Reading {
            cells,
            styles,
            diagnostics,
            ..
        } = reading;
        Ok(SheetCells {
            range,
            cells,
            merges,
            styles,
            diagnostics,
        })
    }

    /// The text of every cell, from the first row on, until `most_bytes` are
    /// taken. A cell counts as its text and one byte more.
    pub fn texts(&mut self, sheet: usize, most_bytes: usize) -> Result<SheetTexts, String> {
        self.load_worksheet(sheet)?;
        let store = self.book.store(sheet);
        let prefix = format!("sheets[{sheet}]");
        let columns = Columns::try_new(store)?;
        let heights = Heights::try_new(store)?;
        let last = store.used().map_or(0, |(_, _, col, _)| col);
        let window = columns.window(&CellRange {
            first: CellRef::new(0, 1),
            last: CellRef::new(last, 1),
        });
        let mut cells = vec![];
        let mut remaining = most_bytes;
        for r in store.row_numbers() {
            let row = store
                .try_row(r)
                .map_err(|e| format!("{prefix}.rows[{r}]: {e}"))?;
            let Some(row) = row else { continue };
            if heights.of(&row.attrs)? == 0.0 {
                continue;
            }
            for (col, cell) in cells_of(Some(&row), r, &prefix)? {
                let Some(column) = window.get(col as usize).filter(|c| c.width > 0.0) else {
                    continue;
                };
                let at = CellRef::new(col, r);
                let style = style_index(Some(cell), Some(&row), column.style);
                let shown = self.shown(Some(cell), style, &format!("{prefix}.cells[{at}]"))?;
                if shown.text.is_empty() {
                    continue;
                }
                let Some(left) = remaining.checked_sub(shown.text.len() + 1) else {
                    return Ok(SheetTexts {
                        cells,
                        is_cut: true,
                    });
                };
                remaining = left;
                cells.push(CellText {
                    at,
                    text: shown.text,
                    formula: shown.formula,
                    formula_result: shown.formula_result,
                });
            }
        }
        Ok(SheetTexts {
            cells,
            is_cut: false,
        })
    }

    pub(super) fn check_window(&self, range: &CellRange) -> Result<(), String> {
        if range.rows() > self.options.max_window_rows
            || range.cols() > self.options.max_window_columns
            || u64::from(range.rows()) * u64::from(range.cols()) > self.options.max_window_cells
        {
            return Err(
                "worksheet window exceeds the configured row/column/cell budget; request a smaller range".into()
            );
        }
        Ok(())
    }

    pub(super) fn load_worksheet(&mut self, sheet: usize) -> Result<SheetInfo, String> {
        let info = self
            .sheets
            .get(sheet)
            .ok_or("worksheet index is out of range")?
            .clone();
        if !info.is_worksheet {
            return Err("chart/macro/dialog sheets do not have a worksheet grid preview".into());
        }
        self.book.load_store(sheet)?;
        Ok(info)
    }

    /// The merged ranges that reach into a window.
    pub(super) fn merges_in(
        &self,
        store: &Store,
        range: &CellRange,
    ) -> Result<Vec<CellRange>, String> {
        let mut merges: Vec<CellRange> = vec![];
        let Some(list) = store.child("mergeCells") else {
            return Ok(merges);
        };
        for e in list.elements().filter(|e| e.local() == "mergeCell") {
            let merge = merge_of(e)?;
            if !merge.intersects(range) {
                continue;
            }
            if merges.len() >= self.options.max_window_merges {
                return Err("window exceeds the configured merged-range budget".into());
            }
            if merges.iter().any(|o| o.intersects(&merge)) {
                return Err("overlapping merged-cell ranges are not supported".into());
            }
            merges.push(merge);
        }
        Ok(merges)
    }

    /// What a cell shows with the look `style`.
    pub(super) fn shown(
        &self,
        cell: Option<&Cell>,
        style: usize,
        path: &str,
    ) -> Result<Shown, String> {
        let Some(c) = cell else {
            return Ok(Shown {
                text: String::new(),
                formula: None,
                formula_result: FormulaResult::NotFormula,
                kind: ValueKind::Text,
            });
        };
        self.check_value(c, path)?;
        let value = self.book.value(c);
        // Use the same effective style as the visual projection: a cell
        // without `s` can inherit its number format from the row/column.
        let format = self.book.styles.format_of(style as u32);
        let text = hanji_xlsx::numfmt::display(&value, &format, self.book.date1904);
        let kind = if c.ty() == "d" || matches!(value, CellValue::Number(_)) {
            ValueKind::Number
        } else if matches!(c.ty(), "b" | "e") {
            ValueKind::BooleanOrError
        } else {
            ValueKind::Text
        };
        let unevaluated = c.lacks_cached_value()
            || (c.ty() != "str" && c.v.as_deref().is_some_and(|v| v.trim().is_empty()));
        let formula_result = if c.f.is_none() {
            FormulaResult::NotFormula
        } else if unevaluated {
            FormulaResult::Missing
        } else if self.possibly_stale {
            FormulaResult::CachedPossiblyStale
        } else {
            FormulaResult::CachedUnverified
        };
        Ok(Shown {
            text: if formula_result == FormulaResult::Missing {
                "#UNEVALUATED".into()
            } else {
                text
            },
            formula: c.formula(),
            formula_result,
            kind,
        })
    }

    fn check_value(&self, c: &Cell, path: &str) -> Result<(), String> {
        let value = c.v.as_deref();
        match c.ty() {
            "s" => value
                .and_then(|s| s.parse::<usize>().ok())
                .and_then(|i| self.book.sst.as_ref()?.get(i))
                .map(|_| ())
                .ok_or_else(|| format!("{path}: invalid shared-string reference")),
            "b" if value.is_some_and(|v| !matches!(v.trim(), "0" | "1" | "true" | "false")) => {
                Err(format!("{path}: invalid boolean value"))
            }
            "n" if value
                .and_then(|s| s.parse::<f64>().ok())
                .is_some_and(|v| !v.is_finite()) =>
            {
                Err(format!("{path}: nonfinite numeric value"))
            }
            "n" | "str" | "inlineStr" | "b" | "e" | "d" => Ok(()),
            other => Err(format!("{path}: unsupported cell value type {other:?}")),
        }
    }
}

fn merge_of(e: &hanji_package::xml::Element) -> Result<CellRange, String> {
    e.get("ref")
        .and_then(|s| CellRange::parse(&s))
        .ok_or_else(|| "invalid merged-cell range".into())
}

fn align_of(style: &styles::Style, kind: ValueKind) -> Align {
    match (style.horizontal.as_str(), kind) {
        ("left", _) => Align::Left,
        ("center", _) => Align::Center,
        ("right", _) => Align::Right,
        (_, ValueKind::Text) => Align::Left,
        (_, ValueKind::Number) => Align::Right,
        (_, ValueKind::BooleanOrError) => Align::Center,
    }
}

struct Reading<'a> {
    book: &'a Workbook,
    prefix: &'a str,
    cells: Vec<GridCell>,
    styles: Vec<CellStyle>,
    /// Where in `styles` a look of the workbook stands.
    places: BTreeMap<usize, usize>,
    diagnostics: Vec<Diagnostic>,
    remaining_text: usize,
}

impl Reading<'_> {
    fn take(
        &mut self,
        at: CellRef,
        cell: Option<&Cell>,
        row: Option<&Row>,
        column: usize,
    ) -> Result<(), String> {
        let index = style_index(cell, row, column);
        if cell.is_none() && index == 0 {
            return Ok(());
        }
        let path = format!("{}.cells[{at}]", self.prefix);
        let style = self
            .book
            .styles
            .get(index)
            .ok_or_else(|| format!("{path}: invalid cell style {index}"))?;
        let shown = self.book.shown(cell, index, &path)?;
        self.remaining_text = self
            .remaining_text
            .checked_sub(shown.text.len())
            .ok_or("worksheet window exceeds the configured text budget")?;
        let place = *self.places.entry(index).or_insert_with(|| {
            self.diagnostics.extend(
                style
                    .losses
                    .iter()
                    .map(|loss| diagnostic(format!("{}.styles[{index}]", self.prefix), loss)),
            );
            self.styles.push(CellStyle::of(style));
            self.styles.len() - 1
        });
        self.cells.push(GridCell {
            at,
            text: shown.text,
            align: align_of(style, shown.kind),
            style: place,
            formula: shown.formula,
            formula_result: shown.formula_result,
        });
        Ok(())
    }
}
