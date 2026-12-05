//! SmartArt graphics as `<diagram>` blocks (DESIGN.md §6 round 16 A, §10
//! item 21): a graphic frame whose data model holds at most two levels of
//! plain-text nodes shows its layout and nodes. The data model is the truth
//! PowerPoint lays the graphic out from (probes P1, P2): a write changes the
//! data part, and the drawing cache too when only text changed; an edit that
//! adds, deletes or reorders nodes drops the cache, which PowerPoint writes
//! again (probes P4, P5).

use std::collections::BTreeMap;

use hanji_core::Part;
use hanji_format::{Atom, DiagramItem, DiagramNode, Inline, Marks, Unit};
use hanji_package::opc::{self, Rel};
use hanji_package::package;
use hanji_package::xml::{self, fragment, Element, Node};

use crate::members;
use crate::pml::c_nv_pr;

pub const DIAGRAM_URI: &str = "http://schemas.openxmlformats.org/drawingml/2006/diagram";

pub const REL_DATA: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/diagramData";

pub const REL_LAYOUT: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/diagramLayout";

pub const REL_DRAWING: &str =
    "http://schemas.microsoft.com/office/2007/relationships/diagramDrawing";

/// The content type of a data part.
pub const CT_DATA: &str = "application/vnd.openxmlformats-officedocument.drawingml.diagramData+xml";

const EXT_URI: &str = "http://schemas.microsoft.com/office/drawing/2008/diagram";

/// The `dgm:relIds` a graphic frame holds.
fn rel_ids(el: &Element) -> Option<&Element> {
    if !el.is("p:graphicFrame") {
        return None;
    }
    let data = el.child("a:graphic")?.child("a:graphicData")?;
    if data.get("uri").as_deref() != Some(DIAGRAM_URI) {
        return None;
    }
    data.elements().find(|c| c.local() == "relIds")
}

/// The relationship id of the data model a SmartArt frame shows (`r:dm`).
pub fn frame_rid(el: &Element) -> Option<String> {
    rel_ids(el)?.get("r:dm")
}

fn layout_rid(el: &Element) -> Option<String> {
    rel_ids(el)?.get("r:lo")
}

/// A node of a graphic's data model: its point's id, its paragraphs as
/// read (marks included) and its children.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Point {
    pub id: String,
    pub paras: Vec<Inline>,
    pub children: Vec<Point>,
}

/// A data model the text can show.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Model {
    /// The `doc` point's id.
    pub doc: String,
    /// The last segment of the doc point's `loTypeId`.
    pub lo_type: String,
    pub nodes: Vec<Point>,
}

/// The text of a paragraph as read.
fn plain(i: &Inline) -> String {
    i.units
        .iter()
        .filter_map(|u| match u.atom {
            Atom::Char(c) => Some(c),
            _ => None,
        })
        .collect()
}

fn shown_paras(paras: &[Inline]) -> Vec<String> {
    let t: Vec<String> = paras.iter().map(plain).collect();
    if t.iter().all(|x| x.is_empty()) {
        vec![]
    } else {
        t
    }
}

impl Point {
    fn shown(&self) -> DiagramNode {
        DiagramNode {
            paras: shown_paras(&self.paras),
            children: self.children.iter().map(Point::shown).collect(),
        }
    }
}

impl Model {
    /// The nodes as the text shows them.
    pub fn shown(&self) -> Vec<DiagramNode> {
        self.nodes.iter().map(Point::shown).collect()
    }
}

fn last_segment(s: &str) -> String {
    s.rsplit('/').next().unwrap_or("").to_string()
}

fn pt_type(pt: &Element) -> String {
    pt.get("type").unwrap_or_else(|| "node".into())
}

fn cxn_type(c: &Element) -> String {
    c.get("type").unwrap_or_else(|| "parOf".into())
}

/// A node's text body (`dgm:t`) holds only paragraphs of runs: `a:rPr` and
/// `a:t`, no fields, line breaks or control characters.
fn plain_body(t: &Element) -> bool {
    t.elements().all(|p| {
        !p.is("a:p")
            || p.elements().all(|c| match c.name.as_str() {
                "a:pPr" | "a:endParaRPr" => true,
                "a:r" => {
                    c.elements()
                        .all(|x| x.is("a:rPr") || (x.is("a:t") && !x.has_elements()))
                        && !c
                            .text_of(&["a:t"])
                            .chars()
                            .any(|ch| (ch as u32) < 0x20 && ch != '\t')
                }
                _ => false,
            })
    })
}

/// The model a data part holds, when the text can show it: only `doc`,
/// `node`, `pres`, `parTrans` and `sibTrans` points; `parOf`, `presOf` and
/// `presParOf` connections; every node under one parent, at most two levels
/// deep; plain paragraphs in each node.
pub fn model(root: &Element) -> Option<Model> {
    if !root.is("dgm:dataModel") {
        return None;
    }
    let pts: Vec<&Element> = root.child("dgm:ptLst")?.elements().collect();
    let mut doc = None;
    let mut nodes: BTreeMap<String, &Element> = BTreeMap::new();
    for pt in &pts {
        let id = pt.get("modelId")?;
        match pt_type(pt).as_str() {
            "doc" if doc.is_none() => doc = Some((id, *pt)),
            "node" => {
                if nodes.insert(id, pt).is_some() {
                    return None;
                }
            }
            "pres" | "parTrans" | "sibTrans" => {}
            _ => return None,
        }
    }
    let (doc_id, doc_pt) = doc?;
    let mut kids: BTreeMap<String, Vec<(i64, String)>> = BTreeMap::new();
    let mut parent: BTreeMap<String, String> = BTreeMap::new();
    if let Some(cl) = root.child("dgm:cxnLst") {
        for c in cl.elements() {
            match cxn_type(c).as_str() {
                "parOf" => {
                    let (src, dest) = (c.get("srcId")?, c.get("destId")?);
                    let ord = c.get("srcOrd").and_then(|v| v.parse().ok()).unwrap_or(0);
                    if !(src == doc_id || nodes.contains_key(&src)) || !nodes.contains_key(&dest) {
                        return None;
                    }
                    if parent.insert(dest.clone(), src.clone()).is_some() {
                        return None;
                    }
                    kids.entry(src).or_default().push((ord, dest));
                }
                "presOf" | "presParOf" => {}
                _ => return None,
            }
        }
    }
    if parent.len() != nodes.len() {
        return None;
    }
    fn build(
        id: &str,
        depth: usize,
        kids: &BTreeMap<String, Vec<(i64, String)>>,
        nodes: &BTreeMap<String, &Element>,
        seen: &mut usize,
    ) -> Option<Vec<Point>> {
        let mut list = kids.get(id).cloned().unwrap_or_default();
        if list.is_empty() {
            return Some(vec![]);
        }
        if depth > 2 {
            return None;
        }
        list.sort_by_key(|x| x.0);
        let mut out = vec![];
        for (_, k) in list {
            *seen += 1;
            let pt = nodes.get(&k)?;
            let paras = match pt.child("dgm:t") {
                Some(t) if plain_body(t) => members::body_paras(t, None, None),
                Some(_) => return None,
                None => vec![],
            };
            out.push(Point {
                id: k.clone(),
                paras,
                children: build(&k, depth + 1, kids, nodes, seen)?,
            });
        }
        Some(out)
    }
    let mut seen = 0;
    let tree = build(&doc_id, 1, &kids, &nodes, &mut seen)?;
    if seen != nodes.len() {
        return None;
    }
    let lo_type = doc_pt
        .child("dgm:prSet")
        .and_then(|p| p.get("loTypeId"))
        .map(|v| last_segment(&v))
        .unwrap_or_default();
    Some(Model {
        doc: doc_id,
        lo_type,
        nodes: tree,
    })
}

/// The graphics of a slide part the text can show: their models by the
/// data's relationship id, and their layouts' short names by the layout's.
#[derive(Clone, Debug, Default)]
pub struct Diagrams {
    pub models: BTreeMap<String, Model>,
    pub layouts: BTreeMap<String, String>,
}

/// The parsed root of a part.
fn root_of(parts: &[Part], name: &str) -> Option<Element> {
    xml::parse(package::get(parts, name)?).ok().map(|d| d.root)
}

/// The SmartArt graphics of `part`.
pub fn diagrams_of(parts: &[Part], part: &str) -> Diagrams {
    let mut out = Diagrams::default();
    for r in opc::rels_of(parts, part)
        .into_iter()
        .filter(|r| !r.external)
    {
        let target = opc::resolve_target(part, &r.target);
        if r.ty == REL_DATA {
            if let Some(m) = root_of(parts, &target).as_ref().and_then(model) {
                out.models.insert(r.id, m);
            }
        } else if r.ty == REL_LAYOUT {
            if let Some(u) = root_of(parts, &target).and_then(|l| l.get("uniqueId")) {
                out.layouts.insert(r.id, last_segment(&u));
            }
        }
    }
    out
}

/// The layout a frame's graphic shows: its layout part's `uniqueId`, else
/// the data model's `loTypeId`, by its last segment.
fn layout_of(el: &Element, d: &Diagrams, m: &Model) -> Option<String> {
    layout_rid(el)
        .and_then(|r| d.layouts.get(&r).cloned())
        .filter(|l| !l.is_empty())
        .or_else(|| Some(m.lo_type.clone()).filter(|l| !l.is_empty()))
}

/// The graphic a frame shows, as the text writes it, with the frame's box
/// `geom`: `None` when the text keeps it.
pub fn item(el: &Element, d: &Diagrams, geom: Option<hanji_format::Geom>) -> Option<DiagramItem> {
    let m = d.models.get(&frame_rid(el)?)?;
    let layout = layout_of(el, d, m)?;
    let pr = c_nv_pr(el)?;
    let id = pr.get("id").filter(|v| v.parse::<u32>().is_ok())?;
    Some(DiagramItem {
        id: format!("s{id}"),
        name: pr.get("name").unwrap_or_default(),
        geom,
        layout,
        nodes: m.shown(),
    })
}

/// What a write changes: parts to put, and the drawing cache's
/// relationship on the slide when the cache goes.
#[derive(Debug, Default)]
pub struct Written {
    pub parts: Vec<(String, Vec<u8>)>,
    pub drop_drawing: Option<String>,
}

/// `new` (a node's paragraphs as written) as paragraphs whose characters
/// keep the marks of the characters of `old` they align with.
fn with_marks(old: &[Inline], new: &[String]) -> Vec<Inline> {
    new.iter()
        .enumerate()
        .map(|(k, t)| {
            let o = old.get(k).or(old.last());
            let chars: Vec<char> = t.chars().collect();
            let Some(o) = o.filter(|o| !o.units.is_empty()) else {
                return Inline::plain(t);
            };
            let oc: Vec<char> = o
                .units
                .iter()
                .map(|u| match u.atom {
                    Atom::Char(c) => c,
                    _ => '\u{0}',
                })
                .collect();
            let mut marks: Vec<Option<Marks>> = vec![None; chars.len()];
            for (a, b) in lcs(&oc, &chars) {
                marks[b] = Some(o.units[a].marks);
            }
            let first = o.units[0].marks;
            let mut last = None;
            let filled: Vec<Marks> = (0..chars.len())
                .map(|k| {
                    if let Some(m) = marks[k] {
                        last = Some(m);
                        return m;
                    }
                    last.or_else(|| marks[k..].iter().flatten().next().copied())
                        .unwrap_or(first)
                })
                .collect();
            let mut i = Inline {
                units: chars
                    .iter()
                    .zip(filled)
                    .map(|(c, m)| Unit::new(Atom::Char(*c), m))
                    .collect(),
                spans: vec![],
            };
            i.normalize();
            i
        })
        .collect()
}

/// Matched positions of two sequences (a longest common subsequence), in order.
fn lcs<T: PartialEq>(a: &[T], b: &[T]) -> Vec<(usize, usize)> {
    let (n, m) = (a.len(), b.len());
    let mut t = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            t[i][j] = if a[i] == b[j] {
                t[i + 1][j + 1] + 1
            } else {
                t[i + 1][j].max(t[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, vec![]);
    while i < n && j < m {
        if a[i] == b[j] {
            out.push((i, j));
            i += 1;
            j += 1;
        } else if t[i + 1][j] >= t[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

/// The point `id` of a data model.
fn point_mut<'e>(root: &'e mut Element, id: &str) -> Option<&'e mut Element> {
    root.child_mut("dgm:ptLst")?
        .elements_mut()
        .find(|p| p.get("modelId").as_deref() == Some(id))
}

/// Writes `new` into node point `pt`, which read as `old`: each paragraph
/// keeps its properties and each character the run of the old character it
/// aligns with. A node given text is no longer a placeholder.
fn write_node(pt: &mut Element, old: &[Inline], new: &[String]) -> Result<(), String> {
    if pt.child("dgm:t").is_none() {
        let t = fragment(
            "<dgm:t><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr lang=\"en-US\"/></a:p></dgm:t>",
        );
        let at = pt
            .children
            .iter()
            .position(|n| matches!(n, Node::El(e) if e.is("dgm:spPr")))
            .map_or(pt.children.len(), |k| k + 1);
        pt.children.insert(at, Node::El(t));
    }
    let t = pt.child_mut("dgm:t").unwrap();
    let mut old = old.to_vec();
    if old.is_empty() {
        old = members::body_paras(t, None, None);
    }
    let new_paras = with_marks(&old, new);
    members::write_body(t, &old, &new_paras, None, None, "a diagram's node")?;
    if !new.is_empty() {
        if let Some(pr) = pt.child_mut("dgm:prSet") {
            pr.remove_attr("phldr");
        }
    }
    Ok(())
}

/// Rewrites the paragraphs of drawing text body `tx` that read as `old` (a
/// node's paragraphs) to read as `new`: all of them, or a run of them that
/// appears once with as many paragraphs as `new`. Whether it could.
fn write_cached(tx: &mut Element, old: &[String], new: &[String]) -> bool {
    let cur = members::body_paras(tx, None, None);
    let texts: Vec<String> = cur.iter().map(plain).collect();
    let norm = |v: &[String]| -> Vec<String> {
        if v.iter().all(|x| x.is_empty()) {
            vec![]
        } else {
            v.to_vec()
        }
    };
    let (from, to) = if norm(&texts) == norm(old) {
        (0, cur.len())
    } else {
        if old.is_empty() || old.len() != new.len() {
            return false;
        }
        let at: Vec<usize> = (0..=texts.len().saturating_sub(old.len()))
            .filter(|&k| texts.len() >= old.len() && texts[k..k + old.len()] == *old)
            .collect();
        match at.as_slice() {
            [k] => (*k, *k + old.len()),
            _ => return false,
        }
    };
    let mut all = cur[..from].to_vec();
    all.extend(with_marks(&cur[from..to], new));
    all.extend(cur[to..].iter().cloned());
    members::write_body(tx, &cur, &all, None, None, "a diagram's shape").is_ok()
}

/// The `dsp:dataModelExt relId` of a data model: its drawing cache's
/// relationship on the slide.
fn drawing_rid(root: &Element) -> Option<String> {
    let mut out = None;
    root.walk(&mut |e| {
        if e.local() == "dataModelExt" && out.is_none() {
            out = e.get("relId");
        }
    });
    out
}

/// The relationship id of the drawing cache a data part names.
pub fn drawing_rid_of(data: &[u8]) -> Option<String> {
    drawing_rid(&xml::parse(data).ok()?.root)
}

/// Removes the data model's link to its drawing cache.
fn drop_ext(root: &mut Element) {
    if let Some(list) = root.child_mut("dgm:extLst") {
        list.children.retain(|n| {
            !matches!(n, Node::El(e) if e.is("a:ext") && e.get("uri").as_deref() == Some(EXT_URI))
        });
        if !list.has_elements() {
            root.children
                .retain(|n| !matches!(n, Node::El(e) if e.is("dgm:extLst")));
        }
    }
}

fn flatten<'p>(ps: &'p [Point], depth: usize, out: &mut Vec<(usize, &'p Point)>) {
    for p in ps {
        out.push((depth, p));
        flatten(&p.children, depth + 1, out);
    }
}

fn same_shape(a: &[Point], b: &[DiagramNode]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| same_shape(&x.children, &y.children))
}

/// Writes `w`'s nodes into the graphic a frame shows (whose layout is `was`):
/// the changed parts, and the drawing cache to drop. Nothing when the
/// graphic already shows them.
pub fn write(
    parts: &[Part],
    part: &str,
    rels: &[Rel],
    el: &Element,
    w: &DiagramItem,
    seed: &str,
) -> Result<Written, String> {
    let rid = frame_rid(el).ok_or("the diagram frame has no data model")?;
    let data_part = rels
        .iter()
        .find(|r| r.id == rid && !r.external)
        .map(|r| opc::resolve_target(part, &r.target))
        .ok_or("the diagram's data model is not in the file")?;
    let mut doc = xml::parse(package::get(parts, &data_part).ok_or("no diagram data part")?)
        .map_err(|e| format!("{data_part}: {e}"))?;
    let m =
        model(&doc.root).ok_or("this diagram is kept as it is (it is not shown as a <diagram>)")?;
    if m.shown() == w.nodes {
        return Ok(Written::default());
    }
    let mut out = Written::default();
    if same_shape(&m.nodes, &w.nodes) {
        let mut olds = vec![];
        flatten(&m.nodes, 0, &mut olds);
        let mut news: Vec<&DiagramNode> = vec![];
        for n in &w.nodes {
            news.push(n);
            news.extend(n.children.iter());
        }
        let mut changed: Vec<(&Point, &DiagramNode)> = vec![];
        for ((_, o), n) in olds.iter().zip(&news) {
            if shown_paras(&o.paras) != n.paras {
                let pt = point_mut(&mut doc.root, &o.id).ok_or("a node without its point")?;
                write_node(pt, &o.paras, &n.paras)?;
                changed.push((o, n));
            }
        }
        let drawing = drawing_rid(&doc.root).and_then(|d| {
            rels.iter()
                .find(|r| r.id == d && !r.external && r.ty == REL_DRAWING)
                .map(|r| (d, opc::resolve_target(part, &r.target)))
        });
        out.parts.push((data_part, xml::write_doc(&doc)));
        if let Some((d, name)) = drawing {
            match cached(parts, &name, &doc.root, &changed) {
                Some(bytes) => out.parts.push((name, bytes)),
                None => {
                    drop_ext(&mut doc.root);
                    out.parts[0].1 = xml::write_doc(&doc);
                    out.drop_drawing = Some(d);
                }
            }
        }
        return Ok(out);
    }
    Err(format!("{seed}: a diagram's nodes may change their text here; adding, deleting or moving one is not written yet"))
}

/// The drawing cache `name` with each changed node's shapes showing its new
/// text: `None` when a node's text cannot be found in its shapes.
fn cached(
    parts: &[Part],
    name: &str,
    data: &Element,
    changed: &[(&Point, &DiagramNode)],
) -> Option<Vec<u8>> {
    let mut d = xml::parse(package::get(parts, name)?).ok()?;
    let mut pres_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for c in data.child("dgm:cxnLst")?.elements() {
        if cxn_type(c) == "presOf" {
            if let (Some(s), Some(t)) = (c.get("srcId"), c.get("destId")) {
                pres_of.entry(s).or_default().push(t);
            }
        }
    }
    for (o, n) in changed {
        let shapes = pres_of.get(&o.id)?;
        let old: Vec<String> = o.paras.iter().map(plain).collect();
        let mut done = false;
        let mut ok = true;
        d.root.walk_mut(&mut |e| {
            if !e.is("dsp:sp") || !e.get("modelId").is_some_and(|m| shapes.contains(&m)) {
                return;
            }
            match e.child_mut("dsp:txBody") {
                Some(tx) => {
                    if write_cached(tx, &old, &n.paras) {
                        done = true;
                    } else {
                        ok = false;
                    }
                }
                None => ok = false,
            }
        });
        if !ok || !done {
            return None;
        }
    }
    Some(xml::write_doc(&d))
}
