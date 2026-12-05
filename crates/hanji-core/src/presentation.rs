//! The Presentation model (DESIGN.md §5.3): a presentation's text resolved
//! to one flat list of blocks, a [`Head`] for each slide, slot, shape,
//! object, line, group, picture and table followed by the blocks it holds
//! (an object: its placeholder; a line, group, picture or table: none). Each head's geometry is its
//! [`Place`]. Re-anchoring (design C, exact spans) then treats slides and
//! shapes as blocks like any other: remainder entries anchored to a slide or
//! a shape sit on its head.

use hanji_format::{self as fmt, Diagnostic, Names};

use crate::edit::Resolved;
use crate::model::{self, Block, BlockSrc, Capabilities, Head, Para, Place, SrcKind, StyleSet};

/// Key of every slide head.
pub const SLIDE: &str = "slide";

/// Key of every object head: which object is its placeholder's id.
pub const OBJECT: &str = "object";

pub fn slot_key(name: &str) -> String {
    format!("slot:{name}")
}

pub fn shape_key(id: &str) -> String {
    format!("shape:{id}")
}

pub fn line_key(id: &str) -> String {
    format!("line:{id}")
}

pub fn group_key(id: &str) -> String {
    format!("group:{id}")
}

pub fn picture_key(id: &str) -> String {
    format!("picture:{id}")
}

pub fn table_key(id: &str) -> String {
    format!("table:{id}")
}

pub fn chart_key(id: &str) -> String {
    format!("chart:{id}")
}

pub fn diagram_key(id: &str) -> String {
    format!("diagram:{id}")
}

/// What a head stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HeadKind<'a> {
    Slide {
        layout: &'a str,
    },
    Slot {
        name: &'a str,
    },
    Shape {
        id: &'a str,
        name: &'a str,
    },
    /// A slide object (rule 8): the head is followed by its `Block::Keep`.
    Object,
    /// A line or connector; an empty id is a new one.
    Line {
        id: &'a str,
        name: &'a str,
    },
    /// A group, its objects in its place.
    Group {
        id: &'a str,
        name: &'a str,
    },
    /// A picture, its image, crop, mask and alternative text in its place;
    /// an empty id is a new one.
    Picture {
        id: &'a str,
        name: &'a str,
    },
    /// A table, its columns, style and grid in its place; an empty id is a
    /// new one.
    Table {
        id: &'a str,
        name: &'a str,
    },
    /// A chart, its type, title and data in its place; an empty id is a new
    /// one.
    Chart {
        id: &'a str,
        name: &'a str,
    },
    /// A SmartArt graphic, its layout and nodes in its place.
    Diagram {
        id: &'a str,
        name: &'a str,
    },
}

pub fn kind(h: &Head) -> HeadKind<'_> {
    if let Some(name) = h.key.strip_prefix("slot:") {
        HeadKind::Slot { name }
    } else if let Some(id) = h.key.strip_prefix("shape:") {
        HeadKind::Shape { id, name: &h.label }
    } else if h.key == OBJECT {
        HeadKind::Object
    } else if let Some(id) = h.key.strip_prefix("line:") {
        HeadKind::Line { id, name: &h.label }
    } else if let Some(id) = h.key.strip_prefix("group:") {
        HeadKind::Group { id, name: &h.label }
    } else if let Some(id) = h.key.strip_prefix("picture:") {
        HeadKind::Picture { id, name: &h.label }
    } else if let Some(id) = h.key.strip_prefix("table:") {
        HeadKind::Table { id, name: &h.label }
    } else if let Some(id) = h.key.strip_prefix("chart:") {
        HeadKind::Chart { id, name: &h.label }
    } else if let Some(id) = h.key.strip_prefix("diagram:") {
        HeadKind::Diagram { id, name: &h.label }
    } else {
        HeadKind::Slide { layout: &h.label }
    }
}

pub fn slide_head(layout: &str) -> Block {
    Block::Head(Head {
        level: 0,
        key: SLIDE.into(),
        label: layout.into(),
        place: None,
        look: Default::default(),
    })
}

pub fn slot_head(name: &str, geom: Option<fmt::Geom>) -> Block {
    Block::Head(Head {
        level: 1,
        key: slot_key(name),
        label: String::new(),
        place: geom.map(Place::Box),
        look: Default::default(),
    })
}

/// The head of a slot holding `object` (§5.3, Slots): the object is its
/// place, with the slot's box as its own.
pub fn slot_object_head(name: &str, object: &fmt::SlotObject, geom: Option<fmt::Geom>) -> Block {
    let place = match object {
        fmt::SlotObject::Picture(p) => Place::Picture(fmt::PictureItem { geom, ..p.clone() }),
        fmt::SlotObject::Table(t) => Place::Table(Box::new(fmt::TableItem {
            geom,
            ..(**t).clone()
        })),
        fmt::SlotObject::Chart(c) => Place::Chart(Box::new(fmt::ChartItem {
            geom,
            ..(**c).clone()
        })),
        fmt::SlotObject::Diagram(d) => Place::Diagram(Box::new(fmt::DiagramItem {
            geom,
            ..(**d).clone()
        })),
        _ => return slot_head(name, geom),
    };
    Block::Head(Head {
        level: 1,
        key: slot_key(name),
        label: String::new(),
        place: Some(place),
        look: Default::default(),
    })
}

/// The object a slot's head holds (see [`slot_object_head`]), without its
/// box; `None` for a slot holding text.
pub fn slot_object(h: &Head) -> Option<fmt::SlotObject> {
    if !holds_object(h) {
        return None;
    }
    match &h.place {
        Some(Place::Picture(p)) => Some(fmt::SlotObject::Picture(fmt::PictureItem {
            geom: None,
            ..p.clone()
        })),
        Some(Place::Table(t)) => Some(fmt::SlotObject::Table(Box::new(fmt::TableItem {
            geom: None,
            ..(**t).clone()
        }))),
        Some(Place::Chart(c)) => Some(fmt::SlotObject::Chart(Box::new(fmt::ChartItem {
            geom: None,
            ..(**c).clone()
        }))),
        Some(Place::Diagram(d)) => Some(fmt::SlotObject::Diagram(Box::new(fmt::DiagramItem {
            geom: None,
            ..(**d).clone()
        }))),
        _ => None,
    }
}

/// Whether a head is a slot holding a picture, table, chart or diagram.
pub fn holds_object(h: &Head) -> bool {
    matches!(kind(h), HeadKind::Slot { .. })
        && matches!(
            h.place,
            Some(Place::Picture(_))
                | Some(Place::Table(_))
                | Some(Place::Chart(_))
                | Some(Place::Diagram(_))
        )
}

pub fn shape_head(id: &str, name: &str, geom: Option<fmt::Geom>) -> Block {
    Block::Head(Head {
        level: 1,
        key: shape_key(id),
        label: name.into(),
        place: geom.map(Place::Box),
        look: Default::default(),
    })
}

pub fn object_head(geom: Option<fmt::Geom>) -> Block {
    Block::Head(Head {
        level: 1,
        key: OBJECT.into(),
        label: String::new(),
        place: geom.map(Place::Box),
        look: Default::default(),
    })
}

pub fn line_head(id: &str, name: &str, ends: fmt::Ends) -> Block {
    Block::Head(Head {
        level: 1,
        key: line_key(id),
        label: name.into(),
        place: Some(Place::Line(ends)),
        look: Default::default(),
    })
}

pub fn group_head(g: &fmt::GroupItem) -> Block {
    Block::Head(Head {
        level: 1,
        key: group_key(&g.id),
        label: g.name.clone(),
        place: Some(Place::Group(g.clone())),
        look: Default::default(),
    })
}

pub fn picture_head(p: &fmt::PictureItem) -> Block {
    Block::Head(Head {
        level: 1,
        key: picture_key(&p.id),
        label: p.name.clone(),
        place: Some(Place::Picture(p.clone())),
        look: Default::default(),
    })
}

pub fn table_head(t: &fmt::TableItem) -> Block {
    Block::Head(Head {
        level: 1,
        key: table_key(&t.id),
        label: t.name.clone(),
        place: Some(Place::Table(Box::new(t.clone()))),
        look: Default::default(),
    })
}

pub fn chart_head(c: &fmt::ChartItem) -> Block {
    Block::Head(Head {
        level: 1,
        key: chart_key(&c.id),
        label: c.name.clone(),
        place: Some(Place::Chart(Box::new(c.clone()))),
        look: Default::default(),
    })
}

pub fn diagram_head(d: &fmt::DiagramItem) -> Block {
    Block::Head(Head {
        level: 1,
        key: diagram_key(&d.id),
        label: d.name.clone(),
        place: Some(Place::Diagram(Box::new(d.clone()))),
        look: Default::default(),
    })
}

/// A head's box, when it has one.
pub fn geom_of(h: &Head) -> Option<fmt::Geom> {
    match &h.place {
        Some(Place::Box(g)) => Some(*g),
        Some(Place::Group(g)) => g.geom,
        Some(Place::Picture(p)) => p.geom,
        Some(Place::Table(t)) => t.geom,
        Some(Place::Chart(c)) => c.geom,
        Some(Place::Diagram(d)) => d.geom,
        _ => None,
    }
}

/// A presentation's paragraphs have no style: formatting comes from the layout.
fn no_styles() -> StyleSet {
    StyleSet::default()
}

fn head_src(h: &fmt::HeadMap) -> BlockSrc {
    BlockSrc {
        start: h.start,
        end: h.end,
        kind: SrcKind::Para(fmt::ParaMap {
            units: vec![],
            mark: h.mark,
        }),
    }
}

/// Parse and check a presentation's text against `names`, and resolve it:
/// its blocks and where each is in the text.
pub fn model_of(
    text: &str,
    names: &Names,
    caps: Capabilities,
    is_block_keep: &dyn Fn(&str) -> Option<bool>,
) -> Result<Resolved, Vec<Diagnostic>> {
    let parsed = fmt::parse_presentation(text, names)?;
    resolve(&parsed, text, caps, is_block_keep)
}

/// The last block, a head, takes `look`.
fn set_look(blocks: &mut [Block], look: &fmt::look::Look) {
    if let Some(Block::Head(h)) = blocks.last_mut() {
        *h.look = look.clone();
    }
}

/// Parsed presentation → flat blocks and their sources.
pub fn resolve(
    parsed: &fmt::ParsedPresentation,
    text: &str,
    caps: Capabilities,
    is_block_keep: &dyn Fn(&str) -> Option<bool>,
) -> Result<Resolved, Vec<Diagnostic>> {
    let styles = no_styles();
    let (mut blocks, mut maps, mut errs) = (vec![], vec![], vec![]);
    for (s, sm) in parsed.pres.slides.iter().zip(&parsed.map.slides) {
        blocks.push(slide_head(&s.layout));
        maps.push(head_src(&sm.head));
        for (it, im) in s.items.iter().zip(&sm.items) {
            let body = match it {
                fmt::SlideItem::Slot(fmt::Slot {
                    name,
                    geom,
                    object: Some(o),
                    ..
                }) => {
                    blocks.push(slot_object_head(name, o, *geom));
                    vec![]
                }
                fmt::SlideItem::Slot(slot) => {
                    blocks.push(slot_head(&slot.name, slot.geom));
                    set_look(&mut blocks, &slot.look);
                    slot.blocks.clone()
                }
                fmt::SlideItem::Shape(sh) => {
                    blocks.push(shape_head(&sh.id, &sh.name, sh.geom));
                    set_look(&mut blocks, &sh.look);
                    let para = |c: &fmt::Inline| {
                        fmt::Block::Para(fmt::Para {
                            props: Default::default(),
                            style: fmt::ParaStyle::Plain,
                            content: c.clone(),
                        })
                    };
                    sh.paras.iter().map(para).collect()
                }
                // `Names::objects` lets only an object's placeholder stand here.
                fmt::SlideItem::Object(o) => {
                    blocks.push(object_head(o.geom));
                    vec![fmt::Block::Keep(o.keep.clone())]
                }
                fmt::SlideItem::Line(l) => {
                    blocks.push(line_head(&l.id, &l.name, l.ends));
                    set_look(&mut blocks, &l.look);
                    vec![]
                }
                fmt::SlideItem::Group(g) => {
                    blocks.push(group_head(g));
                    vec![]
                }
                fmt::SlideItem::Picture(pic) => {
                    blocks.push(picture_head(pic));
                    vec![]
                }
                fmt::SlideItem::Table(t) => {
                    blocks.push(table_head(t));
                    vec![]
                }
                fmt::SlideItem::Chart(c) => {
                    blocks.push(chart_head(c));
                    vec![]
                }
                fmt::SlideItem::Diagram(d) => {
                    blocks.push(diagram_head(d));
                    vec![]
                }
                _ => vec![],
            };
            maps.push(head_src(&im.head));
            if body.is_empty() {
                continue;
            }
            // The item's blocks resolve as a document body would.
            let doc = fmt::Parsed {
                doc: fmt::Document {
                    styles: vec![],
                    front: parsed.pres.front.clone(),
                    blocks: body,
                },
                map: fmt::SourceMap {
                    blocks: im.blocks.clone(),
                },
            };
            match model::resolve(&doc, text, &styles, caps, is_block_keep) {
                Ok(b) => {
                    blocks.extend(b);
                    maps.extend(model::block_maps(&doc.doc.blocks, doc.map));
                }
                Err(e) => errs.extend(e),
            }
        }
    }
    if errs.is_empty() {
        Ok(Resolved::new(blocks, maps))
    } else {
        errs.sort_by_key(|d| (d.line, d.col));
        Err(errs)
    }
}

/// Flat blocks → the Presentation AST, in canonical shape. It takes the
/// blocks, as [`model::unresolve`] does.
pub fn unresolve(
    blocks: Vec<Block>,
    front: fmt::FrontMatter,
    keep: &dyn Fn(&str) -> fmt::Keep,
) -> fmt::Presentation {
    let styles = no_styles();
    let mut pres = fmt::Presentation {
        front: front.clone(),
        slides: vec![],
    };
    // Each head with the blocks it holds, up to the next head, taken rather
    // than copied (a slot's text moves into the AST). A block no head holds
    // is a malformed model's, and is left out.
    let mut held: Vec<(Head, Vec<Block>)> = vec![];
    for b in blocks {
        match b {
            Block::Head(h) => held.push((h, vec![])),
            other => {
                if let Some((_, body)) = held.last_mut() {
                    body.push(other);
                }
            }
        }
    }
    for (h, body) in held {
        let h = &h;
        let geom = geom_of(h);
        match kind(h) {
            HeadKind::Slide { layout } => pres.slides.push(fmt::Slide {
                layout: layout.into(),
                items: vec![],
            }),
            HeadKind::Slot { name } => {
                let object = slot_object(h);
                let blocks = match object {
                    Some(_) => vec![],
                    None => model::unresolve(body, &styles, front.clone(), keep).blocks,
                };
                if let Some(s) = pres.slides.last_mut() {
                    s.items.push(fmt::SlideItem::Slot(fmt::Slot {
                        name: name.into(),
                        geom,
                        look: (*h.look).clone(),
                        blocks,
                        object,
                    }));
                }
            }
            HeadKind::Shape { id, name } => {
                let paras = body
                    .into_iter()
                    .filter_map(|b| match b {
                        Block::Para(Para { content, .. }) => Some(content),
                        _ => None,
                    })
                    .collect();
                if let Some(s) = pres.slides.last_mut() {
                    let sh = fmt::ShapeText {
                        id: id.into(),
                        name: name.into(),
                        geom,
                        look: (*h.look).clone(),
                        paras,
                    };
                    s.items.push(fmt::SlideItem::Shape(sh));
                }
            }
            HeadKind::Object => {
                if let (Some(s), Some(Block::Keep(id))) = (pres.slides.last_mut(), body.first()) {
                    s.items.push(fmt::SlideItem::Object(fmt::ObjectItem {
                        keep: keep(id),
                        geom,
                    }));
                }
            }
            HeadKind::Line { id, name } => {
                if let (Some(s), Some(Place::Line(ends))) = (pres.slides.last_mut(), &h.place) {
                    s.items.push(fmt::SlideItem::Line(fmt::LineItem {
                        id: id.into(),
                        name: name.into(),
                        ends: *ends,
                        look: (*h.look).clone(),
                    }));
                }
            }
            HeadKind::Group { .. } => {
                if let (Some(s), Some(Place::Group(g))) = (pres.slides.last_mut(), &h.place) {
                    s.items.push(fmt::SlideItem::Group(g.clone()));
                }
            }
            HeadKind::Picture { .. } => {
                if let (Some(s), Some(Place::Picture(p))) = (pres.slides.last_mut(), &h.place) {
                    s.items.push(fmt::SlideItem::Picture(p.clone()));
                }
            }
            HeadKind::Table { .. } => {
                if let (Some(s), Some(Place::Table(t))) = (pres.slides.last_mut(), &h.place) {
                    s.items.push(fmt::SlideItem::Table((**t).clone()));
                }
            }
            HeadKind::Chart { .. } => {
                if let (Some(s), Some(Place::Chart(c))) = (pres.slides.last_mut(), &h.place) {
                    s.items.push(fmt::SlideItem::Chart((**c).clone()));
                }
            }
            HeadKind::Diagram { .. } => {
                if let (Some(s), Some(Place::Diagram(d))) = (pres.slides.last_mut(), &h.place) {
                    s.items.push(fmt::SlideItem::Diagram((**d).clone()));
                }
            }
        }
    }
    pres.normalize();
    pres
}
