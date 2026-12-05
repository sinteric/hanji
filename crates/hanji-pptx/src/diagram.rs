//! SmartArt graphics as `<diagram>` blocks (DESIGN.md §6 round 16 A, §10
//! item 21): a graphic frame whose data model holds at most two levels of
//! plain-text nodes shows its layout and nodes. The data model is the truth
//! PowerPoint lays the graphic out from (probes P1, P2): a write changes the
//! data part, and the drawing cache too when only text changed; an edit that
//! adds, deletes or reorders nodes drops the cache, which PowerPoint writes
//! again (probes P4, P5).

use std::collections::{BTreeMap, BTreeSet};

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

/// Why a graphic's layout cannot change, for a message.
pub fn layout_problem(was: &str, now: &str) -> String {
    format!("a diagram's layout is shown, never changed: keep layout={was} (not {now}). The nodes, the box and the diagram's place may change; another SmartArt layout is chosen in PowerPoint")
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
    let mut ds = Diagrams::default();
    if let Some(lo) = layout_rid(el) {
        if let Some(r) = rels.iter().find(|r| r.id == lo && !r.external) {
            let target = opc::resolve_target(part, &r.target);
            if let Some(u) = root_of(parts, &target).and_then(|l| l.get("uniqueId")) {
                ds.layouts.insert(lo, last_segment(&u));
            }
        }
    }
    let was = layout_of(el, &ds, &m).unwrap_or_default();
    if w.layout != was {
        return Err(layout_problem(&was, &w.layout));
    }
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
    restructure(&mut doc.root, &m, &w.nodes, &format!("{seed} {data_part}"))?;
    if let Some(d) = drawing_rid(&doc.root) {
        out.drop_drawing = Some(d);
    }
    drop_ext(&mut doc.root);
    out.parts.push((data_part, xml::write_doc(&doc)));
    Ok(out)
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

/// A new point id, as PowerPoint writes them (`{…}`), not yet in `taken`.
fn fresh_id(seed: &str, taken: &mut BTreeSet<String>) -> String {
    let mut k = 0;
    loop {
        let id = crate::field::new_id(&format!("{seed} {k}"));
        if taken.insert(id.clone()) {
            return id;
        }
        k += 1;
    }
}

/// The data model rewritten to hold `nodes`: old and new nodes paired by
/// their level and text (a longest common subsequence, then a node moved
/// elsewhere, then in order within each stretch between pairs); a paired node keeps its point, a new one gets
/// a point styled like a sibling (one under the same parent, else at the
/// same level), its `parOf` connection and transitions, and an old one left over
/// goes with its transitions, presentation points and connections.
fn restructure(
    root: &mut Element,
    m: &Model,
    nodes: &[DiagramNode],
    seed: &str,
) -> Result<(), String> {
    let mut olds = vec![];
    flatten(&m.nodes, 0, &mut olds);
    let mut news: Vec<(usize, &DiagramNode, Option<usize>)> = vec![];
    for n in nodes {
        news.push((0, n, None));
        let parent = news.len() - 1;
        news.extend(n.children.iter().map(|c| (1, c, Some(parent))));
    }
    let ok: Vec<(usize, Vec<String>)> = olds
        .iter()
        .map(|(d, p)| (*d, shown_paras(&p.paras)))
        .collect();
    let nk: Vec<(usize, Vec<String>)> =
        news.iter().map(|(d, n, _)| (*d, n.paras.clone())).collect();
    let anchors = lcs(&ok, &nk);
    let mut pair: Vec<Option<usize>> = vec![None; news.len()];
    let mut used = vec![false; olds.len()];
    for &(a, b) in &anchors {
        pair[b] = Some(a);
        used[a] = true;
    }
    for b in 0..news.len() {
        if pair[b].is_none() {
            if let Some(a) = (0..olds.len()).find(|&a| !used[a] && ok[a] == nk[b]) {
                pair[b] = Some(a);
                used[a] = true;
            }
        }
    }
    let bounds: Vec<(usize, usize)> = std::iter::once((0, 0))
        .chain(anchors.iter().map(|&(a, b)| (a + 1, b + 1)))
        .collect();
    for (w, &(oa, nb)) in bounds.iter().enumerate() {
        let (oe, ne) = anchors.get(w).copied().unwrap_or((olds.len(), news.len()));
        let mut next = oa;
        for b in nb..ne {
            if let Some(a) = (next..oe).find(|&a| !used[a] && olds[a].0 == news[b].0) {
                pair[b] = Some(a);
                used[a] = true;
                next = a + 1;
            }
        }
    }
    let mut taken: BTreeSet<String> = BTreeSet::new();
    root.walk(&mut |e| {
        if let Some(id) = e.get("modelId") {
            taken.insert(id);
        }
    });
    let ids: Vec<String> = news
        .iter()
        .enumerate()
        .map(|(b, _)| match pair[b] {
            Some(a) => olds[a].1.id.clone(),
            None => fresh_id(&format!("{seed} node {b}"), &mut taken),
        })
        .collect();
    let gone: BTreeSet<String> = olds
        .iter()
        .enumerate()
        .filter(|(a, _)| !used[*a])
        .map(|(_, (_, p))| p.id.clone())
        .collect();
    let mut place: BTreeMap<String, (String, usize)> = BTreeMap::new();
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    for (b, (_, _, parent)) in news.iter().enumerate() {
        let p = parent.map_or(m.doc.clone(), |k| ids[k].clone());
        let ord = count.entry(p.clone()).or_default();
        place.insert(ids[b].clone(), (p, *ord));
        *ord += 1;
    }
    let cxns = root
        .child("dgm:cxnLst")
        .map(|l| l.elements().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    let mut removed: BTreeSet<String> = gone.clone();
    for c in &cxns {
        if cxn_type(c) == "parOf" && c.get("destId").is_some_and(|d| gone.contains(&d)) {
            removed.extend(c.get("parTransId"));
            removed.extend(c.get("sibTransId"));
            removed.extend(c.get("modelId"));
        }
    }
    let pts: Vec<Element> = root
        .child("dgm:ptLst")
        .map(|l| l.elements().cloned().collect())
        .unwrap_or_default();
    loop {
        let before = removed.len();
        for p in &pts {
            let assoc = p.child("dgm:prSet").and_then(|s| s.get("presAssocID"));
            if pt_type(p) == "pres" && assoc.is_some_and(|a| removed.contains(&a)) {
                removed.extend(p.get("modelId"));
            }
        }
        for c in &cxns {
            if cxn_type(c) == "presParOf" && c.get("srcId").is_some_and(|s| removed.contains(&s)) {
                removed.extend(c.get("destId"));
            }
        }
        if removed.len() == before {
            break;
        }
    }
    let element = |p: &Point| {
        pts.iter()
            .find(|e| e.get("modelId").as_deref() == Some(&p.id))
    };
    let live = |p: &&Point| !gone.contains(&p.id);
    let sibling = |b: usize| -> Option<&Element> {
        let (depth, _, parent) = news[b];
        let under = match parent {
            None => Some(&m.nodes),
            Some(k) => pair[k].map(|a| &olds[a].1.children),
        };
        under
            .and_then(|s| s.iter().filter(live).find_map(element))
            .or_else(|| {
                olds.iter()
                    .filter(|(d, p)| *d == depth && live(p))
                    .find_map(|(_, p)| element(p))
            })
    };
    let mut new_pts: Vec<Element> = vec![];
    let mut new_cxns: Vec<Element> = vec![];
    for (b, (_, n, _)) in news.iter().enumerate() {
        if pair[b].is_some() {
            continue;
        }
        let id = &ids[b];
        let (src, ord) = place[id].clone();
        let cxn = fresh_id(&format!("{seed} cxn {b}"), &mut taken);
        let par = fresh_id(&format!("{seed} parTrans {b}"), &mut taken);
        let sib = fresh_id(&format!("{seed} sibTrans {b}"), &mut taken);
        let mut pt = fragment(&format!(
            "<dgm:pt modelId=\"{id}\"><dgm:prSet phldrT=\"[Text]\"/><dgm:spPr/></dgm:pt>"
        ));
        let like = sibling(b);
        if let Some(like) = like {
            if let Some(pr) = like.child("dgm:prSet") {
                let set = pt.child_mut("dgm:prSet").unwrap();
                for (k, v) in &pr.attrs {
                    if !(k.starts_with("phldr") || k.starts_with("pres") || k.ends_with("Id")) {
                        set.attrs.push((k.clone(), v.clone()));
                    }
                }
            }
            if let Some(sp) = like.child("dgm:spPr") {
                *pt.child_mut("dgm:spPr").unwrap() = sp.clone();
            }
        }
        let mut t = like
            .or_else(|| olds.iter().filter(|(_, p)| live(p)).find_map(|(_, p)| element(p)))
            .and_then(|e| e.child("dgm:t").cloned())
            .unwrap_or_else(|| {
                fragment(
                    "<dgm:t><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr lang=\"en-US\"/></a:p></dgm:t>",
                )
            });
        let first = t.elements().find(|p| p.is("a:p")).cloned();
        t.children
            .retain(|c| !matches!(c, Node::El(e) if e.is("a:p")));
        let mut p = first.unwrap_or_else(|| fragment("<a:p><a:endParaRPr lang=\"en-US\"/></a:p>"));
        let rpr = p
            .elements()
            .find(|c| c.is("a:r"))
            .and_then(|r| r.child("a:rPr"))
            .or_else(|| p.child("a:endParaRPr"))
            .map(|r| Element {
                name: "a:rPr".into(),
                ..r.clone()
            });
        if p.child("a:endParaRPr").is_none() {
            if let Some(r) = &rpr {
                p.children.push(Node::El(Element {
                    name: "a:endParaRPr".into(),
                    ..r.clone()
                }));
            }
        }
        p.children
            .retain(|c| matches!(c, Node::El(e) if e.is("a:pPr") || e.is("a:endParaRPr")));
        let paras = if n.paras.is_empty() {
            vec![String::new()]
        } else {
            n.paras.clone()
        };
        for text in &paras {
            let mut q = p.clone();
            if !text.is_empty() {
                let mut r = Element::new("a:r");
                r.children.extend(rpr.clone().map(Node::El));
                let mut at = Element::new("a:t");
                at.children.push(Node::Text(xml::escape_text(text)));
                r.children.push(Node::El(at));
                let end = q
                    .children
                    .iter()
                    .position(|c| matches!(c, Node::El(e) if e.is("a:endParaRPr")))
                    .unwrap_or(q.children.len());
                q.children.insert(end, Node::El(r));
            }
            t.children.push(Node::El(q));
        }
        pt.children.push(Node::El(t));
        new_pts.push(pt);
        for (ty, tid) in [("parTrans", &par), ("sibTrans", &sib)] {
            new_pts.push(fragment(&format!(
                "<dgm:pt modelId=\"{tid}\" type=\"{ty}\" cxnId=\"{cxn}\"><dgm:prSet/><dgm:spPr/><dgm:t><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr lang=\"en-US\"/></a:p></dgm:t></dgm:pt>"
            )));
        }
        new_cxns.push(fragment(&format!(
            "<dgm:cxn modelId=\"{cxn}\" srcId=\"{src}\" destId=\"{id}\" srcOrd=\"{ord}\" destOrd=\"0\" parTransId=\"{par}\" sibTransId=\"{sib}\"/>"
        )));
    }
    for (b, n) in news.iter().enumerate() {
        let Some(a) = pair[b] else { continue };
        let o = olds[a].1;
        if shown_paras(&o.paras) != n.1.paras {
            let pt = point_mut(root, &o.id).ok_or("a node without its point")?;
            write_node(pt, &o.paras, &n.1.paras)?;
        }
    }
    let list = root
        .child_mut("dgm:ptLst")
        .ok_or("a data model without points")?;
    list.children.retain(
        |n| !matches!(n, Node::El(e) if e.get("modelId").is_some_and(|id| removed.contains(&id))),
    );
    let at = list
        .children
        .iter()
        .position(|n| matches!(n, Node::El(e) if pt_type(e) == "pres"))
        .unwrap_or(list.children.len());
    for (k, p) in new_pts.into_iter().enumerate() {
        list.children.insert(at + k, Node::El(p));
    }
    if root.child("dgm:cxnLst").is_none() {
        let at = root
            .children
            .iter()
            .position(|n| matches!(n, Node::El(e) if e.is("dgm:ptLst")))
            .map_or(0, |k| k + 1);
        root.children
            .insert(at, Node::El(Element::new("dgm:cxnLst")));
    }
    let list = root.child_mut("dgm:cxnLst").unwrap();
    list.children.retain(|n| {
        let Node::El(e) = n else { return true };
        let hit = |k: &str| e.get(k).is_some_and(|v| removed.contains(&v));
        !(hit("modelId") || hit("srcId") || hit("destId"))
    });
    for c in list.elements_mut() {
        if cxn_type(c) != "parOf" {
            continue;
        }
        let Some((src, ord)) = c.get("destId").and_then(|d| place.get(&d).cloned()) else {
            continue;
        };
        if c.get("srcId").as_deref() != Some(&src) {
            c.set("srcId", &src);
        }
        if c.get("srcOrd").as_deref() != Some(&ord.to_string()) {
            c.set("srcOrd", &ord.to_string());
        }
    }
    list.children.extend(new_cxns.into_iter().map(Node::El));
    reorder_pres(root, &place);
    Ok(())
}

/// Puts each presentation point's children, in runs by the sibling nodes
/// they show, in those nodes' new order (`place`), which PowerPoint lays the
/// graphic out from. A last run shorter than the others by its trailing
/// points (a spacer) stays so: those points move to the old last node.
fn reorder_pres(root: &mut Element, place: &BTreeMap<String, (String, usize)>) {
    let mut pres: BTreeMap<String, (String, String)> = BTreeMap::new();
    for p in root
        .child("dgm:ptLst")
        .into_iter()
        .flat_map(|l| l.elements())
    {
        if let (true, Some(id), Some(s)) =
            (pt_type(p) == "pres", p.get("modelId"), p.child("dgm:prSet"))
        {
            let get = |k: &str| s.get(k).unwrap_or_default();
            pres.insert(id, (get("presAssocID"), get("presName")));
        }
    }
    let mut kids: BTreeMap<String, Vec<(usize, String)>> = BTreeMap::new();
    for c in root
        .child("dgm:cxnLst")
        .into_iter()
        .flat_map(|l| l.elements())
    {
        if let (true, Some(s), Some(d)) =
            (cxn_type(c) == "presParOf", c.get("srcId"), c.get("destId"))
        {
            let ord = c.get("srcOrd").and_then(|o| o.parse().ok()).unwrap_or(0);
            kids.entry(s).or_default().push((ord, d));
        }
    }
    let names = |v: &[String]| -> Vec<String> { v.iter().map(|d| pres[d].1.clone()).collect() };
    let mut ords: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut moved: BTreeMap<String, String> = BTreeMap::new();
    for (s, mut ks) in kids {
        ks.sort();
        let mut runs: Vec<(String, Vec<String>)> = vec![];
        for (_, d) in ks {
            let Some(a) = pres
                .get(&d)
                .map(|p| p.0.clone())
                .filter(|a| place.contains_key(a))
            else {
                runs.clear();
                break;
            };
            match runs.last_mut() {
                Some((n, v)) if *n == a => v.push(d),
                _ => runs.push((a, vec![d])),
            }
        }
        let distinct: BTreeSet<&String> = runs.iter().map(|r| &r.0).collect();
        let parents: BTreeSet<&String> = runs.iter().map(|r| &place[&r.0].0).collect();
        if runs.len() < 2 || distinct.len() != runs.len() || parents.len() != 1 {
            continue;
        }
        let (first, last) = (names(&runs[0].1), names(&runs[runs.len() - 1].1));
        let tail = match first.strip_prefix(last.as_slice()) {
            Some(t) if first.len() > last.len() => t.to_vec(),
            _ => vec![],
        };
        let old_last = runs[runs.len() - 1].0.clone();
        runs.sort_by_key(|r| place[&r.0].1);
        let k = runs.len() - 1;
        if !tail.is_empty() && runs[k].0 != old_last && names(&runs[k].1).ends_with(&tail) {
            let at = runs[k].1.len() - tail.len();
            let spill = runs[k].1.split_off(at);
            let to = runs.iter_mut().find(|r| r.0 == old_last).unwrap();
            moved.extend(spill.iter().map(|d| (d.clone(), old_last.clone())));
            to.1.extend(spill);
        }
        for (k, d) in runs.into_iter().flat_map(|r| r.1).enumerate() {
            ords.insert((s.clone(), d), k);
        }
    }
    if let Some(list) = root.child_mut("dgm:cxnLst") {
        for c in list.elements_mut() {
            let (s, d) = (
                c.get("srcId").unwrap_or_default(),
                c.get("destId").unwrap_or_default(),
            );
            match cxn_type(c).as_str() {
                "presParOf" => {
                    if let Some(k) = ords.get(&(s, d)).map(|k| k.to_string()) {
                        if c.get("srcOrd").as_deref() != Some(&k) {
                            c.set("srcOrd", &k);
                        }
                    }
                }
                "presOf" => {
                    if let Some(n) = moved.get(&d) {
                        c.set("srcId", n);
                    }
                }
                _ => {}
            }
        }
    }
    if let Some(list) = root.child_mut("dgm:ptLst") {
        for p in list.elements_mut() {
            let Some(n) = p.get("modelId").and_then(|id| moved.get(&id).cloned()) else {
                continue;
            };
            if let Some(s) = p.child_mut("dgm:prSet") {
                s.set("presAssocID", &n);
            }
        }
    }
}
