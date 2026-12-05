//! SmartArt graphics as `<diagram>` blocks (DESIGN.md §6 round 16 A, §10
//! item 21): a graphic frame whose data model holds at most two levels of
//! plain-text nodes shows its layout and nodes. The data model is the truth
//! PowerPoint lays the graphic out from (probes P1, P2): a write changes the
//! data part, and the drawing cache too when only text changed; an edit that
//! adds, deletes or reorders nodes drops the cache, which PowerPoint writes
//! again (probes P4, P5).

use std::collections::BTreeMap;

use hanji_core::Part;
use hanji_format::{Atom, DiagramItem, DiagramNode, Inline};
use hanji_package::opc::{self, Rel};
use hanji_package::package;
use hanji_package::xml::{self, Element};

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
    let doc = xml::parse(package::get(parts, &data_part).ok_or("no diagram data part")?)
        .map_err(|e| format!("{data_part}: {e}"))?;
    let m =
        model(&doc.root).ok_or("this diagram is kept as it is (it is not shown as a <diagram>)")?;
    if m.shown() == w.nodes {
        return Ok(Written::default());
    }
    Err(format!(
        "{seed}: a diagram's nodes are shown here and not written yet: leave them as they are"
    ))
}
