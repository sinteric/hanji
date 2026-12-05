//! The Presentation grammar (DESIGN.md §5.3): slides separated by a line
//! `---`, each opened by `layout: Name`, then its objects in z-order: slot
//! markers (`::title box="…"::`), `<shape>`, `<keep/>`, `<line/>` and
//! `<group>` lines. A slot's text is the Document grammar's paragraphs, list
//! items, empty paragraphs and placeholders (§5.1), parsed by the same code.
//! Boxes are in points in the text and in EMU in the AST.

use crate::ast::*;
use crate::diag::{quoted, Diagnostic};
use crate::inline_style::{self as style, TextStyle};
use crate::look::{self, Look};
use crate::names::{Layout, Names};
use crate::parse::{chars_of, parse_tag, BlockMap, BlockMapKind, ParaMap, Parser, Tag};
use crate::serialize::{attr, blocks_with, cell_text_with, front_lines, keep_tag};

/// Where a head line is: its byte range, and the offset that stands for it
/// (its line end; for a shape, its `<shape` tag).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HeadMap {
    pub start: usize,
    pub end: usize,
    pub mark: usize,
}

/// Where every slide, slot, shape, line, group and block of a presentation is in its text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PresentationMap {
    pub slides: Vec<SlideMap>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SlideMap {
    /// The `layout:` line.
    pub head: HeadMap,
    pub items: Vec<ItemMap>,
}

/// A slot (its marker line and blocks), a shape (its tag and one block per
/// paragraph), an object (its tag and placeholder), a line (its tag) or a
/// group (all its lines, no blocks).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemMap {
    pub head: HeadMap,
    pub blocks: Vec<BlockMap>,
}

#[derive(Clone, Debug)]
pub struct ParsedPresentation {
    pub pres: Presentation,
    pub map: PresentationMap,
}

/// Parse a Presentation, checking layouts, slots, shapes and placeholders
/// against `names` (a `None` list skips its check).
pub fn parse_presentation(
    text: &str,
    names: &Names,
) -> Result<ParsedPresentation, Vec<Diagnostic>> {
    let mut p = Parser::new(text, names);
    p.presentation = true;
    let (front, first) = p.front_matter("presentation");
    let Some(front) = front.filter(|_| p.errors.is_empty()) else {
        return Err(p.errors);
    };
    let n = p.lines.len();
    let seps: Vec<usize> = (first..n)
        .filter(|&i| is_separator(p.lines[i].text))
        .collect();
    let mut segs = vec![];
    let mut from = first;
    for &s in &seps {
        segs.push((from, s));
        from = s + 1;
    }
    segs.push((from, n));
    let blank = |p: &Parser, a: usize, b: usize| (a..b).all(|i| p.lines[i].text.trim().is_empty());
    let mut pres = Presentation {
        front,
        slides: vec![],
    };
    let mut map = PresentationMap::default();
    if seps.is_empty() && blank(&p, from, n) {
        // No slides at all.
        p.check_names_after();
        return if p.errors.is_empty() {
            Ok(ParsedPresentation { pres, map })
        } else {
            Err(p.errors)
        };
    }
    for (k, &(a, b)) in segs.iter().enumerate() {
        if blank(&p, a, b) {
            let (line, msg) = if k == 0 {
                (seps[0], "a line --- separates two slides, and there is no slide before this one: the first slide begins right after the front matter, with its layout: line. Delete this ---.")
            } else if k + 1 == segs.len() {
                (seps[k - 1], "a line --- separates two slides, and no slide follows this one. Delete this ---.")
            } else {
                (
                    seps[k],
                    "two lines --- with no slide between them; every slide begins with layout: Name. Delete one ---.",
                )
            };
            p.err(line, 1, msg);
            continue;
        }
        // Slidev closes a slide's front matter with a second `---`.
        let slidev = k > 0 && {
            let (pa, pb) = segs[k - 1];
            (pa..pb).any(|i| layout_value(p.lines[i].text.trim()).is_some())
                && (pa..pb).all(|i| {
                    p.lines[i].text.trim().is_empty() || key_value(p.lines[i].text.trim()).is_some()
                })
        };
        let before = p.errors.len();
        let parsed = slide(&mut p, a, b, slidev.then(|| seps[k - 1]));
        if let Some((s, m)) = parsed.filter(|_| p.errors.len() == before) {
            pres.slides.push(s);
            map.slides.push(m);
        }
    }
    p.check_names_after();
    if !p.errors.is_empty() {
        return Err(p.errors);
    }
    pres.normalize();
    Ok(ParsedPresentation { pres, map })
}

/// A line `---` (a slide separator).
fn is_separator(line: &str) -> bool {
    line.trim() == "---"
}

/// `layout: Name` (quotes allowed) → the name.
fn layout_value(t: &str) -> Option<String> {
    let v = t.strip_prefix("layout:")?.trim();
    let unq = |q: char| v.len() >= 2 && v.starts_with(q) && v.ends_with(q);
    Some(if unq('"') || unq('\'') {
        v[1..v.len() - 1].to_string()
    } else {
        v.to_string()
    })
}

/// The layout `layout: v` stands for (§5.3): the one named `v`, else the one
/// layout whose type is `v`. A name wins over a type: a layout named `obj`
/// is `layout: obj` even when another layout's type is `obj`.
fn find_layout<'l>(layouts: &'l [Layout], v: &str) -> Result<&'l Layout, String> {
    if let Some(l) = layouts.iter().find(|x| x.name == v) {
        return Ok(l);
    }
    let typed: Vec<&Layout> = layouts
        .iter()
        .filter(|x| x.ty.as_deref() == Some(v))
        .collect();
    match typed[..] {
        [l] => Ok(l),
        [] => {
            let list: Vec<String> = layouts
                .iter()
                .map(|l| match &l.ty {
                    Some(t) => format!("\"{}\" ({t})", l.name),
                    None => format!("\"{}\"", l.name),
                })
                .collect();
            Err(format!(
                "layout: {v} is not a layout of this file; write a layout's name as listed, spaces included, or its type (in brackets) when only that layout has it. Layouts: {}.",
                list.join(", ")
            ))
        }
        _ => Err(format!(
            "layout: {v} is the type of {} layouts of this file, so it does not say which; write the layout's name: {}.",
            typed.len(),
            quoted(&typed.iter().map(|l| l.name.clone()).collect::<Vec<_>>())
        )),
    }
}

/// A `key: value` line: its key.
fn key_value(t: &str) -> Option<&str> {
    let (k, rest) = t.split_once(':')?;
    let ok = k.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && k.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    (ok && (rest.is_empty() || rest.starts_with(' '))).then_some(k)
}

/// `::name::` or `::name box="…"::` → what is between the colons
/// (possibly malformed; the caller checks it).
fn marker(t: &str) -> Option<&str> {
    let inner = t.strip_prefix("::")?.strip_suffix("::")?;
    (!t.is_empty() && t.len() >= 4).then_some(inner)
}

/// A marker's inside → its name and the byte offset of its attributes.
fn marker_parts(inner: &str) -> (&str, usize) {
    match inner.find(char::is_whitespace) {
        Some(k) => (&inner[..k], k),
        None => (inner, inner.len()),
    }
}

fn valid_slot_name(s: &str) -> bool {
    s.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn is_shape_line(t: &str) -> bool {
    t.starts_with("<shape") && t[6..].starts_with([' ', '>', '/'])
}

fn is_line_line(t: &str) -> bool {
    t.starts_with("<line") && t[5..].starts_with([' ', '>', '/'])
}

fn is_picture_line(t: &str) -> bool {
    t.starts_with("<picture") && t[8..].starts_with([' ', '>', '/'])
}

fn is_chart_line(t: &str) -> bool {
    t.starts_with("<chart") && t[6..].starts_with([' ', '>', '/'])
}

fn is_table_open(t: &str) -> bool {
    t.starts_with("<table") && t[6..].starts_with([' ', '>', '/'])
}

fn is_table_close(t: &str) -> bool {
    t == "</table>"
}

fn is_diagram_open(t: &str) -> bool {
    t.starts_with("<diagram") && t[8..].starts_with([' ', '>', '/'])
}

fn is_diagram_close(t: &str) -> bool {
    t == "</diagram>"
}

/// The line `</diagram>` that closes the diagram opened on line `i` (before `b`).
fn diagram_close(p: &Parser, i: usize, b: usize) -> Option<usize> {
    (i + 1..b).find(|&j| is_diagram_close(p.lines[j].text.trim()))
}

fn is_group_open(t: &str) -> bool {
    t.starts_with("<group") && t[6..].starts_with([' ', '>'])
}

fn is_group_close(t: &str) -> bool {
    t.starts_with("</group")
}

// ---------------------------------------------------------------- geometry

/// A number of points (`36`, `12.5`, `-3`) → EMU.
pub fn parse_pt(s: &str) -> Option<i64> {
    let emu = parse_num(s)? * EMU_PER_PT as f64;
    (emu.abs() < 1e13).then(|| emu.round() as i64)
}

/// A plain decimal number: digits, an optional sign and fraction.
pub(crate) fn parse_num(s: &str) -> Option<f64> {
    let u = s.strip_prefix('-').unwrap_or(s);
    let ok = u.starts_with(|c: char| c.is_ascii_digit())
        && u.chars().all(|c| c.is_ascii_digit() || c == '.')
        && u.matches('.').count() <= 1
        && !u.ends_with('.');
    s.parse().ok().filter(|_| ok)
}

/// EMU → the whole points the text shows.
pub fn pt(emu: i64) -> String {
    shown_pt(emu).to_string()
}

/// `x y` → a point in EMU.
fn parse_point(v: &str) -> Option<(i64, i64)> {
    let n: Vec<&str> = v.split_whitespace().collect();
    match n.as_slice() {
        [x, y] => Some((parse_pt(x)?, parse_pt(y)?)),
        _ => None,
    }
}

const BOX_FORM: &str = "box=\"x y w h\": the left edge, top edge, width and height in points from the slide's top-left corner, such as box=\"36 22 648 90\"";

/// `box`, `rot` and `flip` attributes → the geometry they write; the error
/// is at a column. `None` without a box.
pub(crate) fn geom_of(
    attrs: &[(String, String, usize)],
    col: usize,
) -> Result<Option<Geom>, (usize, String)> {
    let get = |k: &str| attrs.iter().find(|a| a.0 == k);
    let Some((_, b, bcol)) = get("box") else {
        return match attrs.first() {
            Some((k, _, c)) => Err((
                *c,
                format!("{k}=\"…\" goes with a box: write {BOX_FORM}, then {k}."),
            )),
            None => Ok(None),
        };
    };
    let n: Vec<Option<i64>> = b.split_whitespace().map(parse_pt).collect();
    let [Some(x), Some(y), Some(w), Some(h)] = n.as_slice() else {
        return Err((
            *bcol,
            format!("box=\"{b}\" is not a box; it is {BOX_FORM}."),
        ));
    };
    if *w < 0 || *h < 0 {
        return Err((
            *bcol,
            format!("box=\"{b}\" has a negative width or height; a box's width and height are 0 or more."),
        ));
    }
    let mut g = Geom {
        x: *x,
        y: *y,
        w: *w,
        h: *h,
        ..Default::default()
    };
    if let Some((_, r, rcol)) = get("rot") {
        match parse_num(r) {
            Some(d) if (-360.0..=360.0).contains(&d) => {
                g.rot = ((d * 60_000.0).round() as i64).rem_euclid(FULL_TURN)
            }
            _ => {
                return Err((
                    *rcol,
                    format!(
                    "rot=\"{r}\" is not a rotation; it is degrees clockwise, such as rot=\"15\"."
                ),
                ))
            }
        }
    }
    if let Some((_, f, fcol)) = get("flip") {
        match f.as_str() {
            "h" => g.flip_h = true,
            "v" => g.flip_v = true,
            "hv" | "vh" => (g.flip_h, g.flip_v) = (true, true),
            _ => {
                return Err((
                    *fcol,
                    format!(
                        "flip=\"{f}\" is not a flip; it is flip=\"h\", flip=\"v\" or flip=\"hv\"."
                    ),
                ))
            }
        }
    }
    let _ = col;
    Ok(Some(g))
}

/// A tag's attributes split into the named ones (`id`, `name`, …, each once)
/// and its geometry (`box`, `rot`, `flip`); an unknown one is an error.
#[allow(clippy::type_complexity)]
fn split_attrs(
    tag: &Tag,
    named: &[&str],
    geometry: bool,
    form: &str,
) -> Result<(Vec<Option<String>>, Option<Geom>), (usize, String)> {
    split_attrs_of(&tag.attrs, &tag.name, tag.col, named, geometry, form)
}

/// [`split_attrs`] of a tag's look and text formatting too (§5.3): the fill
/// it gives, and the style its `font`, `size` and `color` give.
#[allow(clippy::type_complexity)]
fn split_styled_attrs(
    tag: &Tag,
    named: &[&str],
    form: &str,
) -> Result<(Vec<Option<String>>, Option<Geom>, Look, TextStyle), (usize, String)> {
    let (st, rest) = style::split_text_keys(&tag.attrs)?;
    let (look, rest) = look::split_look_keys(&rest)?;
    let (vals, geom) = split_attrs_of(&rest, &tag.name, tag.col, named, true, form)?;
    Ok((vals, geom, look, st))
}

#[allow(clippy::type_complexity)]
fn split_attrs_of(
    attrs: &[(String, String, usize)],
    tag_name: &str,
    tag_col: usize,
    named: &[&str],
    geometry: bool,
    form: &str,
) -> Result<(Vec<Option<String>>, Option<Geom>), (usize, String)> {
    let mut vals: Vec<Option<String>> = vec![None; named.len()];
    let mut geo = vec![];
    for (k, v, col) in attrs {
        if v.contains("<field ") || v.contains("<field/") {
            return Err((
                *col,
                format!("a field is text: <field type=…/> goes in a slot's, a shape's, a table cell's or the notes' text, not in {k}=\"…\"."),
            ));
        }
        if let Some(n) = named.iter().position(|x| x == k) {
            if vals[n].is_some() {
                return Err((*col, format!("{k}=\"…\" is written twice: {form}.")));
            }
            vals[n] = Some(v.clone());
        } else if geometry && matches!(k.as_str(), "box" | "rot" | "flip") {
            geo.push((k.clone(), v.clone(), *col));
        } else {
            return Err((
                *col,
                format!("<{tag_name}> has no attribute \"{k}\": {form}."),
            ));
        }
    }
    Ok((vals, geom_of(&geo, tag_col)?))
}

/// ` box="…"`, and ` rot="…"` and ` flip="…"` when set.
pub fn geom_attrs(g: &Option<Geom>) -> String {
    let Some(g) = g else { return String::new() };
    let mut out = format!(" box=\"{} {} {} {}\"", pt(g.x), pt(g.y), pt(g.w), pt(g.h));
    // Within one turn, as the parse reads it back: a file's rot="-5400000"
    // shows as rot="270" (the stored value stays while it is left so, §5.3).
    let deg = shown_deg(g.rot).rem_euclid(360);
    if deg != 0 {
        out.push_str(&format!(" rot=\"{deg}\""));
    }
    let flip = match (g.flip_h, g.flip_v) {
        (true, true) => "hv",
        (true, false) => "h",
        (false, true) => "v",
        _ => "",
    };
    if !flip.is_empty() {
        out.push_str(&format!(" flip=\"{flip}\""));
    }
    out
}

/// ` fill=…` when the object has a fill.
fn look_attrs(l: &Look) -> String {
    if l.is_empty() {
        String::new()
    } else {
        format!(" {}", l.attrs())
    }
}

/// Parse `key="value"` attributes after a marker's name: (key, value, column).
/// Attributes as parsed: (name, value, column).
type Attrs = Vec<(String, String, usize)>;

fn marker_attrs(src: &str, col0: usize) -> Result<Attrs, (usize, String)> {
    match crate::parse::loose_attrs(src) {
        Some(a) => Ok(a.into_iter().map(|(k, v, c)| (k, v, col0 + c - 1)).collect()),
        None => Err((
            col0,
            format!("a slot marker's attributes are written key=\"value\" or key=value, such as ::title {BOX_FORM} size=24pt::."),
        )),
    }
}

/// A line holding one `<keep …/>` tag and nothing else: the tag's id.
fn keep_line_id(p: &Parser, i: usize) -> Option<String> {
    let line = &p.lines[i];
    if !line.text.trim().starts_with("<keep") {
        return None;
    }
    let src = chars_of(line, line.indent());
    let (tag, after) = parse_tag(&src, 0)?;
    let alone =
        tag.name == "keep" && tag.self_closing && src[after..].iter().all(|c| c.2.is_whitespace());
    alone
        .then(|| tag.attrs.iter().find(|a| a.0 == "id").map(|a| a.1.clone()))
        .flatten()
}

/// Whether line `i` is a slide object's `<keep/>` line: one with a box, one
/// outside a slot, or one inside a slot when its id is one of the file's
/// objects (a slot's own `<keep/>` is not; with no list of objects, none
/// without a box inside a slot is).
fn is_object_line(p: &Parser, i: usize, in_slot: bool) -> bool {
    // A `<keep/>` with a box is a slide object: a slot's own has its box on the marker.
    let boxed = || line_tag(p, i).is_some_and(|t| t.0.attrs.iter().any(|a| a.0 == "box"));
    match (keep_line_id(p, i), &p.names.objects) {
        (Some(_), _) if boxed() => true,
        (Some(id), Some(objects)) => !in_slot || objects.contains(&id),
        (Some(_), None) => !in_slot,
        (None, _) => false,
    }
}

const SLOT_TEXT: &str =
    "Slot text is plain lines, - and 1. list items, <p/> empty paragraphs and <keep/> placeholders";

/// A slide object's `<keep/>` line: the head stands on the tag's `<`, the
/// placeholder block on the rest of the line (distinct offsets, so an exact
/// span tells them apart).
/// A slide object's `<keep/>` line: the head stands on the tag's `<`, the
/// placeholder block on the rest of the line (distinct offsets, so an exact
/// span tells them apart).
fn object(p: &mut Parser, i: usize) -> Option<(ObjectItem, ItemMap)> {
    p.object_line = true;
    p.object_geom = None;
    let parsed = p.block(i);
    p.object_line = false;
    let geom = p.object_geom.take();
    let (b, m, _) = parsed?;
    let keep = match b {
        Block::Para(Para {
            style: ParaStyle::Plain,
            content,
            ..
        }) if content.units.len() == 1 => match &content.units[0].atom {
            Atom::Keep(k) => (**k).clone(),
            _ => return None,
        },
        Block::Keep(k) => k,
        _ => return None,
    };
    let line = &p.lines[i];
    let tag = line.at + line.indent();
    let head = HeadMap {
        start: line.at,
        end: tag + 1,
        mark: tag,
    };
    let mark = match &m.kind {
        BlockMapKind::Para(pm) => pm.mark,
        _ => line.end,
    };
    let block = BlockMap {
        start: tag + 1,
        end: m.end,
        kind: BlockMapKind::Para(ParaMap {
            units: vec![tag + 1],
            mark,
        }),
    };
    Some((
        ObjectItem { keep, geom },
        ItemMap {
            head,
            blocks: vec![block],
        },
    ))
}

fn slot_list(slots: &[String]) -> String {
    slots
        .iter()
        .map(|s| format!("::{s}::"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Whether line `j` ends the slot before it: another object or slot.
fn ends_slot(p: &Parser, j: usize) -> bool {
    let t = p.lines[j].text.trim();
    marker(t).is_some()
        || is_shape_line(t)
        || is_line_line(t)
        || is_picture_line(t)
        || is_chart_line(t)
        || is_table_open(t)
        || is_table_close(t)
        || is_diagram_open(t)
        || is_diagram_close(t)
        || is_group_open(t)
        || is_group_close(t)
        || is_object_line(p, j, true)
}

/// The kind of object a line opens when it is a picture, chart or table.
fn slot_object_kind(t: &str) -> Option<&'static str> {
    if is_picture_line(t) {
        Some("picture")
    } else if is_chart_line(t) {
        Some("chart")
    } else if is_table_open(t) {
        Some("table")
    } else if is_diagram_open(t) {
        Some("diagram")
    } else {
        None
    }
}

/// How a free object of a kind is written, for a message.
fn free_form(what: &str) -> &'static str {
    match what {
        "picture" => "<picture box=\"x y w h\" src=\"…\"/>",
        "chart" => "<chart box=\"x y w h\" type=… categories=\"…\" series=\"…\"/>",
        "diagram" => {
            "<diagram id=\"…\" name=\"…\" box=\"x y w h\" layout=…>, its nodes and </diagram>"
        }
        _ => "<table box=\"x y w h\" cols=\"…\">, its rows and </table>",
    }
}

/// The line of an object in a slot, for a message.
fn slot_form(what: &str) -> &'static str {
    match what {
        "picture" => "<picture src=\"…\" crop=\"…\" mask=\"…\" alt=\"…\"/>",
        "chart" => "<chart type=… title=\"…\" categories=\"…\" series=\"…\"/>",
        "diagram" => "<diagram layout=…>, its nodes and </diagram>",
        _ => "<table cols=\"…\" style=\"…\" look=\"…\">, its rows and </table>",
    }
}

/// The slot an object's line fills: its name and the box on its marker.
struct SlotAt<'n> {
    name: &'n str,
    geom: Option<Geom>,
}

/// An object's line in a slot has no id, name or box: the column and the
/// message for the first it has.
fn in_slot_problem(tag: &Tag, s: &SlotAt, what: &str) -> Option<(usize, String)> {
    let a = tag
        .attrs
        .iter()
        .find(|a| matches!(a.0.as_str(), "id" | "name" | "box" | "rot" | "flip"))?;
    let n = s.name;
    let form = slot_form(what);
    Some((
        a.2,
        match a.0.as_str() {
            "id" | "name" => format!("the {what} in ::{n}:: has no id or name: an object in a slot is its marker line, then the object's line with its own attributes only, {form}, and the write names it. An object outside the slots keeps its id and name."),
            _ => format!("the {what} in ::{n}:: takes its slot's box, written on the marker: ::{n} box=\"x y w h\"::, then the {what}'s line without a box, {form}."),
        },
    ))
}

/// Where a slot's lines are: its text up to `end`, or its object's first
/// and last lines and the line that ends the slot after it, and the
/// layout's slots.
struct Region<'a> {
    end: usize,
    object: Option<(usize, usize, usize)>,
    allowed: Option<&'a [String]>,
    layout: &'a str,
}

/// One slide from lines `a..b`; `slidev` is the line of a `---` that closed
/// a Slidev-style front matter just before.
fn slide(p: &mut Parser, a: usize, b: usize, slidev: Option<usize>) -> Option<(Slide, SlideMap)> {
    let names = p.names;
    let i0 = (a..b).find(|&i| !p.lines[i].text.trim().is_empty())?;
    let layouts = names.layouts.as_deref();
    let layout_names =
        || layouts.map(|l| quoted(&l.iter().map(|x| x.name.clone()).collect::<Vec<_>>()));
    let Some(layout) = layout_value(p.lines[i0].text.trim()) else {
        let list = layout_names()
            .map(|l| format!(" Layouts: {l}."))
            .unwrap_or_default();
        match slidev {
            Some(sep) => p.err(sep, 1, format!("this --- starts a new slide, and a slide begins with layout: Name. Slidev closes a slide's front matter with a second ---; here the layout: line is the slide's first line and needs no closing line. Delete this ---.{list}")),
            None => p.err(i0, 1, format!("every slide begins with a line layout: Name, the name of one of the file's layouts.{list}")),
        }
        return None;
    };
    let lay: Option<&Layout> = match layouts.map(|l| find_layout(l, &layout)).transpose() {
        Ok(l) => l,
        Err(msg) => {
            p.err(i0, 1, msg);
            return None;
        }
    };
    // A layout given by its type is its name from here on: the text the
    // write returns shows the name.
    let layout = lay.map_or(layout, |l| l.name.clone());
    let slots: Option<Vec<String>> = lay.map(|l| {
        l.slots
            .iter()
            .cloned()
            .chain(["notes".to_string()])
            .collect()
    });
    let line = &p.lines[i0];
    let head = HeadMap {
        start: line.at,
        end: line.next,
        mark: line.end,
    };
    let (mut items, mut maps) = (vec![], vec![]);
    let mut seen: Vec<String> = vec![];
    let mut after_slot: Option<(String, Option<&'static str>)> = None;
    let mut i = i0 + 1;
    while i < b {
        let t = p.lines[i].text.trim();
        if t.is_empty() {
            i += 1;
            continue;
        }
        let just_after = after_slot.take();
        if let (Some((name, held)), Some(what)) = (&just_after, slot_object_kind(t)) {
            let bare = line_tag(p, i).is_some_and(|tg| {
                !tg.0
                    .attrs
                    .iter()
                    .any(|a| matches!(a.0.as_str(), "id" | "box"))
            });
            if bare {
                let msg = match held {
                    _ if what == "diagram" => format!("a diagram in a slot is the slot's marker line, then the diagram's lines without id, name or box, and ::{name}:: already holds {}: a diagram cannot be created here, and a slot holds its text or one object.", held.map_or("text".to_string(), |h| format!("a {h}"))),
                    Some(h) => format!("::{name}:: already holds a {h}, and a slot holds one object: write this {what} into an empty slot of the layout that takes it (its marker, then this line), or outside the slots with its own box, {}.", free_form(what)),
                    None => format!("::{name}:: holds text, and a slot holds its text or one object, not both: a new {what} needs its box, {}, or goes into an empty slot of the layout that takes it (its marker, then this line).", free_form(what)),
                };
                p.err(i, 1, msg);
                i = match what {
                    "diagram" => diagram_close(p, i, b).map_or(b, |c| c + 1),
                    "table" => (i + 1..b)
                        .find(|&j| !p.lines[j].text.trim_start().starts_with('|'))
                        .map_or(b, |j| {
                            if is_table_close(p.lines[j].text.trim()) {
                                j + 1
                            } else {
                                j
                            }
                        }),
                    _ => i + 1,
                };
                continue;
            }
        }
        if let Some(inner) = marker(t) {
            let inner = inner.to_string();
            let end = (i + 1..b).find(|&j| ends_slot(p, j)).unwrap_or(b);
            let empty = (i + 1..end).all(|j| p.lines[j].text.trim().is_empty());
            let object = (empty && end < b)
                .then(|| slot_object_kind(p.lines[end].text.trim()))
                .flatten();
            let (span, next) = match object {
                Some(what) => {
                    let last = if what == "diagram" {
                        match diagram_close(p, end, b) {
                            Some(c) => c,
                            None => {
                                p.err(end, 1, DIAGRAM_OPEN);
                                i = b;
                                continue;
                            }
                        }
                    } else if what == "table" {
                        let close = (end + 1..b)
                            .find(|&j| !p.lines[j].text.trim_start().starts_with('|'))
                            .unwrap_or(b);
                        if close == b || !is_table_close(p.lines[close].text.trim()) {
                            p.err(end, 1, "this <table> is not closed: a table is a <table …> line, its rows (each starting with |), then a line </table> right after the last row.");
                            i = close;
                            continue;
                        }
                        close
                    } else {
                        end
                    };
                    let next = (last + 1..b).find(|&j| ends_slot(p, j)).unwrap_or(b);
                    (Some((end, last, next)), next)
                }
                None => (None, end),
            };
            let at = Region {
                end,
                object: span,
                allowed: slots.as_deref(),
                layout: &layout,
            };
            if let Some((slot, m)) = slot(p, i, &inner, at, &mut seen) {
                after_slot = Some((slot.name.clone(), object));
                items.push(SlideItem::Slot(slot));
                maps.push(m);
            }
            i = next;
        } else if is_shape_line(t) {
            if let Some((sh, m)) = shape(p, i, &mut seen, false) {
                items.push(SlideItem::Shape(sh));
                maps.push(m);
            }
            i += 1;
        } else if is_line_line(t) {
            if let Some((l, m)) = line_item(p, i, &mut seen, false) {
                items.push(SlideItem::Line(l));
                maps.push(m);
            }
            i += 1;
        } else if is_picture_line(t) {
            if let Some((pic, m)) = picture(p, i, &mut seen, false, None) {
                items.push(SlideItem::Picture(pic));
                maps.push(m);
            }
            i += 1;
        } else if is_chart_line(t) {
            if let Some((c, m)) = chart(p, i, &mut seen, None) {
                items.push(SlideItem::Chart(c));
                maps.push(m);
            }
            i += 1;
        } else if is_table_open(t) {
            let end = (i + 1..b)
                .find(|&j| !p.lines[j].text.trim_start().starts_with('|'))
                .unwrap_or(b);
            if end == b || !is_table_close(p.lines[end].text.trim()) {
                p.err(i, 1, "this <table> is not closed: a table is a <table …> line, its rows (each starting with |), then a line </table> right after the last row.");
                i = end;
                continue;
            }
            if let Some((t, m)) = table_item(p, i, end, &mut seen, None) {
                items.push(SlideItem::Table(t));
                maps.push(m);
            }
            i = end + 1;
        } else if is_table_close(t) {
            p.err(
                i,
                1,
                "</table> without its table: a table is a <table …> line, its rows, then </table>.",
            );
            i += 1;
        } else if is_diagram_open(t) {
            let Some(close) = diagram_close(p, i, b) else {
                p.err(i, 1, DIAGRAM_OPEN);
                break;
            };
            if let Some((d, m)) = diagram_item(p, i, close, &mut seen, None, false) {
                items.push(SlideItem::Diagram(d));
                maps.push(m);
            }
            i = close + 1;
        } else if is_diagram_close(t) {
            p.err(
                i,
                1,
                "</diagram> without its diagram: a diagram is a <diagram …> line, its nodes (- text), then </diagram>.",
            );
            i += 1;
        } else if is_group_open(t) {
            let Some(close) = group_close(p, i, b) else {
                p.err(i, 1, "this <group> is not closed: a group is a <group …> line, its objects' lines, then a line </group>, on one slide.");
                break;
            };
            if let Some((g, m)) = group(p, i, close, &mut seen, false) {
                items.push(SlideItem::Group(g));
                maps.push(m);
            }
            i = close + 1;
        } else if is_group_close(t) {
            p.err(i, 1, "</group> without a <group …> line before it: a group is a <group …> line, its objects' lines, then </group>.");
            i += 1;
        } else if is_object_line(p, i, false) {
            if let Some((k, m)) = object(p, i) {
                items.push(SlideItem::Object(k));
                maps.push(m);
            }
            i += 1;
        } else {
            let msg = match key_value(t) {
                Some("layout") if items.is_empty() => {
                    format!("this slide already has its layout: line (line {}); a slide has one.", i0 + 1)
                }
                Some(k) if items.is_empty() => format!(
                    "\"{k}:\" is not a slide setting: a slide has one key: value line, layout: Name, and it is the slide's first line. Put text in a slot, after a marker such as ::title::."
                ),
                _ => {
                    let list = slots.as_deref().map(|s| format!(" This slide's slots: {}.", slot_list(s))).unwrap_or_default();
                    format!("text outside a slot: every line of a slide after its layout: line belongs to a slot, after its marker line such as ::title:: or ::body::, or is an object's line: <shape>, <picture/>, <table>, <chart/>, <diagram>, <keep/>, <line/> or <group>.{list}")
                }
            };
            p.err(i, 1, msg);
            i += 1;
        }
    }
    Some((Slide { layout, items }, SlideMap { head, items: maps }))
}

/// The line `</group>` that closes the group opened on line `i` (before `b`).
fn group_close(p: &Parser, i: usize, b: usize) -> Option<usize> {
    let mut depth = 0;
    for j in i..b {
        let t = p.lines[j].text.trim();
        if is_group_open(t) {
            depth += 1;
        } else if is_group_close(t) {
            depth -= 1;
            if depth == 0 {
                return Some(j);
            }
        }
    }
    None
}

/// The tag a line starts with, the index after it, and the line's chars.
fn line_tag(p: &Parser, i: usize) -> Option<(Tag, usize, Vec<crate::parse::Src>)> {
    let line = &p.lines[i];
    let src = chars_of(line, line.indent());
    let (tag, after) = parse_tag(&src, 0)?;
    Some((tag, after, src))
}

/// Nothing but spaces after `after` on the line, else the error's column.
fn rest_blank(src: &[crate::parse::Src], after: usize) -> Result<(), usize> {
    match src[after..].iter().find(|c| !c.2.is_whitespace()) {
        Some(c) => Err(c.1),
        None => Ok(()),
    }
}
fn slot(
    p: &mut Parser,
    i: usize,
    inner: &str,
    region: Region,
    seen: &mut Vec<String>,
) -> Option<(Slot, ItemMap)> {
    let Region {
        end,
        object,
        allowed,
        layout,
    } = region;
    let before = p.errors.len();
    let (name, at) = marker_parts(inner);
    let geom = {
        let line = &p.lines[i];
        let lead = line.indent();
        let col0 = line.text[..lead].chars().count() + 2 + inner[..at].chars().count() + 1;
        let split = marker_attrs(&inner[at..], col0)
            .and_then(|a| style::split_text_keys(&a))
            .and_then(|(st, a)| {
                let (look, rest) = look::split_look_keys(&a)?;
                Ok((st, look, rest))
            });
        match split {
            Ok((st, look, attrs)) => match attrs.iter().find(|a| !matches!(a.0.as_str(), "box" | "rot" | "flip")) {
                Some((k, _, col)) => Err((
                    *col,
                    format!("a slot marker has no attribute \"{k}\"; it is ::{name}:: or ::{name} {BOX_FORM}::, with its fill and the text's font, size and color after the box."),
                )),
                None => geom_of(&attrs, col0).map(|g| (g, look, st)),
            },
            Err(e) => Err(e),
        }
    };
    let none = || (None, Look::default(), TextStyle::default());
    let (geom, look, obj_style) = match geom {
        Ok((Some(_), _, _)) if name == "notes" => {
            p.err(i, 1, "::notes:: has no box: speaker notes are not on the slide. Write the marker ::notes::.");
            none()
        }
        Ok((_, look, st)) if name == "notes" && !(st.is_empty() && look.is_empty()) => {
            p.err(i, 1, "::notes:: shows no formatting: speaker notes keep theirs. Write the marker ::notes::.");
            none()
        }
        Ok((_, look, _)) if look.start.is_some() || look.end.is_some() => {
            p.err(
                i,
                1,
                "arrowheads are a line's: <line … start=… end=…/>; a slot has none.",
            );
            none()
        }
        Ok(g) => g,
        Err((col, msg)) => {
            p.err(i, col, msg);
            none()
        }
    };
    if !valid_slot_name(name) {
        let lower = name.trim().to_ascii_lowercase();
        let hint = if valid_slot_name(&lower) && lower != name {
            format!(" Slot names are lower case: ::{lower}::.")
        } else {
            String::new()
        };
        p.err(
            i,
            1,
            format!("a slot marker is a line ::name:: holding the slot's name, such as ::title:: or ::body::.{hint}"),
        );
    } else if let Some(allowed) = allowed.filter(|a| !a.iter().any(|s| s == name)) {
        p.err(
            i,
            1,
            format!(
                "::{name}:: is not a slot of layout \"{layout}\": a slide has only its layout's slots. Its slots: {}.",
                slot_list(allowed)
            ),
        );
    } else if seen.iter().any(|s| s == name) {
        p.err(
            i,
            1,
            format!("::{name}:: appears twice on this slide; a slot is written once, all its text after its marker."),
        );
    }
    seen.push(name.to_string());
    let line = &p.lines[i];
    let head = HeadMap {
        start: line.at,
        end: line.next,
        mark: line.end,
    };
    if let Some((j, last, next)) = object {
        let what = slot_object_kind(p.lines[j].text.trim()).unwrap_or("picture");
        if name == "notes" {
            p.err(j, 1, format!("::notes:: holds the speaker notes' text, never a {what}: put the {what} on the slide, outside the slots, with its own box, {}.", free_form(what)));
            return None;
        }
        if !(look.is_empty() && obj_style.is_empty()) {
            p.err(i, 1, format!("::{name}:: holds a {what}: its marker shows only the slot's box, ::{name} box=\"x y w h\"::, and the {what}'s own attributes are on its line."));
            return None;
        }
        let at = SlotAt { name, geom };
        let parsed = match what {
            "picture" => picture(p, j, seen, false, Some(&at)).map(|x| SlotObject::Picture(x.0)),
            "chart" => chart(p, j, seen, Some(&at)).map(|x| SlotObject::Chart(Box::new(x.0))),
            "diagram" => diagram_item(p, j, last, seen, Some(&at), false)
                .map(|x| SlotObject::Diagram(Box::new(x.0))),
            _ => table_item(p, j, last, seen, Some(&at)).map(|x| SlotObject::Table(Box::new(x.0))),
        };
        if let Some(k) = (last + 1..next).find(|&k| !p.lines[k].text.trim().is_empty()) {
            p.err(k, 1, format!("::{name}:: holds a {what}, so it has no text: a slot holds its text or one object, not both. Put this text in a text box, <shape box=\"x y w h\">text</shape>, or in another slot."));
            return None;
        }
        let obj = parsed.filter(|_| p.errors.len() == before)?;
        let head = HeadMap {
            end: p.lines[last].next,
            ..head
        };
        return Some((
            Slot {
                name: name.to_string(),
                geom,
                look,
                blocks: vec![],
                object: Some(obj),
            },
            ItemMap {
                head,
                blocks: vec![],
            },
        ));
    }
    let (mut bl, mut bm) = (vec![], vec![]);
    p.stop = end;
    p.text_styles = name != "notes";
    let mut j = i + 1;
    while j < end {
        let before_block = p.errors.len();
        match p.block(j) {
            Some((b, m, next)) => {
                if p.errors.len() == before_block {
                    if let Some(msg) = not_slot_text(&b) {
                        p.err(j, 1, format!("{msg} {SLOT_TEXT}."));
                    } else {
                        bl.push(b);
                        bm.push(m);
                    }
                }
                j = next;
            }
            None => j += 1,
        }
    }
    p.stop = p.lines.len();
    p.text_styles = false;
    if p.errors.len() > before {
        return None;
    }
    // The marker's formatting is beneath each paragraph's (§5.3).
    let mut inls = slot_inlines(&mut bl);
    style::fold_under(&mut inls, &obj_style);
    style::normalize(&mut inls);
    if bl.is_empty() {
        p.err(i, 1, format!("::{name}:: has no text. An unfilled slot is left out: delete this marker line, or write the slot's text or one object (a <picture/>, <table> or <chart/> line without id, name or box) after it."));
        return None;
    }
    Some((
        Slot {
            name: name.to_string(),
            geom,
            look,
            blocks: bl,
            object: None,
        },
        ItemMap { head, blocks: bm },
    ))
}

/// Why a block cannot be slot text.
fn not_slot_text(b: &Block) -> Option<&'static str> {
    Some(match b {
        Block::Para(Para { style: ParaStyle::Heading(_), .. }) => {
            "a heading (#) is not slot text: a slide's title is its ::title:: slot."
        }
        Block::Para(Para { style: ParaStyle::Named(_), .. }) => {
            "a slide has no paragraph styles: formatting comes from the layout, so a slot holds no <div style> or <p style>."
        }
        Block::Table(_) => "a table cannot be written in a slot yet; a slide's tables stay in the file as they are.",
        Block::PageBreak => "a slide has no page breaks; slides are separated by a line ---.",
        Block::FootnoteDef(_) => "a presentation has no footnotes.",
        Block::Chart(_) => "a slide's chart is a line of the slide, <chart box=\"…\" type=… categories=\"…\" series=\"…\"/>, outside any slot or shape.",
        Block::Para(p) if has_flow_break(&p.content) => {
            "a slide has no page or column breaks; slides are separated by a line ---."
        }
        Block::List(items) if items.iter().any(|it| has_flow_break(&it.content)) => {
            "a slide has no page or column breaks; slides are separated by a line ---."
        }
        Block::Para(_) | Block::List(_) | Block::Keep(_) => return None,
    })
}

fn has_flow_break(i: &Inline) -> bool {
    i.units
        .iter()
        .any(|u| matches!(u.atom, Atom::PageBreak | Atom::ColumnBreak))
}

const SHAPE_FORM: &str = "a shape line is <shape id=\"…\" name=\"…\" box=\"…\">text</shape>, its id and name as they are in the file; a shape without text is <shape id=\"…\" name=\"…\" box=\"…\"/>, and a new text box is <shape box=\"…\">text</shape>";

/// A `<shape …>text</shape>` or `<shape …/>` line; `member`: one of a group's objects.
fn shape(
    p: &mut Parser,
    i: usize,
    seen: &mut Vec<String>,
    member: bool,
) -> Option<(ShapeText, ItemMap)> {
    let form = SHAPE_FORM;
    let line = &p.lines[i];
    let (at, next, lead) = (line.at, line.next, line.indent());
    let Some((tag, after, src)) = line_tag(p, i).filter(|t| !t.0.closing) else {
        p.err(i, lead + 1, format!("expected {form}."));
        return None;
    };
    let (vals, geom, look, obj_style) = match split_styled_attrs(&tag, &["id", "name"], form) {
        Ok(v) => v,
        Err((col, msg)) => {
            p.err(i, col, msg);
            return None;
        }
    };
    let (id, name) = match (&vals[0], &vals[1]) {
        (Some(id), Some(name)) => (id.clone(), name.clone()),
        (None, None) if member => {
            p.err(
                i,
                tag.col,
                "a group's objects are never added here: a new text box goes outside the group.",
            );
            return None;
        }
        (None, None) => (String::new(), String::new()),
        _ => {
            p.err(
                i,
                tag.col,
                format!("<shape> needs both id and name, or neither for a new text box: {form}."),
            );
            return None;
        }
    };
    let new = id.is_empty();
    if new && geom.is_none() {
        p.err(
            i,
            tag.col,
            "a new text box needs its box: <shape box=\"x y w h\">text</shape>.",
        );
        return None;
    }
    let (paras, pmaps, open_end) = if tag.self_closing {
        if let Err(col) = rest_blank(&src, after) {
            p.err(
                i,
                col,
                format!("nothing may follow a shape's tag on its line: {form}."),
            );
            return None;
        }
        (vec![], vec![], next)
    } else {
        p.in_cell = true;
        p.text_styles = true;
        let out = p.inline_full(i, &src[after..], Some("shape"));
        p.in_cell = false;
        p.text_styles = false;
        let out = out?;
        let Some(stop) = out.stop else {
            p.err(
                i,
                src.last().map_or(1, |c| c.1),
                format!("<shape> is not closed by </shape> on the same line: {form}."),
            );
            return None;
        };
        let stop = after + stop;
        if let Some(extra) = src[stop..].iter().find(|c| !c.2.is_whitespace()) {
            p.err(
                i,
                extra.1,
                format!("nothing may follow </shape> on its line: {form}."),
            );
            return None;
        }
        let close = (after..stop)
            .rev()
            .find(|&k| src[k].2 == '<')
            .map_or(at, |k| src[k].0);
        let (paras, pmaps, _) = out.cell_paras(close);
        if paras.iter().any(|x| x.style.is_some()) {
            p.err(
                i,
                lead + 1,
                "a slide has no paragraph styles: a shape's paragraphs are started by <p/> alone.",
            );
            return None;
        }
        let open_end = src.get(after).map_or(p.lines[i].end, |c| c.0);
        if paras.iter().all(|x| x.content.is_empty()) {
            (vec![], vec![], next)
        } else {
            (paras, pmaps, open_end)
        }
    };
    if new && paras.is_empty() {
        p.err(
            i,
            tag.col,
            "a new text box holds its text: <shape box=\"x y w h\">text</shape>.",
        );
        return None;
    }
    if !new && !member {
        if let Some(shapes) = &p.names.shapes {
            if !shapes.iter().any(|(a, b)| *a == id && *b == name) {
                let msg = match shapes.iter().find(|(a, _)| *a == id) {
                    Some((_, n)) => {
                        format!("<shape id=\"{id}\"> is named \"{n}\" in the file; keep its id and name as they are.")
                    }
                    None => format!("<shape id=\"{id}\" name=\"{name}\"> is not a shape of this file. Keep the id and name of a shape of the file; a new text box is written without them, <shape box=\"x y w h\">text</shape>, and the write gives it both."),
                };
                p.err(i, tag.col, msg);
                return None;
            }
        }
    }
    if !new {
        let key = format!("<shape id=\"{id}\">");
        if seen.contains(&key) {
            p.err(
                i,
                tag.col,
                format!("{key} appears twice on this slide; a shape is written once."),
            );
            return None;
        }
        seen.push(key);
    }
    let head = HeadMap {
        start: at,
        end: open_end,
        mark: at + lead,
    };
    let n = pmaps.len();
    let mut starts = vec![open_end];
    if n > 0 {
        starts.extend(pmaps[..n - 1].iter().map(|m| m.mark));
    }
    let blocks = pmaps
        .into_iter()
        .enumerate()
        .map(|(k, m)| BlockMap {
            start: starts[k],
            end: starts.get(k + 1).copied().unwrap_or(next),
            kind: BlockMapKind::Para(m),
        })
        .collect();
    let mut paras: Vec<Inline> = paras.into_iter().map(|x| x.content).collect();
    {
        let mut inls: Vec<&mut Inline> = paras.iter_mut().collect();
        style::fold_under(&mut inls, &obj_style);
        style::normalize(&mut inls);
    }
    if paras.is_empty() && !obj_style.is_empty() {
        p.err(
            i,
            tag.col,
            "a shape without text has no text formatting: write its text, or leave out font, size and color.",
        );
        return None;
    }
    if look.start.is_some() || look.end.is_some() {
        p.err(
            i,
            tag.col,
            "arrowheads are a line's: <line … start=… end=…/>; a shape has none.",
        );
        return None;
    }
    let sh = ShapeText {
        id,
        name,
        geom,
        look,
        paras,
    };
    Some((sh, ItemMap { head, blocks }))
}

const LINE_FORM: &str = "a line is <line id=\"…\" name=\"…\" from=\"x y\" to=\"x y\"/>, its two ends in points (a connector's end attached to an object is that object's id and connection site, from=\"s3.2\"), its id and name as they are in the file, with kind=\"bentConnector3\" (or another connector) when it is not straight, border=\"<width>pt <style> <colour>\" and start= and end= arrowheads (triangle, stealth, diamond, oval, arrow) when it has them; a new line is <line from=\"x y\" to=\"x y\"/>";

/// A `<line …/>` line.
fn line_item(
    p: &mut Parser,
    i: usize,
    seen: &mut Vec<String>,
    member: bool,
) -> Option<(LineItem, ItemMap)> {
    let form = LINE_FORM;
    let line = &p.lines[i];
    let (at, next, lead) = (line.at, line.next, line.indent());
    let Some((tag, after, src)) = line_tag(p, i).filter(|t| t.0.self_closing && !t.0.closing)
    else {
        p.err(i, lead + 1, format!("expected {form}."));
        return None;
    };
    if let Err(col) = rest_blank(&src, after) {
        p.err(
            i,
            col,
            format!("nothing may follow a line's tag on its line: {form}."),
        );
        return None;
    }
    let split = look::split_look_keys(&tag.attrs).and_then(|(look, rest)| {
        let (vals, _) = split_attrs_of(
            &rest,
            &tag.name,
            tag.col,
            &["id", "name", "from", "to"],
            false,
            form,
        )?;
        Ok((vals, look))
    });
    let (vals, look) = match split {
        Ok(v) => v,
        Err((col, msg)) => {
            p.err(i, col, msg);
            return None;
        }
    };
    if look.fill.is_some() {
        p.err(
            i,
            tag.col,
            format!("a line has no fill; its colour is its border=: {form}."),
        );
        return None;
    }
    // An end is a point, or (a connector's) the connection site it is attached to.
    let point = |k: usize| {
        vals[k].as_deref().map(|v| match Attach::parse(v) {
            Some(a) => (v, Some(((0, 0), Some(a)))),
            None => (v, parse_point(v).map(|p| (p, None))),
        })
    };
    let ((from, from_at), (to, to_at)) = match (point(2), point(3)) {
        (Some((_, Some(f))), Some((_, Some(t)))) => (f, t),
        (Some((v, None)), _) | (_, Some((v, None))) => {
            p.err(i, tag.col, format!("\"{v}\" is not a point or a connection site; a line's ends are x y in points, or an object's id and site such as s3.2: {form}."));
            return None;
        }
        _ => {
            p.err(
                i,
                tag.col,
                format!("a line has both its ends, from and to: {form}."),
            );
            return None;
        }
    };
    let (id, name) = match (&vals[0], &vals[1]) {
        (Some(id), Some(name)) => (id.clone(), name.clone()),
        (None, None) if member => {
            p.err(
                i,
                tag.col,
                "a group's objects are never added here: a new line goes outside the group.",
            );
            return None;
        }
        (None, None) => (String::new(), String::new()),
        _ => {
            p.err(
                i,
                tag.col,
                format!("<line> needs both id and name, or neither for a new line: {form}."),
            );
            return None;
        }
    };
    if !id.is_empty() && !member {
        if let Some(shapes) = &p.names.shapes {
            if !shapes.iter().any(|(a, b)| *a == id && *b == name) {
                p.err(i, tag.col, format!("<line id=\"{id}\" name=\"{name}\"> is not a line of this file: keep a line's id and name as they are, and write a new line without them."));
                return None;
            }
        }
        let key = format!("<line id=\"{id}\">");
        if seen.contains(&key) {
            p.err(
                i,
                tag.col,
                format!("{key} appears twice on this slide; a line is written once."),
            );
            return None;
        }
        seen.push(key);
    }
    let head = HeadMap {
        start: at,
        end: next,
        mark: at + lead,
    };
    Some((
        LineItem {
            id,
            name,
            ends: Ends {
                from,
                to,
                from_at,
                to_at,
            },
            look,
        },
        ItemMap {
            head,
            blocks: vec![],
        },
    ))
}

const PICTURE_FORM: &str = "a picture is <picture id=\"…\" name=\"…\" box=\"…\" src=\"…\"/>, its id and name as they are in the file, with crop=\"left top right bottom\" (percent cut off each edge), mask=\"ellipse\" (the preset shape it is cut to) and alt=\"…\" (its alternative text) when it has them; a new picture is <picture box=\"…\" src=\"…\"/>";

/// A `<picture …/>` line; `member`: one of a group's objects.
fn picture(
    p: &mut Parser,
    i: usize,
    seen: &mut Vec<String>,
    member: bool,
    slot: Option<&SlotAt>,
) -> Option<(PictureItem, ItemMap)> {
    let form = PICTURE_FORM;
    let line = &p.lines[i];
    let (at, next, lead) = (line.at, line.next, line.indent());
    let Some((tag, after, src)) = line_tag(p, i).filter(|t| t.0.self_closing && !t.0.closing)
    else {
        p.err(i, lead + 1, format!("expected {form}."));
        return None;
    };
    if let Err(col) = rest_blank(&src, after) {
        p.err(
            i,
            col,
            format!("nothing may follow a picture's tag on its line: {form}."),
        );
        return None;
    }
    let (vals, geom) = match split_attrs(
        &tag,
        &["id", "name", "src", "crop", "mask", "alt"],
        true,
        form,
    ) {
        Ok(v) => v,
        Err((col, msg)) => {
            p.err(i, col, msg);
            return None;
        }
    };
    let col_of = |k: &str| tag.attrs.iter().find(|a| a.0 == k).map_or(tag.col, |a| a.2);
    if let Some((col, msg)) = slot.and_then(|s| in_slot_problem(&tag, s, "picture")) {
        p.err(i, col, msg);
        return None;
    }
    let (id, name) = match (&vals[0], &vals[1]) {
        (Some(id), Some(name)) => (id.clone(), name.clone()),
        (None, None) if member => {
            p.err(
                i,
                tag.col,
                "a group's objects are never added here: a new picture goes outside the group.",
            );
            return None;
        }
        (None, None) => (String::new(), String::new()),
        _ => {
            p.err(
                i,
                tag.col,
                format!("<picture> needs both id and name, or neither for a new picture: {form}."),
            );
            return None;
        }
    };
    let Some(src_v) = vals[2].clone().filter(|s| !s.trim().is_empty()) else {
        p.err(
            i,
            tag.col,
            format!("a picture names its image, src=\"…\": {form}."),
        );
        return None;
    };
    if slot.is_none() && id.is_empty() && geom.is_none() {
        p.err(
            i,
            tag.col,
            "a new picture needs its box: <picture box=\"x y w h\" src=\"…\"/>.",
        );
        return None;
    }
    if slot.is_none() && geom.is_none() {
        p.err(i, tag.col, format!("a picture shows its box: {form}."));
        return None;
    }
    let crop = match vals[3].as_deref().map(crate::picture::parse_crop) {
        None => None,
        Some(Ok(c)) => Some(c),
        Some(Err(m)) => {
            p.err(i, col_of("crop"), m);
            return None;
        }
    };
    let mask = match vals[4].as_deref().map(crate::picture::parse_mask) {
        None => None,
        Some(Ok(m)) => Some(m),
        Some(Err(m)) => {
            p.err(i, col_of("mask"), m);
            return None;
        }
    };
    let alt = vals[5].clone().filter(|a| !a.is_empty());
    if !id.is_empty() && !member {
        if let Some(shapes) = &p.names.shapes {
            if !shapes.iter().any(|(a, b)| *a == id && *b == name) {
                p.err(i, tag.col, format!("<picture id=\"{id}\" name=\"{name}\"> is not a picture of this file: keep a picture's id and name as they are, and write a new picture without them."));
                return None;
            }
        }
        let key = format!("<picture id=\"{id}\">");
        if seen.contains(&key) {
            p.err(
                i,
                tag.col,
                format!("{key} appears twice on this slide; a picture is written once."),
            );
            return None;
        }
        seen.push(key);
    }
    let head = HeadMap {
        start: at,
        end: next,
        mark: at + lead,
    };
    let crop = crop.filter(|c| !c.is_zero());
    let mask = mask.filter(|m| m != "rect");
    Some((
        PictureItem {
            id,
            name,
            geom,
            src: src_v,
            crop,
            mask,
            alt,
        },
        ItemMap {
            head,
            blocks: vec![],
        },
    ))
}

const CHART_FORM: &str = "a chart is <chart id=\"…\" name=\"…\" box=\"…\" type=column title=\"…\" categories=\"1분기|2분기\" series=\"매출: 1.2|2.1; 비용: 1.8|2.0\"/>, its id and name as they are in the file; a new chart is <chart box=\"…\" type=… categories=\"…\" series=\"…\"/>";

fn chart(
    p: &mut Parser,
    i: usize,
    seen: &mut Vec<String>,
    slot: Option<&SlotAt>,
) -> Option<(ChartItem, ItemMap)> {
    let form = CHART_FORM;
    let line = &p.lines[i];
    let (at, next, lead) = (line.at, line.next, line.indent());
    let Some((tag, after, src)) = line_tag(p, i).filter(|t| !t.0.closing) else {
        p.err(i, lead + 1, format!("expected {form}."));
        return None;
    };
    if !tag.self_closing {
        p.err(
            i,
            tag.col,
            format!("a chart is one line closed by />, its data in its attributes: {form}."),
        );
        return None;
    }
    if let Err(col) = rest_blank(&src, after) {
        p.err(
            i,
            col,
            format!("nothing may follow a chart's tag on its line: {form}."),
        );
        return None;
    }
    let (vals, geom) = match split_attrs(
        &tag,
        &["id", "name", "type", "title", "categories", "series"],
        true,
        form,
    ) {
        Ok(v) => v,
        Err((col, msg)) => {
            p.err(i, col, msg);
            return None;
        }
    };
    let col_of = |k: &str| tag.attrs.iter().find(|a| a.0 == k).map_or(tag.col, |a| a.2);
    if let Some((col, msg)) = slot.and_then(|s| in_slot_problem(&tag, s, "chart")) {
        p.err(i, col, msg);
        return None;
    }
    let (id, name) = match (&vals[0], &vals[1]) {
        (Some(id), Some(name)) => (id.clone(), name.clone()),
        (None, None) => (String::new(), String::new()),
        _ => {
            p.err(
                i,
                tag.col,
                format!("<chart> needs both id and name, or neither for a new chart: {form}."),
            );
            return None;
        }
    };
    if slot.is_none() && geom.is_none() {
        let msg = if id.is_empty() {
            "a new chart needs its box: <chart box=\"x y w h\" type=… categories=\"…\" series=\"…\"/>.".to_string()
        } else {
            format!("a chart shows its box: {form}.")
        };
        p.err(i, tag.col, msg);
        return None;
    }
    let Some(ty) = vals[2].clone() else {
        p.err(
            i,
            tag.col,
            format!("a chart names its type, type=…: {form}."),
        );
        return None;
    };
    if !crate::chart::is_chart_type(&ty) {
        p.err(i, col_of("type"), crate::chart::type_problem(&ty));
        return None;
    }
    let (Some(cats), Some(series)) = (&vals[4], &vals[5]) else {
        p.err(
            i,
            tag.col,
            format!("a chart holds its data in categories=\"…\" and series=\"…\": {form}."),
        );
        return None;
    };
    let data = match crate::chart::parse_data(cats, series) {
        Ok(d) => d,
        Err(m) => {
            p.err(i, col_of("series"), m);
            return None;
        }
    };
    if !id.is_empty() {
        if let Some(shapes) = &p.names.shapes {
            if !shapes.iter().any(|(a, b)| *a == id && *b == name) {
                p.err(i, tag.col, format!("<chart id=\"{id}\" name=\"{name}\"> is not a chart of this file: keep a chart's id and name as they are, and write a new chart without them."));
                return None;
            }
        }
        let key = format!("<chart id=\"{id}\">");
        if seen.contains(&key) {
            p.err(
                i,
                tag.col,
                format!("{key} appears twice on this slide; a chart is written once."),
            );
            return None;
        }
        seen.push(key);
    }
    let head = HeadMap {
        start: at,
        end: next,
        mark: at + lead,
    };
    Some((
        ChartItem {
            id,
            name,
            geom,
            ty,
            title: vals[3].clone().filter(|t| !t.is_empty()),
            data,
        },
        ItemMap {
            head,
            blocks: vec![],
        },
    ))
}

const TABLE_FORM: &str = "a table is a line <table id=\"…\" name=\"…\" box=\"…\" cols=\"…\" style=\"…\" look=\"…\">, its id and name as they are in the file, then its pipe rows, then a line </table>; a new table is <table box=\"…\" cols=\"…\">";

fn table_item(
    p: &mut Parser,
    i: usize,
    close: usize,
    seen: &mut Vec<String>,
    slot: Option<&SlotAt>,
) -> Option<(TableItem, ItemMap)> {
    let form = TABLE_FORM;
    let line = &p.lines[i];
    let (at, lead) = (line.at, line.indent());
    let Some((tag, after, src)) = line_tag(p, i).filter(|t| !t.0.closing) else {
        p.err(i, lead + 1, format!("expected {form}."));
        return None;
    };
    if tag.self_closing {
        p.err(
            i,
            tag.col,
            format!("a table's tag is not closed by />: its rows follow it, and a line </table> closes it. {form}."),
        );
        return None;
    }
    if let Err(col) = rest_blank(&src, after) {
        p.err(
            i,
            col,
            format!("nothing may follow a table's tag on its line: its rows start on the next line. {form}."),
        );
        return None;
    }
    let (vals, geom, look, obj_style) =
        match split_styled_attrs(&tag, &["id", "name", "cols", "style", "look"], form) {
            Ok(v) => v,
            Err((col, msg)) => {
                p.err(i, col, msg);
                return None;
            }
        };
    let col_of = |k: &str| tag.attrs.iter().find(|a| a.0 == k).map_or(tag.col, |a| a.2);
    if !look.is_empty() {
        p.err(
            i,
            tag.col,
            "a table has no fill, border or effects of its own: a cell's fill and borders are written {fill=… border=…} at the start of the cell, and the rest comes from the table's style.",
        );
        return None;
    }
    if let Some((col, msg)) = slot.and_then(|s| in_slot_problem(&tag, s, "table")) {
        p.err(i, col, msg);
        return None;
    }
    let (id, name) = match (&vals[0], &vals[1]) {
        (Some(id), Some(name)) => (id.clone(), name.clone()),
        (None, None) => (String::new(), String::new()),
        _ => {
            p.err(
                i,
                tag.col,
                format!("<table> needs both id and name, or neither for a new table: {form}."),
            );
            return None;
        }
    };
    let g = match (slot, geom) {
        (Some(s), _) => s.geom,
        (None, Some(g)) => Some(g),
        (None, None) => {
            p.err(i, tag.col, format!("a table shows its box: {form}."));
            return None;
        }
    };
    if let Some(g) = g.filter(|g| g.rot != 0 || g.flip_h || g.flip_v) {
        match slot {
            Some(s) => p.err(
                i,
                1,
                format!(
                    "a table cannot be rotated or flipped: write the marker ::{} box=\"x y w h\":: without rot or flip.",
                    s.name
                ),
            ),
            None => p.err(
                i,
                col_of(if g.rot != 0 { "rot" } else { "flip" }),
                "a table cannot be rotated or flipped.",
            ),
        }
        return None;
    }
    let Some(cols_v) = vals[2].clone() else {
        p.err(
            i,
            tag.col,
            format!("a table shows its column widths, cols=\"…\", one width in points per column: {form}."),
        );
        return None;
    };
    let widths: Vec<Option<i64>> = cols_v.split_whitespace().map(parse_pt).collect();
    if widths.is_empty() || widths.iter().any(|w| w.is_none_or(|w| w <= 0)) {
        p.err(
            i,
            col_of("cols"),
            format!("cols=\"{cols_v}\" is not a list of column widths: one width in points per column, left to right, such as cols=\"192 192 192\"."),
        );
        return None;
    }
    let cols: Vec<i64> = widths.into_iter().flatten().collect();
    let style_name = vals[3].clone();
    if let (Some(s), Some(list)) = (&style_name, &p.names.table_styles) {
        if !list.iter().any(|x| x == s) {
            p.err(
                i,
                col_of("style"),
                format!(
                    "style=\"{s}\" is not a table style of this file; its table styles are {}.",
                    quoted(list)
                ),
            );
            return None;
        }
    }
    let mut on = vec![];
    for x in vals[4].as_deref().unwrap_or("").split_whitespace() {
        if !TABLE_LOOK.contains(&x) {
            p.err(
                i,
                col_of("look"),
                format!(
                    "look=\"…\" holds the style options that are on, from {}; \"{x}\" is not one.",
                    TABLE_LOOK.join(", ")
                ),
            );
            return None;
        }
        on.push(x);
    }
    let look_on: Vec<String> = TABLE_LOOK
        .iter()
        .filter(|x| on.contains(x))
        .map(|x| x.to_string())
        .collect();
    if !id.is_empty() {
        if let Some(shapes) = &p.names.shapes {
            if !shapes.iter().any(|(a, b)| *a == id && *b == name) {
                p.err(i, tag.col, format!("<table id=\"{id}\" name=\"{name}\"> is not a table of this file: keep a table's id and name as they are, and write a new table without them."));
                return None;
            }
        }
        let key = format!("<table id=\"{id}\">");
        if seen.contains(&key) {
            p.err(
                i,
                tag.col,
                format!("{key} appears twice on this slide; a table is written once."),
            );
            return None;
        }
        seen.push(key);
    }
    let before = p.errors.len();
    let saved = (p.stop, p.text_styles, p.own_boxes);
    p.stop = close;
    p.text_styles = true;
    p.own_boxes = true;
    let out = p.table_with(i + 1, None, crate::props::Props::new());
    (p.stop, p.text_styles, p.own_boxes) = saved;
    let (mut table, _, _) = out?;
    if p.errors.len() > before {
        return None;
    }
    let width = table.rows.first().map_or(0, Vec::len);
    if cols.len() != width {
        p.err(
            i,
            col_of("cols"),
            format!("cols has {} widths but the table has {width} columns: one width per column, left to right.", cols.len()),
        );
        return None;
    }
    let sum: i64 = cols.iter().sum();
    if let Some(g) = g.filter(|g| (sum - g.w).abs() > EMU_PER_PT / 2 * cols.len() as i64) {
        let msg = match slot {
            Some(s) => format!("the columns add up to {}pt but the box on ::{}:: is {}pt wide: write every width and make the box's width their sum.", pt(sum), s.name, pt(g.w)),
            None => format!("the columns add up to {}pt but the box is {}pt wide: write every width and make the box's width their sum.", pt(sum), pt(g.w)),
        };
        p.err(i, col_of("cols"), msg);
        return None;
    }
    let mut paras: Vec<&mut Inline> = vec![];
    for row in &mut table.rows {
        for c in row {
            if let Cell::Text(ps) = c {
                for cp in ps.iter_mut() {
                    if cp.style.is_some() {
                        p.err(
                            i,
                            tag.col,
                            "a slide has no paragraph styles: a cell's paragraphs are started by <p/> alone.",
                        );
                        return None;
                    }
                    paras.push(&mut cp.content);
                }
            }
        }
    }
    style::fold_under(&mut paras, &obj_style);
    style::normalize(&mut paras);
    let head = HeadMap {
        start: at,
        end: p.lines[close].next,
        mark: at + lead,
    };
    Some((
        TableItem {
            id,
            name,
            geom,
            cols,
            style: style_name,
            look: look_on,
            table,
        },
        ItemMap {
            head,
            blocks: vec![],
        },
    ))
}

const DIAGRAM_OPEN: &str = "this <diagram> is not closed: a diagram is a <diagram …> line, one line per node (- text, a child indented by two spaces), then a line </diagram> right after the last node.";

const DIAGRAM_FORM: &str = "a diagram is a line <diagram id=\"…\" name=\"…\" box=\"…\" layout=…>, its id, name and layout as they are in the file, then one line per node, - text (a child indented by two spaces, <p/> between a node's paragraphs, - alone for an empty node), then a line </diagram>";

const NODE_TEXT: &str = "a node's text is plain paragraphs, <p/> between them: formatting inside a node (bold, colour, size) cannot be written here, and the node keeps the formatting the file gives it";

/// The diagram opened on line `i` and closed on line `close`.
fn diagram_item(
    p: &mut Parser,
    i: usize,
    close: usize,
    seen: &mut Vec<String>,
    slot: Option<&SlotAt>,
    member: bool,
) -> Option<(DiagramItem, ItemMap)> {
    let form = DIAGRAM_FORM;
    let line = &p.lines[i];
    let (at, lead) = (line.at, line.indent());
    let Some((tag, after, src)) = line_tag(p, i).filter(|t| !t.0.closing) else {
        p.err(i, lead + 1, format!("expected {form}."));
        return None;
    };
    if tag.self_closing {
        p.err(
            i,
            tag.col,
            format!("a diagram's tag is not closed by />: its nodes follow it, one per line, and a line </diagram> closes it. {form}."),
        );
        return None;
    }
    if let Err(col) = rest_blank(&src, after) {
        p.err(
            i,
            col,
            format!("nothing may follow a diagram's tag on its line: its nodes start on the next line. {form}."),
        );
        return None;
    }
    let (vals, geom) = match split_attrs(&tag, &["id", "name", "layout"], true, form) {
        Ok(v) => v,
        Err((col, msg)) => {
            p.err(i, col, msg);
            return None;
        }
    };
    if let Some((col, msg)) = slot.and_then(|s| in_slot_problem(&tag, s, "diagram")) {
        p.err(i, col, msg);
        return None;
    }
    let (id, name) = match (&vals[0], &vals[1]) {
        (Some(id), Some(name)) => (id.clone(), name.clone()),
        (None, None) if slot.is_some() => (String::new(), String::new()),
        (None, None) => {
            p.err(
                i,
                tag.col,
                "a diagram cannot be created here: a SmartArt graphic is made in PowerPoint. You may change the nodes of a diagram of the file, move, resize or delete it; draw new content with text boxes, <shape box=\"x y w h\">text</shape>.",
            );
            return None;
        }
        _ => {
            p.err(
                i,
                tag.col,
                format!("<diagram> keeps both its id and its name: {form}."),
            );
            return None;
        }
    };
    if slot.is_none() && geom.is_none() {
        p.err(i, tag.col, format!("a diagram shows its box: {form}."));
        return None;
    }
    let Some(layout) = vals[2].clone().filter(|l| !l.trim().is_empty()) else {
        p.err(
            i,
            tag.col,
            format!("a diagram shows its layout, layout=…, as the file has it: {form}."),
        );
        return None;
    };
    if !id.is_empty() && !member {
        if let Some(shapes) = &p.names.shapes {
            if !shapes.iter().any(|(a, b)| *a == id && *b == name) {
                p.err(i, tag.col, format!("<diagram id=\"{id}\" name=\"{name}\"> is not a diagram of this file: keep a diagram's id and name as they are. A diagram cannot be created here."));
                return None;
            }
        }
        let key = format!("<diagram id=\"{id}\">");
        if seen.contains(&key) {
            p.err(
                i,
                tag.col,
                format!("{key} appears twice on this slide; a diagram is written once."),
            );
            return None;
        }
        seen.push(key);
    }
    let mut nodes: Vec<DiagramNode> = vec![];
    for j in i + 1..close {
        let line = &p.lines[j];
        let text = line.text;
        if text.trim().is_empty() {
            continue;
        }
        let indent = text.len() - text.trim_start_matches(' ').len();
        let rest = &text[indent..];
        let item = rest == "-" || rest.trim_end() == "-" || rest.starts_with("- ");
        if !item {
            let msg = if rest.starts_with('\t') {
                "a diagram's node lines are indented with spaces: a child is two spaces, then - and its text.".to_string()
            } else {
                format!("a diagram's lines are its nodes, each - and its text (- alone for an empty node), a child indented by two spaces under its parent; {form}.")
            };
            p.err(j, indent + 1, msg);
            return None;
        }
        let level = match indent {
            0 => 0,
            2 if !nodes.is_empty() => 1,
            2 => {
                p.err(j, 1, "a child node (indented by two spaces) comes after its parent: the diagram's first node is a top-level node, - text, with no indent.");
                return None;
            }
            n if n >= 4 && n % 2 == 0 && nodes.last().is_some_and(|x| !x.children.is_empty()) => {
                p.err(j, 1, "a diagram's nodes are at most two levels: a top-level node and its children. A third level (a child of a child) cannot be written; put this text in its parent child's text, or make it a child of the top-level node (two spaces).");
                return None;
            }
            _ => {
                p.err(j, 1, "a node is indented by none (a top-level node) or by two spaces (a child of the top-level node above it).");
                return None;
            }
        };
        let body = if rest.starts_with("- ") {
            chars_of(line, indent + 2)
        } else {
            vec![]
        };
        let mut paras: Vec<String> = vec![];
        if !body.iter().all(|c| c.2 == ' ') {
            let saved = (p.in_cell, p.text_styles);
            p.in_cell = true;
            p.text_styles = true;
            let out = p.inline_full(j, &body, None);
            (p.in_cell, p.text_styles) = saved;
            let out = out?;
            let end = p.lines[j].end;
            let (cps, _, _) = out.cell_paras(end);
            for cp in &cps {
                let plain = cp.style.is_none()
                    && cp.content.spans.is_empty()
                    && cp.content.units.iter().all(|u| {
                        matches!(u.atom, Atom::Char(_))
                            && u.marks == Marks::default()
                            && u.props.is_empty()
                    });
                if !plain {
                    p.err(j, indent + 3, format!("{NODE_TEXT}."));
                    return None;
                }
            }
            paras = cps.iter().map(|cp| cp.content.text()).collect();
            if paras.iter().all(|t| t.is_empty()) {
                paras.clear();
            }
        }
        let node = DiagramNode {
            paras,
            children: vec![],
        };
        match level {
            0 => nodes.push(node),
            _ => nodes.last_mut().unwrap().children.push(node),
        }
    }
    let head = HeadMap {
        start: at,
        end: p.lines[close].next,
        mark: at + lead,
    };
    Some((
        DiagramItem {
            id,
            name,
            geom,
            layout,
            nodes,
        },
        ItemMap {
            head,
            blocks: vec![],
        },
    ))
}

const GROUP_FORM: &str = "a group is a line <group id=\"…\" name=\"…\" box=\"…\">, its objects' lines, then a line </group>, its id and name as they are in the file";

/// The group opened on line `i` and closed on line `close`.
fn group(
    p: &mut Parser,
    i: usize,
    close: usize,
    seen: &mut Vec<String>,
    member: bool,
) -> Option<(GroupItem, ItemMap)> {
    let form = GROUP_FORM;
    let before = p.errors.len();
    let line = &p.lines[i];
    let (at, lead) = (line.at, line.indent());
    let Some((tag, after, src)) = line_tag(p, i).filter(|t| !t.0.self_closing && !t.0.closing)
    else {
        p.err(i, lead + 1, format!("expected {form}."));
        return None;
    };
    if let Err(col) = rest_blank(&src, after) {
        p.err(
            i,
            col,
            format!("the group's objects go on the lines after its <group> line: {form}."),
        );
        return None;
    }
    let (vals, geom) = match split_attrs(&tag, &["id", "name"], true, form) {
        Ok(v) => v,
        Err((col, msg)) => {
            p.err(i, col, msg);
            return None;
        }
    };
    let (Some(id), Some(name)) = (vals[0].clone(), vals[1].clone()) else {
        p.err(
            i,
            tag.col,
            format!(
                "groups are never created here, and a group line keeps its id and name: {form}."
            ),
        );
        return None;
    };
    if !member {
        if let Some(shapes) = &p.names.shapes {
            if !shapes.iter().any(|(a, b)| *a == id && *b == name) {
                p.err(i, tag.col, format!("<group id=\"{id}\" name=\"{name}\"> is not a group of this file: groups are never created here; keep a group's id and name as they are."));
                return None;
            }
        }
        let key = format!("<group id=\"{id}\">");
        if seen.contains(&key) {
            p.err(
                i,
                tag.col,
                format!("{key} appears twice on this slide; a group is written once."),
            );
            return None;
        }
        seen.push(key);
    }
    let mut items = vec![];
    let mut local = vec![];
    let mut j = i + 1;
    while j < close {
        let t = p.lines[j].text.trim();
        if t.is_empty() {
            j += 1;
            continue;
        }
        if is_group_open(t) {
            let Some(k) = group_close(p, j, close) else {
                p.err(
                    j,
                    1,
                    format!("this <group> is not closed inside its group: {form}."),
                );
                return None;
            };
            if let Some((g, _)) = group(p, j, k, &mut local, true) {
                items.push(SlideItem::Group(g));
            }
            j = k + 1;
            continue;
        }
        if is_diagram_open(t) {
            let Some(k) = diagram_close(p, j, close) else {
                p.err(j, 1, DIAGRAM_OPEN);
                return None;
            };
            if let Some((d, _)) = diagram_item(p, j, k, &mut local, None, true) {
                items.push(SlideItem::Diagram(d));
            }
            j = k + 1;
            continue;
        }
        if is_shape_line(t) {
            if let Some((sh, _)) = shape(p, j, &mut local, true) {
                items.push(SlideItem::Shape(sh));
            }
        } else if is_line_line(t) {
            if let Some((l, _)) = line_item(p, j, &mut local, true) {
                items.push(SlideItem::Line(l));
            }
        } else if is_picture_line(t) {
            if let Some((pic, _)) = picture(p, j, &mut local, true, None) {
                items.push(SlideItem::Picture(pic));
            }
        } else if t.starts_with("<keep") {
            if let Some(o) = member_keep(p, j) {
                items.push(SlideItem::Object(o));
            }
        } else if marker(t).is_some() {
            p.err(j, 1, "a slot is never in a group: close the group with its line </group> before the slot's marker.");
        } else {
            p.err(
                j,
                1,
                format!(
                    "a group holds its objects' lines only (<shape>, <picture/>, <line/>, <diagram>, <keep/>, <group>): {form}."
                ),
            );
        }
        j += 1;
    }
    if p.lines[close].text.trim() != "</group>" {
        p.err(
            close,
            1,
            "a group is closed by a line holding only </group>.",
        );
    }
    if p.errors.len() > before {
        return None;
    }
    if items.is_empty() {
        p.err(i, 1, "a group without objects: to delete a group, delete its lines, from <group> to </group>.");
        return None;
    }
    let head = HeadMap {
        start: at,
        end: p.lines[close].next,
        mark: at + lead,
    };
    Some((
        GroupItem {
            id,
            name,
            geom,
            items,
        },
        ItemMap {
            head,
            blocks: vec![],
        },
    ))
}

/// A group's `<keep id kind summary box/>` line: the id is the object's shape id.
fn member_keep(p: &mut Parser, j: usize) -> Option<ObjectItem> {
    let form = "an object in a group is <keep id=\"…\" kind=\"…\" summary=\"…\" box=\"…\"/>, kept as it is";
    let lead = p.lines[j].indent();
    let Some((tag, after, src)) = line_tag(p, j).filter(|t| t.0.self_closing && t.0.name == "keep")
    else {
        p.err(j, lead + 1, format!("expected {form}."));
        return None;
    };
    if let Err(col) = rest_blank(&src, after) {
        p.err(
            j,
            col,
            format!("nothing may follow the tag on its line: {form}."),
        );
        return None;
    }
    match split_attrs(&tag, &["id", "kind", "summary"], true, form) {
        Ok((v, geom)) => match (&v[0], &v[1], &v[2]) {
            (Some(id), Some(kind), Some(summary)) => Some(ObjectItem {
                keep: Keep {
                    id: id.clone(),
                    kind: kind.clone(),
                    summary: summary.clone(),
                },
                geom,
            }),
            _ => {
                p.err(j, tag.col, format!("{form}."));
                None
            }
        },
        Err((col, msg)) => {
            p.err(j, col, msg);
            None
        }
    }
}

// ---------------------------------------------------------------- serializer

/// Canonical text of a presentation: the front matter, a blank line, then
/// the slides with a line `---` between them (a blank line on either side);
/// slot markers directly after the text before them; blocks in a slot as in
/// a document.
pub fn serialize_presentation(pres: &Presentation) -> String {
    let mut out = front_lines(&pres.front);
    for (k, s) in pres.slides.iter().enumerate() {
        if k > 0 {
            out.extend([String::new(), "---".into()]);
        }
        out.push(String::new());
        out.push(format!("layout: {}", write_layout(&s.layout)));
        item_lines(&mut out, &s.items);
    }
    out.join("\n") + "\n"
}

fn item_lines(out: &mut Vec<String>, items: &[SlideItem]) {
    for it in items {
        match it {
            SlideItem::Slot(Slot {
                name,
                geom,
                object: Some(o),
                ..
            }) => {
                out.push(format!("::{name}{}::", geom_attrs(geom)));
                match o {
                    SlotObject::Picture(pic) => out.push(picture_line(pic)),
                    SlotObject::Table(t) => out.extend(table_lines(t)),
                    SlotObject::Chart(c) => out.push(chart_line(c)),
                    SlotObject::Diagram(d) => out.extend(diagram_lines(d)),
                }
            }
            SlideItem::Slot(sl) => {
                // Lifting (§5.3): what all its text shares on the marker, a
                // paragraph's own at its line's end, the rest in [text]{…}.
                let mut bl = sl.blocks.clone();
                let (obj, ends) = lifted(&mut bl);
                let st = if obj.is_empty() {
                    String::new()
                } else {
                    format!(" {}", obj.attrs())
                };
                out.push(format!(
                    "::{}{}{}{st}::",
                    sl.name,
                    geom_attrs(&sl.geom),
                    look_attrs(&sl.look)
                ));
                let from = out.len();
                blocks_with(out, &bl, true, &ends);
                for l in &mut out[from..] {
                    escape_slot_line(l);
                }
            }
            SlideItem::Shape(sh) => out.push(shape_line(sh)),
            SlideItem::Object(o) => out.push(object_line(o)),
            SlideItem::Line(l) => out.push(line_line(l)),
            SlideItem::Picture(pic) => out.push(picture_line(pic)),
            SlideItem::Table(t) => out.extend(table_lines(t)),
            SlideItem::Chart(c) => out.push(chart_line(c)),
            SlideItem::Diagram(d) => out.extend(diagram_lines(d)),
            SlideItem::Group(g) => {
                out.push(format!(
                    "<group id=\"{}\" name=\"{}\"{}>",
                    attr(&g.id),
                    attr(&g.name),
                    geom_attrs(&g.geom)
                ));
                item_lines(out, &g.items);
                out.push("</group>".into());
            }
        }
    }
}

fn write_layout(name: &str) -> String {
    let needs = name.is_empty() || name.trim() != name || name.starts_with(['"', '\'']);
    match (needs, name.contains('"')) {
        (false, _) => name.to_string(),
        (true, false) => format!("\"{name}\""),
        (true, true) => format!("'{name}'"),
    }
}

/// A slot line that would read as a marker or a slide separator.
fn escape_slot_line(l: &mut String) {
    let t = l.trim();
    if marker(t).is_some() || is_separator(t) {
        let k = l.len() - l.trim_start().len();
        l.insert(k, '\\');
    }
}

pub fn shape_line(sh: &ShapeText) -> String {
    let refs: Vec<&Inline> = sh.paras.iter().collect();
    let (obj, own, stated) = style::lift(&refs);
    let mut g = geom_attrs(&sh.geom);
    g.push_str(&look_attrs(&sh.look));
    if !obj.is_empty() {
        g.push(' ');
        g.push_str(&obj.attrs());
    }
    let ps: Vec<CellPara> = stated
        .into_iter()
        .map(|c| CellPara {
            style: None,
            content: c,
            props: Default::default(),
        })
        .collect();
    let ends: Vec<String> = own
        .iter()
        .map(|o| {
            if o.is_empty() {
                String::new()
            } else {
                format!(" {{{}}}", o.attrs())
            }
        })
        .collect();
    let text = cell_text_with(&ps, true, &ends);
    match (sh.id.is_empty(), sh.paras.is_empty()) {
        (true, _) => format!("<shape{g}>{text}</shape>"),
        (false, true) => format!(
            "<shape id=\"{}\" name=\"{}\"{g}/>",
            attr(&sh.id),
            attr(&sh.name)
        ),
        (false, false) => format!(
            "<shape id=\"{}\" name=\"{}\"{g}>{text}</shape>",
            attr(&sh.id),
            attr(&sh.name)
        ),
    }
}

/// The inlines of a slot's paragraphs and list items, in order.
fn slot_inlines(bl: &mut [Block]) -> Vec<&mut Inline> {
    let mut out = vec![];
    for b in bl.iter_mut() {
        match b {
            Block::Para(p) => out.push(&mut p.content),
            Block::List(items) => out.extend(items.iter_mut().map(|it| &mut it.content)),
            _ => {}
        }
    }
    out
}

/// A slot's blocks lifted in place (see [`style::lift`]): what its marker
/// states, and what each block's lines end with.
fn lifted(bl: &mut [Block]) -> (TextStyle, Vec<Vec<String>>) {
    let refs: Vec<Inline> = {
        let mut v = vec![];
        for b in bl.iter() {
            match b {
                Block::Para(p) => v.push(p.content.clone()),
                Block::List(items) => v.extend(items.iter().map(|it| it.content.clone())),
                _ => {}
            }
        }
        v
    };
    let (obj, own, stated) = style::lift(&refs.iter().collect::<Vec<_>>());
    let end = |o: &TextStyle| {
        if o.is_empty() {
            String::new()
        } else {
            format!(" {{{}}}", o.attrs())
        }
    };
    let mut k = 0;
    let mut ends = vec![];
    for b in bl.iter_mut() {
        match b {
            Block::Para(p) => {
                p.content = stated[k].clone();
                ends.push(vec![end(&own[k])]);
                k += 1;
            }
            Block::List(items) => {
                let mut e = vec![];
                for it in items.iter_mut() {
                    it.content = stated[k].clone();
                    e.push(end(&own[k]));
                    k += 1;
                }
                ends.push(e);
            }
            _ => ends.push(vec![]),
        }
    }
    (obj, ends)
}

pub fn object_line(o: &ObjectItem) -> String {
    let t = keep_tag(&o.keep);
    format!("{}{}/>", &t[..t.len() - 2], geom_attrs(&o.geom))
}

/// A table's lines: its tag (what all its text shares on it), the header
/// row, the delimiter row, its rows (each cell's own box first, each
/// paragraph's own formatting at its end), and `</table>`.
pub fn table_lines(t: &TableItem) -> Vec<String> {
    let mut refs: Vec<&Inline> = vec![];
    for row in &t.table.rows {
        for c in row {
            if let Cell::Text(ps) = c {
                refs.extend(ps.iter().map(|p| &p.content));
            }
        }
    }
    let (obj, own, stated) = style::lift(&refs);
    let mut tag = String::from("<table");
    if !t.id.is_empty() {
        tag.push_str(&format!(
            " id=\"{}\" name=\"{}\"",
            attr(&t.id),
            attr(&t.name)
        ));
    }
    tag.push_str(&geom_attrs(&t.geom));
    let cols: Vec<String> = t.cols.iter().map(|w| pt(*w)).collect();
    tag.push_str(&format!(" cols=\"{}\"", cols.join(" ")));
    if let Some(s) = &t.style {
        tag.push_str(&format!(" style=\"{}\"", attr(s)));
    }
    if !t.look.is_empty() {
        tag.push_str(&format!(" look=\"{}\"", t.look.join(" ")));
    }
    if !obj.is_empty() {
        tag.push(' ');
        tag.push_str(&obj.attrs());
    }
    tag.push('>');
    let mut out = vec![tag];
    let mut k = 0;
    for (r, row) in t.table.rows.iter().enumerate() {
        let mut line = String::from("|");
        for (c, cell) in row.iter().enumerate() {
            match cell {
                Cell::Left => line.push('|'),
                Cell::Up => line.push_str(" ^^ |"),
                Cell::Text(ps) => {
                    let n = ps.len();
                    let cps: Vec<CellPara> = stated[k..k + n]
                        .iter()
                        .map(|c| CellPara {
                            style: None,
                            content: c.clone(),
                            props: Default::default(),
                        })
                        .collect();
                    let ends: Vec<String> = own[k..k + n]
                        .iter()
                        .map(|o| {
                            if o.is_empty() {
                                String::new()
                            } else {
                                format!(" {{{}}}", o.attrs())
                            }
                        })
                        .collect();
                    k += n;
                    let bx = t.table.box_at(r, c);
                    let text = cell_text_with(&cps, true, &ends);
                    let body = match (bx.is_empty(), text.is_empty()) {
                        (true, true) => String::new(),
                        (true, false) => text,
                        (false, true) => format!("{{{}}}", bx.write()),
                        (false, false) => format!("{{{}}} {text}", bx.write()),
                    };
                    line.push_str(&format!(" {body} |"));
                }
            }
        }
        out.push(line);
        if r == 0 {
            out.push(format!("|{}", "---|".repeat(row.len())));
        }
    }
    out.push("</table>".into());
    out
}

pub fn chart_line(c: &ChartItem) -> String {
    let mut out = String::from("<chart");
    if !c.id.is_empty() {
        out.push_str(&format!(
            " id=\"{}\" name=\"{}\"",
            attr(&c.id),
            attr(&c.name)
        ));
    }
    out.push_str(&geom_attrs(&c.geom));
    out.push_str(&format!(" type={}", c.ty));
    if let Some(t) = &c.title {
        out.push_str(&format!(" title=\"{}\"", attr(t).replace('\n', "&#10;")));
    }
    let (cats, series) = crate::chart::data_attrs(&c.data);
    out.push_str(&format!(
        " categories=\"{}\" series=\"{}\"/>",
        attr(&cats).replace('\n', "&#10;"),
        attr(&series).replace('\n', "&#10;")
    ));
    out
}

/// A diagram's lines: its tag, one `- text` line per node (a child
/// indented by two spaces, `-` alone for an empty node), and `</diagram>`.
pub fn diagram_lines(d: &DiagramItem) -> Vec<String> {
    let mut tag = String::from("<diagram");
    if !d.id.is_empty() {
        tag.push_str(&format!(
            " id=\"{}\" name=\"{}\"",
            attr(&d.id),
            attr(&d.name)
        ));
    }
    tag.push_str(&geom_attrs(&d.geom));
    let bare = !d.layout.is_empty()
        && d.layout
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.'));
    if bare {
        tag.push_str(&format!(" layout={}>", d.layout));
    } else {
        tag.push_str(&format!(" layout=\"{}\">", attr(&d.layout)));
    }
    let mut out = vec![tag];
    fn node(out: &mut Vec<String>, n: &DiagramNode, indent: &str) {
        let ps: Vec<CellPara> = n
            .paras
            .iter()
            .map(|t| CellPara {
                style: None,
                content: Inline::plain(t),
                props: Default::default(),
            })
            .collect();
        let text = cell_text_with(&ps, true, &[]);
        if text.is_empty() {
            out.push(format!("{indent}-"));
        } else {
            out.push(format!("{indent}- {text}"));
        }
    }
    for n in &d.nodes {
        node(&mut out, n, "");
        for c in &n.children {
            node(&mut out, c, "  ");
        }
    }
    out.push("</diagram>".into());
    out
}

pub fn picture_line(pic: &PictureItem) -> String {
    let mut out = String::from("<picture");
    if !pic.id.is_empty() {
        out.push_str(&format!(
            " id=\"{}\" name=\"{}\"",
            attr(&pic.id),
            attr(&pic.name)
        ));
    }
    out.push_str(&geom_attrs(&pic.geom));
    out.push_str(&format!(" src=\"{}\"", attr(&pic.src)));
    out.push_str(&crate::picture::look_attrs(
        pic.crop,
        pic.mask.as_deref(),
        pic.alt.as_deref(),
    ));
    out.push_str("/>");
    out
}

pub fn line_line(l: &LineItem) -> String {
    let p = |(x, y): (i64, i64), at: Option<Attach>| {
        at.map_or_else(|| format!("{} {}", pt(x), pt(y)), |a| a.to_string())
    };
    let e = &l.ends;
    let ends = format!(
        "from=\"{}\" to=\"{}\"{}",
        p(e.from, e.from_at),
        p(e.to, e.to_at),
        look_attrs(&l.look)
    );
    if l.id.is_empty() {
        format!("<line {ends}/>")
    } else {
        format!(
            "<line id=\"{}\" name=\"{}\" {ends}/>",
            attr(&l.id),
            attr(&l.name)
        )
    }
}
