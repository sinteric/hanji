//! The pptx engine (PresentationML): splits the slides, their notes pages
//! and the slide list in `presentation.xml` into model text (§5.3) and
//! remainder entries at the XML level, and puts them back. Every other part
//! is copied through byte for byte, except where new, deleted or moved slides
//! change relationships and content types. No I/O: package bytes in, package
//! bytes out.
//!
//! rpptx is not on the import/export path: its model is typed and it writes
//! parts from it (text bodies as `CT_TextBody`, shapes re-serialized in
//! schema order), so the original `a:rPr`/`a:pPr` fragments and the slide
//! XML around the text, which the remainder stores, are not available as
//! written. Its `add_slide` makes a slide from the layout's placeholder types
//! and indices, which is what export does here too.

pub mod chart;
pub mod deck;
pub mod diagram;
pub mod effects;
pub mod export;
mod field;
pub mod fill;
pub mod geom;
pub mod import;
pub mod kind;
pub mod members;
pub mod outline;
pub mod pml;
pub mod route;
pub mod safety;
pub mod table;
pub mod text;

pub use hanji_package::{package, xml};

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use hanji_core::{
    Block, Capabilities, Engine, EngineError, ImportOptions, ImportReport, Imported, Part,
    Remainder, Resolved, StyleSet, TextModel,
};
use hanji_format::{self as fmt, Diagnostic, FrontMatter, Layout, Names};
use hanji_package::opc;
use hanji_package::xml::{Element, Node};

use crate::deck::Deck;
use crate::import::{Importer, NotesInfo, SlideInfo, Stats};
use crate::pml::*;

pub struct PptxEngine;

/// What export needs besides the entries, stored once.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DeckShell {
    pub pres_part: String,
    pub prolog: String,
    pub epilog: String,
    /// `presentation.xml` with an empty slide list.
    pub pres: String,
    pub deck: Deck,
    /// The slide parts at import, in slide order.
    pub slides: Vec<String>,
    /// Their `p:sldId` ids, in slide order.
    pub order: Vec<u32>,
    /// Every slide id the file had (new slides take higher ones).
    pub slide_ids: Vec<u32>,
    /// Shapes shown as `<shape>`: `(id, name)`.
    pub shapes: Vec<(String, String)>,
    /// The table styles the deck's tables may name.
    #[serde(default)]
    pub table_styles: table::TableStyles,
}

impl DeckShell {
    pub fn of(rem: &Remainder) -> Result<DeckShell, String> {
        serde_json::from_str(rem.shell.first().ok_or("the remainder has no deck shell")?)
            .map_err(|e| e.to_string())
    }

    /// The names the text may use: layouts and their slots, shapes,
    /// placeholders and which of them are slide objects.
    pub fn names(&self, rem: &Remainder) -> Names {
        Names {
            layouts: Some(
                self.deck
                    .layouts
                    .iter()
                    .map(|l| Layout {
                        name: l.name.clone(),
                        slots: l.slots.iter().map(|s| s.name.clone()).collect(),
                        ty: l.ty.clone(),
                    })
                    .collect(),
            ),
            shapes: Some(self.shapes.clone()),
            keeps: Some(rem.keep_list()),
            objects: Some(
                rem.entries
                    .iter()
                    .filter(|e| {
                        e.kind == hanji_core::Kind::Bkeep && e.meta.tag == import::OBJECT_TAG
                    })
                    .filter_map(|e| e.meta.keep.as_ref().map(|k| k.id.clone()))
                    .collect(),
            ),
            formats: Some(vec!["pptx".into()]),
            table_styles: Some(self.table_styles.names()),
            ..Default::default()
        }
    }
}

/// A new line's outline (the line export draws, `export::new_line`).
pub const NEW_LINE_BORDER: &str = "1pt solid tx1";

/// The Presentation grammar against a pptx remainder.
pub struct PptxModel;

impl PptxModel {
    /// The grammar with the files the host hands the write, by the name a
    /// picture's `src` gives them (§5.3, a picture from a file): a picture
    /// written bare into an empty slot reads back with the box and crop
    /// its image gives it, as [`PptxEngine::export_with_files`] writes them.
    /// Pass the same files to both.
    #[must_use]
    pub fn with_files(files: &export::Files) -> PptxModelWithFiles<'_> {
        PptxModelWithFiles { files }
    }
}

/// [`PptxModel`] with the host's files: made by [`PptxModel::with_files`].
pub struct PptxModelWithFiles<'a> {
    files: &'a export::Files,
}

impl TextModel for PptxModelWithFiles<'_> {
    fn settle(
        &self,
        before: &Remainder,
        old: &[Block],
        new: &[Block],
        after: &mut Remainder,
        report: &mut hanji_core::Report,
    ) {
        PptxModel.settle(before, old, new, after, report);
    }

    fn reads_entries(&self) -> bool {
        PptxModel.reads_entries()
    }

    fn resolve(
        &self,
        text: &str,
        rem: &Remainder,
        caps: Capabilities,
    ) -> Result<Resolved, Vec<Diagnostic>> {
        resolve(text, rem, caps, self.files)
    }
}

impl TextModel for PptxModel {
    fn settle(
        &self,
        before: &Remainder,
        old: &[Block],
        new: &[Block],
        after: &mut Remainder,
        report: &mut hanji_core::Report,
    ) {
        field::settle(before, old, new, after, report);
    }

    fn reads_entries(&self) -> bool {
        true
    }

    fn resolve(
        &self,
        text: &str,
        rem: &Remainder,
        caps: Capabilities,
    ) -> Result<Resolved, Vec<Diagnostic>> {
        resolve(text, rem, caps, &export::NO_FILES)
    }
}

fn resolve(
    text: &str,
    rem: &Remainder,
    caps: Capabilities,
    files: &export::Files,
) -> Result<Resolved, Vec<Diagnostic>> {
    let shell = DeckShell::of(rem).map_err(|m| vec![Diagnostic::new(1, 1, m)])?;
    check_size(text, shell.deck.size)?;
    let Resolved {
        mut blocks, maps, ..
    } = hanji_core::presentation::model_of(text, &shell.names(rem), caps, &|id| {
        rem.is_block_keep(id)
    })?;
    // A bare slot marker is the slot where its layout puts it (§5.3): its
    // box is the layout's, which the canonical text shows.
    let mut layout = None;
    for (at, b) in blocks.iter_mut().enumerate() {
        let Block::Head(h) = b else { continue };
        match hanji_core::presentation::kind(h) {
            hanji_core::presentation::HeadKind::Slide { layout: l } => {
                layout = shell.deck.layout(l)
            }
            hanji_core::presentation::HeadKind::Slot { name }
                if hanji_core::presentation::holds_object(h)
                    && hanji_core::presentation::geom_of(h).is_none() =>
            {
                if let Some(slot) = layout.and_then(|l| l.slot(name)) {
                    show_slot_object(h, slot, rem, at, files);
                }
            }
            // A new line is drawn as the write draws it unless its text says otherwise.
            hanji_core::presentation::HeadKind::Line { id: "", .. } if h.look.border.is_none() => {
                h.look.border = Some(NEW_LINE_BORDER.into());
            }
            hanji_core::presentation::HeadKind::Slot { name }
                if h.place.is_none() && name != "notes" =>
            {
                let slot = layout.and_then(|l| l.slot(name));
                h.place = slot
                    .and_then(|s| s.geom)
                    .map(|g| hanji_core::Place::Box(g.shown()));
                // …and looks as its layout has it.
                if h.look.is_empty() {
                    h.look.fill = fill::shown(slot.and_then(|s| s.fill.as_ref()));
                    h.look.border = slot.and_then(|s| s.line.as_ref()).and_then(|l| l.border());
                    h.look.effects = crate::effects::shown(slot.and_then(|s| s.fx.as_ref()));
                    (h.look.kind, h.look.adj) = slot
                        .and_then(|s| s.geo.as_ref())
                        .map_or((None, None), |g| g.shown(false));
                }
            }
            _ => {}
        }
    }
    // A group written with a new box, or with objects moved, reads back
    // with its objects and its box where the write puts them (§5.3).
    let mut layout = None;
    for b in &mut blocks {
        let Block::Head(h) = b else { continue };
        if let hanji_core::presentation::HeadKind::Slide { layout: l } =
            hanji_core::presentation::kind(h)
        {
            layout = shell.deck.layout(l);
        }
        if let Some(hanji_core::Place::Group(g)) = &h.place {
            if let Some(c) = canonical_group(g, rem, layout.map(members::Styling::of)) {
                h.place = Some(hanji_core::Place::Group(c));
            }
        }
    }
    show_inherited(&mut blocks, rem, &shell);
    // A slide paragraph has no list of its own: items in a row are one list.
    for k in 1..blocks.len() {
        let prev_item = matches!(&blocks[k - 1], Block::Para(p) if p.item.is_some());
        if let (true, Block::Para(p)) = (prev_item, &mut blocks[k]) {
            if let Some(it) = &mut p.item {
                it.first = false;
            }
        }
    }
    Ok(Resolved::new(blocks, maps))
}

fn show_slot_object(
    h: &mut hanji_core::Head,
    slot: &deck::SlotInfo,
    rem: &Remainder,
    at: usize,
    files: &export::Files,
) {
    use hanji_core::Place;
    let Some(obj) = hanji_core::presentation::slot_object(h) else {
        return;
    };
    let stored = rem
        .entries
        .iter()
        .filter(|e| e.kind == hanji_core::Kind::Shape && e.path == [at])
        .map(|e| (e, xml::fragment(&e.xml[0])))
        .find(|(_, el)| export::fits(Some(&obj), el))
        .map(|(e, el)| import::shown_of(&e.meta.aux).or_else(|| geom::own(&el)));
    let image = match &obj {
        fmt::SlotObject::Picture(p) => {
            export::image_info(&rem.parts, &[], files, &p.src).map(|i| i.natural_emu())
        }
        _ => None,
    };
    let Some(g) = export::bare_slot_box(&obj, slot, image, stored) else {
        return;
    };
    let g = g.shown();
    match &mut h.place {
        Some(Place::Picture(p)) => {
            p.geom = Some(g);
            if stored.is_none() && p.crop.is_none() && export::fills_slot(&slot.ty) {
                p.crop = image
                    .zip(slot.geom)
                    .and_then(|(i, l)| export::fill_crop(i, &l))
                    .map(|c| c.shown());
            }
        }
        Some(Place::Table(t)) => t.geom = Some(g),
        Some(Place::Chart(c)) => c.geom = Some(g),
        Some(Place::Diagram(d)) => d.geom = Some(g),
        _ => {}
    }
}

/// The group `g` as the write leaves it: its stored element (the one group
/// of the file with its id, name and objects) with `g` applied, read back.
/// `None` when no group or more than one matches, or the write refuses it.
fn canonical_group(
    g: &fmt::GroupItem,
    rem: &Remainder,
    sty: Option<members::Styling>,
) -> Option<fmt::GroupItem> {
    let frame = geom::Frame::SLIDE;
    let mut out: Option<fmt::GroupItem> = None;
    for e in rem
        .entries
        .iter()
        .filter(|e| e.kind == hanji_core::Kind::Shape && e.meta.tag == "p:grpSp")
    {
        let el = xml::fragment(&e.xml[0]);
        let part = e.meta.aux.get(1).map_or("", String::as_str);
        let rels = import::rels_of(&rem.parts, part);
        let dg = diagram::diagrams_of(&rem.parts, part);
        let Some(st) = import::group_item(&el, &frame, &rels, sty, Some(&dg)) else {
            continue;
        };
        if st.id != g.id || st.name != g.name || export::sig(&st.items) != export::sig(&g.items) {
            continue;
        }
        let mut after = el.clone();
        export::apply_group(&mut after, g, &frame, &rels, sty, Some(&dg), &mut vec![]).ok()?;
        let mut c = shown_group(import::group_item(&after, &frame, &rels, sty, Some(&dg))?);
        written_diagrams(&mut c.items, &g.items);
        if out.as_ref().is_some_and(|o| *o != c) {
            return None;
        }
        out = Some(c);
    }
    out
}

/// The text formatting each run inherits, where the text leaves it unsaid
/// (§5.3), as a write gives it: from the item's `Shape` entry at its head,
/// or for a new placeholder or text box from its layout. Items without
/// either keep what the text says. (Read against the remainder of another
/// revision, an entry may be another item's: an edit resolves its new text
/// again against the placed remainder, `TextModel::reads_entries`.)
fn show_inherited(out: &mut [Block], rem: &Remainder, shell: &DeckShell) {
    use hanji_core::presentation::{kind, HeadKind};
    use hanji_core::Kind;
    use hanji_format::inline_style as istyle;
    let mut shapes: BTreeMap<usize, &hanji_core::Entry> = BTreeMap::new();
    let mut levels: BTreeMap<usize, u32> = BTreeMap::new();
    for e in &rem.entries {
        match (e.kind, e.path.as_slice()) {
            (Kind::Shape, [b]) if e.xml.first().is_some_and(|x| x.contains("<p:txBody")) => {
                shapes.insert(*b, e);
            }
            (Kind::Ppr, [b]) => {
                if let Some(l) = e.meta.aux.first().and_then(|v| v.parse().ok()) {
                    levels.insert(*b, l);
                }
            }
            _ => {}
        }
    }
    let mut layout = None;
    let mut k = 0;
    while k < out.len() {
        let Block::Head(h) = &out[k] else {
            k += 1;
            continue;
        };
        let hi = k;
        k += 1;
        let base = match kind(h) {
            HeadKind::Slide { layout: l } => {
                layout = shell.deck.layout(l);
                continue;
            }
            HeadKind::Slot { name } if name != "notes" => layout.and_then(|l| {
                let t = &l.slot(name)?.text;
                Some(match shapes.get(&hi) {
                    Some(e) => text::base(&xml::fragment(&e.xml[0]), t, &l.fonts),
                    None => t.clone(),
                })
            }),
            HeadKind::Shape { id, .. } => layout.and_then(|l| match shapes.get(&hi) {
                Some(e) => Some(text::base(
                    &xml::fragment(&e.xml[0]),
                    &l.other_text,
                    &l.fonts,
                )),
                None if id.is_empty() => Some(l.other_text.clone()),
                None => None,
            }),
            _ => None,
        };
        let end = (k..out.len())
            .find(|&j| matches!(out[j], Block::Head(_)))
            .unwrap_or(out.len());
        let Some(base) = base else { continue };
        let mut paras: Vec<&mut fmt::Inline> = vec![];
        for (bi, b) in out[hi + 1..end].iter_mut().enumerate() {
            let Block::Para(p) = b else { continue };
            let lvl = p.item.as_ref().map_or_else(
                || levels.get(&(hi + 1 + bi)).copied().unwrap_or(0) as usize,
                |i| i.level,
            );
            let under = base[lvl.min(8)].shown_for(text::has_hangul(&p.content.units));
            let st: Vec<istyle::TextStyle> = istyle::unit_styles(&p.content)
                .into_iter()
                .zip(&p.content.units)
                .map(|(s, u)| {
                    if istyle::visible(&u.atom) {
                        s.over(&under)
                    } else {
                        s
                    }
                })
                .collect();
            istyle::set_unit_styles(&mut p.content, &st);
            paras.push(&mut p.content);
        }
        istyle::normalize(&mut paras);
        k = end;
    }
}

/// A group's diagrams as written: their nodes are in their data parts,
/// which a group's write leaves to the export.
fn written_diagrams(read: &mut [fmt::SlideItem], written: &[fmt::SlideItem]) {
    for (a, b) in read.iter_mut().zip(written) {
        match (a, b) {
            (fmt::SlideItem::Diagram(a), fmt::SlideItem::Diagram(b)) => {
                a.nodes = b.nodes.clone();
                a.layout = b.layout.clone();
            }
            (fmt::SlideItem::Group(a), fmt::SlideItem::Group(b)) => {
                written_diagrams(&mut a.items, &b.items)
            }
            _ => {}
        }
    }
}

/// A group as its text reads: every number rounded as shown.
fn shown_group(mut g: fmt::GroupItem) -> fmt::GroupItem {
    let r = |v: i64| fmt::shown_pt(v) * fmt::EMU_PER_PT;
    g.geom = g.geom.map(|x| x.shown());
    for it in &mut g.items {
        match it {
            fmt::SlideItem::Shape(sh) => sh.geom = sh.geom.map(|x| x.shown()),
            fmt::SlideItem::Object(o) => o.geom = o.geom.map(|x| x.shown()),
            fmt::SlideItem::Line(l) => {
                l.ends = fmt::Ends {
                    from: (r(l.ends.from.0), r(l.ends.from.1)),
                    to: (r(l.ends.to.0), r(l.ends.to.1)),
                    ..l.ends
                }
            }
            fmt::SlideItem::Group(inner) => *inner = shown_group(inner.clone()),
            fmt::SlideItem::Picture(p) => {
                p.geom = p.geom.map(|x| x.shown());
                p.crop = p.crop.map(|c| c.shown());
            }
            fmt::SlideItem::Diagram(d) => d.geom = d.geom.map(|x| x.shown()),
            fmt::SlideItem::Slot(_) => {}
            _ => {}
        }
    }
    g
}

/// The front matter's `size:` line, when there is one, is the deck's slide
/// size: it is shown, never changed here.
fn check_size(text: &str, size: Option<(i64, i64)>) -> Result<(), Vec<Diagnostic>> {
    let Some(end) = text.strip_prefix("---\n").and_then(|t| t.find("\n---")) else {
        return Ok(());
    };
    let Some((k, line)) = text[..end + 4]
        .lines()
        .enumerate()
        .find(|(_, l)| l.trim_start().starts_with("size:"))
    else {
        return Ok(());
    };
    let want = size.map(|(w, h)| format!("{} x {} pt", fmt::pres::pt(w), fmt::pres::pt(h)));
    let got = line
        .trim_start()
        .trim_start_matches("size:")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    match want {
        Some(w) if w == got => Ok(()),
        Some(w) => Err(vec![Diagnostic::new(
            k + 1,
            1,
            format!(
                "size is the deck's slide size, size: {w}, and it cannot be changed here; keep the line as it is."
            ),
        )]),
        None => Err(vec![Diagnostic::new(
            k + 1,
            1,
            "this deck states no slide size, so the front matter has no size: line; delete it.",
        )]),
    }
}

impl PptxEngine {
    /// Model text for resolved blocks and a remainder. It takes the blocks
    /// (`hanji_core::model::unresolve`).
    pub fn text_of(blocks: Vec<Block>, rem: &Remainder, template: Option<&str>) -> String {
        let mut front = FrontMatter::presentation("pptx", template);
        front.size = DeckShell::of(rem).ok().and_then(|s| s.deck.size);
        let p = hanji_core::presentation::unresolve(blocks, front, &|id| {
            rem.keep(id).cloned().expect("keep in remainder")
        });
        fmt::serialize_presentation(&p)
    }

    /// Model blocks of an import (for tests and tools).
    pub fn split(
        package: &[u8],
        opts: &ImportOptions,
    ) -> Result<(Vec<Block>, Remainder, ImportReport, Stats), EngineError> {
        let pkg = EngineError::Package;
        let mut parts = package::read(package).map_err(pkg)?;
        let root_rels = opc::parse_rels(
            package::get(&parts, "_rels/.rels").ok_or_else(|| pkg("no _rels/.rels".into()))?,
        );
        let pres_part = root_rels
            .iter()
            .find(|r| r.short_type() == "officeDocument" && !r.external)
            .map(|r| opc::resolve_target("", &r.target))
            .ok_or_else(|| pkg("the package has no main part".into()))?;
        let parse = |parts: &[Part], name: &str| -> Result<xml::Doc, EngineError> {
            let d = package::get(parts, name).ok_or_else(|| pkg(format!("no {name}")))?;
            xml::parse(d).map_err(|e| pkg(format!("{name}: {e}")))
        };
        let pres_doc = parse(&parts, &pres_part)?;
        check_prefixes(&pres_doc.root, &pres_part, "p:presentation")?;
        // The slides, in slide-list order, and their notes pages.
        let mut slides: Vec<(Element, String)> = vec![];
        for s in pres_doc
            .root
            .child("p:sldIdLst")
            .map(|l| l.elements().cloned().collect::<Vec<_>>())
            .unwrap_or_default()
        {
            let rid = s.get("r:id").unwrap_or_default();
            let part = opc::target_of(&parts, &pres_part, &rid)
                .ok_or_else(|| pkg(format!("slide {rid} has no part")))?;
            slides.push((s, part));
        }
        let mut docs: BTreeMap<String, xml::Doc> = BTreeMap::new();
        let mut notes_of: BTreeMap<String, String> = BTreeMap::new();
        for (_, part) in &slides {
            let d = parse(&parts, part)?;
            check_prefixes(&d.root, part, "p:sld")?;
            docs.insert(part.clone(), d);
            if let Some(r) = opc::rels_of(&parts, part)
                .into_iter()
                .find(|r| r.ty == REL_NOTES && !r.external)
            {
                let n = opc::resolve_target(part, &r.target);
                let d = parse(&parts, &n)?;
                check_prefixes(&d.root, &n, "p:notes")?;
                docs.insert(n.clone(), d);
                notes_of.insert(part.clone(), n);
            }
        }
        let mut report = ImportReport::default();
        let mut roots: BTreeMap<String, Element> = docs
            .iter()
            .map(|(k, d)| (k.clone(), d.root.clone()))
            .collect();
        roots.insert(pres_part.clone(), pres_doc.root.clone());
        if opts.neutralise {
            safety::neutralise(&mut parts, &mut roots, &mut report).map_err(pkg)?;
        }
        {
            let view: Vec<(String, &Element)> =
                slides.iter().map(|(_, p)| (p.clone(), &roots[p])).collect();
            safety::surface(&parts, &view, &mut report);
        }
        let pres_root = roots.remove(&pres_part).unwrap();
        let deck = Deck::read(&parts, &pres_part, &pres_root).map_err(pkg)?;
        let scope = xml::scope_of(&pres_root);
        let mut imp = Importer::new(scope);
        imp.table_styles = table::TableStyles::read(
            &parts,
            &pres_part,
            &slides.iter().map(|(_, p)| &roots[p]).collect::<Vec<_>>(),
        );
        for (sld, part) in &slides {
            let d = &docs[part];
            let lpart = opc::rels_of(&parts, part)
                .into_iter()
                .find(|r| r.ty == REL_LAYOUT)
                .map(|r| opc::resolve_target(part, &r.target))
                .ok_or_else(|| pkg(format!("{part} has no layout")))?;
            let layout = deck.layout_of_part(&lpart).ok_or_else(|| {
                pkg(format!(
                    "{part}: its layout {lpart} is not one of a master's layouts"
                ))
            })?;
            let info = SlideInfo {
                part: part.clone(),
                prolog: d.prolog.clone(),
                epilog: d.epilog.clone(),
                sld_id: sld.to_xml(),
                layout: lpart.clone(),
                ids: vec![],
                attachment_targets: vec![],
                named: vec![],
            };
            let notes = notes_of.get(part).map(|n| {
                let nd = &docs[n];
                let ni = NotesInfo {
                    part: n.clone(),
                    prolog: nd.prolog.clone(),
                    epilog: nd.epilog.clone(),
                };
                (
                    ni,
                    &roots[n],
                    deck.notes.as_ref().map_or([Bu::Unset; 9], |m| m.bullets),
                )
            });
            imp.rels = import::rels_of(&parts, part);
            imp.charts = chart::charts_of(&parts, part);
            imp.diagrams = diagram::diagrams_of(&parts, part);
            imp.slide(info, &roots[part], layout, notes)
                .map_err(|e| pkg(format!("{part}: {e}")))?;
        }
        let mut skel = pres_root.clone();
        let ids: Vec<u32> = slides
            .iter()
            .filter_map(|(s, _)| s.get("id").and_then(|v| v.parse().ok()))
            .collect();
        if let Some(l) = skel.child_mut("p:sldIdLst") {
            l.children.retain(|n| !matches!(n, Node::El(_)));
        }
        let shell = DeckShell {
            pres_part: pres_part.clone(),
            prolog: pres_doc.prolog.clone(),
            epilog: pres_doc.epilog.clone(),
            pres: skel.to_xml(),
            deck,
            slides: slides.iter().map(|s| s.1.clone()).collect(),
            order: ids.clone(),
            slide_ids: ids,
            shapes: imp.shapes.clone(),
            table_styles: imp.table_styles.clone(),
        };
        let namespaces = pres_root
            .attrs
            .iter()
            .filter_map(|(k, v)| xml::ns_prefix(k).map(|p| (p.to_string(), v.clone())))
            .collect();
        let split: std::collections::BTreeSet<&String> = docs.keys().chain([&pres_part]).collect();
        for p in &mut parts {
            if split.contains(&p.name) {
                p.data.clear();
            }
        }
        let stats = imp.stats.clone();
        let rem = Remainder {
            format: "pptx".into(),
            namespaces,
            shell: vec![serde_json::to_string(&shell).unwrap()],
            styles: StyleSet::default(),
            entries: imp.entries,
            parts,
            next_id: imp.next_id,
        };
        Ok((imp.blocks, rem, report, stats))
    }
}

/// PresentationML must use the prefixes `p:` and `a:` (other prefixes are not supported yet).
fn check_prefixes(root: &Element, part: &str, name: &str) -> Result<(), EngineError> {
    let bound = |prefix: &str, ns: &str| {
        root.attr(&format!("xmlns:{prefix}"))
            .is_some_and(|v| v == ns)
    };
    if root.name != name
        || !bound("p", P_NS)
        || (root.name != "p:presentation" && !bound("a", A_NS))
    {
        return Err(EngineError::Package(format!(
            "{part}: PresentationML must use the prefixes p: and a: (other prefixes are not supported yet)"
        )));
    }
    Ok(())
}

impl Engine for PptxEngine {
    fn format(&self) -> &'static str {
        "pptx"
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities::default()
    }

    fn import(&self, package: &[u8], opts: &ImportOptions) -> Result<Imported, EngineError> {
        let (blocks, remainder, report, _) = Self::split(package, opts)?;
        let text = Self::text_of(blocks, &remainder, opts.template.as_deref());
        Ok(Imported::new(text, remainder, report))
    }

    fn export(&self, text: &str, rem: &Remainder) -> Result<Vec<u8>, EngineError> {
        let blocks = PptxModel
            .resolve(text, rem, self.capabilities())
            .map_err(EngineError::Invalid)?
            .blocks;
        write_package(&export_parts(&blocks, rem)?)
    }
}

/// The package's parts for resolved blocks placed against `rem`.
pub fn export_parts(blocks: &[Block], rem: &Remainder) -> Result<Vec<Part>, EngineError> {
    export_parts_with(blocks, rem, &export::Files::new())
}

/// [`export_parts`] with the files the host hands the write: a picture's
/// `src` may name one (§5.3, a picture from a file).
pub fn export_parts_with(
    blocks: &[Block],
    rem: &Remainder,
    files: &export::Files,
) -> Result<Vec<Part>, EngineError> {
    let shell = DeckShell::of(rem).map_err(EngineError::Package)?;
    export::Exporter::new(blocks, rem, &shell)
        .with_files(files)
        .package()
        .map_err(EngineError::Refused)
}

impl PptxEngine {
    /// [`Engine::export`] with the files the host hands the write, by the
    /// name a picture's `src` gives them.
    pub fn export_with_files(
        &self,
        text: &str,
        rem: &Remainder,
        files: &export::Files,
    ) -> Result<Vec<u8>, EngineError> {
        let blocks = PptxModel::with_files(files)
            .resolve(text, rem, self.capabilities())
            .map_err(EngineError::Invalid)?
            .blocks;
        write_package(&export_parts_with(&blocks, rem, files)?)
    }
}

pub fn write_package(parts: &[Part]) -> Result<Vec<u8>, EngineError> {
    package::write(parts).map_err(EngineError::Package)
}
