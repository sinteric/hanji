//! DOCX pictures the text shows (DESIGN.md §5.2): a `w:drawing` that holds
//! one picture of the package, inline or floating, is
//! `![alt](src){width=… height=…}` where it is anchored. Its XML stays in
//! a wrap; a changed image, size or alternative text is written into its
//! own XML only (`a:blip r:embed`; `wp:extent` and `a:ext`; `wp:docPr
//! descr`), as Word does. An embedded object's preview picture (a
//! `w:object` left with one VML picture once §8 removed the object) is the
//! same form, written into `v:imagedata r:id`, the `v:shape` style's width
//! and height, and `v:shape alt`. A new picture is inline, as Word inserts
//! one at the cursor.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use hanji_core::{Block, Entry, Kind, Part, Path, Remainder};
use hanji_format::serialize::picture_text;
use hanji_format::{Atom, Cell as TextCell, DocChart, Inline, Picture};
use hanji_package::opc::{self, Rel};
use hanji_package::xml::{self, Element, Node};
use hanji_package::{chart_parts, image, package};

use crate::ooxml::DOC_PART;

/// Files the host hands the write, by the name a picture's `src` gives them.
pub type Files = BTreeMap<String, Vec<u8>>;

const IMAGE_REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
const PIC_URI: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";
const A_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const WP_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
const R_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
/// `a:ext` of an SVG image whose `a:blip` is its PNG fallback.
const SVG_EXT: &str = "{96DAC541-7B7A-43D3-8B79-37D633B846F1}";
/// EMU per tenth of a point.
const EMU_PER_TENTH: i64 = 1270;
const EMU_PER_PT: f64 = 12700.0;
const PICTURE_FRAME: &str = "#_x0000_t75";
/// Word's default left and right cell margins, in twips.
const CELL_MARGIN: i64 = 108;

/// What the text shows of a picture's drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shown {
    pub rid: String,
    pub cx: i64,
    pub cy: i64,
    pub alt: String,
}

/// EMU → tenths of a point, rounded.
pub(crate) fn tenths(emu: i64) -> i64 {
    (emu as f64 / EMU_PER_TENTH as f64).round() as i64
}

/// An element with these children.
trait WithChildren {
    fn with_children(self, kids: Vec<Element>) -> Element;
}

impl WithChildren for Element {
    fn with_children(mut self, kids: Vec<Element>) -> Element {
        self.children = kids.into_iter().map(Node::El).collect();
        self
    }
}

fn by_local<'a>(e: &'a Element, local: &str) -> Option<&'a Element> {
    e.elements().find(|c| c.local() == local)
}

fn by_local_mut<'a>(e: &'a mut Element, local: &str) -> Option<&'a mut Element> {
    e.elements_mut().find(|c| c.local() == local)
}

/// An attribute by its local name (`r:embed` under any prefix).
fn attr_local(e: &Element, local: &str) -> Option<String> {
    e.attrs
        .iter()
        .find(|(k, _)| k.contains(':') && xml::local_name(k) == local)
        .map(|(_, v)| xml::unescape(v))
}

/// `wp:inline` or `wp:anchor`, the drawing's only element.
fn frame(drawing: &Element) -> Option<&Element> {
    let mut els = drawing.elements();
    let f = els.next()?;
    (els.next().is_none() && matches!(f.local(), "inline" | "anchor")).then_some(f)
}

fn frame_mut(drawing: &mut Element) -> Option<&mut Element> {
    drawing
        .elements_mut()
        .find(|f| matches!(f.local(), "inline" | "anchor"))
}

/// The frame's one `pic:pic`.
fn pic_of(frame: &Element) -> Option<&Element> {
    let data = by_local(by_local(frame, "graphic")?, "graphicData")?;
    if data.get("uri").as_deref() != Some(PIC_URI) {
        return None;
    }
    let mut pics = data.elements();
    let p = pics.next()?;
    (pics.next().is_none() && p.local() == "pic").then_some(p)
}

/// A `w:drawing` or `w:object` the text shows as a picture: one picture of
/// the package (`a:blip r:embed`, or an object's `v:imagedata r:id`; not a
/// linked image), with its size.
pub(crate) fn shown(drawing: &Element) -> Option<Shown> {
    match drawing.local() {
        "drawing" => drawing_shown(drawing),
        "object" => object_shown(drawing),
        _ => None,
    }
}

fn drawing_shown(drawing: &Element) -> Option<Shown> {
    let f = frame(drawing)?;
    let pic = pic_of(f)?;
    let blip = by_local(by_local(pic, "blipFill")?, "blip")?;
    let rid = attr_local(blip, "embed").filter(|r| !r.is_empty())?;
    if attr_local(blip, "link").is_some() {
        return None;
    }
    let ext = by_local(f, "extent")?;
    let cx = ext
        .get("cx")?
        .trim()
        .parse::<i64>()
        .ok()
        .filter(|v| *v > 0)?;
    let cy = ext
        .get("cy")?
        .trim()
        .parse::<i64>()
        .ok()
        .filter(|v| *v > 0)?;
    let doc_pr = by_local(f, "docPr")?;
    Some(Shown {
        rid,
        cx,
        cy,
        alt: doc_pr.get("descr").unwrap_or_default(),
    })
}

fn object_shape(object: &Element) -> Option<&Element> {
    let mut shape = None;
    let mut shapetype = false;
    for n in &object.children {
        match n {
            Node::El(e) if e.local() == "shapetype" && !shapetype && shape.is_none() => {
                shapetype = true
            }
            Node::El(e) if e.local() == "shape" && shape.is_none() => shape = Some(e),
            n if xml::is_blank(n) => {}
            _ => return None,
        }
    }
    let shape = shape?;
    let mut kids = shape.children.iter().filter(|n| !xml::is_blank(n));
    match (kids.next(), kids.next()) {
        (Some(Node::El(d)), None) if d.local() == "imagedata" => Some(shape),
        _ => None,
    }
}

fn css_points(v: &str) -> Option<f64> {
    let v = v.trim();
    let split = v
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(v.len());
    let n = v[..split].parse::<f64>().ok()?;
    let per = match v[split..].trim() {
        "pt" => 1.0,
        "in" => 72.0,
        "cm" => 72.0 / 2.54,
        "mm" => 72.0 / 25.4,
        "pc" => 12.0,
        "px" | "" => 0.75,
        _ => return None,
    };
    Some(n * per).filter(|p| *p > 0.0)
}

fn style_decls(style: &str) -> impl Iterator<Item = (&str, &str)> {
    style.split(';').filter_map(|d| {
        let (k, v) = d.split_once(':')?;
        Some((k.trim(), v.trim()))
    })
}

fn style_size(style: &str) -> Option<(i64, i64)> {
    let get = |name: &str| {
        style_decls(style)
            .filter(|(k, _)| k.eq_ignore_ascii_case(name))
            .last()
            .and_then(|(_, v)| css_points(v))
            .map(|p| (p * EMU_PER_PT).round() as i64)
            .filter(|e| *e > 0)
    };
    Some((get("width")?, get("height")?))
}

fn with_style_size(style: &str, size: Option<(&str, &str)>) -> String {
    let mut out: Vec<String> = vec![];
    let mut placed = (false, false);
    for d in style.split(';') {
        let key = d
            .split_once(':')
            .map(|(k, _)| k.trim().to_ascii_lowercase());
        match (key.as_deref(), size) {
            (Some("width"), Some((w, _))) if !placed.0 => {
                placed.0 = true;
                out.push(format!("width:{w}"));
            }
            (Some("height"), Some((_, h))) if !placed.1 => {
                placed.1 = true;
                out.push(format!("height:{h}"));
            }
            (Some("width" | "height"), _) => {}
            _ if d.trim().is_empty() => {}
            _ => out.push(d.to_string()),
        }
    }
    if let Some((w, h)) = size {
        if !placed.0 {
            out.push(format!("width:{w}"));
        }
        if !placed.1 {
            out.push(format!("height:{h}"));
        }
    }
    out.join(";")
}

fn object_shown(object: &Element) -> Option<Shown> {
    let shape = object_shape(object)?;
    let data = by_local(shape, "imagedata")?;
    let rid = attr_local(data, "id").filter(|r| !r.is_empty())?;
    if attr_local(data, "href").is_some() || data.get("src").is_some() {
        return None;
    }
    let (cx, cy) = style_size(&shape.get("style")?)?;
    Some(Shown {
        rid,
        cx,
        cy,
        alt: shape.get("alt").unwrap_or_default(),
    })
}

fn object_locked(object: &Element) -> bool {
    let mut lock = None;
    object.walk(&mut |e| {
        if e.local() == "lock" {
            if let Some(v) = e.get("aspectratio") {
                lock = Some(matches!(v.as_str(), "t" | "true"));
            }
        }
    });
    if let Some(on) = lock {
        return on;
    }
    let has_type = object.elements().any(|e| e.local() == "shapetype");
    !has_type && object_shape(object).and_then(|s| s.get("type")).as_deref() == Some(PICTURE_FRAME)
}

/// Whether Word keeps the picture's aspect ratio (`noChangeAspect`, on its
/// frame or the picture itself).
fn locked(drawing: &Element) -> bool {
    if drawing.local() == "object" {
        return object_locked(drawing);
    }
    let mut on = false;
    drawing.walk(&mut |e| {
        if matches!(e.local(), "graphicFrameLocks" | "picLocks")
            && matches!(e.get("noChangeAspect").as_deref(), Some("1" | "true"))
        {
            on = true;
        }
    });
    on
}

/// A copy without what the text shows, so the wrap's fingerprint is the
/// picture's placement and look, not its image, size or alt text.
pub(crate) fn fingerprint_el(drawing: &Element) -> Element {
    let mut x = drawing.clone();
    if x.local() == "object" {
        x.walk_mut(&mut |e| match e.local() {
            "shape" => {
                e.remove_attr("alt");
                if let Some(style) = e.get("style") {
                    e.set("style", &with_style_size(&style, None));
                }
            }
            "imagedata" => {
                e.attrs
                    .retain(|(k, _)| !(k.contains(':') && xml::local_name(k) == "id"));
            }
            _ => {}
        });
        return x;
    }
    x.walk_mut(&mut |e| match e.local() {
        "extent" | "ext" if e.attr("cx").is_some() => {
            e.remove_attr("cx");
            e.remove_attr("cy");
        }
        "docPr" | "cNvPr" => {
            e.remove_attr("descr");
        }
        "blip" => {
            e.attrs.retain(|(k, _)| xml::local_name(k) != "embed");
        }
        _ => {}
    });
    x
}

/// The document part's image relationships: id → `src`.
pub(crate) fn images(parts: &[Part]) -> HashMap<String, String> {
    opc::rels_of(parts, DOC_PART)
        .into_iter()
        .filter(|r| r.ty.ends_with("/image") && !r.external)
        .filter_map(|r| {
            let part = opc::resolve_target(DOC_PART, &r.target);
            package::get(parts, &part)?;
            Some((r.id, src_of(&part)))
        })
        .collect()
}

/// A part's name as a picture's `src`: from the document's folder.
fn src_of(part: &str) -> String {
    opc::relative_target(DOC_PART, part)
}

/// A `src` as a part name.
fn part_of(src: &str) -> String {
    opc::resolve_target(DOC_PART, src)
}

/// Whether `(w, h)` in tenths of a point has the ratio `rw : rh`, within the
/// rounding of one decimal (either number may be the one computed).
fn keeps_ratio((w, h): (i64, i64), (rw, rh): (f64, f64)) -> bool {
    if rw <= 0.0 || rh <= 0.0 {
        return true;
    }
    let from_w = (w as f64 * rh / rw).round() as i64;
    let from_h = (h as f64 * rw / rh).round() as i64;
    (from_w - h).abs() <= 1 || (from_h - w).abs() <= 1
}

/// `(w, h)` with its height from its width at the ratio `rw : rh`.
fn with_ratio(w: i64, (rw, rh): (f64, f64)) -> (i64, i64) {
    (w, ((w as f64 * rh / rw).round() as i64).max(1))
}

/// A new picture's size in tenths of a point: its image's own, shrunk to
/// `room` (EMU) when wider, keeping its ratio.
pub(crate) fn default_size(info: &image::Info, room: Option<i64>) -> (i64, i64) {
    let (mut w, mut h) = info.natural_emu();
    if let Some(r) = room.filter(|r| *r > 0 && w > *r) {
        h = (h as f64 * r as f64 / w as f64).round() as i64;
        w = r;
    }
    (tenths(w).max(1), tenths(h).max(1))
}

// ---------------------------------------------------------------- the room a picture has

fn twips(e: &Element, k: &str) -> Option<i64> {
    e.get(k)?.trim().parse::<f64>().ok().map(|v| v as i64)
}

/// The text width of a section (`w:sectPr`), in twips: the page less its
/// margins and gutter, divided among equal columns.
fn section_width(sect: &Element) -> Option<i64> {
    let sz = by_local(sect, "pgSz")?;
    let w = twips(sz, "w:w")?;
    let (l, r, g) = by_local(sect, "pgMar").map_or((0, 0, 0), |m| {
        (
            twips(m, "w:left").unwrap_or(0),
            twips(m, "w:right").unwrap_or(0),
            twips(m, "w:gutter").unwrap_or(0),
        )
    });
    let mut text = w - l - r - g;
    if let Some(cols) = by_local(sect, "cols") {
        let n = twips(cols, "w:num").unwrap_or(1).max(1);
        if n > 1 && cols.get("w:equalWidth").as_deref() != Some("0") {
            let space = twips(cols, "w:space").unwrap_or(720);
            text = (text - space * (n - 1)) / n;
        }
    }
    (text > 0).then_some(text)
}

fn find_local<'a>(e: &'a Element, local: &str) -> Option<&'a Element> {
    let mut found = None;
    e.walk(&mut |x| {
        if found.is_none() && x.local() == local {
            found = Some(x);
        }
    });
    found
}

fn in_entry<T>(e: &Entry, f: impl Fn(&Element) -> Option<T>) -> Option<T> {
    e.xml.iter().find_map(|x| f(&xml::fragment(x)))
}

/// The width a picture written at `path` has to fill, in EMU: its table
/// cell's (`w:tcW` in twips, less the cell margins), else its section's.
pub(crate) fn room(entries: &[Entry], path: &Path) -> Option<i64> {
    let top = *path.first()?;
    if path.len() == 4 {
        let cell = [path[0], path[1], path[2]];
        let width = entries
            .iter()
            .filter(|e| e.kind == Kind::Tc && e.path == cell)
            .find_map(|e| {
                in_entry(e, |x| {
                    let w = find_local(x, "tcW")?;
                    (w.get("w:type").as_deref() == Some("dxa")).then(|| twips(w, "w:w"))?
                })
            });
        if let Some(w) = width {
            let margins = entries
                .iter()
                .filter(|e| e.kind == Kind::Tbl && e.path == [top])
                .find_map(|e| {
                    in_entry(e, |x| {
                        let m = find_local(x, "tblCellMar")?;
                        let side = |a: &str, b: &str| {
                            by_local(m, a)
                                .or_else(|| by_local(m, b))
                                .and_then(|s| twips(s, "w:w"))
                        };
                        Some(
                            side("left", "start").unwrap_or(CELL_MARGIN)
                                + side("right", "end").unwrap_or(CELL_MARGIN),
                        )
                    })
                })
                .unwrap_or(2 * CELL_MARGIN);
            if w > margins {
                return Some((w - margins) * 635);
            }
        }
    }
    let at_para = entries
        .iter()
        .filter(|e| e.kind == Kind::Ppr && e.path.len() == 1 && e.path[0] >= top)
        .filter_map(|e| {
            in_entry(e, |x| find_local(x, "sectPr").and_then(section_width)).map(|w| (e.path[0], w))
        })
        .min_by_key(|(b, _)| *b)
        .map(|(_, w)| w);
    let width = at_para.or_else(|| {
        entries
            .iter()
            .filter(|e| e.kind == Kind::Tail)
            .find_map(|e| in_entry(e, |x| find_local(x, "sectPr").and_then(section_width)))
    })?;
    Some(width * 635)
}

// ---------------------------------------------------------------- export

/// Every picture a write holds, resolved against the package before the
/// body is written: each `src` to a relationship of the document part, new
/// images to new parts.
pub struct Plan<'a> {
    parts: &'a [Part],
    files: &'a Files,
    /// `src` → relationship id.
    rid: HashMap<String, String>,
    /// Relationship id → `src`, for the package's images.
    src: HashMap<String, String>,
    added_rels: Vec<Rel>,
    added_parts: Vec<(String, Vec<u8>, &'static str)>,
    next_doc_pr: Cell<u64>,
    /// The namespaces `document.xml`'s root declares, by prefix.
    declared: BTreeSet<String>,
    charts: crate::chart::Charts<'a>,
}

/// What a write changes in the package beyond `document.xml`.
#[derive(Default)]
pub struct Changes {
    pub put: Vec<(String, Vec<u8>)>,
    pub remove: BTreeSet<String>,
}

fn is_image_part(parts: &[Part], name: &str) -> Option<image::Info> {
    package::get(parts, name).and_then(image::info)
}

/// The image a picture's `src` names, as a write finds it: a part of the
/// package, one the write adds, else the host's file of that exact name.
fn image_info(
    parts: &[Part],
    added: &[(String, Vec<u8>, &'static str)],
    files: &Files,
    src: &str,
) -> Option<image::Info> {
    is_image_part(parts, &part_of(src))
        .or_else(|| {
            added
                .iter()
                .find(|a| src_of(&a.0) == src)
                .and_then(|a| image::info(&a.1))
        })
        .or_else(|| files.get(src).and_then(|d| image::info(d)))
}

impl<'a> Plan<'a> {
    pub fn new(blocks: &[Block], rem: &'a Remainder, files: &'a Files) -> Result<Plan<'a>, String> {
        let parts = &rem.parts;
        let rels = opc::rels_of(parts, DOC_PART);
        let mut plan = Plan {
            parts,
            files,
            rid: HashMap::new(),
            src: HashMap::new(),
            added_rels: vec![],
            added_parts: vec![],
            next_doc_pr: Cell::new(max_doc_pr(rem) + 1),
            declared: rem.namespaces.iter().map(|(p, _)| p.clone()).collect(),
            charts: crate::chart::Charts::new(rem),
        };
        for r in rels
            .iter()
            .filter(|r| r.ty.ends_with("/image") && !r.external)
        {
            let src = src_of(&opc::resolve_target(DOC_PART, &r.target));
            plan.src.insert(r.id.clone(), src.clone());
            plan.rid.entry(src).or_insert_with(|| r.id.clone());
        }
        let mut taken: Vec<Rel> = rels;
        for src in sources(blocks) {
            if plan.rid.contains_key(&src) {
                continue;
            }
            let part = plan.part_for(&src)?;
            let id = opc::free_rel_id(&taken);
            let rel = Rel {
                id: id.clone(),
                ty: IMAGE_REL.into(),
                target: opc::relative_target(DOC_PART, &part),
                external: false,
            };
            taken.push(rel.clone());
            plan.added_rels.push(rel);
            plan.rid.insert(src.clone(), id.clone());
            plan.src.insert(id, src);
        }
        plan.charts.reserve(taken);
        Ok(plan)
    }

    pub(crate) fn tracked(mut self) -> Self {
        self.charts.tracked();
        self
    }

    fn doc_pr(&self) -> u64 {
        let id = self.next_doc_pr.get();
        self.next_doc_pr.set(id + 1);
        id
    }

    pub(crate) fn apply_chart(&self, stored: &str, c: &DocChart) -> Result<String, String> {
        self.charts.apply(stored, c)
    }

    pub(crate) fn new_chart(&self, c: &DocChart) -> Result<String, String> {
        self.charts.new_drawing(c, self.doc_pr())
    }

    /// The part a new `src` names: the package's own image, else the host's
    /// file (an image with the bytes of one the package has reuses that
    /// part, as Word does).
    fn part_for(&mut self, src: &str) -> Result<String, String> {
        let own = part_of(src);
        if is_image_part(self.parts, &own).is_some() {
            return Ok(own);
        }
        if let Some((name, _, _)) = self.added_parts.iter().find(|(n, _, _)| src_of(n) == src) {
            return Ok(name.clone());
        }
        let Some(data) = self.files.get(src) else {
            return Err(format!("the picture ![…]({src}) names an image that is neither one of this file's (such as media/image1.png, as another picture shows it) nor a file handed to this write: a picture from a file needs the host to hand over the image"));
        };
        let info = image::info(data)
            .ok_or_else(|| format!("{src} is not a PNG, JPEG, GIF or BMP image"))?;
        if let Some(p) = self
            .parts
            .iter()
            .find(|p| p.name.starts_with("word/media/") && p.data == *data)
        {
            return Ok(p.name.clone());
        }
        let name = self.next_media(info.ext);
        self.added_parts
            .push((name.clone(), data.clone(), info.content_type));
        Ok(name)
    }

    fn next_media(&self, ext: &str) -> String {
        let base = "word/media/image";
        let n = self
            .parts
            .iter()
            .map(|p| p.name.as_str())
            .chain(self.added_parts.iter().map(|a| a.0.as_str()))
            .filter_map(|p| p.strip_prefix(base)?.split('.').next()?.parse::<u32>().ok())
            .max()
            .unwrap_or(0);
        format!("{base}{}.{ext}", n + 1)
    }

    /// The image of `src`: its bytes' type and size.
    fn info(&self, src: &str) -> Option<image::Info> {
        image_info(self.parts, &self.added_parts, self.files, src)
    }

    fn rid_of(&self, src: &str) -> Result<&str, String> {
        self.rid
            .get(src)
            .map(String::as_str)
            .ok_or_else(|| format!("the picture ![…]({src}) has no image"))
    }

    /// A kept picture's XML with the text's image, size and alt text.
    pub(crate) fn apply(&self, stored: &str, pic: &Picture) -> Result<String, String> {
        let mut el = xml::fragment(stored);
        let sh = shown(&el)
            .ok_or_else(|| "a picture's drawing no longer holds a picture".to_string())?;
        let old_src = self.src.get(&sh.rid).cloned();
        let new_src = old_src.as_deref() != Some(pic.src.as_str());
        let shown_size = (tenths(sh.cx), tenths(sh.cy));
        let want = pic.size.unwrap_or(shown_size);
        let resize = want != shown_size;
        let realt = pic.alt != sh.alt;
        if !new_src && !resize && !realt {
            return Ok(stored.to_string());
        }
        if resize && locked(&el) {
            let stored_ratio = (sh.cx as f64, sh.cy as f64);
            let image_ratio = if new_src {
                self.info(&pic.src)
                    .map(|i| (i.width as f64, i.height as f64))
            } else {
                None
            };
            if !keeps_ratio(want, stored_ratio)
                && !image_ratio.is_some_and(|r| keeps_ratio(want, r))
            {
                let fix = Picture {
                    size: Some(with_ratio(want.0, image_ratio.unwrap_or(stored_ratio))),
                    ..pic.clone()
                };
                return Err(format!(
                    "this picture keeps its aspect ratio, as Word does: {} (its size as it stands is {}); scale both numbers by the same factor",
                    picture_text(&fix),
                    Picture::length_text(shown_size.0) + " × " + &Picture::length_text(shown_size.1)
                ));
            }
        }
        if el.local() == "object" {
            let rid = if new_src {
                Some(self.rid_of(&pic.src)?.to_string())
            } else {
                None
            };
            write_object(
                &mut el,
                resize.then_some(want),
                realt.then_some(pic.alt.as_str()),
                rid.as_deref(),
            )?;
            return Ok(el.to_xml());
        }
        let f = frame_mut(&mut el).ok_or_else(|| "a picture's drawing has no frame".to_string())?;
        if resize {
            let (cx, cy) = (want.0 * EMU_PER_TENTH, want.1 * EMU_PER_TENTH);
            if let Some(ext) = by_local_mut(f, "extent") {
                ext.set("cx", &cx.to_string());
                ext.set("cy", &cy.to_string());
            }
            f.walk_mut(&mut |e| {
                if e.local() == "xfrm" {
                    if let Some(ext) = by_local_mut(e, "ext") {
                        ext.set("cx", &cx.to_string());
                        ext.set("cy", &cy.to_string());
                    }
                }
            });
        }
        if realt {
            f.walk_mut(&mut |e| match e.local() {
                "docPr" => set_alt(e, &pic.alt),
                "cNvPr" if e.attr("descr").is_some() => set_alt(e, &pic.alt),
                _ => {}
            });
        }
        if new_src {
            let rid = self.rid_of(&pic.src)?.to_string();
            f.walk_mut(&mut |e| {
                if e.local() == "blip" {
                    if let Some(k) = e
                        .attrs
                        .iter()
                        .position(|(k, _)| k.contains(':') && xml::local_name(k) == "embed")
                    {
                        e.attrs[k].1 = xml::escape_attr(&rid);
                    }
                    drop_svg(e);
                }
            });
        }
        Ok(el.to_xml())
    }

    /// A new inline picture, as Word inserts one at the cursor.
    pub(crate) fn new_drawing(&self, pic: &Picture, room: Option<i64>) -> Result<String, String> {
        let rid = self.rid_of(&pic.src)?.to_string();
        let info = self.info(&pic.src);
        let size = match (pic.size, info) {
            (Some(s), Some(i)) => {
                let r = (i.width as f64, i.height as f64);
                if !keeps_ratio(s, r) {
                    let fix = Picture {
                        size: Some(with_ratio(s.0, r)),
                        ..pic.clone()
                    };
                    return Err(format!(
                        "a new picture keeps its image's ratio ({} × {} pixels): {}; scale both numbers by the same factor",
                        i.width,
                        i.height,
                        picture_text(&fix)
                    ));
                }
                s
            }
            (Some(s), None) => s,
            (None, Some(i)) => default_size(&i, room),
            (None, None) => return Err(format!("the image of ![…]({}) cannot be read", pic.src)),
        };
        let (cx, cy) = (size.0 * EMU_PER_TENTH, size.1 * EMU_PER_TENTH);
        let id = self.doc_pr();
        let name = format!("Picture {id}");
        let file = pic.src.rsplit('/').next().unwrap_or(&pic.src).to_string();
        let mut doc_pr = Element::new("wp:docPr")
            .with_attr("id", &id.to_string())
            .with_attr("name", &name);
        if !pic.alt.is_empty() {
            set_alt(&mut doc_pr, &pic.alt);
        }
        let mut inline = Element::new("wp:inline")
            .with_attr("distT", "0")
            .with_attr("distB", "0")
            .with_attr("distL", "0")
            .with_attr("distR", "0");
        if !self.declared.contains("wp") {
            inline = inline.with_attr("xmlns:wp", WP_NS);
        }
        if !self.declared.contains("r") {
            inline = inline.with_attr("xmlns:r", R_NS);
        }
        let ext = |name: &str| {
            Element::new(name)
                .with_attr("cx", &cx.to_string())
                .with_attr("cy", &cy.to_string())
        };
        let pic_el = Element::new("pic:pic")
            .with_attr("xmlns:pic", PIC_URI)
            .with_children(vec![
                Element::new("pic:nvPicPr").with_children(vec![
                    Element::new("pic:cNvPr")
                        .with_attr("id", &id.to_string())
                        .with_attr("name", &file),
                    Element::new("pic:cNvPicPr"),
                ]),
                Element::new("pic:blipFill").with_children(vec![
                    Element::new("a:blip").with_attr("r:embed", &rid),
                    Element::new("a:stretch").with_children(vec![Element::new("a:fillRect")]),
                ]),
                Element::new("pic:spPr").with_children(vec![
                    Element::new("a:xfrm").with_children(vec![
                        Element::new("a:off")
                            .with_attr("x", "0")
                            .with_attr("y", "0"),
                        ext("a:ext"),
                    ]),
                    Element::new("a:prstGeom")
                        .with_attr("prst", "rect")
                        .with_children(vec![Element::new("a:avLst")]),
                ]),
            ]);
        let inline = inline.with_children(vec![
            ext("wp:extent"),
            Element::new("wp:effectExtent")
                .with_attr("l", "0")
                .with_attr("t", "0")
                .with_attr("r", "0")
                .with_attr("b", "0"),
            doc_pr,
            Element::new("wp:cNvGraphicFramePr").with_children(vec![Element::new(
                "a:graphicFrameLocks",
            )
            .with_attr("xmlns:a", A_NS)
            .with_attr("noChangeAspect", "1")]),
            Element::new("a:graphic")
                .with_attr("xmlns:a", A_NS)
                .with_children(vec![Element::new("a:graphicData")
                    .with_attr("uri", PIC_URI)
                    .with_children(vec![pic_el])]),
        ]);
        Ok(Element::new("w:drawing")
            .with_children(vec![inline])
            .to_xml())
    }

    /// The package's changes once `document` is written: new relationships
    /// and image parts, and the images whose last picture was deleted
    /// (`removable`, those the document's pictures showed at import), as
    /// Word drops them on save.
    pub fn changes(&self, document: &[u8], removable: &[String]) -> Result<Changes, String> {
        let mut out = Changes::default();
        out.put.extend(self.charts.edited());
        let used = used_rel_ids(document);
        let gone: BTreeSet<String> = removable
            .iter()
            .filter(|id| !used.contains(*id))
            .cloned()
            .collect();
        let charts = self.charts.added(&used);
        let added: Vec<&Rel> = self
            .added_rels
            .iter()
            .filter(|r| used.contains(&r.id))
            .chain(charts.iter().map(|c| &c.0))
            .collect();
        if gone.is_empty() && added.is_empty() {
            return Ok(out);
        }
        let rels_name = opc::rels_part(DOC_PART);
        let mut d = match package::get(self.parts, &rels_name) {
            Some(data) => xml::parse(data).map_err(|e| format!("{rels_name}: {e}"))?,
            None => xml::Doc {
                prolog: "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n".into(),
                root: Element::new("Relationships").with_attr("xmlns", opc::RELS_NS),
                epilog: String::new(),
            },
        };
        let mut dropped_targets = vec![];
        d.root.children.retain(|n| match n {
            Node::El(e) if e.local() == "Relationship" => {
                let id = e.get("Id").unwrap_or_default();
                if gone.contains(&id) {
                    dropped_targets.push(opc::resolve_target(
                        DOC_PART,
                        &e.get("Target").unwrap_or_default(),
                    ));
                    false
                } else {
                    true
                }
            }
            _ => true,
        });
        for r in &added {
            d.root.children.push(Node::El(
                Element::new("Relationship")
                    .with_attr("Id", &r.id)
                    .with_attr("Type", &r.ty)
                    .with_attr("Target", &r.target),
            ));
        }
        let new_rels = xml::write_doc(&d);
        let mut parts: Vec<Part> = self.parts.to_vec();
        for p in &mut parts {
            if p.name == rels_name {
                p.data = new_rels.clone();
            }
        }
        let mut new_parts: Vec<&(String, Vec<u8>, &'static str)> = self
            .added_parts
            .iter()
            .filter(|a| {
                added
                    .iter()
                    .any(|r| opc::resolve_target(DOC_PART, &r.target) == a.0)
            })
            .collect();
        new_parts.extend(charts.iter().flat_map(|c| c.1.iter()));
        for (name, data, _) in &new_parts {
            out.put.push((name.clone(), data.clone()));
        }
        out.put.push((rels_name.clone(), new_rels));
        let mut removed: BTreeSet<String> = BTreeSet::new();
        let targeted = all_targets(&parts, &removed);
        for t in dropped_targets {
            if !targeted.contains(&t) && package::get(self.parts, &t).is_some() {
                removed.insert(t);
            }
        }
        let mut below: Vec<String> = vec![];
        for r in removed.clone() {
            let own = opc::rels_part(&r);
            if let Some(data) = package::get(self.parts, &own) {
                below.extend(
                    opc::parse_rels(data)
                        .into_iter()
                        .filter(|x| !x.external)
                        .map(|x| opc::resolve_target(&r, &x.target)),
                );
                removed.insert(own);
            }
        }
        let targeted = all_targets(&parts, &removed);
        for t in below {
            if !targeted.contains(&t) && package::get(self.parts, &t).is_some() {
                removed.insert(t);
            }
        }
        out.remove = removed;
        let defaults: Vec<(&str, &str)> = new_parts
            .iter()
            .filter(|a| !is_override(a.2))
            .map(|a| (a.0.as_str(), a.2))
            .collect();
        let overrides: Vec<(&str, &str)> = new_parts
            .iter()
            .filter(|a| is_override(a.2))
            .map(|a| (a.0.as_str(), a.2))
            .collect();
        if let Some(ct) = content_types(self.parts, &out.remove, &defaults, &overrides)? {
            out.put.push((opc::CT_PART.into(), ct));
        }
        Ok(out)
    }
}

fn is_override(ct: &str) -> bool {
    matches!(
        ct,
        chart_parts::CT_CHART | chart_parts::CT_STYLE | chart_parts::CT_COLORS
    )
}

/// `descr`, a line break written `&#10;` so it survives attribute
/// normalisation.
fn set_alt(e: &mut Element, alt: &str) {
    set_text_attr(e, "descr", alt);
}

fn set_text_attr(e: &mut Element, name: &str, text: &str) {
    if text.is_empty() {
        e.remove_attr(name);
        return;
    }
    let raw = xml::escape_attr(text)
        .replace('\n', "&#10;")
        .replace('\r', "&#13;")
        .replace('\t', "&#9;");
    match e.attrs.iter_mut().find(|a| a.0 == name) {
        Some(a) => a.1 = raw,
        None => e.attrs.push((name.into(), raw)),
    }
}

fn write_object(
    object: &mut Element,
    size: Option<(i64, i64)>,
    alt: Option<&str>,
    rid: Option<&str>,
) -> Result<(), String> {
    let shape = object
        .elements_mut()
        .find(|e| e.local() == "shape")
        .ok_or_else(|| "an object's preview no longer holds a picture".to_string())?;
    if let Some((w, h)) = size {
        let style = shape.get("style").unwrap_or_default();
        let (w, h) = (Picture::length_text(w), Picture::length_text(h));
        shape.set("style", &with_style_size(&style, Some((&w, &h))));
    }
    if let Some(alt) = alt {
        set_text_attr(shape, "alt", alt);
    }
    if let Some(rid) = rid {
        let data = by_local_mut(shape, "imagedata")
            .ok_or_else(|| "an object's preview has no image".to_string())?;
        if let Some(k) = data
            .attrs
            .iter()
            .position(|(k, _)| k.contains(':') && xml::local_name(k) == "id")
        {
            data.attrs[k].1 = xml::escape_attr(rid);
        }
    }
    Ok(())
}

/// An SVG image whose fallback was replaced is dropped with it.
fn drop_svg(blip: &mut Element) {
    let Some(list) = by_local_mut(blip, "extLst") else {
        return;
    };
    list.children
        .retain(|n| !matches!(n, Node::El(e) if e.get("uri").as_deref() == Some(SVG_EXT)));
    if !list.has_elements() {
        blip.children
            .retain(|n| !matches!(n, Node::El(e) if e.local() == "extLst"));
    }
}

/// Every `src` the blocks' pictures name, in order.
fn sources(blocks: &[Block]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut take = |i: &Inline| {
        for u in &i.units {
            if let Atom::Picture(p) = &u.atom {
                if !out.contains(&p.src) {
                    out.push(p.src.clone());
                }
            }
        }
    };
    for b in blocks {
        match b {
            Block::Para(p) => take(&p.content),
            Block::Table(t) => {
                for row in &t.rows {
                    for c in row {
                        if let TextCell::Text(ps) = c {
                            for p in ps {
                                take(&p.content);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// The largest `wp:docPr id` the document holds, so a new picture's is new.
fn max_doc_pr(rem: &Remainder) -> u64 {
    let mut max = 0;
    let mut scan = |s: &str| {
        let mut rest = s;
        while let Some(k) = rest.find("docPr ") {
            rest = &rest[k + 6..];
            let tag = &rest[..rest.find('>').unwrap_or(rest.len())];
            if let Some(i) = tag
                .find(" id=\"")
                .map(|i| i + 5)
                .or_else(|| tag.starts_with("id=\"").then_some(4))
            {
                let n: String = tag[i..].chars().take_while(char::is_ascii_digit).collect();
                max = max.max(n.parse::<u64>().unwrap_or(0));
            }
        }
    };
    for e in &rem.entries {
        for x in &e.xml {
            scan(x);
        }
    }
    for p in rem
        .parts
        .iter()
        .filter(|p| p.name.starts_with("word/") && p.name.ends_with(".xml"))
    {
        scan(&String::from_utf8_lossy(&p.data));
    }
    max.min(u32::MAX as u64 - 1000)
}

/// The relationship ids `document` refers to (`r:embed`, `r:id`, …).
fn used_rel_ids(document: &[u8]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Ok(d) = xml::parse(document) else {
        return out;
    };
    let prefixes: BTreeSet<String> = {
        let mut s = BTreeSet::new();
        d.root.walk(&mut |e| {
            for (k, v) in &e.attrs {
                if let Some(p) = k.strip_prefix("xmlns:") {
                    if xml::unescape(v) == R_NS {
                        s.insert(p.to_string());
                    }
                }
            }
        });
        s
    };
    d.root.walk(&mut |e| {
        for (k, v) in &e.attrs {
            if let Some((p, _)) = k.split_once(':') {
                if prefixes.contains(p) {
                    out.insert(xml::unescape(v));
                }
            }
        }
    });
    out
}

/// Every part some relationship of the package points at.
fn all_targets(parts: &[Part], skip: &BTreeSet<String>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for p in parts
        .iter()
        .filter(|p| p.name.ends_with(".rels") && !skip.contains(&p.name))
    {
        let Some(source) = opc::source_of_rels(&p.name) else {
            continue;
        };
        for r in opc::parse_rels(&p.data).into_iter().filter(|r| !r.external) {
            out.insert(opc::resolve_target(&source, &r.target));
        }
    }
    out
}

/// `[Content_Types].xml` with the overrides of `gone` removed and a
/// `Default` for each new image's extension it lacks; `None` when unchanged.
fn content_types(
    parts: &[Part],
    gone: &BTreeSet<String>,
    added: &[(&str, &str)],
    overrides: &[(&str, &str)],
) -> Result<Option<Vec<u8>>, String> {
    let Some(data) = package::get(parts, opc::CT_PART) else {
        return Ok(None);
    };
    let mut d = xml::parse(data).map_err(|e| format!("{}: {e}", opc::CT_PART))?;
    let n = d.root.children.len();
    d.root.children.retain(|c| {
        !matches!(c, Node::El(e) if e.local() == "Override"
            && e.get("PartName").is_some_and(|p| gone.contains(p.trim_start_matches('/'))))
    });
    let mut changed = d.root.children.len() != n;
    for (name, ct) in added {
        let ext = name
            .rsplit('.')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let has = d.root.elements().any(|e| {
            (e.local() == "Default"
                && e.get("Extension")
                    .is_some_and(|x| x.to_ascii_lowercase() == ext))
                || (e.local() == "Override"
                    && e.get("PartName").as_deref() == Some(format!("/{name}").as_str()))
        });
        if !has {
            let at = d
                .root
                .children
                .iter()
                .position(|c| matches!(c, Node::El(e) if e.local() == "Override"))
                .unwrap_or(d.root.children.len());
            d.root.children.insert(
                at,
                Node::El(
                    Element::new("Default")
                        .with_attr("Extension", &ext)
                        .with_attr("ContentType", ct),
                ),
            );
            changed = true;
        }
    }
    for (name, ct) in overrides {
        let path = format!("/{name}");
        let has = d.root.elements().any(|e| {
            e.local() == "Override" && e.get("PartName").as_deref() == Some(path.as_str())
        });
        if !has {
            d.root.children.push(Node::El(
                Element::new("Override")
                    .with_attr("PartName", &path)
                    .with_attr("ContentType", ct),
            ));
            changed = true;
        }
    }
    Ok(changed.then(|| xml::write_doc(&d)))
}

/// A new picture's size where the text leaves it out (§5.2, decision 5):
/// its image's own, shrunk to the width it lands in. Its image is found as
/// the write finds it: the package's, else the host's file in `files`.
pub(crate) fn complete_sizes(blocks: &mut [Block], rem: &Remainder, files: &Files) {
    let kept: Vec<(Path, usize, i64, i64)> = rem
        .entries
        .iter()
        .filter(|e| e.kind == Kind::Wrap && e.meta.tag == hanji_core::place::PICTURE)
        .filter_map(|e| {
            let sh = shown(&xml::fragment(e.xml.first()?))?;
            Some((e.path.clone(), e.start?, sh.cx, sh.cy))
        })
        .collect();
    let fill = |path: Path, inl: &mut Inline| {
        for (c, u) in inl.units.iter_mut().enumerate() {
            let Atom::Picture(p) = &mut u.atom else {
                continue;
            };
            if p.size.is_some() {
                continue;
            }
            if let Some(k) = kept.iter().find(|k| k.0 == path && k.1 == c) {
                p.size = Some((tenths(k.2), tenths(k.3)));
                continue;
            }
            if let Some(i) = image_info(&rem.parts, &[], files, &p.src) {
                p.size = Some(default_size(&i, room(&rem.entries, &path)));
            }
        }
    };
    for (bi, b) in blocks.iter_mut().enumerate() {
        match b {
            Block::Para(p) => fill(vec![bi], &mut p.content),
            Block::Table(t) => {
                for (ri, row) in t.rows.iter_mut().enumerate() {
                    for (ci, c) in row.iter_mut().enumerate() {
                        if let TextCell::Text(ps) = c {
                            for (pi, p) in ps.iter_mut().enumerate() {
                                fill(vec![bi, ri, ci, pi], &mut p.content);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratio_within_one_decimal() {
        assert!(keeps_ratio((2000, 1000), (2.0, 1.0)));
        assert!(keeps_ratio((1134, 567), (1_440_180.0, 720_090.0)));
        assert!(keeps_ratio((3400, 2267), (1500.0, 1000.0)));
        assert!(!keeps_ratio((2000, 2000), (2.0, 1.0)));
        assert_eq!(with_ratio(2000, (2.0, 1.0)), (2000, 1000));
    }
}
