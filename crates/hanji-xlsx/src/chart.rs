//! Charts on a worksheet as `<chart …/>` lines (DESIGN.md §5.4, §10 item
//! 16): a chart whose series all read ranges of the workbook's sheets shows
//! its name, anchor, type, title, categories and series; a write changes its
//! drawing anchor and chart part as Excel does, with the caches read from
//! the cells. Other charts stay placeholders.

use std::collections::HashMap;

use hanji_core::cells::{CellRange, CellRef};
use hanji_format::chart::{split_range, RangeSeries, SeriesName};
use hanji_format::sheet::ChartDecl;
use hanji_package::chart::{self as core, ChartType, Series, Text, Values};
use hanji_package::opc::{self, Rel};
use hanji_package::package;
use hanji_package::xml::{self, Element, Node};

use crate::book::{Book, SheetKind, ValueKind, R_NS};
use crate::calc::Changed;
use crate::shapes;
use crate::store::Cell;

const CHART_URI: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";

/// The content type of a chart part.
pub const CT_CHART: &str = "application/vnd.openxmlformats-officedocument.drawingml.chart+xml";

/// A new chart starts from the chart part Excel for Mac 16 wrote for
/// *Insert › Chart › Clustered Column* on 2026-12-04 (round 11 probe E1),
/// whose type, title and series the new chart's then replace.
const CHART_XML: &[u8] = include_bytes!("../chart/chart.xml");

const EXCEL_NEW_CHART_EMU: (u64, u64) = (4_572_000, 2_743_200);

struct Shown {
    node: usize,
    part: String,
    decl: ChartDecl,
}

/// The `<chart/>` line of drawing anchor `a` of drawing part `drawing`
/// (whose root is `root`), when the text shows that chart: a chart frame
/// not in a group whose chart part nothing else shows, of a type the text
/// names, whose series read ranges of this workbook's sheets (one row or one
/// column each) and share one categories range.
pub fn decl(
    book: &Book,
    drawing: &str,
    root: &Element,
    a: &Element,
    rels: &[Rel],
) -> Option<ChartDecl> {
    found(book, drawing, root, a, rels).map(|(_, d)| d)
}

fn found(
    book: &Book,
    drawing: &str,
    root: &Element,
    a: &Element,
    rels: &[Rel],
) -> Option<(String, ChartDecl)> {
    let anchor = shapes::anchor_range(a)?;
    let frame = shapes::object_of(a)?;
    let rid = frame_rid(frame)?;
    let uses = root
        .elements()
        .filter_map(shapes::object_of)
        .filter(|o| frame_rid(o).as_deref() == Some(rid.as_str()))
        .count();
    if uses != 1 {
        return None;
    }
    let rel = rels
        .iter()
        .find(|r| r.id == rid && !r.external && r.short_type() == "chart")?;
    let part = opc::resolve_target(drawing, &rel.target);
    if book.links_to(&part) != 1 {
        return None;
    }
    let doc = xml::parse(package::get(&book.parts, &part)?).ok()?;
    let chart = core::read(&doc.root)?;
    let (categories, series) = ranges_of(book, &chart)?;
    Some((
        part,
        ChartDecl {
            name: shapes::cnv_name(frame)?,
            anchor,
            ty: chart.ty.name().to_string(),
            title: chart.title,
            categories,
            series,
        },
    ))
}

fn frame_rid(frame: &Element) -> Option<String> {
    if frame.local() != "graphicFrame" {
        return None;
    }
    let data = frame
        .elements()
        .find(|e| e.local() == "graphic")?
        .elements()
        .find(|e| e.local() == "graphicData")?;
    if data.get("uri").as_deref() != Some(CHART_URI) {
        return None;
    }
    let c = data.elements().find(|e| e.local() == "chart")?;
    c.attrs
        .iter()
        .find(|x| x.0.ends_with(":id"))
        .map(|x| xml::unescape(&x.1))
}

fn ranges_of(book: &Book, chart: &core::Chart) -> Option<(Option<String>, Vec<RangeSeries>)> {
    let mut categories: Option<Option<String>> = None;
    let mut series = vec![];
    for s in &chart.series {
        let cats = match &s.categories {
            None => None,
            Some(v) => Some(v.f.clone()?),
        };
        match &categories {
            None => categories = Some(cats),
            Some(c) if *c != cats => return None,
            Some(_) => {}
        }
        let name = match &s.name {
            Text::Ref { f, .. } => {
                area(book, f).ok()?;
                SeriesName::Ref(f.clone())
            }
            Text::Literal(t) => SeriesName::Text(t.clone()),
            Text::None => SeriesName::None,
        };
        let values = s.values.f.clone()?;
        area(book, &values).ok()?;
        series.push(RangeSeries { name, values });
    }
    let categories = categories?;
    if let Some(c) = &categories {
        area(book, c).ok()?;
    }
    Some((categories, series))
}

struct Area {
    sheet: usize,
    range: CellRange,
}

fn area(book: &Book, r: &str) -> Result<Area, String> {
    let (sheet, cells) = split_range(r)?;
    let i = book
        .sheet_index(&sheet)
        .ok_or_else(|| format!("{r} names sheet \"{sheet}\", which this workbook does not have"))?;
    if book.sheets[i].kind != SheetKind::Work {
        return Err(format!(
            "{r} names \"{sheet}\", which is not a sheet of cells"
        ));
    }
    let range = CellRange::parse(&cells).ok_or_else(|| format!("\"{r}\" is not a range"))?;
    if range.rows() > 1 && range.cols() > 1 {
        return Err(format!(
            "{r} is {} rows by {} columns; a chart's range is one row or one column",
            range.rows(),
            range.cols()
        ));
    }
    Ok(Area { sheet: i, range })
}

fn cells(book: &Book, a: &Area) -> Vec<Option<Cell>> {
    let r = a.range;
    let rows: HashMap<u32, crate::store::Row> = book
        .store(a.sheet)
        .rows_in(r.first.row, r.last.row)
        .into_iter()
        .map(|row| (row.r, row))
        .collect();
    let mut out = vec![];
    for row in r.first.row..=r.last.row {
        for col in r.first.col..=r.last.col {
            out.push(rows.get(&row).and_then(|x| x.cell(col)).cloned());
        }
    }
    out
}

fn number(book: &Book, c: &Cell) -> Option<String> {
    (book.kind(c) == ValueKind::Number).then(|| {
        xml::unescape(c.v.as_deref().unwrap_or_default())
            .trim()
            .to_string()
    })
}

fn shown(book: &Book, c: &Cell) -> Option<String> {
    (book.kind(c) != ValueKind::Empty).then(|| book.display(c))
}

fn series_of(
    book: &mut Book,
    w: &ChartDecl,
    numeric_categories: bool,
) -> Result<Vec<Series>, String> {
    let at = |what: &str, m: String| format!("chart \"{}\": {what}: {m}", w.name);
    let mut sheets = vec![];
    if let Some(c) = &w.categories {
        sheets.push(area(book, c).map_err(|m| at("categories", m))?.sheet);
    }
    for (k, s) in w.series.iter().enumerate() {
        let label = match &s.name {
            SeriesName::Ref(r) => format!("series {} ({r})", k + 1),
            SeriesName::Text(t) => format!("series {} (\"{t}\")", k + 1),
            SeriesName::None => format!("series {}", k + 1),
        };
        if let SeriesName::Ref(r) = &s.name {
            sheets.push(area(book, r).map_err(|m| at(&label, m))?.sheet);
        }
        sheets.push(area(book, &s.values).map_err(|m| at(&label, m))?.sheet);
    }
    for i in sheets {
        book.load_store(i)?;
    }
    let read = |a: &Area, f: &dyn Fn(&Book, &Cell) -> Option<String>| -> Vec<Option<String>> {
        cells(book, a)
            .iter()
            .map(|c| c.as_ref().and_then(|c| f(book, c)))
            .collect()
    };
    let categories = match &w.categories {
        None => None,
        Some(r) => {
            let a = area(book, r).map_err(|m| at("categories", m))?;
            let points = read(&a, &|b, c| {
                if numeric_categories {
                    number(b, c).or_else(|| shown(b, c))
                } else {
                    shown(b, c)
                }
            });
            Some(Values {
                f: Some(r.clone()),
                points,
            })
        }
    };
    let mut out = vec![];
    for s in &w.series {
        let name = match &s.name {
            SeriesName::Ref(r) => {
                let a = area(book, r)?;
                Text::Ref {
                    f: r.clone(),
                    cached: read(&a, &shown)
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join(" "),
                }
            }
            SeriesName::Text(t) => Text::Literal(t.clone()),
            SeriesName::None => Text::None,
        };
        let a = area(book, &s.values)?;
        out.push(Series {
            name,
            categories: categories.clone(),
            values: Values {
                f: Some(s.values.clone()),
                points: read(&a, &number),
            },
        });
    }
    Ok(out)
}

fn numeric_categories(root: &Element, ty: ChartType) -> bool {
    if ty == ChartType::Scatter {
        return true;
    }
    let mut numeric = false;
    let mut seen = false;
    root.walk(&mut |e| {
        if !seen && e.local() == "cat" {
            seen = true;
            numeric = e
                .elements()
                .next()
                .is_some_and(|d| d.local().starts_with("num"));
        }
    });
    numeric
}

fn chart_type(w: &ChartDecl) -> Result<ChartType, String> {
    ChartType::from_name(&w.ty).ok_or_else(|| hanji_format::chart::type_problem(&w.ty))
}

fn shown_charts(book: &Book, i: usize) -> Vec<Shown> {
    let mut out = vec![];
    for drawing in shapes::drawing_parts(book, i) {
        let Some(d) = package::get(&book.parts, &drawing).and_then(|d| xml::parse(d).ok()) else {
            continue;
        };
        let rels = book.rels_of(&drawing);
        for (node, n) in d.root.children.iter().enumerate() {
            let Node::El(a) = n else {
                continue;
            };
            if let Some((part, decl)) = found(book, &drawing, &d.root, a, &rels) {
                out.push(Shown { node, part, decl });
            }
        }
    }
    out
}

fn matching(have: &[Shown], wanted: &[ChartDecl]) -> Vec<Option<usize>> {
    let mut used = vec![false; have.len()];
    let mut placed = vec![None; wanted.len()];
    let rules: [fn(&ChartDecl, &ChartDecl) -> bool; 4] = [
        |h, w| h == w,
        |h, w| h.name == w.name,
        |h, w| h.anchor == w.anchor,
        |h, w| (&h.categories, &h.series) == (&w.categories, &w.series),
    ];
    for rule in rules {
        for (wi, w) in wanted.iter().enumerate() {
            if placed[wi].is_some() {
                continue;
            }
            if let Some(k) = (0..have.len()).find(|&k| !used[k] && rule(&have[k].decl, w)) {
                used[k] = true;
                placed[wi] = Some(k);
            }
        }
    }
    placed
}

/// Make sheet `i`'s charts the `<chart/>` lines `wanted`: an edited line
/// rewrites its anchor and chart part, a new one writes a chart, and a
/// missing one removes its chart. Nothing changes when they already match.
pub fn apply(book: &mut Book, i: usize, wanted: &[ChartDecl]) -> Result<(), String> {
    if shapes::modelled(book, i).is_none() {
        return if wanted.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "this sheet has more than {} shapes; its charts stay placeholders",
                hanji_format::sheet::MAX_SHAPE_LINES
            ))
        };
    }
    let have = shown_charts(book, i);
    if have.iter().map(|h| &h.decl).eq(wanted.iter()) {
        return Ok(());
    }
    for w in wanted {
        chart_type(w).map_err(|m| format!("chart \"{}\": {m}", w.name))?;
        CellRange::parse(&w.anchor).ok_or_else(|| {
            format!(
                "chart \"{}\": anchor \"{}\" is not an A1 range",
                w.name, w.anchor
            )
        })?;
    }
    let placed = matching(&have, wanted);
    let parts = shapes::drawing_parts(book, i);
    if parts.len() > 1 {
        return Err(
            "this sheet has more than one drawing part; editing its charts is not supported yet"
                .into(),
        );
    }
    let drawing = match parts.into_iter().next() {
        Some(p) => p,
        None => shapes::create_drawing(book, i)?,
    };
    let data = package::get(&book.parts, &drawing).ok_or_else(|| format!("no {drawing}"))?;
    let mut d = xml::parse(data).map_err(|e| format!("{drawing}: {e}"))?;
    let xdr = shapes::ns_prefix(&d.root.name);
    let mut dirty = false;
    let mut writes: Vec<(String, Vec<u8>)> = vec![];
    for (w, slot) in wanted.iter().zip(&placed) {
        let Some(k) = *slot else {
            continue;
        };
        let h = &have[k];
        if h.decl == *w {
            continue;
        }
        if h.decl.anchor != w.anchor || h.decl.name != w.name {
            let Some(Node::El(el)) = d.root.children.get_mut(h.node) else {
                return Err(format!("{drawing}: the chart \"{}\" moved", h.decl.name));
            };
            move_anchor(el, &w.anchor, &xdr)?;
            if let Some(frame) = shapes::object_of_mut(el) {
                shapes::set_name(frame, &w.name);
            }
            dirty = true;
        }
        if (
            &h.decl.ty,
            &h.decl.title,
            &h.decl.categories,
            &h.decl.series,
        ) != (&w.ty, &w.title, &w.categories, &w.series)
        {
            writes.push((h.part.clone(), rewrite(book, &h.part, &h.decl, w)?));
        }
    }
    let gone: Vec<usize> = (0..have.len())
        .filter(|k| !placed.contains(&Some(*k)))
        .collect();
    let mut new = vec![];
    for (w, slot) in wanted.iter().zip(&placed) {
        if slot.is_none() {
            new.push((w, new_chart_part(book, w)?));
        }
    }
    for (part, bytes) in writes {
        book.put_part(&part, bytes);
    }
    let mut dropped_rels = vec![];
    for &k in gone.iter().rev() {
        let h = &have[k];
        if let Some(Node::El(el)) = d.root.children.get(h.node) {
            if let Some(rid) = shapes::object_of(el).and_then(frame_rid) {
                dropped_rels.push((rid, h.part.clone()));
            }
        }
        d.root.children.remove(h.node);
        dirty = true;
    }
    if !dropped_rels.is_empty() {
        let rels: Vec<Rel> = book
            .rels_of(&drawing)
            .into_iter()
            .filter(|r| !dropped_rels.iter().any(|(id, _)| *id == r.id))
            .collect();
        book.set_rels(&drawing, rels);
        for (_, part) in &dropped_rels {
            prune(book, part);
        }
    }
    let a = shapes::a_prefix(&d.root);
    let declare_a = !d.root.attrs.iter().any(|x| x.1 == shapes::A_NS);
    let mut next_id = shapes::max_cnv_id(&d.root);
    for (w, bytes) in new {
        let part = book.free_part("xl/charts", "chart");
        book.add_part(&part, bytes, CT_CHART);
        let rid = book.add_rel(&drawing, "chart", &part);
        next_id += 1;
        d.root
            .children
            .push(Node::El(new_anchor(w, &xdr, &a, declare_a, next_id, &rid)?));
        dirty = true;
    }
    if !dirty {
        return Ok(());
    }
    if d.root.elements().next().is_none() {
        return shapes::drop_drawing(book, i, &drawing);
    }
    book.put_part(&drawing, xml::write_doc(&d));
    Ok(())
}

fn move_anchor(el: &mut Element, range: &str, xdr: &str) -> Result<(), String> {
    let r =
        CellRange::parse(range).ok_or_else(|| format!("anchor \"{range}\" is not an A1 range"))?;
    if r.first == r.last && el.local() == "twoCellAnchor" {
        if let Some(old) = shapes::anchor_range(el).and_then(|s| CellRange::parse(&s)) {
            let shift = |c: u32, from: u32, to: u32| (c + to).saturating_sub(from);
            let last = CellRef::new(
                shift(old.last.col, old.first.col, r.first.col),
                shift(old.last.row, old.first.row, r.first.row),
            );
            return shapes::set_anchor_range(el, &CellRange::new(r.first, last).to_string(), xdr);
        }
    }
    shapes::set_anchor_range(el, range, xdr)
}

fn rewrite(
    book: &mut Book,
    part: &str,
    have: &ChartDecl,
    w: &ChartDecl,
) -> Result<Vec<u8>, String> {
    let data = package::get(&book.parts, part).ok_or_else(|| format!("no {part}"))?;
    let mut doc = xml::parse(data).map_err(|e| format!("{part}: {e}"))?;
    let ty = chart_type(w)?;
    let at = |m: String| format!("chart \"{}\": {m}", w.name);
    if have.ty != w.ty {
        core::set_type(&mut doc.root, ty).map_err(at)?;
    }
    if have.title != w.title {
        core::set_title(&mut doc.root, w.title.as_deref()).map_err(at)?;
    }
    if (&have.categories, &have.series) != (&w.categories, &w.series) {
        let series = series_of(book, w, numeric_categories(&doc.root, ty))?;
        core::set_series(&mut doc.root, &series).map_err(at)?;
    }
    Ok(xml::write_doc(&doc))
}

fn new_chart_part(book: &mut Book, w: &ChartDecl) -> Result<Vec<u8>, String> {
    let ty = chart_type(w)?;
    let at = |m: String| format!("chart \"{}\": {m}", w.name);
    let mut doc = xml::parse(CHART_XML).map_err(|e| format!("the chart template: {e}"))?;
    let series = series_of(book, w, ty == ChartType::Scatter)?;
    core::set_type(&mut doc.root, ty).map_err(at)?;
    if w.title.is_some() {
        core::set_title(&mut doc.root, w.title.as_deref()).map_err(at)?;
    }
    core::set_series(&mut doc.root, &series).map_err(at)?;
    Ok(xml::write_doc(&doc))
}

fn new_anchor(
    w: &ChartDecl,
    xdr: &str,
    a: &str,
    declare_a: bool,
    id: u32,
    rid: &str,
) -> Result<Element, String> {
    let r = CellRange::parse(&w.anchor)
        .ok_or_else(|| format!("anchor \"{}\" is not an A1 range", w.anchor))?;
    let end = |tag: &str, c: CellRef| {
        format!(
            "<{xdr}{tag}><{xdr}col>{}</{xdr}col><{xdr}colOff>0</{xdr}colOff><{xdr}row>{}</{xdr}row><{xdr}rowOff>0</{xdr}rowOff></{xdr}{tag}>",
            c.col,
            c.row.saturating_sub(1)
        )
    };
    let (kind, place) = if r.first == r.last {
        (
            "oneCellAnchor",
            format!(
                "{}<{xdr}ext cx=\"{}\" cy=\"{}\"/>",
                end("from", r.first),
                EXCEL_NEW_CHART_EMU.0,
                EXCEL_NEW_CHART_EMU.1
            ),
        )
    } else {
        (
            "twoCellAnchor",
            format!("{}{}", end("from", r.first), end("to", r.last)),
        )
    };
    let a_ns = if declare_a {
        format!(" xmlns:{}=\"{}\"", a.trim_end_matches(':'), shapes::A_NS)
    } else {
        String::new()
    };
    Ok(xml::fragment(&format!(
        concat!(
            "<{x}{kind}>{place}<{x}graphicFrame macro=\"\"{ans}><{x}nvGraphicFramePr>",
            "<{x}cNvPr id=\"{id}\" name=\"{name}\"/><{x}cNvGraphicFramePr/></{x}nvGraphicFramePr>",
            "<{x}xfrm><{a}off x=\"0\" y=\"0\"/><{a}ext cx=\"0\" cy=\"0\"/></{x}xfrm>",
            "<{a}graphic><{a}graphicData uri=\"{uri}\">",
            "<c:chart xmlns:c=\"{uri}\" xmlns:r=\"{r}\" r:id=\"{rid}\"/>",
            "</{a}graphicData></{a}graphic></{x}graphicFrame><{x}clientData/></{x}{kind}>"
        ),
        x = xdr,
        kind = kind,
        place = place,
        ans = a_ns,
        id = id,
        name = xml::escape_attr(&w.name),
        a = a,
        uri = CHART_URI,
        r = R_NS,
        rid = xml::escape_attr(rid),
    )))
}

fn prune(book: &mut Book, part: &str) {
    if package::get(&book.parts, part).is_none() || book.links_to(part) > 0 {
        return;
    }
    let targets: Vec<String> = book
        .rels_of(part)
        .iter()
        .filter(|r| !r.external)
        .map(|r| opc::resolve_target(part, &r.target))
        .collect();
    book.remove_part(part);
    for t in targets {
        prune(book, &t);
    }
}

/// Rewrites the caches of the charts the text shows whose cells `changed`
/// touched (or, when formulas were computed, that read formula cells), as
/// Excel does when it saves: nothing for a chart whose caches already agree.
pub fn refresh(book: &mut Book, changed: &Changed, computed: bool) -> Result<(), String> {
    if changed.is_empty() && !computed {
        return Ok(());
    }
    for i in 0..book.sheets.len() {
        if book.sheets[i].kind != SheetKind::Work || shapes::modelled(book, i).is_none() {
            continue;
        }
        for h in shown_charts(book, i) {
            let refs: Vec<&str> = h
                .decl
                .categories
                .iter()
                .map(String::as_str)
                .chain(h.decl.series.iter().flat_map(|s| {
                    let name = match &s.name {
                        SeriesName::Ref(r) => Some(r.as_str()),
                        _ => None,
                    };
                    name.into_iter().chain([s.values.as_str()])
                }))
                .collect();
            let areas: Vec<Area> = refs.iter().filter_map(|r| area(book, r).ok()).collect();
            for a in &areas {
                book.load_store(a.sheet)?;
            }
            let touched = areas.iter().any(|a| touches(book, changed, a))
                || computed
                    && areas
                        .iter()
                        .any(|a| cells(book, a).iter().flatten().any(|c| c.f.is_some()));
            if !touched {
                continue;
            }
            let data =
                package::get(&book.parts, &h.part).ok_or_else(|| format!("no {}", h.part))?;
            let mut doc = xml::parse(data).map_err(|e| format!("{}: {e}", h.part))?;
            let Some(chart) = core::read(&doc.root) else {
                continue;
            };
            let series = series_of(book, &h.decl, numeric_categories(&doc.root, chart.ty))?;
            if series == chart.series {
                continue;
            }
            core::set_series(&mut doc.root, &series)?;
            book.put_part(&h.part, xml::write_doc(&doc));
        }
    }
    Ok(())
}

fn touches(book: &Book, changed: &Changed, a: &Area) -> bool {
    let r = a.range;
    let cell =
        |&(s, row, col): &(usize, u32, u32)| s == a.sheet && r.contains(CellRef::new(col, row));
    changed.cells.iter().any(cell)
        || changed.formulas.iter().any(cell)
        || changed
            .areas
            .iter()
            .chain(&changed.moved)
            .any(|(s, x)| *s == a.sheet && x.intersects(&r))
        || book.tables.iter().any(|t| {
            t.sheet == a.sheet
                && changed
                    .tables
                    .iter()
                    .any(|n| n.eq_ignore_ascii_case(&t.name))
                && t.range.intersects(&r)
        })
}
