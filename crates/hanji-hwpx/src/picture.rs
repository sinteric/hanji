//! HWPX pictures the text shows (DESIGN.md §5.2): an `hp:pic` that shows
//! one image of the package (`hc:img binaryItemIDRef`), as a character or
//! floating, is `![alt](src){width=… height=…}` where it is anchored. Its
//! XML stays in a wrap; a changed image, size or alternative text is
//! written into its own XML only, as Hancom writes them (probe H1: `hp:sz`
//! as given, the scale `sz / orgSz` to six decimals, `hp:curSz` as `orgSz ×
//! scale` cut to a whole number, `rotationInfo`'s centre half of it). A
//! new picture is a character (글자처럼 취급), as 6 of the corpus's 9 are.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use hanji_core::{Block, Entry, Kind, Part, Path, Remainder};
use hanji_format::serialize::picture_text;
use hanji_format::{Atom, Cell as TextCell, Inline, Picture};
use hanji_package::xml::{self, Element, Node};
use hanji_package::{image, package};

use crate::owpml::CONTENT_PART;

/// Files the host hands the write, by the name a picture's `src` gives them.
pub type Files = BTreeMap<String, Vec<u8>>;

/// HWPUNIT per inch.
const HWP_PER_INCH: f64 = 7200.0;

/// What the text shows of a picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shown {
    /// The manifest item of its image.
    pub item: String,
    /// `hp:sz`, in HWPUNIT.
    pub w: i64,
    pub h: i64,
    pub alt: String,
}

/// HWPUNIT → tenths of a point, rounded (1 pt = 100 HWPUNIT).
pub(crate) fn tenths(hwp: i64) -> i64 {
    (hwp as f64 / 10.0).round() as i64
}

fn num(e: &Element, k: &str) -> Option<i64> {
    e.get(k)?.trim().parse::<f64>().ok().map(|v| v as i64)
}

/// The text of `hp:shapeComment`, as stored.
fn comment(pic: &Element) -> String {
    pic.child("hp:shapeComment")
        .map(|c| {
            c.children
                .iter()
                .filter_map(|n| match n {
                    Node::Text(t) => Some(xml::unescape(t)),
                    Node::CData(t) => Some(t.clone()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// An `hp:pic` the text shows: an image of the package, with its size.
pub(crate) fn shown(pic: &Element) -> Option<Shown> {
    if !pic.is("hp:pic") {
        return None;
    }
    let item = pic
        .child("hc:img")?
        .get("binaryItemIDRef")
        .filter(|r| !r.is_empty())?;
    let sz = pic.child("hp:sz")?;
    let (w, h) = (num(sz, "width")?, num(sz, "height")?);
    (w > 0 && h > 0).then(|| Shown {
        item,
        w,
        h,
        alt: comment(pic),
    })
}

/// A copy without what the text shows, so the wrap's fingerprint is the
/// picture's placement and look, not its image, size or alt text.
pub(crate) fn fingerprint_el(pic: &Element) -> Element {
    let mut x = pic.clone();
    x.children.retain(|n| {
        !matches!(n, Node::El(e) if matches!(e.name.as_str(),
            "hp:shapeComment" | "hp:sz" | "hp:curSz" | "hp:orgSz" | "hp:renderingInfo"
            | "hp:rotationInfo" | "hp:imgRect" | "hp:imgClip" | "hp:imgDim" | "hc:img"))
    });
    x
}

/// The manifest's items that are images of the package: id → `src` (its
/// `href`, `BinData/image1.png`).
pub(crate) fn images(parts: &[Part]) -> HashMap<String, String> {
    let Some(d) = package::get(parts, CONTENT_PART).and_then(|d| xml::parse(d).ok()) else {
        return HashMap::new();
    };
    let mut out = HashMap::new();
    d.root.walk(&mut |e| {
        if e.local() == "item" {
            if let (Some(id), Some(href)) = (e.get("id"), e.get("href")) {
                if package::get(parts, &href).is_some_and(|d| image::info(d).is_some()) {
                    out.insert(id, href);
                }
            }
        }
    });
    out
}

/// The image a picture's `src` names, as a write finds it: an image of the
/// package (`package`, as [`images`] gives them), else the host's file of
/// that exact name.
fn image_info(
    parts: &[Part],
    package: &HashMap<String, String>,
    files: &Files,
    src: &str,
) -> Option<image::Info> {
    if package.values().any(|s| s == src) {
        package::get(parts, src).and_then(image::info)
    } else {
        files.get(src).and_then(|d| image::info(d))
    }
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

/// An image's own size in HWPUNIT, at its stored resolution or else 96
/// pixels per inch (Hancom's, probe H2), in Hancom's steps of 60 HWPUNIT
/// (`orgSz` of the corpus: 579 × 338 px at 96 dpi is 43440 × 25380, 1080 ×
/// 1350 px is 81000 × 101280).
fn natural(info: &image::Info) -> (i64, i64) {
    let (dx, dy) = info
        .dpi
        .filter(|(x, y)| *x >= 1.0 && *y >= 1.0)
        .unwrap_or((image::DEFAULT_DPI, image::DEFAULT_DPI));
    let step =
        |px: u32, dpi: f64| ((px as f64 * HWP_PER_INCH / dpi / 60.0).round() as i64).max(1) * 60;
    (step(info.width, dx), step(info.height, dy))
}

/// A new picture's size in tenths of a point: its image's own, shrunk to
/// `room` (HWPUNIT) when wider, keeping its ratio.
pub(crate) fn default_size(info: &image::Info, room: Option<i64>) -> (i64, i64) {
    let (mut w, mut h) = natural(info);
    if let Some(r) = room.filter(|r| *r > 0 && w > *r) {
        h = (h as f64 * r as f64 / w as f64).round() as i64;
        w = r;
    }
    (tenths(w).max(1), tenths(h).max(1))
}

/// The scale Hancom writes: `sz / orgSz`, six decimals.
fn scale(sz: i64, org: i64) -> f64 {
    if org <= 0 {
        return 1.0;
    }
    (sz as f64 / org as f64 * 1e6).round() / 1e6
}

fn scale_text(s: f64) -> String {
    let t = format!("{s:.6}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t.is_empty() {
        "0".into()
    } else {
        t.to_string()
    }
}

/// `hp:sz`, `hp:curSz`, the scale and the rotation centre for a size
/// `(w, h)` in HWPUNIT, as Hancom writes them (probe H1).
fn set_size(pic: &mut Element, w: i64, h: i64) {
    let org = pic
        .child("hp:orgSz")
        .map(|o| (num(o, "width").unwrap_or(w), num(o, "height").unwrap_or(h)))
        .unwrap_or((w, h));
    let (sx, sy) = (scale(w, org.0), scale(h, org.1));
    let (cw, ch) = (
        (org.0 as f64 * sx).trunc() as i64,
        (org.1 as f64 * sy).trunc() as i64,
    );
    if let Some(sz) = pic.child_mut("hp:sz") {
        sz.set("width", &w.to_string());
        sz.set("height", &h.to_string());
    }
    if let Some(c) = pic.child_mut("hp:curSz") {
        c.set("width", &cw.to_string());
        c.set("height", &ch.to_string());
    }
    if let Some(r) = pic.child_mut("hp:rotationInfo") {
        r.set("centerX", &((cw as f64 / 2.0).round() as i64).to_string());
        r.set("centerY", &((ch as f64 / 2.0).round() as i64).to_string());
    }
    if let Some(m) = pic
        .child_mut("hp:renderingInfo")
        .and_then(|r| r.child_mut("hc:scaMatrix"))
    {
        m.set("e1", &scale_text(sx));
        m.set("e5", &scale_text(sy));
    }
}

/// `orgSz`, the image's rectangle, clip and size for a new image of
/// `(w, h)` HWPUNIT.
fn set_original(pic: &mut Element, (w, h): (i64, i64)) {
    let (ws, hs) = (w.to_string(), h.to_string());
    if let Some(o) = pic.child_mut("hp:orgSz") {
        o.set("width", &ws);
        o.set("height", &hs);
    }
    if let Some(r) = pic.child_mut("hp:imgRect") {
        for (k, x, y) in [
            ("hc:pt0", "0", "0"),
            ("hc:pt1", ws.as_str(), "0"),
            ("hc:pt2", ws.as_str(), hs.as_str()),
            ("hc:pt3", "0", hs.as_str()),
        ] {
            if let Some(p) = r.child_mut(k) {
                p.set("x", x);
                p.set("y", y);
            }
        }
    }
    if let Some(c) = pic.child_mut("hp:imgClip") {
        c.set("left", "0");
        c.set("top", "0");
        c.set("right", &ws);
        c.set("bottom", &hs);
    }
    if let Some(d) = pic.child_mut("hp:imgDim") {
        d.set("dimwidth", &ws);
        d.set("dimheight", &hs);
    }
}

/// `hp:shapeComment` holding `alt` (removed when empty).
fn set_comment(pic: &mut Element, alt: &str) {
    if alt.is_empty() {
        pic.children
            .retain(|n| !matches!(n, Node::El(e) if e.is("hp:shapeComment")));
        return;
    }
    let body = vec![Node::Text(xml::escape_text(alt).replace('\r', "&#13;"))];
    match pic.child_mut("hp:shapeComment") {
        Some(c) => c.children = body,
        None => {
            let mut c = Element::new("hp:shapeComment");
            c.children = body;
            pic.children.push(Node::El(c));
        }
    }
}

// ---------------------------------------------------------------- the room a picture has

/// The first element of `entry`'s fragments named `name`.
fn piece(entry: &Entry, name: &str) -> Option<Element> {
    entry
        .xml
        .iter()
        .map(|x| xml::fragment(x))
        .find(|e| e.is(name))
}

/// The width a picture written at `path` has to fill, in HWPUNIT: its
/// table cell's (`hp:cellSz` less the cell's margins: its own when
/// `hasMargin`, else the table's `hp:inMargin`), else its section's text
/// width.
pub(crate) fn room(
    entries: &[Entry],
    path: &[usize],
    section_width: &dyn Fn(usize) -> Option<i64>,
) -> Option<i64> {
    let top = *path.first()?;
    if path.len() == 4 {
        let cell = [path[0], path[1], path[2]];
        let tc = entries
            .iter()
            .find(|e| e.kind == Kind::Tc && e.path == cell);
        let tbl = entries
            .iter()
            .find(|e| e.kind == Kind::Tbl && e.path == [top] && e.meta.tag.is_empty());
        let sides = |m: Option<Element>| {
            m.map_or(0, |m| {
                num(&m, "left").unwrap_or(0) + num(&m, "right").unwrap_or(0)
            })
        };
        let w = tc.and_then(|tc| {
            let w = num(&piece(tc, "hp:cellSz")?, "width")?;
            let own =
                piece(tc, "hp:tc").is_some_and(|t| t.get("hasMargin").as_deref() == Some("1"));
            let margin = if own {
                sides(piece(tc, "hp:cellMargin"))
            } else {
                sides(tbl.and_then(|t| piece(t, "hp:inMargin")))
            };
            Some(w - margin)
        });
        if let Some(w) = w.filter(|w| *w > 0) {
            return Some(w);
        }
    }
    let section = entries
        .iter()
        .filter(|e| {
            e.kind == Kind::Bmarker
                && e.meta.tag == "hwpx:section"
                && e.path.first().is_some_and(|b| *b <= top)
        })
        .max_by_key(|e| (e.path.first().copied(), e.seq))
        .and_then(|e| e.meta.aux.first()?.parse::<usize>().ok())
        .unwrap_or(0);
    section_width(section)
}

// ---------------------------------------------------------------- export

/// Every picture a write holds, resolved against the package before the
/// sections are written: each `src` to a manifest item, new images to new
/// `BinData` parts and items.
pub struct Plan<'a> {
    parts: &'a [Part],
    files: &'a Files,
    /// The package's images: manifest item id → `src`.
    package: HashMap<String, String>,
    /// `src` → manifest item id.
    item: HashMap<String, String>,
    /// Manifest item id → `src`.
    src: HashMap<String, String>,
    /// New images: (part, bytes, item id, media type).
    added: Vec<(String, Vec<u8>, String, &'static str)>,
    next_id: Cell<u64>,
    next_z: Cell<u64>,
}

/// What a write changes in the package beyond the sections.
#[derive(Default)]
pub struct Changes {
    pub put: Vec<(String, Vec<u8>, bool)>,
    pub remove: BTreeSet<String>,
}

/// Hancom's media type and extension for an image.
fn hancom_type(info: &image::Info) -> (&'static str, &'static str) {
    match info.ext {
        "jpeg" => ("jpg", "image/jpg"),
        "png" => ("png", "image/png"),
        "gif" => ("gif", "image/gif"),
        _ => ("bmp", "image/bmp"),
    }
}

impl<'a> Plan<'a> {
    pub fn new(blocks: &[Block], rem: &'a Remainder, files: &'a Files) -> Result<Plan<'a>, String> {
        let parts = &rem.parts;
        let mut plan = Plan {
            parts,
            files,
            package: images(parts),
            item: HashMap::new(),
            src: HashMap::new(),
            added: vec![],
            next_id: Cell::new(0),
            next_z: Cell::new(0),
        };
        let mut ids: BTreeSet<String> = BTreeSet::new();
        if let Some(d) = package::get(parts, CONTENT_PART).and_then(|d| xml::parse(d).ok()) {
            d.root.walk(&mut |e| {
                if e.local() == "item" {
                    if let Some(id) = e.get("id") {
                        ids.insert(id);
                    }
                }
            });
        }
        let mut items: Vec<(String, String)> = plan.package.clone().into_iter().collect();
        items.sort();
        for (id, src) in items {
            plan.src.insert(id.clone(), src.clone());
            plan.item.entry(src).or_insert(id);
        }
        let (mut max_id, mut max_z) = (0u64, 0u64);
        for e in &rem.entries {
            for x in e.xml.iter().filter(|x| x.contains("zOrder=")) {
                xml::fragment(x).walk(&mut |o| {
                    if let Some(z) = o.get("zOrder").and_then(|v| v.parse::<u64>().ok()) {
                        max_z = max_z.max(z);
                        for k in ["id", "instid"] {
                            if let Some(v) = o.get(k).and_then(|v| v.parse::<u64>().ok()) {
                                max_id = max_id.max(v);
                            }
                        }
                    }
                });
            }
        }
        plan.next_id
            .set(max_id.clamp(1_000_000, u32::MAX as u64 - 1000) + 1);
        plan.next_z.set(max_z + 1);
        for src in sources(blocks) {
            if plan.item.contains_key(&src) {
                continue;
            }
            let data = plan.files.get(&src).ok_or_else(|| {
                format!("the picture ![…]({src}) names an image that is neither one of this file's (such as BinData/image1.png, as another picture shows it) nor a file handed to this write: a picture from a file needs the host to hand over the image")
            })?;
            let info = image::info(data)
                .ok_or_else(|| format!("{src} is not a PNG, JPEG, GIF or BMP image"))?;
            let same = plan
                .src
                .iter()
                .find(|(_, s)| package::get(parts, s).is_some_and(|d| d == data.as_slice()))
                .map(|(id, _)| id.clone());
            if let Some(id) = same {
                plan.item.insert(src.clone(), id);
                continue;
            }
            let (ext, ct) = hancom_type(&info);
            let n = (1..)
                .find(|n| {
                    let id = format!("image{n}");
                    !ids.contains(&id)
                        && !parts.iter().any(|p| {
                            p.name
                                .strip_prefix("BinData/")
                                .and_then(|f| f.split('.').next())
                                == Some(id.as_str())
                        })
                })
                .expect("a free image number");
            let id = format!("image{n}");
            let part = format!("BinData/{id}.{ext}");
            ids.insert(id.clone());
            plan.item.insert(src.clone(), id.clone());
            plan.src.insert(id.clone(), part.clone());
            plan.added.push((part, data.clone(), id, ct));
        }
        Ok(plan)
    }

    /// The image `src` shows: its bytes' type and size.
    fn info(&self, src: &str) -> Option<image::Info> {
        image_info(self.parts, &self.package, self.files, src)
    }

    fn item_of(&self, src: &str) -> Result<&str, String> {
        self.item
            .get(src)
            .map(String::as_str)
            .ok_or_else(|| format!("the picture ![…]({src}) has no image"))
    }

    /// A kept picture's XML with the text's image, size and alt text.
    pub(crate) fn apply(&self, stored: &str, pic: &Picture) -> Result<Element, String> {
        let mut el = xml::fragment(stored);
        let sh = shown(&el).ok_or_else(|| "a picture no longer shows an image".to_string())?;
        let old_src = self.src.get(&sh.item).cloned();
        let new_src = old_src.as_deref() != Some(pic.src.as_str())
            && self.item.get(&pic.src) != Some(&sh.item);
        let shown_size = (tenths(sh.w), tenths(sh.h));
        let want = pic.size.unwrap_or(shown_size);
        let resize = want != shown_size;
        if resize
            && el
                .child("hp:sz")
                .is_some_and(|s| matches!(s.get("protect").as_deref(), Some("1" | "true")))
        {
            return Err(format!(
                "this picture's size is fixed (크기 고정), as Hancom keeps it: leave its size as {}; release 크기 고정 in Hancom first to resize it",
                picture_text(&Picture {
                    size: Some(shown_size),
                    ..pic.clone()
                })
            ));
        }
        if new_src {
            let item = self.item_of(&pic.src)?.to_string();
            if let Some(img) = el.child_mut("hc:img") {
                img.set("binaryItemIDRef", &item);
            }
            if let Some(info) = self.info(&pic.src) {
                set_original(&mut el, natural(&info));
            }
        }
        if resize || new_src {
            let (w, h) = if resize {
                (want.0 * 10, want.1 * 10)
            } else {
                (sh.w, sh.h)
            };
            set_size(&mut el, w, h);
        }
        if pic.alt != sh.alt {
            set_comment(&mut el, &pic.alt);
        }
        Ok(el)
    }

    /// A new picture, as a character (글자처럼 취급), with Hancom's automatic
    /// 개체 설명문 unless the text gives alt text.
    pub(crate) fn new_pic(&self, pic: &Picture, room: Option<i64>) -> Result<Element, String> {
        let item = self.item_of(&pic.src)?.to_string();
        let info = self
            .info(&pic.src)
            .ok_or_else(|| format!("the image of ![…]({}) cannot be read", pic.src))?;
        let size = match pic.size {
            Some(s) => {
                let org = natural(&info);
                let r = (org.0 as f64, org.1 as f64);
                if !keeps_ratio(s, r) {
                    let fix = Picture {
                        size: Some((s.0, ((s.0 as f64 * r.1 / r.0).round() as i64).max(1))),
                        ..pic.clone()
                    };
                    return Err(format!(
                        "a new picture keeps its image's ratio ({} × {} pixels): {}; scale both numbers by the same factor",
                        info.width,
                        info.height,
                        picture_text(&fix)
                    ));
                }
                s
            }
            None => default_size(&info, room),
        };
        let (w, h) = (size.0 * 10, size.1 * 10);
        let org = natural(&info);
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        let z = self.next_z.get();
        self.next_z.set(z + 1);
        let (ows, ohs) = (org.0.to_string(), org.1.to_string());
        let mut el = Element::new("hp:pic")
            .with_attr("id", &id.to_string())
            .with_attr("zOrder", &z.to_string())
            .with_attr("numberingType", "PICTURE")
            .with_attr("textWrap", "TOP_AND_BOTTOM")
            .with_attr("textFlow", "BOTH_SIDES")
            .with_attr("lock", "0")
            .with_attr("dropcapstyle", "None")
            .with_attr("href", "")
            .with_attr("groupLevel", "0")
            .with_attr("instid", &(id + 1).to_string())
            .with_attr("reverse", "0");
        let pt = |n: &str, x: &str, y: &str| Element::new(n).with_attr("x", x).with_attr("y", y);
        let matrix = |n: &str| {
            Element::new(n)
                .with_attr("e1", "1")
                .with_attr("e2", "0")
                .with_attr("e3", "0")
                .with_attr("e4", "0")
                .with_attr("e5", "1")
                .with_attr("e6", "0")
        };
        let margin = |n: &str| {
            Element::new(n)
                .with_attr("left", "0")
                .with_attr("right", "0")
                .with_attr("top", "0")
                .with_attr("bottom", "0")
        };
        let kids = vec![
            Element::new("hp:offset")
                .with_attr("x", "0")
                .with_attr("y", "0"),
            Element::new("hp:orgSz")
                .with_attr("width", &ows)
                .with_attr("height", &ohs),
            Element::new("hp:curSz")
                .with_attr("width", "0")
                .with_attr("height", "0"),
            Element::new("hp:flip")
                .with_attr("horizontal", "0")
                .with_attr("vertical", "0"),
            Element::new("hp:rotationInfo")
                .with_attr("angle", "0")
                .with_attr("centerX", "0")
                .with_attr("centerY", "0")
                .with_attr("rotateimage", "1"),
            with_kids(
                Element::new("hp:renderingInfo"),
                vec![
                    matrix("hc:transMatrix"),
                    matrix("hc:scaMatrix"),
                    matrix("hc:rotMatrix"),
                ],
            ),
            with_kids(
                Element::new("hp:imgRect"),
                vec![
                    pt("hc:pt0", "0", "0"),
                    pt("hc:pt1", &ows, "0"),
                    pt("hc:pt2", &ows, &ohs),
                    pt("hc:pt3", "0", &ohs),
                ],
            ),
            Element::new("hp:imgClip")
                .with_attr("left", "0")
                .with_attr("right", &ows)
                .with_attr("top", "0")
                .with_attr("bottom", &ohs),
            margin("hp:inMargin"),
            Element::new("hp:imgDim")
                .with_attr("dimwidth", &ows)
                .with_attr("dimheight", &ohs),
            Element::new("hc:img")
                .with_attr("binaryItemIDRef", &item)
                .with_attr("bright", "0")
                .with_attr("contrast", "0")
                .with_attr("effect", "REAL_PIC")
                .with_attr("alpha", "0"),
            Element::new("hp:effects"),
            Element::new("hp:sz")
                .with_attr("width", "0")
                .with_attr("widthRelTo", "ABSOLUTE")
                .with_attr("height", "0")
                .with_attr("heightRelTo", "ABSOLUTE")
                .with_attr("protect", "0"),
            Element::new("hp:pos")
                .with_attr("treatAsChar", "1")
                .with_attr("affectLSpacing", "0")
                .with_attr("flowWithText", "1")
                .with_attr("allowOverlap", "0")
                .with_attr("holdAnchorAndSO", "0")
                .with_attr("vertRelTo", "PARA")
                .with_attr("horzRelTo", "PARA")
                .with_attr("vertAlign", "TOP")
                .with_attr("horzAlign", "LEFT")
                .with_attr("vertOffset", "0")
                .with_attr("horzOffset", "0"),
            margin("hp:outMargin"),
        ];
        el = with_kids(el, kids);
        set_size(&mut el, w, h);
        let alt = if pic.alt.is_empty() {
            auto_comment(&pic.src, &info)
        } else {
            pic.alt.clone()
        };
        set_comment(&mut el, &alt);
        Ok(el)
    }

    /// The package's changes once the sections are written: new images and
    /// their manifest items, and the images whose last picture was deleted
    /// (`removable`, the items the document's pictures showed at import),
    /// as Hancom drops them on save (probe H4).
    pub fn changes(
        &self,
        sections: &[(String, Vec<u8>)],
        removable: &[String],
    ) -> Result<Changes, String> {
        let mut out = Changes::default();
        let mut used = BTreeSet::new();
        for (_, data) in sections {
            if let Ok(d) = xml::parse(data) {
                d.root.walk(&mut |e| {
                    for a in ["binaryItemIDRef", "fileIDRef", "imageIDRef"] {
                        if let Some(v) = e.get(a) {
                            used.insert(v);
                        }
                    }
                });
            }
        }
        if let Some(h) = package::get(self.parts, crate::owpml::HEADER_PART) {
            let s = String::from_utf8_lossy(h);
            for id in removable {
                if s.contains(&format!("\"{id}\"")) {
                    used.insert(id.clone());
                }
            }
        }
        let gone: BTreeSet<&String> = removable.iter().filter(|id| !used.contains(*id)).collect();
        let added: Vec<&(String, Vec<u8>, String, &'static str)> =
            self.added.iter().filter(|a| used.contains(&a.2)).collect();
        if gone.is_empty() && added.is_empty() {
            return Ok(out);
        }
        let data = package::get(self.parts, CONTENT_PART)
            .ok_or_else(|| format!("the package has no {CONTENT_PART}"))?;
        let mut d = xml::parse(data).map_err(|e| format!("{CONTENT_PART}: {e}"))?;
        let manifest =
            manifest_mut(&mut d.root).ok_or_else(|| format!("{CONTENT_PART} has no manifest"))?;
        let prefix = manifest
            .name
            .split_once(':')
            .map_or(String::new(), |(p, _)| format!("{p}:"));
        manifest.children.retain(|n| match n {
            Node::El(e) if e.local() == "item" => {
                let id = e.get("id").unwrap_or_default();
                if gone.contains(&id) {
                    if let Some(h) = e.get("href") {
                        out.remove.insert(h);
                    }
                    false
                } else {
                    true
                }
            }
            _ => true,
        });
        for (part, data, id, ct) in &added {
            manifest.children.push(Node::El(
                Element::new(&format!("{prefix}item"))
                    .with_attr("id", id)
                    .with_attr("href", part)
                    .with_attr("media-type", ct)
                    .with_attr("isEmbeded", "1"),
            ));
            out.put
                .push((part.clone(), data.clone(), part.ends_with(".bmp")));
        }
        out.put
            .push((CONTENT_PART.into(), xml::write_doc(&d), true));
        Ok(out)
    }
}

/// The 개체 설명문 Hancom gives a new picture of the image `src`.
fn auto_comment(src: &str, info: &image::Info) -> String {
    let name = src.rsplit('/').next().unwrap_or(src);
    format!(
        "그림입니다.\n원본 그림의 이름: {name}\n원본 그림의 크기: 가로 {}pixel, 세로 {}pixel",
        info.width, info.height
    )
}

fn manifest_mut(root: &mut Element) -> Option<&mut Element> {
    if root.local() == "manifest" {
        return Some(root);
    }
    root.elements_mut().find_map(manifest_mut)
}

fn with_kids(mut e: Element, kids: Vec<Element>) -> Element {
    e.children = kids.into_iter().map(Node::El).collect();
    e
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

/// A new picture's size where the text leaves it out (§5.2, decision 5):
/// its image's own, shrunk to the width it lands in; a kept picture's as
/// stored. A new picture without alt text gets Hancom's automatic
/// 개체 설명문 (decision 2). Pictures whose image is not yet in the package
/// (a host's file) are left for the write.
pub(crate) fn complete_sizes(
    blocks: &mut [Block],
    rem: &Remainder,
    section_width: &dyn Fn(usize) -> Option<i64>,
) {
    let kept: Vec<(Path, usize, i64, i64)> = rem
        .entries
        .iter()
        .filter(|e| e.kind == Kind::Wrap && e.meta.tag == hanji_core::place::PICTURE)
        .filter_map(|e| {
            let sh = shown(&xml::fragment(e.xml.first()?))?;
            Some((e.path.clone(), e.start?, sh.w, sh.h))
        })
        .collect();
    let by_src: HashMap<String, image::Info> = images(&rem.parts)
        .into_values()
        .filter_map(|s| {
            Some((
                s.clone(),
                package::get(&rem.parts, &s).and_then(image::info)?,
            ))
        })
        .collect();
    let fill = |path: Path, inl: &mut Inline| {
        for (c, u) in inl.units.iter_mut().enumerate() {
            let Atom::Picture(p) = &mut u.atom else {
                continue;
            };
            if let Some(k) = kept.iter().find(|k| k.0 == path && k.1 == c) {
                p.size.get_or_insert((tenths(k.2), tenths(k.3)));
                continue;
            }
            if let Some(i) = by_src.get(&p.src) {
                if p.size.is_none() {
                    p.size = Some(default_size(i, room(&rem.entries, &path, section_width)));
                }
                if p.alt.is_empty() {
                    p.alt = auto_comment(&p.src, i);
                }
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
    fn a_resize_is_written_as_hancom_writes_it() {
        let mut pic = xml::fragment(
            "<hp:pic><hp:orgSz width=\"43440\" height=\"25380\"/><hp:curSz width=\"20304\" height=\"16652\"/><hp:rotationInfo angle=\"0\" centerX=\"10152\" centerY=\"8326\" rotateimage=\"1\"/><hp:renderingInfo><hc:transMatrix e1=\"1\"/><hc:scaMatrix e1=\"0.467426\" e2=\"0\" e3=\"0\" e4=\"0\" e5=\"0.656107\" e6=\"0\"/></hp:renderingInfo><hp:sz width=\"20305\" height=\"16652\"/></hp:pic>",
        );
        set_size(&mut pic, 28346, 16652);
        let x = pic.to_xml();
        assert!(
            x.contains("<hp:sz width=\"28346\" height=\"16652\"/>"),
            "{x}"
        );
        assert!(x.contains("e1=\"0.652532\""), "{x}");
        assert!(
            x.contains("<hp:curSz width=\"28345\" height=\"16651\"/>"),
            "{x}"
        );
        assert!(x.contains("centerX=\"14173\" centerY=\"8326\""), "{x}");
    }
}
