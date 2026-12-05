//! DOCX charts the text shows (DESIGN.md §5.2, round 11 B): an inline
//! `w:drawing` alone in its paragraph whose chart keeps its data in an
//! embedded workbook in the usual layout is a `<chart …/>` line. Its drawing
//! stays in a wrap; a changed size is written into `wp:extent`, and a
//! changed type, title or data into the chart part and its workbook
//! together, as Word's *Edit Data* does. A new chart is inline in a
//! paragraph of its own, as Word inserts one.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use hanji_core::{Block, Kind, Part, Remainder};
use hanji_format::chart::{ChartData, DataSeries};
use hanji_format::{Atom, DocChart};
use hanji_package::chart::{ChartType, DataTable};
use hanji_package::chart_parts::{self, NewPart, NewParts, Source};
use hanji_package::opc::{self, Rel};
use hanji_package::xml::{self, Element};

use crate::ooxml::DOC_PART;

const CHART_URI: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
const A_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const WP_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
const R_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const EMU_PER_TENTH: i64 = 1270;
pub(crate) const DEFAULT_SIZE: (i64, i64) = (4320, 2520);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shown {
    pub rid: String,
    pub cx: i64,
    pub cy: i64,
}

fn by_local<'a>(e: &'a Element, local: &str) -> Option<&'a Element> {
    e.elements().find(|c| c.local() == local)
}

fn attr_local(e: &Element, local: &str) -> Option<String> {
    e.attrs
        .iter()
        .find(|(k, _)| k.contains(':') && xml::local_name(k) == local)
        .map(|(_, v)| xml::unescape(v))
}

pub(crate) fn shown(drawing: &Element) -> Option<Shown> {
    if drawing.local() != "drawing" {
        return None;
    }
    let mut els = drawing.elements();
    let inline = els.next().filter(|f| f.local() == "inline")?;
    if els.next().is_some() {
        return None;
    }
    let data = by_local(by_local(inline, "graphic")?, "graphicData")?;
    if data.get("uri").as_deref() != Some(CHART_URI) {
        return None;
    }
    let mut kids = data.elements();
    let chart = kids.next().filter(|c| c.local() == "chart")?;
    if kids.next().is_some() {
        return None;
    }
    let rid = attr_local(chart, "id").filter(|r| !r.is_empty())?;
    let ext = by_local(inline, "extent")?;
    let len = |k: &str| ext.get(k)?.trim().parse::<i64>().ok().filter(|v| *v > 0);
    Some(Shown {
        rid,
        cx: len("cx")?,
        cy: len("cy")?,
    })
}

pub(crate) fn fingerprint_el(drawing: &Element) -> Element {
    let mut x = drawing.clone();
    x.walk_mut(&mut |e| {
        if matches!(e.local(), "extent" | "ext") && e.attr("cx").is_some() {
            e.remove_attr("cx");
            e.remove_attr("cy");
        }
    });
    x
}

pub(crate) fn tenths(emu: i64) -> i64 {
    (emu as f64 / EMU_PER_TENTH as f64).round() as i64
}

fn data_of(t: &DataTable) -> ChartData {
    ChartData {
        categories: t.categories.clone(),
        series: t
            .series
            .iter()
            .map(|(name, values)| DataSeries {
                name: name.clone(),
                values: values.clone(),
            })
            .collect(),
    }
}

fn table_of(d: &ChartData) -> DataTable {
    DataTable {
        categories: d.categories.clone(),
        series: d
            .series
            .iter()
            .map(|s| (s.name.clone(), s.values.clone()))
            .collect(),
    }
}

pub(crate) fn sources(parts: &[Part]) -> BTreeMap<String, Source> {
    chart_parts::sources(parts, DOC_PART)
}

pub(crate) fn labels(parts: &[Part]) -> BTreeMap<String, String> {
    opc::rels_of(parts, DOC_PART)
        .into_iter()
        .filter(|r| !r.external && r.short_type() == "chart")
        .filter_map(|r| {
            let part = opc::resolve_target(DOC_PART, &r.target);
            let data = &parts.iter().find(|p| p.name == part)?.data;
            let doc = xml::parse(data).ok()?;
            Some((r.id, hanji_package::chart::label(&doc.root)))
        })
        .collect()
}

pub(crate) fn atom_of(src: &Source, sh: &Shown) -> DocChart {
    DocChart {
        size: Some((tenths(sh.cx), tenths(sh.cy))),
        ty: src.chart.ty.name().to_string(),
        title: src.chart.title.clone(),
        data: data_of(&src.table),
    }
}

fn chart_type(c: &DocChart) -> Result<ChartType, String> {
    ChartType::from_name(&c.ty).ok_or_else(|| hanji_format::chart::type_problem(&c.ty))
}

#[derive(Default)]
struct Written {
    put: BTreeMap<String, Vec<u8>>,
    added: Vec<(Rel, Vec<NewPart>)>,
}

pub(crate) struct Charts<'a> {
    parts: &'a [Part],
    sources: BTreeMap<String, Source>,
    tracked: bool,
    taken: RefCell<Vec<Rel>>,
    written: RefCell<Written>,
    declared: BTreeSet<String>,
}

impl<'a> Charts<'a> {
    pub(crate) fn new(rem: &'a Remainder) -> Charts<'a> {
        Charts {
            parts: &rem.parts,
            sources: sources(&rem.parts),
            tracked: false,
            taken: RefCell::new(vec![]),
            written: RefCell::new(Written::default()),
            declared: rem.namespaces.iter().map(|(p, _)| p.clone()).collect(),
        }
    }

    pub(crate) fn reserve(&mut self, taken: Vec<Rel>) {
        self.taken = RefCell::new(taken);
    }

    pub(crate) fn tracked(&mut self) {
        self.tracked = true;
    }

    pub(crate) fn apply(&self, stored: &str, c: &DocChart) -> Result<String, String> {
        let mut el = xml::fragment(stored);
        let sh = shown(&el).ok_or("a chart's drawing no longer holds a chart")?;
        let src = self
            .sources
            .get(&sh.rid)
            .ok_or("this chart is kept as it is (it is not shown as a <chart/>)")?;
        let ty = chart_type(c)?;
        let table = table_of(&c.data);
        let stored_size = (tenths(sh.cx), tenths(sh.cy));
        let want = c.size.unwrap_or(stored_size);
        let resize = want != stored_size;
        let rewrite = ty != src.chart.ty || c.title != src.chart.title || table != src.table;
        if self.tracked && (resize || rewrite) {
            return Err("a chart's type, title, data or size cannot be a tracked change (Word changes a chart's data and size directly, not as a revision): export without tracked_changes".into());
        }
        if rewrite {
            let changed = chart_parts::write(self.parts, src, ty, c.title.as_deref(), &table)?;
            let mut w = self.written.borrow_mut();
            for (name, data) in changed {
                w.put.insert(name, data);
            }
        }
        if !resize {
            return Ok(stored.to_string());
        }
        let (cx, cy) = (want.0 * EMU_PER_TENTH, want.1 * EMU_PER_TENTH);
        el.walk_mut(&mut |e| {
            if e.local() == "extent" || (e.local() == "ext" && e.attr("cx").is_some()) {
                e.set("cx", &cx.to_string());
                e.set("cy", &cy.to_string());
            }
        });
        Ok(el.to_xml())
    }

    pub(crate) fn new_drawing(&self, c: &DocChart, doc_pr: u64) -> Result<String, String> {
        let ty = chart_type(c)?;
        let names = self.names();
        let parts = chart_parts::new_parts(ty, c.title.as_deref(), &table_of(&c.data), &names)?;
        let id = {
            let mut taken = self.taken.borrow_mut();
            let id = opc::free_rel_id(&taken);
            let rel = Rel {
                id: id.clone(),
                ty: chart_parts::REL_CHART.into(),
                target: opc::relative_target(DOC_PART, &names.chart),
                external: false,
            };
            taken.push(rel.clone());
            self.written.borrow_mut().added.push((rel, parts));
            id
        };
        let (w, h) = c.size.unwrap_or(DEFAULT_SIZE);
        let (cx, cy) = (w * EMU_PER_TENTH, h * EMU_PER_TENTH);
        let mut inline = Element::new("wp:inline")
            .with_attr("distT", "0")
            .with_attr("distB", "0")
            .with_attr("distL", "0")
            .with_attr("distR", "0");
        if !self.declared.contains("wp") {
            inline = inline.with_attr("xmlns:wp", WP_NS);
        }
        let mut x = format!(
            "<wp:extent cx=\"{cx}\" cy=\"{cy}\"/><wp:effectExtent l=\"0\" t=\"0\" r=\"0\" b=\"0\"/><wp:docPr id=\"{doc_pr}\" name=\"Chart {doc_pr}\"/><wp:cNvGraphicFramePr/>"
        );
        x.push_str(&format!(
            "<a:graphic xmlns:a=\"{A_NS}\"><a:graphicData uri=\"{CHART_URI}\"><c:chart xmlns:c=\"{CHART_URI}\" xmlns:r=\"{R_NS}\" r:id=\"{id}\"/></a:graphicData></a:graphic>"
        ));
        let body = xml::fragment(&format!("<x>{x}</x>"));
        inline.children = body.children;
        let mut drawing = Element::new("w:drawing");
        drawing.children = vec![xml::Node::El(inline)];
        Ok(drawing.to_xml())
    }

    fn names(&self) -> NewParts {
        let w = self.written.borrow();
        let names: Vec<&str> = self
            .parts
            .iter()
            .map(|p| p.name.as_str())
            .chain(
                w.added
                    .iter()
                    .flat_map(|(_, ps)| ps.iter().map(|p| p.0.as_str())),
            )
            .collect();
        let next = |base: &str, suffix: &str, bare: bool| {
            chart_parts::next_name(names.iter().copied(), base, suffix, bare)
        };
        NewParts {
            chart: next("word/charts/chart", ".xml", false),
            style: next("word/charts/style", ".xml", false),
            colors: next("word/charts/colors", ".xml", false),
            workbook: next("word/embeddings/Microsoft_Excel_Worksheet", ".xlsx", true),
        }
    }

    pub(crate) fn edited(&self) -> Vec<(String, Vec<u8>)> {
        self.written
            .borrow()
            .put
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    pub(crate) fn added(&self, used: &BTreeSet<String>) -> Vec<(Rel, Vec<NewPart>)> {
        self.written
            .borrow()
            .added
            .iter()
            .filter(|(r, _)| used.contains(&r.id))
            .cloned()
            .collect()
    }
}

pub(crate) fn rels(entries: &[hanji_core::Entry]) -> Vec<String> {
    let mut out: Vec<String> = entries
        .iter()
        .filter(|e| e.kind == Kind::Wrap && e.meta.tag == hanji_core::place::CHART)
        .filter_map(|e| shown(&xml::fragment(e.xml.first()?)).map(|s| s.rid))
        .collect();
    out.sort();
    out.dedup();
    out
}

pub(crate) fn complete_sizes(blocks: &mut [Block], rem: &Remainder) {
    let kept: HashMap<(Vec<usize>, usize), (i64, i64)> = rem
        .entries
        .iter()
        .filter(|e| e.kind == Kind::Wrap && e.meta.tag == hanji_core::place::CHART)
        .filter_map(|e| {
            let sh = shown(&xml::fragment(e.xml.first()?))?;
            Some(((e.path.clone(), e.start?), (tenths(sh.cx), tenths(sh.cy))))
        })
        .collect();
    for (bi, b) in blocks.iter_mut().enumerate() {
        let Block::Para(p) = b else { continue };
        for (c, u) in p.content.units.iter_mut().enumerate() {
            if let Atom::Chart(ch) = &mut u.atom {
                if ch.size.is_none() {
                    ch.size = Some(kept.get(&(vec![bi], c)).copied().unwrap_or(DEFAULT_SIZE));
                }
            }
        }
    }
}
