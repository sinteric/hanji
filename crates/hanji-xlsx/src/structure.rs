//! Edits to the structure text (§5.4: the structure is text the model may
//! edit): a column's type, format or formula, a new column at the end of a
//! table, a new table, a new sheet at the end, merged ranges, hyperlinks,
//! notes, data validations, conditional formats, drawing shapes, charts,
//! pictures, a deleted placeholder. Table, sheet and column edits become range operations, so
//! the text and the operations share one validator and one implementation.
//! Merged ranges, hyperlinks, notes, validations, conditional formats,
//! drawing shapes, charts and pictures are applied from their structure lines. Any other change
//! is refused with the form it should take.

use hanji_format::ops::{ColumnSpec, RangeOp};
use hanji_format::sheet::{
    ChartDecl, CondFormatDecl, DrawingItem, HyperlinkDecl, MergeDecl, NoteDecl, PictureDecl,
    SheetItem, Spreadsheet, TableDecl, ValidationDecl,
};

/// Whether two structures are the same (front matter aside).
pub fn same(a: &Spreadsheet, b: &Spreadsheet) -> bool {
    a.sheets == b.sheets && a.default_format == b.default_format
}

/// The refusal for a format line the text changed: they are read-only.
fn format_refusal(what: &str) -> String {
    format!("{what}; the format lines show the cells' formatting and are read-only — keep them as they are, and change formatting with the format operation: {{\"op\": \"format\", \"range\": \"Sheet!A1:D1\", \"set\": {{\"fill\": \"#D9D9D9\", \"bold\": true}}}}")
}

fn spec(c: &hanji_format::sheet::ColumnDecl) -> ColumnSpec {
    ColumnSpec {
        name: c.name.clone(),
        ty: c.ty.clone(),
        format: Some(c.format.clone()),
        formula: (!c.formula.is_empty()).then(|| c.formula.clone()),
    }
}

fn tables(items: &[SheetItem]) -> Vec<&TableDecl> {
    items
        .iter()
        .filter_map(|i| {
            if let SheetItem::Table(t) = i {
                Some(t)
            } else {
                None
            }
        })
        .collect()
}

/// The `<merge range/>` lines of a sheet, in the order written.
pub fn merge_ranges(items: &[SheetItem]) -> Vec<&MergeDecl> {
    items
        .iter()
        .filter_map(|i| match i {
            SheetItem::Merge(m) => Some(m),
            _ => None,
        })
        .collect()
}

/// The `<hyperlink/>` lines of a sheet, in the order written.
pub fn hyperlinks(items: &[SheetItem]) -> Vec<&HyperlinkDecl> {
    items
        .iter()
        .filter_map(|i| match i {
            SheetItem::Hyperlink(h) => Some(h),
            _ => None,
        })
        .collect()
}

/// The `<note/>` lines of a sheet, in the order written.
pub fn notes(items: &[SheetItem]) -> Vec<&NoteDecl> {
    items
        .iter()
        .filter_map(|i| match i {
            SheetItem::Note(n) => Some(n),
            _ => None,
        })
        .collect()
}

/// The `<validation/>` lines of a sheet, in the order written.
pub fn validations(items: &[SheetItem]) -> Vec<&ValidationDecl> {
    items
        .iter()
        .filter_map(|i| match i {
            SheetItem::Validation(v) => Some(v),
            _ => None,
        })
        .collect()
}

/// The `<conditional-format/>` lines of a sheet, in the order written
/// (Excel's sheet-wide `priority` order).
pub fn conditional_formats(items: &[SheetItem]) -> Vec<&CondFormatDecl> {
    items
        .iter()
        .filter_map(|i| match i {
            SheetItem::ConditionalFormat(c) => Some(c.as_ref()),
            _ => None,
        })
        .collect()
}

/// The `<shape>` / `<group>` lines of a sheet, in the order written.
pub fn drawing_items(items: &[SheetItem]) -> Vec<DrawingItem> {
    items
        .iter()
        .filter_map(|i| match i {
            SheetItem::Shape(s) => Some(DrawingItem::Shape(s.clone())),
            SheetItem::Group(g) => Some(DrawingItem::Group(g.clone())),
            _ => None,
        })
        .collect()
}

/// The `<chart/>` lines of a sheet, in the order written.
pub fn charts(items: &[SheetItem]) -> Vec<ChartDecl> {
    items
        .iter()
        .filter_map(|i| match i {
            SheetItem::Chart(c) => Some(c.clone()),
            _ => None,
        })
        .collect()
}

/// The `<picture/>` lines of a sheet, in the order written.
pub fn pictures(items: &[SheetItem]) -> Vec<PictureDecl> {
    items
        .iter()
        .filter_map(|i| match i {
            SheetItem::Picture(p) => Some(p.clone()),
            _ => None,
        })
        .collect()
}

/// The operations `new` asks for against `old`, and the placeholders it deleted.
pub fn reconcile(
    new: &Spreadsheet,
    old: &Spreadsheet,
) -> Result<(Vec<RangeOp>, Vec<String>), String> {
    let mut ops = vec![];
    let mut drops = vec![];
    if new.default_format != old.default_format {
        return Err(format_refusal(
            "the line <format default …/> is not the workbook's",
        ));
    }
    if new.sheets.len() < old.sheets.len() {
        let gone: Vec<&str> = old
            .sheets
            .iter()
            .filter(|s| !new.sheets.iter().any(|n| n.name == s.name))
            .map(|s| s.name.as_str())
            .collect();
        return Err(format!(
            "sheet {} is missing from the text; deleting a sheet is not supported yet — keep its <sheet> block",
            gone.join(", ")
        ));
    }
    for (k, ns) in new.sheets.iter().enumerate() {
        let Some(os) = old.sheets.get(k) else {
            if !ns.formats.is_empty() {
                return Err(format_refusal(&format!(
                    "new sheet {} has format lines",
                    ns.name
                )));
            }
            ops.push(RangeOp::AddSheet {
                name: ns.name.clone(),
            });
            for t in tables(&ns.items) {
                ops.push(new_table(&ns.name, t)?);
            }
            continue;
        };
        if ns.name != os.name {
            return Err(format!(
                "sheet {} is written as {}; renaming or reordering sheets is not supported yet — keep the sheets as the file has them, in order, and add new ones at the end",
                os.name, ns.name
            ));
        }
        if ns.formats != os.formats {
            let changed = ns
                .formats
                .iter()
                .find(|f| !os.formats.contains(f))
                .map(|f| f.line())
                .or_else(|| {
                    os.formats
                        .iter()
                        .find(|f| !ns.formats.contains(f))
                        .map(|f| format!("{} is missing", f.line()))
                })
                .unwrap_or_else(|| "the format lines are in another order".into());
            return Err(format_refusal(&format!("sheet {}: {changed}", ns.name)));
        }
        let (nt, ot) = (tables(&ns.items), tables(&os.items));
        for t in &ot {
            if !nt.iter().any(|x| x.name == t.name) {
                return Err(format!(
                    "table {} is missing from the text; deleting a table is not supported yet — keep its <table> block",
                    t.name
                ));
            }
        }
        for t in &nt {
            let Some(o) = ot.iter().find(|x| x.name == t.name) else {
                ops.push(new_table(&ns.name, t)?);
                continue;
            };
            if t.range != o.range {
                return Err(format!("table {}: range=\"{}\" is written as \"{}\"; a table's range is read-only and follows its rows and columns — change them with range operations", t.name, o.range, t.range));
            }
            for (ci, c) in t.columns.iter().enumerate() {
                let Some(oc) = o.columns.get(ci) else {
                    if !c.formula.is_empty() || c.ty != "mixed" {
                        ops.push(RangeOp::AddColumn {
                            table: t.name.clone(),
                            column: spec(c),
                        });
                        continue;
                    }
                    ops.push(RangeOp::AddColumn {
                        table: t.name.clone(),
                        column: spec(c),
                    });
                    continue;
                };
                if c.name != oc.name {
                    return Err(format!("table {}: column {} is written as {}; renaming or reordering columns is not supported yet — new columns go at the end", t.name, oc.name, c.name));
                }
                if c.formula != oc.formula {
                    if c.formula.is_empty() {
                        return Err(format!("table {}: column {} loses its formula; turning a formula column into values is not supported yet", t.name, c.name));
                    }
                    ops.push(RangeOp::FillFormula {
                        table: t.name.clone(),
                        column: c.name.clone(),
                        formula: c.formula.clone(),
                    });
                }
                if c.ty != oc.ty || c.format != oc.format {
                    ops.push(RangeOp::SetType {
                        table: t.name.clone(),
                        column: c.name.clone(),
                        ty: c.ty.clone(),
                        format: Some(c.format.clone()),
                    });
                }
            }
            if t.columns.len() < o.columns.len() {
                return Err(format!(
                    "table {}: column {} is missing; deleting a column is not supported yet",
                    t.name,
                    o.columns[t.columns.len()].name
                ));
            }
        }
        let nk: Vec<&str> = ns
            .items
            .iter()
            .filter_map(|i| {
                if let SheetItem::Keep(k) = i {
                    Some(k.id.as_str())
                } else {
                    None
                }
            })
            .collect();
        for i in &os.items {
            if let SheetItem::Keep(k) = i {
                if !nk.contains(&k.id.as_str()) {
                    drops.push(k.id.clone());
                }
            }
        }
        if ns.range != os.range && ns.range.is_some() {
            return Err(format!("sheet {}: range=\"{}\" is its used range, which is read-only; write it as the file has it (\"{}\") or leave it out", ns.name, ns.range.clone().unwrap_or_default(), os.range.clone().unwrap_or_default()));
        }
    }
    Ok((ops, drops))
}

fn new_table(sheet: &str, t: &TableDecl) -> Result<RangeOp, String> {
    let anchor = t.range.split(':').next().unwrap_or(&t.range).to_string();
    Ok(RangeOp::AddTable {
        sheet: sheet.to_string(),
        name: t.name.clone(),
        anchor,
        columns: t.columns.iter().map(spec).collect(),
        rows: vec![],
    })
}
