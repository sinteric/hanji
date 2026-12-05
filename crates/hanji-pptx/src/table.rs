//! Tables on slides (DESIGN.md §5.3): a `p:graphicFrame` holding an
//! `a:tbl` is a `<table>` with its frame, column widths, table style and
//! style options, and its grid as a pipe table: each cell's text with the
//! formatting its runs set, its own fill, borders and vertical alignment,
//! and its merges. The frame is one remainder entry; a write changes in it
//! only what the text changes, as PowerPoint does: an added row copies the
//! row it follows (its height and each cell's properties), an added column
//! the column it follows, and the frame grows or shrinks by what is added
//! or removed.

use hanji_format::props::{Key, Props, Value};
use hanji_format::vocab::{Border, Color, Fill};
use hanji_format::{
    Cell, CellPara, Geom, Inline, Table, TableItem, TablePlace, EMU_PER_PT, TABLE_LOOK,
};
use hanji_package::xml::{fragment, insert_ordered, Element, Node};
use serde::{Deserialize, Serialize};

use crate::members;
use crate::outline::Ln;
use crate::pml::c_nv_pr;
use crate::text::{self, RunStyle, ThemeFonts};

const TABLE_URI: &str = "http://schemas.openxmlformats.org/drawingml/2006/table";

const LOOK_ATTRS: [&str; 6] = [
    "firstRow", "lastRow", "bandRow", "firstCol", "lastCol", "bandCol",
];

const TCPR_ORDER: &[&str] = &[
    "a:lnL",
    "a:lnR",
    "a:lnT",
    "a:lnB",
    "a:lnTlToBr",
    "a:lnBlToTr",
    "a:cell3D",
    "a:noFill",
    "a:solidFill",
    "a:gradFill",
    "a:blipFill",
    "a:pattFill",
    "a:grpFill",
    "a:headers",
    "a:extLst",
];

const LN_ORDER: &[&str] = &[
    "a:noFill",
    "a:solidFill",
    "a:gradFill",
    "a:pattFill",
    "a:prstDash",
    "a:custDash",
    "a:round",
    "a:bevel",
    "a:miter",
    "a:headEnd",
    "a:tailEnd",
    "a:extLst",
];

const FILLS: &[&str] = &[
    "a:noFill",
    "a:solidFill",
    "a:gradFill",
    "a:blipFill",
    "a:pattFill",
    "a:grpFill",
];

const SIDES: [(Key, &str); 4] = [
    (Key::BorderLeft, "a:lnL"),
    (Key::BorderRight, "a:lnR"),
    (Key::BorderTop, "a:lnT"),
    (Key::BorderBottom, "a:lnB"),
];

const BUILT_IN: [(&str, &str); 4] = [
    (
        "{2D5ABB26-0587-4C30-8999-92F81FD0307C}",
        "No Style, No Grid",
    ),
    (
        "{5940675A-B579-460E-94D1-54222C63F5DA}",
        "No Style, Table Grid",
    ),
    (
        "{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}",
        "Medium Style 2 - Accent 1",
    ),
    ("{D7AC3CCA-C797-4891-BE02-D94E43425B78}", "Medium Style 4"),
];

const NEW_ROW_H: i64 = 370_840;

/// The table styles a deck's tables may name: those `ppt/tableStyles.xml`
/// defines (id, name), its default, and the ids its tables use.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableStyles {
    #[serde(default)]
    pub defined: Vec<(String, String)>,
    #[serde(default)]
    pub def: Option<String>,
    #[serde(default)]
    pub used: Vec<String>,
}

impl TableStyles {
    /// The styles of the deck whose main part is `pres_part`, and the ids
    /// the slides `slides` use.
    pub fn read(parts: &[hanji_core::Part], pres_part: &str, slides: &[&Element]) -> TableStyles {
        let mut out = TableStyles::default();
        let part = hanji_package::opc::rels_of(parts, pres_part)
            .into_iter()
            .find(|r| r.short_type() == "tableStyles" && !r.external)
            .map(|r| hanji_package::opc::resolve_target(pres_part, &r.target));
        if let Some(d) = part
            .and_then(|n| hanji_package::package::get(parts, &n))
            .and_then(|d| hanji_package::xml::parse(d).ok())
        {
            out.def = d.root.get("def");
            for s in d.root.elements().filter(|e| e.is("a:tblStyle")) {
                if let (Some(id), Some(name)) = (s.get("styleId"), s.get("styleName")) {
                    out.defined.push((id, name));
                }
            }
        }
        for root in slides {
            root.walk(&mut |e| {
                if e.is("a:tableStyleId") {
                    let id = e.text_of(&["a:tableStyleId"]).trim().to_string();
                    if !id.is_empty() && !out.used.contains(&id) {
                        out.used.push(id);
                    }
                }
            });
        }
        out
    }

    /// The name a style id shows as: the deck's, PowerPoint's for a
    /// built-in one, else the id itself.
    pub fn name_of(&self, id: &str) -> String {
        self.defined
            .iter()
            .find(|(i, _)| i.eq_ignore_ascii_case(id))
            .map(|(_, n)| n.clone())
            .or_else(|| {
                BUILT_IN
                    .iter()
                    .find(|(i, _)| i.eq_ignore_ascii_case(id))
                    .map(|(_, n)| n.to_string())
            })
            .unwrap_or_else(|| id.to_string())
    }

    /// The id a style name stands for.
    pub fn id_of(&self, name: &str) -> Option<String> {
        self.defined
            .iter()
            .find(|(_, n)| n == name)
            .map(|(i, _)| i.clone())
            .or_else(|| {
                BUILT_IN
                    .iter()
                    .find(|(_, n)| *n == name)
                    .map(|(i, _)| i.to_string())
            })
            .or_else(|| self.used.iter().find(|i| *i == name).cloned())
    }

    /// Every name a table's `style` may give.
    pub fn names(&self) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        let ids = self
            .defined
            .iter()
            .map(|(i, _)| i.as_str())
            .chain(BUILT_IN.iter().map(|(i, _)| *i))
            .chain(self.used.iter().map(String::as_str))
            .chain(self.def.as_deref());
        for id in ids {
            let n = self.name_of(id);
            if !out.contains(&n) {
                out.push(n);
            }
        }
        out
    }
}

/// The `a:tbl` of a table frame.
pub fn tbl(el: &Element) -> Option<&Element> {
    if !el.is("p:graphicFrame") {
        return None;
    }
    let gd = el.child("a:graphic")?.child("a:graphicData")?;
    if gd.get("uri").as_deref() != Some(TABLE_URI) {
        return None;
    }
    gd.child("a:tbl")
}

fn tbl_mut(el: &mut Element) -> Option<&mut Element> {
    el.child_mut("a:graphic")?
        .child_mut("a:graphicData")?
        .child_mut("a:tbl")
}

fn no_base() -> [RunStyle; 9] {
    Default::default()
}

fn rows_of(t: &Element) -> Vec<&Element> {
    t.elements().filter(|e| e.is("a:tr")).collect()
}

fn cells_of(tr: &Element) -> Vec<&Element> {
    tr.elements().filter(|e| e.is("a:tc")).collect()
}

fn on(e: &Element, k: &str) -> bool {
    e.get(k).is_some_and(|v| v == "1" || v == "true")
}

fn int(e: &Element, k: &str) -> Option<i64> {
    e.get(k).and_then(|v| v.trim().parse().ok())
}

fn cell_paras(tc: &Element, fonts: &ThemeFonts) -> Vec<Inline> {
    let paras = tc
        .child("a:txBody")
        .map(|tx| members::body_paras(tx, Some(&no_base()), Some(fonts)))
        .unwrap_or_default();
    if paras.is_empty() {
        vec![Inline::default()]
    } else {
        paras
    }
}

fn side(ln: &Element) -> Option<Border> {
    if ln.child("a:noFill").is_some() {
        return Some(Border::None);
    }
    Border::parse(&Ln::of(ln).border()?).ok()
}

fn cell_box(tc: &Element) -> Props {
    let mut p = Props::new();
    let Some(pr) = tc.child("a:tcPr") else {
        return p;
    };
    if let Some(f) = pr.elements().find(|e| FILLS.contains(&e.name.as_str())) {
        let fill = match f.name.as_str() {
            "a:noFill" => Some(Fill::None),
            "a:solidFill" => text::color_of(f)
                .and_then(|c| Color::parse(&c).ok())
                .map(Fill::Color),
            "a:gradFill" => Some(Fill::Gradient),
            "a:pattFill" => Some(Fill::Pattern),
            "a:blipFill" => Some(Fill::Picture),
            _ => None,
        };
        if let Some(fill) = fill {
            p.set(Key::Fill, Value::Fill(fill));
        }
    }
    for (k, name) in SIDES {
        if let Some(b) = pr.child(name).and_then(side) {
            p.set(k, Value::Border(b));
        }
    }
    let v = match pr.get("anchor").as_deref() {
        Some("t") => Some("top"),
        Some("ctr") => Some("middle"),
        Some("b") => Some("bottom"),
        _ => None,
    };
    if let Some(v) = v {
        p.set(Key::Valign, Value::Choice(v.into()));
    }
    p
}

/// A table frame as the text shows it; `None` for one it keeps whole (a
/// frame that is no table, a ragged grid).
pub fn read(el: &Element, styles: &TableStyles, fonts: &ThemeFonts) -> Option<TableItem> {
    let t = tbl(el)?;
    let id = crate::geom::shape_id(el)?;
    let name = c_nv_pr(el)?.get("name").unwrap_or_default();
    let geom = crate::geom::own(el)?;
    let cols: Vec<i64> = t
        .child("a:tblGrid")?
        .elements()
        .filter(|e| e.is("a:gridCol"))
        .map(|c| int(c, "w"))
        .collect::<Option<_>>()?;
    if cols.is_empty() {
        return None;
    }
    // PowerPoint for Mac 16, 2026-12-04: draws a table as wide as its columns, whatever the frame stores, so the box shows their sum.
    let geom = Geom {
        w: cols.iter().sum(),
        ..geom
    };
    let pr = t.child("a:tblPr");
    let look = TABLE_LOOK
        .iter()
        .zip(LOOK_ATTRS)
        .filter(|(_, a)| pr.is_some_and(|p| on(p, a)))
        .map(|(l, _)| l.to_string())
        .collect();
    let style = pr
        .and_then(|p| p.child("a:tableStyleId"))
        .map(|s| s.text_of(&["a:tableStyleId"]).trim().to_string())
        .filter(|s| !s.is_empty())
        .map(|s| styles.name_of(&s));
    let mut rows = vec![];
    let mut boxes = vec![];
    for tr in rows_of(t) {
        let tcs = cells_of(tr);
        if tcs.len() != cols.len() {
            return None;
        }
        let mut row = vec![];
        let mut brow = vec![];
        for tc in tcs {
            if on(tc, "hMerge") {
                row.push(Cell::Left);
                brow.push(Props::new());
            } else if on(tc, "vMerge") {
                row.push(Cell::Up);
                brow.push(Props::new());
            } else {
                let ps = cell_paras(tc, fonts)
                    .into_iter()
                    .map(|content| CellPara {
                        style: None,
                        content,
                        props: Props::new(),
                    })
                    .collect();
                row.push(Cell::Text(ps));
                brow.push(cell_box(tc));
            }
        }
        rows.push(row);
        boxes.push(brow);
    }
    if rows.is_empty() || matches!(rows[0].first(), Some(Cell::Left | Cell::Up)) {
        return None;
    }
    if hanji_format::parse::merge_problem(&rows).is_some() {
        return None;
    }
    for row in rows.iter_mut().skip(1) {
        for c in 1..row.len() {
            if row[c] == Cell::Up && matches!(row[c - 1], Cell::Up | Cell::Left) {
                row[c] = Cell::Left;
            }
        }
    }
    if boxes.iter().flatten().all(Props::is_empty) {
        boxes.clear();
    }
    let mut item = TableItem {
        id: format!("s{id}"),
        name,
        geom: Some(geom),
        cols,
        style,
        look,
        table: Table {
            style: None,
            rows,
            boxes,
            place: TablePlace::default(),
        },
    };
    let mut paras: Vec<&mut Inline> = vec![];
    for row in &mut item.table.rows {
        for c in row {
            if let Cell::Text(ps) = c {
                paras.extend(ps.iter_mut().map(|p| &mut p.content));
            }
        }
    }
    hanji_format::inline_style::normalize(&mut paras);
    Some(item)
}

/// A table frame without what the text shows of it (its box, grid, style
/// options and cells): what its fingerprint is made from.
pub fn without_shown(el: &Element) -> Element {
    let mut e = crate::geom::without_geometry(el);
    if let Some(t) = tbl_mut(&mut e) {
        t.children
            .retain(|n| !matches!(n, Node::El(c) if c.is("a:tr") || c.is("a:tblGrid")));
        if let Some(pr) = t.child_mut("a:tblPr") {
            for a in LOOK_ATTRS {
                pr.remove_attr(a);
            }
            pr.children
                .retain(|n| !matches!(n, Node::El(c) if c.is("a:tableStyleId")));
        }
    }
    e
}

fn shown(t: &TableItem) -> (Vec<i64>, &Option<String>, &Vec<String>, &Table) {
    let cols = t.cols.iter().map(|w| hanji_format::shown_pt(*w)).collect();
    (cols, &t.style, &t.look, &t.table)
}

fn sig(cells: &[&Cell]) -> String {
    cells
        .iter()
        .map(|c| match c {
            Cell::Text(ps) => ps
                .iter()
                .map(|p| p.content.text())
                .collect::<Vec<_>>()
                .join("\n"),
            Cell::Up => "\u{1}^^".into(),
            Cell::Left => "\u{1}||".into(),
            _ => String::new(),
        })
        .collect::<Vec<_>>()
        .join("\u{2}")
}

fn align(a: &[String], b: &[String]) -> Vec<Option<usize>> {
    let (n, m) = (a.len(), b.len());
    let mut l = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            l[i][j] = if a[i] == b[j] {
                l[i + 1][j + 1] + 1
            } else {
                l[i + 1][j].max(l[i][j + 1])
            };
        }
    }
    let mut out = vec![None; m];
    let (mut i, mut j) = (0, 0);
    let mut pairs = vec![];
    while i < n && j < m {
        if a[i] == b[j] {
            pairs.push((i, j));
            i += 1;
            j += 1;
        } else if l[i + 1][j] >= l[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    let mut prev = (0usize, 0usize);
    pairs.push((n, m));
    for (pi, pj) in pairs {
        let gap = (pi - prev.0).min(pj - prev.1);
        for k in 0..gap {
            out[prev.1 + k] = Some(prev.0 + k);
        }
        if pj < m {
            out[pj] = Some(pi);
        }
        prev = (pi + 1, pj + 1);
    }
    out
}

fn sources(map: &[Option<usize>]) -> Vec<(usize, bool)> {
    (0..map.len())
        .map(|k| match map[k] {
            Some(o) => (o, false),
            None => {
                let before = (0..k).rev().find_map(|x| map[x]);
                let after = (k + 1..map.len()).find_map(|x| map[x]);
                (before.or(after).unwrap_or(0), true)
            }
        })
        .collect()
}

fn write_cell(
    tc: &mut Element,
    old: &[Inline],
    new: &[Inline],
    old_box: &Props,
    new_box: &Props,
    fonts: &ThemeFonts,
) -> Result<(), String> {
    if old != new {
        if tc.child("a:txBody").is_none() {
            insert_ordered(
                tc,
                fragment("<a:txBody><a:bodyPr/><a:lstStyle/><a:p/></a:txBody>"),
                &["a:txBody", "a:tcPr", "a:extLst"],
            );
        }
        let tx = tc.child_mut("a:txBody").expect("a:txBody");
        members::write_body(tx, old, new, Some(&no_base()), Some(fonts), "a table cell")?;
    }
    if old_box != new_box {
        write_box(tc, old_box, new_box)?;
    }
    Ok(())
}

fn border_parts(b: &Border) -> Option<(i64, String, Color)> {
    match b {
        Border::Line {
            width,
            style,
            color,
        } => Some((*width, style.clone(), color.clone())),
        _ => None,
    }
}

fn dash_of(style: &str) -> &'static str {
    match style {
        "dashed" => "dash",
        "dotted" => "sysDot",
        "dash-dot" => "dashDot",
        "dash-dot-dot" => "lgDashDotDot",
        _ => "solid",
    }
}

fn set_fill_child(parent: &mut Element, xml: &str, order: &[&str]) {
    parent
        .children
        .retain(|n| !matches!(n, Node::El(c) if FILLS.contains(&c.name.as_str())));
    insert_ordered(parent, fragment(xml), order);
}

fn write_box(tc: &mut Element, old: &Props, new: &Props) -> Result<(), String> {
    if tc.child("a:tcPr").is_none() {
        insert_ordered(
            tc,
            Element::new("a:tcPr"),
            &["a:txBody", "a:tcPr", "a:extLst"],
        );
    }
    let pr = tc.child_mut("a:tcPr").expect("a:tcPr");
    if old.get(Key::Fill) != new.get(Key::Fill) {
        match new.get(Key::Fill) {
            None => pr
                .children
                .retain(|n| !matches!(n, Node::El(c) if FILLS.contains(&c.name.as_str()))),
            Some(Value::Fill(Fill::None)) => set_fill_child(pr, "<a:noFill/>", TCPR_ORDER),
            Some(Value::Fill(Fill::Color(c))) if c.is_writable() => {
                set_fill_child(pr, &text::fill_xml(&c.to_string()), TCPR_ORDER)
            }
            Some(v) => {
                return Err(format!(
                    "fill={v}: a cell's fill is a colour (#RRGGBB or a theme colour) or none; the file's own {v} is kept only while it is left as shown"
                ))
            }
        }
    }
    for (k, name) in SIDES {
        if old.get(k) == new.get(k) {
            continue;
        }
        match new.get(k) {
            None => pr
                .children
                .retain(|n| !matches!(n, Node::El(c) if c.is(name))),
            Some(Value::Border(Border::None)) => {
                pr.children
                    .retain(|n| !matches!(n, Node::El(c) if c.is(name)));
                insert_ordered(
                    pr,
                    fragment(&format!("<{name} w=\"12700\" cmpd=\"sng\"><a:noFill/></{name}>")),
                    TCPR_ORDER,
                );
            }
            Some(Value::Border(b)) if b.is_writable() => {
                let (width, style, color) =
                    border_parts(b).ok_or("a border that cannot be written")?;
                if pr.child(name).is_none() {
                    insert_ordered(
                        pr,
                        fragment(&format!(
                            "<{name} w=\"{}\" cap=\"flat\" cmpd=\"sng\" algn=\"ctr\"/>",
                            width * EMU_PER_PT / 100
                        )),
                        TCPR_ORDER,
                    );
                }
                let ln = pr.child_mut(name).expect("a cell side");
                ln.set("w", &(width * EMU_PER_PT / 100).to_string());
                set_fill_child(ln, &text::fill_xml(&color.to_string()), LN_ORDER);
                ln.children
                    .retain(|n| !matches!(n, Node::El(c) if c.is("a:prstDash") || c.is("a:custDash")));
                if style == "double" {
                    ln.set("cmpd", "dbl");
                } else {
                    ln.set("cmpd", "sng");
                    insert_ordered(
                        ln,
                        Element::new("a:prstDash").with_attr("val", dash_of(&style)),
                        LN_ORDER,
                    );
                }
            }
            Some(v) => {
                return Err(format!(
                    "{}={v}: this border is shown as the file draws it and cannot be written; write \"<width>pt <style> <colour>\" with solid, dashed, dotted, double, dash-dot or dash-dot-dot, or none",
                    k.name()
                ))
            }
        }
    }
    if old.get(Key::Valign) != new.get(Key::Valign) {
        match new.get(Key::Valign) {
            Some(Value::Choice(v)) => {
                let a = match v.as_str() {
                    "middle" => "ctr",
                    "bottom" => "b",
                    _ => "t",
                };
                pr.set("anchor", a);
            }
            _ => {
                pr.remove_attr("anchor");
            }
        }
    }
    Ok(())
}

fn set_merge(tc: &mut Element, rows: &[Vec<Cell>], r: usize, c: usize) {
    for a in ["gridSpan", "rowSpan", "hMerge", "vMerge"] {
        tc.remove_attr(a);
    }
    let width = rows[r].len();
    let across = (c + 1..width)
        .take_while(|&k| rows[r][k] == Cell::Left)
        .count();
    match &rows[r][c] {
        Cell::Left => {
            tc.set("hMerge", "1");
            let start = (0..c)
                .rev()
                .find(|&k| rows[r][k] != Cell::Left)
                .unwrap_or(0);
            if rows[r][start] == Cell::Up {
                tc.set("vMerge", "1");
            }
        }
        Cell::Up => {
            if across > 0 {
                tc.set("gridSpan", &(across + 1).to_string());
            }
            tc.set("vMerge", "1");
        }
        _ => {
            let down = (r + 1..rows.len())
                .take_while(|&k| rows[k][c] == Cell::Up)
                .count();
            if across > 0 {
                tc.set("gridSpan", &(across + 1).to_string());
            }
            if down > 0 {
                tc.set("rowSpan", &(down + 1).to_string());
            }
        }
    }
}

fn text_of(c: &Cell) -> Vec<Inline> {
    match c {
        Cell::Text(ps) => ps.iter().map(|p| p.content.clone()).collect(),
        _ => vec![Inline::default()],
    }
}

fn strip_ext(e: &mut Element) {
    e.children
        .retain(|n| !matches!(n, Node::El(c) if c.is("a:extLst")));
}

/// What a write did to a table's grid: whether it wrote its column widths,
/// and how much taller its rows' stored heights make it (EMU).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub cols: bool,
    pub grew: i64,
}

/// Write `new` (the table as the text shows it) into the frame `el`: only
/// what differs from what `el` shows is written.
pub fn write(
    el: &mut Element,
    new: &TableItem,
    styles: &TableStyles,
    fonts: &ThemeFonts,
) -> Result<Written, String> {
    let old = read(el, styles, fonts).ok_or("this table's grid cannot be read")?;
    if shown(&old) == shown(new) {
        return Ok(Written::default());
    }
    let t = tbl_mut(el).ok_or("a table frame without its table")?;
    if old.style != new.style || old.look != new.look {
        if t.child("a:tblPr").is_none() {
            t.children.insert(0, Node::El(Element::new("a:tblPr")));
        }
        let pr = t.child_mut("a:tblPr").expect("a:tblPr");
        for (l, a) in TABLE_LOOK.iter().zip(LOOK_ATTRS) {
            let want = new.look.iter().any(|x| x == l);
            if want != on(pr, a) {
                if want {
                    pr.set(a, "1");
                } else {
                    pr.remove_attr(a);
                }
            }
        }
        if old.style != new.style {
            pr.children
                .retain(|n| !matches!(n, Node::El(c) if c.is("a:tableStyleId")));
            if let Some(name) = &new.style {
                let id = styles
                    .id_of(name)
                    .ok_or_else(|| format!("style=\"{name}\" is not a table style of this file"))?;
                let mut s = Element::new("a:tableStyleId");
                s.children.push(Node::Text(id));
                insert_ordered(
                    pr,
                    s,
                    &[
                        "a:noFill",
                        "a:solidFill",
                        "a:gradFill",
                        "a:blipFill",
                        "a:pattFill",
                        "a:grpFill",
                        "a:effectLst",
                        "a:effectDag",
                        "a:tableStyle",
                        "a:tableStyleId",
                        "a:extLst",
                    ],
                );
            }
        }
    }
    let (orows, nrows) = (&old.table.rows, &new.table.rows);
    let ncols = new.cols.len();
    let col_map: Vec<Option<usize>> = if old.cols.len() == ncols {
        (0..ncols).map(Some).collect()
    } else {
        let col_sig = |rows: &Vec<Vec<Cell>>, c: usize| {
            sig(&rows.iter().map(|r| &r[c]).take(1).collect::<Vec<_>>())
        };
        let a: Vec<String> = (0..old.cols.len()).map(|c| col_sig(orows, c)).collect();
        let b: Vec<String> = (0..ncols).map(|c| col_sig(nrows, c)).collect();
        align(&a, &b)
    };
    let col_src = sources(&col_map);
    let row_map: Vec<Option<usize>> = if orows.len() == nrows.len() {
        (0..nrows.len()).map(Some).collect()
    } else {
        let row_sig = |r: &Vec<Cell>, map: &dyn Fn(usize) -> Option<usize>| {
            sig(&(0..r.len())
                .filter(|&c| map(c).is_some())
                .map(|c| &r[c])
                .collect::<Vec<_>>())
        };
        let kept_old: Vec<usize> = col_map.iter().flatten().copied().collect();
        let a: Vec<String> = orows
            .iter()
            .map(|r| row_sig(r, &|c| kept_old.contains(&c).then_some(c)))
            .collect();
        let b: Vec<String> = nrows.iter().map(|r| row_sig(r, &|c| col_map[c])).collect();
        align(&a, &b)
    };
    let row_src = sources(&row_map);
    let old_trs: Vec<Element> = rows_of(t).into_iter().cloned().collect();
    let old_cols: Vec<Element> = t
        .child("a:tblGrid")
        .map(|g| {
            g.elements()
                .filter(|e| e.is("a:gridCol"))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let mut wrote_cols = false;
    let mut grid: Vec<Element> = vec![];
    for (j, &(src, fresh)) in col_src.iter().enumerate() {
        let mut g = old_cols
            .get(src)
            .cloned()
            .unwrap_or_else(|| Element::new("a:gridCol"));
        if fresh {
            strip_ext(&mut g);
        }
        let had = int(&g, "w").unwrap_or(0);
        if fresh || hanji_format::shown_pt(had) != hanji_format::shown_pt(new.cols[j]) {
            g.set("w", &new.cols[j].to_string());
            wrote_cols = true;
        }
        grid.push(g);
    }
    wrote_cols |= old_cols.len() != ncols;
    let mut trs: Vec<Element> = vec![];
    let mut grew = 0i64;
    for (i, &(src, fresh)) in row_src.iter().enumerate() {
        let from = old_trs.get(src).ok_or("a row the table does not have")?;
        let mut tr = from.clone();
        if fresh {
            strip_ext(&mut tr);
            grew += int(&tr, "h").unwrap_or(0);
        }
        let tcs: Vec<Element> = cells_of(from).into_iter().cloned().collect();
        tr.children
            .retain(|n| !matches!(n, Node::El(c) if c.is("a:tc")));
        let at = tr
            .children
            .iter()
            .position(|n| matches!(n, Node::El(c) if c.is("a:extLst")))
            .unwrap_or(tr.children.len());
        let mut cells = vec![];
        for (j, &(csrc, cfresh)) in col_src.iter().enumerate() {
            let mut tc = tcs
                .get(csrc)
                .cloned()
                .ok_or("a cell the table does not have")?;
            if cfresh || fresh {
                strip_ext(&mut tc);
            }
            set_merge(&mut tc, nrows, i, j);
            let ocell = &orows[src][csrc];
            let ncell = &nrows[i][j];
            let obox = old.table.box_at(src, csrc).clone();
            let nbox = match ncell {
                Cell::Text(_) => new.table.box_at(i, j).clone(),
                _ => obox.clone(),
            };
            let otext = text_of(ocell);
            let ntext = text_of(ncell);
            let otext = if matches!(ocell, Cell::Text(_)) || !matches!(ncell, Cell::Text(_)) {
                otext
            } else {
                cell_paras(&tc, fonts)
            };
            write_cell(&mut tc, &otext, &ntext, &obox, &nbox, fonts)
                .map_err(|m| format!("row {}, column {}: {m}", i + 1, j + 1))?;
            cells.push(Node::El(tc));
        }
        for (k, c) in cells.into_iter().enumerate() {
            tr.children.insert(at + k, c);
        }
        trs.push(tr);
    }
    for (o, tr) in old_trs.iter().enumerate() {
        if !row_map.contains(&Some(o)) {
            grew -= int(tr, "h").unwrap_or(0);
        }
    }
    if let Some(g) = t.child_mut("a:tblGrid") {
        g.children
            .retain(|n| !matches!(n, Node::El(c) if c.is("a:gridCol")));
        let at = g
            .children
            .iter()
            .position(|n| matches!(n, Node::El(c) if c.is("a:extLst")))
            .unwrap_or(g.children.len());
        for (k, c) in grid.into_iter().enumerate() {
            g.children.insert(at + k, Node::El(c));
        }
    }
    let first = t
        .children
        .iter()
        .position(|n| matches!(n, Node::El(c) if c.is("a:tr")))
        .unwrap_or(t.children.len());
    t.children
        .retain(|n| !matches!(n, Node::El(c) if c.is("a:tr")));
    let at = first.min(t.children.len());
    for (k, tr) in trs.into_iter().enumerate() {
        t.children.insert(at + k, Node::El(tr));
    }
    Ok(Written {
        cols: wrote_cols,
        grew,
    })
}

/// The width of a frame's columns together (EMU).
pub fn grid_width(el: &Element) -> Option<i64> {
    let g = tbl(el)?.child("a:tblGrid")?;
    Some(
        g.elements()
            .filter(|e| e.is("a:gridCol"))
            .filter_map(|c| int(c, "w"))
            .sum(),
    )
}

pub(crate) fn new_heights(t: &TableItem, h: i64) -> (i64, i64) {
    let n = t.table.rows.len().max(1) as i64;
    let row = (h / n).max(NEW_ROW_H);
    (row, h.max(row * n))
}

/// A new table frame for `t` (§5.3): its box, columns, style and
/// options as the text writes them, rows of equal height filling the box
/// (at least PowerPoint's 29.2 pt), and its cells' text and boxes.
pub fn new_frame(
    t: &TableItem,
    g: &Geom,
    styles: &TableStyles,
    fonts: &ThemeFonts,
) -> Result<Element, String> {
    let (h, cy) = new_heights(t, g.h);
    let mut pr = String::from("<a:tblPr");
    for (l, a) in TABLE_LOOK.iter().zip(LOOK_ATTRS) {
        if t.look.iter().any(|x| x == l) {
            pr.push_str(&format!(" {a}=\"1\""));
        }
    }
    pr.push('>');
    if let Some(name) = &t.style {
        let id = styles
            .id_of(name)
            .ok_or_else(|| format!("style=\"{name}\" is not a table style of this file"))?;
        pr.push_str(&format!("<a:tableStyleId>{id}</a:tableStyleId>"));
    }
    pr.push_str("</a:tblPr>");
    let grid: String = t
        .cols
        .iter()
        .map(|w| format!("<a:gridCol w=\"{w}\"/>"))
        .collect();
    let cell = "<a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr dirty=\"0\"/></a:p></a:txBody><a:tcPr/></a:tc>";
    let rows: String = t
        .table
        .rows
        .iter()
        .map(|r| format!("<a:tr h=\"{h}\">{}</a:tr>", cell.repeat(r.len())))
        .collect();
    let xml = format!(
        "<p:graphicFrame xmlns:p=\"{}\" xmlns:a=\"{}\"><p:nvGraphicFramePr><p:cNvPr id=\"0\" name=\"\"/><p:cNvGraphicFramePr><a:graphicFrameLocks noGrp=\"1\"/></p:cNvGraphicFramePr><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></p:xfrm><a:graphic><a:graphicData uri=\"{TABLE_URI}\"><a:tbl>{pr}<a:tblGrid>{grid}</a:tblGrid>{rows}</a:tbl></a:graphicData></a:graphic></p:graphicFrame>",
        crate::pml::P_NS,
        crate::pml::A_NS,
        g.x,
        g.y,
        g.w,
        cy
    );
    let mut el = fragment(&xml);
    el.remove_attr("xmlns:p");
    el.remove_attr("xmlns:a");
    let tb = tbl_mut(&mut el).expect("a new table");
    let mut trs: Vec<&mut Element> = tb.elements_mut().filter(|e| e.is("a:tr")).collect();
    for (i, tr) in trs.iter_mut().enumerate() {
        let mut tcs: Vec<&mut Element> = tr.elements_mut().filter(|e| e.is("a:tc")).collect();
        for (j, tc) in tcs.iter_mut().enumerate() {
            set_merge(tc, &t.table.rows, i, j);
            if let Cell::Text(_) = &t.table.rows[i][j] {
                let empty = vec![Inline::default()];
                write_cell(
                    tc,
                    &empty,
                    &text_of(&t.table.rows[i][j]),
                    &Props::new(),
                    t.table.box_at(i, j),
                    fonts,
                )
                .map_err(|m| format!("row {}, column {}: {m}", i + 1, j + 1))?;
            }
        }
    }
    Ok(el)
}
