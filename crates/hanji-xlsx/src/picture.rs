//! Pictures on a worksheet as `<picture …/>` lines (DESIGN.md §5.4, §10 item
//! 17): a picture of its own (not in a group) whose image is embedded in
//! the file shows its name, anchor, image, crop, mask and alternative text;
//! a write changes its drawing anchor as Excel does, and a new picture is
//! written as Excel inserts one. Linked and camera-tool pictures, pictures
//! cut to a custom shape and pictures in a group or a chart sheet stay
//! placeholders.

use std::collections::BTreeSet;

use hanji_core::cells::{CellRange, CellRef};
use hanji_format::sheet::PictureDecl;
use hanji_format::Crop;
use hanji_package::opc::{self, Rel};
use hanji_package::xml::{self, Element, Node};
use hanji_package::{image, package, picture as dml};

use crate::book::{Book, R_NS};
use crate::shapes;

const USE_LOCAL_DPI_URI: &str = "{28A0092B-C50C-407E-A947-70E740481C1C}";
const A14_NS: &str = "http://schemas.microsoft.com/office/drawing/2010/main";
const EMU_PER_PX: i64 = 9_525;
const EMU_PER_PT: f64 = 12_700.0;
const MAX_DIGIT_PX: f64 = 7.0;
const NEW_SHAPE_EMU: (i64, i64) = (1_371_600, 685_800);

struct Shown {
    node: usize,
    rid: String,
    part: String,
    decl: PictureDecl,
}

/// The `<picture/>` line of drawing anchor `a` of drawing part `drawing`,
/// when the text shows that picture: an `xdr:pic` in a two-cell or
/// one-cell anchor whose image is embedded (`r:embed`) in the package, not
/// linked, not a camera-tool picture and not cut to a custom shape.
pub fn decl(book: &Book, drawing: &str, a: &Element, rels: &[Rel]) -> Option<PictureDecl> {
    found(book, drawing, a, rels).map(|(_, _, d)| d)
}

fn found(
    book: &Book,
    drawing: &str,
    a: &Element,
    rels: &[Rel],
) -> Option<(String, String, PictureDecl)> {
    let anchor = shapes::anchor_range(a)?;
    let pic = shapes::object_of(a)?;
    if pic.local() != "pic" {
        return None;
    }
    let mut camera = false;
    pic.walk(&mut |e| camera |= e.local() == "cameraTool");
    if camera {
        return None;
    }
    let bf = child(pic, "blipFill")?;
    let blip = child(bf, "blip")?;
    if blip_attr(blip, "link").is_some() {
        return None;
    }
    let rid = blip_attr(blip, "embed")?;
    let rel = rels
        .iter()
        .find(|r| r.id == rid && !r.external && r.short_type() == "image")?;
    let part = opc::resolve_target(drawing, &rel.target);
    package::get(&book.parts, &part)?;
    let sp = child(pic, "spPr")?;
    if child(sp, "custGeom").is_some() {
        return None;
    }
    let mask = child(sp, "prstGeom")
        .and_then(|g| g.get("prst"))
        .filter(|m| m != "rect");
    let crop = dml::src_rect_of(bf)
        .map(|r| Crop::from(dml::src_rect(r)))
        .filter(|c| !c.is_zero());
    let pr = cnv_pr(pic)?;
    Some((
        part.clone(),
        rid,
        PictureDecl {
            name: pr.get("name")?,
            anchor,
            src: opc::relative_target(&book.wb_part, &part),
            crop,
            mask,
            alt: pr.get("descr").filter(|d| !d.is_empty()),
        },
    ))
}

fn child<'a>(e: &'a Element, local: &str) -> Option<&'a Element> {
    e.elements().find(|x| x.local() == local)
}

fn child_mut<'a>(e: &'a mut Element, local: &str) -> Option<&'a mut Element> {
    e.elements_mut().find(|x| x.local() == local)
}

fn cnv_pr(pic: &Element) -> Option<&Element> {
    child(child(pic, "nvPicPr")?, "cNvPr")
}

fn blip_attr(blip: &Element, local: &str) -> Option<String> {
    blip.attrs
        .iter()
        .find(|(k, _)| k.rsplit_once(':').is_some_and(|(_, l)| l == local))
        .map(|(_, v)| xml::unescape(v))
        .filter(|v| !v.is_empty())
}

fn set_embed(blip: &mut Element, rid: &str) {
    let key = blip
        .attrs
        .iter()
        .find(|(k, _)| k.ends_with(":embed"))
        .map_or_else(|| "r:embed".to_string(), |(k, _)| k.clone());
    blip.set(&key, rid);
}

fn shown_pictures(book: &Book, i: usize) -> Vec<Shown> {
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
            if let Some((part, rid, decl)) = found(book, &drawing, a, &rels) {
                out.push(Shown {
                    node,
                    rid,
                    part,
                    decl,
                });
            }
        }
    }
    out
}

fn matching(have: &[Shown], wanted: &[PictureDecl]) -> Vec<Option<usize>> {
    let mut used = vec![false; have.len()];
    let mut placed = vec![None; wanted.len()];
    let rules: [fn(&PictureDecl, &PictureDecl) -> bool; 4] = [
        |h, w| h.shown() == *w,
        |h, w| h.name == w.name,
        |h, w| h.anchor == w.anchor,
        |h, w| h.src == w.src,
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

struct Types {
    defaults: Vec<(String, String)>,
    overrides: Vec<(String, String)>,
}

impl Types {
    fn of(book: &Book) -> Types {
        let mut t = Types {
            defaults: vec![],
            overrides: vec![],
        };
        let Some(d) = package::get(&book.parts, opc::CT_PART).and_then(|d| xml::parse(d).ok())
        else {
            return t;
        };
        for e in d.root.elements() {
            let Some(ct) = e.get("ContentType") else {
                continue;
            };
            match (e.local(), e.get("Extension"), e.get("PartName")) {
                ("Default", Some(x), _) => t.defaults.push((x.to_ascii_lowercase(), ct)),
                ("Override", _, Some(n)) => t
                    .overrides
                    .push((n.trim_start_matches('/').to_ascii_lowercase(), ct)),
                _ => {}
            }
        }
        t
    }

    fn of_part(&self, part: &str) -> Option<&str> {
        let name = part.to_ascii_lowercase();
        if let Some((_, ct)) = self.overrides.iter().find(|(n, _)| *n == name) {
            return Some(ct);
        }
        let ext = name.rsplit_once('.')?.1;
        self.defaults
            .iter()
            .find(|(x, _)| x == ext)
            .map(|(_, ct)| ct.as_str())
    }

    fn is_image(&self, book: &Book, part: &str) -> bool {
        self.of_part(part).is_some_and(|c| c.starts_with("image/"))
            || package::get(&book.parts, part).is_some_and(|d| image::kind(d).is_some())
    }
}

fn image_part(book: &Book, types: &Types, w: &PictureDecl) -> Result<String, String> {
    let at = |why: &str| {
        let list: Vec<String> = book
            .parts
            .iter()
            .filter(|p| types.is_image(book, &p.name))
            .map(|p| opc::relative_target(&book.wb_part, &p.name))
            .collect::<BTreeSet<String>>()
            .into_iter()
            .collect();
        let named = if list.is_empty() {
            "this file has no images, so a picture cannot be added".to_string()
        } else {
            format!(
                "src names one of the file's images, from the workbook's folder: {}",
                list.join(", ")
            )
        };
        format!("picture \"{}\": src=\"{}\" {why}; {named}", w.name, w.src)
    };
    if w.src.contains("://") || w.src.starts_with("data:") {
        return Err(at(
            "is a web address, and an image from outside the file cannot be added",
        ));
    }
    let part = opc::resolve_target(&book.wb_part, &w.src);
    if package::get(&book.parts, &part).is_none() {
        return Err(at(
            "is not an image of this file (a path on a computer cannot be added)",
        ));
    }
    if !types.is_image(book, &part) {
        return Err(at("is a part of the file but not an image"));
    }
    Ok(part)
}

/// Make sheet `i`'s pictures the `<picture/>` lines `wanted`: an edited
/// line rewrites what changed of its picture, a new one inserts a picture
/// as Excel does, and a missing one removes its picture with its image when
/// nothing else shows it. Nothing changes when they already match.
pub fn apply(book: &mut Book, i: usize, wanted: &[PictureDecl]) -> Result<(), String> {
    if shapes::modelled(book, i).is_none() {
        return if wanted.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "this sheet has more than {} shapes; its pictures stay placeholders",
                hanji_format::sheet::MAX_SHAPE_LINES
            ))
        };
    }
    let have = shown_pictures(book, i);
    if have
        .iter()
        .map(|h| h.decl.shown())
        .eq(wanted.iter().cloned())
    {
        return Ok(());
    }
    let types = Types::of(book);
    let mut targets = vec![];
    for w in wanted {
        CellRange::parse(&w.anchor).ok_or_else(|| {
            format!(
                "picture \"{}\": anchor \"{}\" is not an A1 range",
                w.name, w.anchor
            )
        })?;
        targets.push(image_part(book, &types, w)?);
    }
    let placed = matching(&have, wanted);
    let parts = shapes::drawing_parts(book, i);
    if parts.len() > 1 {
        return Err(
            "this sheet has more than one drawing part; editing its pictures is not supported yet"
                .into(),
        );
    }
    let drawing = match parts.into_iter().next() {
        Some(p) => p,
        None => shapes::create_drawing(book, i)?,
    };
    book.load_store(i)?;
    let data = package::get(&book.parts, &drawing).ok_or_else(|| format!("no {drawing}"))?;
    let mut d = xml::parse(data).map_err(|e| format!("{drawing}: {e}"))?;
    let xdr = shapes::ns_prefix(&d.root.name);
    let a = shapes::a_prefix(&d.root);
    let grid = Grid::of(book, i);
    let mut dirty = false;
    let mut released: Vec<(String, String)> = vec![];
    for ((w, slot), target) in wanted.iter().zip(&placed).zip(&targets) {
        let Some(k) = *slot else {
            continue;
        };
        let h = &have[k];
        if h.decl.shown() == *w {
            continue;
        }
        let Some(Node::El(el)) = d.root.children.get_mut(h.node) else {
            return Err(format!("{drawing}: the picture \"{}\" moved", h.decl.name));
        };
        if h.decl.anchor != w.anchor {
            shapes::move_anchor(el, &w.anchor, &xdr)?;
            grid.place(el, &a);
        }
        let pic = shapes::object_of_mut(el)
            .ok_or_else(|| format!("{drawing}: the picture \"{}\" has no pic", h.decl.name))?;
        patch(pic, &h.decl, w, &a)?;
        if *target != h.part {
            let rid = image_rel(book, &drawing, target);
            let blip = child_mut(pic, "blipFill")
                .and_then(|b| child_mut(b, "blip"))
                .ok_or_else(|| format!("picture \"{}\" has no a:blip", w.name))?;
            set_embed(blip, &rid);
            released.push((h.rid.clone(), h.part.clone()));
        }
        dirty = true;
    }
    let gone: Vec<usize> = (0..have.len())
        .filter(|k| !placed.contains(&Some(*k)))
        .collect();
    for &k in gone.iter().rev() {
        let h = &have[k];
        d.root.children.remove(h.node);
        released.push((h.rid.clone(), h.part.clone()));
        dirty = true;
    }
    let declare_a = !d.root.attrs.iter().any(|x| x.1 == shapes::A_NS);
    let mut next_id = shapes::max_cnv_id(&d.root);
    for ((w, slot), target) in wanted.iter().zip(&placed).zip(&targets) {
        if slot.is_some() {
            continue;
        }
        let rid = image_rel(book, &drawing, target);
        next_id += 1;
        let size = natural_size(book, target);
        let mut el = new_anchor(w, &xdr, &a, declare_a, next_id, &rid, size)?;
        grid.place(&mut el, &a);
        d.root.children.push(Node::El(el));
        dirty = true;
    }
    if !dirty {
        return Ok(());
    }
    release(book, &drawing, &d.root, &released);
    if d.root.elements().next().is_none() {
        return shapes::drop_drawing(book, i, &drawing);
    }
    book.put_part(&drawing, xml::write_doc(&d));
    Ok(())
}

fn patch(pic: &mut Element, h: &PictureDecl, w: &PictureDecl, a: &str) -> Result<(), String> {
    let missing = |what: &str| format!("picture \"{}\" has no {what}", h.name);
    if h.name != w.name {
        shapes::set_name(pic, &w.name);
    }
    if h.alt != w.alt {
        let pr = shapes::cnv_name_mut(pic).ok_or_else(|| missing("xdr:cNvPr"))?;
        match &w.alt {
            Some(t) => pr.set("descr", t),
            None => {
                pr.remove_attr("descr");
            }
        }
    }
    if !w
        .crop
        .unwrap_or_default()
        .shows_as(&h.crop.unwrap_or_default())
    {
        let bf = child_mut(pic, "blipFill").ok_or_else(|| missing("xdr:blipFill"))?;
        let stored = dml::src_rect_of(bf).map_or([0; 4], dml::src_rect);
        let c = Crop::from(stored).merged(&w.crop.unwrap_or_default());
        dml::set_src_rect(bf, c.into(), a);
    }
    if h.mask != w.mask {
        let sp = child_mut(pic, "spPr").ok_or_else(|| missing("xdr:spPr"))?;
        dml::set_preset(sp, w.mask.as_deref().unwrap_or("rect"), a);
    }
    Ok(())
}

fn image_rel(book: &mut Book, drawing: &str, target: &str) -> String {
    let have = book.rels_of(drawing).into_iter().find(|r| {
        !r.external
            && r.short_type() == "image"
            && opc::resolve_target(drawing, &r.target) == target
    });
    match have {
        Some(r) => r.id,
        None => book.add_rel(drawing, "image", target),
    }
}

fn release(book: &mut Book, drawing: &str, root: &Element, released: &[(String, String)]) {
    if released.is_empty() {
        return;
    }
    let mut used: BTreeSet<String> = BTreeSet::new();
    root.walk(&mut |e| {
        for (k, v) in &e.attrs {
            if k.contains(':') && !k.starts_with("xmlns") {
                used.insert(xml::unescape(v));
            }
        }
    });
    let unused: BTreeSet<&str> = released
        .iter()
        .map(|(rid, _)| rid.as_str())
        .filter(|rid| !used.contains(*rid))
        .collect();
    if !unused.is_empty() {
        let rels: Vec<Rel> = book
            .rels_of(drawing)
            .into_iter()
            .filter(|r| !unused.contains(r.id.as_str()))
            .collect();
        book.set_rels(drawing, rels);
    }
    let parts: BTreeSet<&str> = released.iter().map(|(_, p)| p.as_str()).collect();
    for part in parts {
        if package::get(&book.parts, part).is_some() && book.links_to(part) == 0 {
            book.remove_part(part);
        }
    }
}

fn natural_size(book: &Book, part: &str) -> (i64, i64) {
    package::get(&book.parts, part)
        .and_then(image::info)
        .map_or(NEW_SHAPE_EMU, |info| {
            (
                i64::from(info.width) * EMU_PER_PX,
                i64::from(info.height) * EMU_PER_PX,
            )
        })
}

fn new_anchor(
    w: &PictureDecl,
    xdr: &str,
    a: &str,
    declare_a: bool,
    id: u32,
    rid: &str,
    size: (i64, i64),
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
    let (open, close, place) = if r.first == r.last {
        (
            format!("<{xdr}oneCellAnchor>"),
            format!("</{xdr}oneCellAnchor>"),
            format!(
                "{}<{xdr}ext cx=\"{}\" cy=\"{}\"/>",
                end("from", r.first),
                size.0,
                size.1
            ),
        )
    } else {
        (
            format!("<{xdr}twoCellAnchor editAs=\"oneCell\">"),
            format!("</{xdr}twoCellAnchor>"),
            format!("{}{}", end("from", r.first), end("to", r.last)),
        )
    };
    let a_ns = if declare_a {
        format!(" xmlns:{}=\"{}\"", a.trim_end_matches(':'), shapes::A_NS)
    } else {
        String::new()
    };
    let descr = w
        .alt
        .as_ref()
        .map(|t| format!(" descr=\"{}\"", xml::escape_attr(t)))
        .unwrap_or_default();
    let mut el = xml::fragment(&format!(
        concat!(
            "{open}{place}<{x}pic{ans}><{x}nvPicPr>",
            "<{x}cNvPr id=\"{id}\" name=\"{name}\"{descr}/><{x}cNvPicPr><{a}picLocks/></{x}cNvPicPr></{x}nvPicPr>",
            "<{x}blipFill><{a}blip xmlns:r=\"{r}\" r:embed=\"{rid}\"><{a}extLst><{a}ext uri=\"{dpi}\">",
            "<a14:useLocalDpi xmlns:a14=\"{a14}\" val=\"0\"/></{a}ext></{a}extLst></{a}blip>",
            "<{a}stretch><{a}fillRect/></{a}stretch></{x}blipFill>",
            "<{x}spPr><{a}xfrm><{a}off x=\"0\" y=\"0\"/><{a}ext cx=\"{cx}\" cy=\"{cy}\"/></{a}xfrm>",
            "<{a}prstGeom prst=\"rect\"><{a}avLst/></{a}prstGeom></{x}spPr></{x}pic>",
            "<{x}clientData/>{close}"
        ),
        open = open,
        close = close,
        place = place,
        x = xdr,
        ans = a_ns,
        id = id,
        name = xml::escape_attr(&w.name),
        descr = descr,
        a = a,
        r = R_NS,
        rid = xml::escape_attr(rid),
        dpi = USE_LOCAL_DPI_URI,
        a14 = A14_NS,
        cx = size.0,
        cy = size.1,
    ));
    if let Some(pic) = shapes::object_of_mut(&mut el) {
        let blank = PictureDecl {
            crop: None,
            mask: None,
            ..w.clone()
        };
        patch(pic, &blank, w, a)?;
    }
    Ok(el)
}

struct Grid {
    cols: Vec<(u32, u32, i64)>,
    col: i64,
    row: i64,
    rows: Vec<(u32, i64)>,
}

impl Grid {
    fn of(book: &Book, i: usize) -> Grid {
        let st = book.store(i);
        let fmt = st.child("sheetFormatPr");
        let num = |k: &str| {
            fmt.and_then(|f| f.get(k))
                .and_then(|v| v.trim().parse::<f64>().ok())
        };
        let col = match num("defaultColWidth") {
            Some(w) => width_px(w),
            None => {
                let base = num("baseColWidth").unwrap_or(8.0);
                let px = (base * MAX_DIGIT_PX + 5.0) as i64;
                (px + 7) / 8 * 8
            }
        } * EMU_PER_PX;
        let row = (num("defaultRowHeight").unwrap_or(15.0) * EMU_PER_PT).round() as i64;
        let cols = st
            .child("cols")
            .map(|c| {
                c.elements()
                    .filter(|e| e.local() == "col")
                    .filter_map(|e| {
                        let min = e.get("min")?.trim().parse::<u32>().ok()?;
                        let max = e.get("max")?.trim().parse::<u32>().ok()?;
                        let hidden = e.get("hidden").is_some_and(|h| h == "1" || h == "true");
                        let w = e
                            .get("width")
                            .and_then(|w| w.trim().parse::<f64>().ok())
                            .map_or(col, |w| width_px(w) * EMU_PER_PX);
                        Some((min, max, if hidden { 0 } else { w }))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut rows = vec![];
        st.for_each_row_in(1, u32::MAX, &mut |r| {
            let hidden = r.get("hidden").is_some_and(|h| h == "1" || h == "true");
            let ht = r
                .get("ht")
                .and_then(|h| h.trim().parse::<f64>().ok())
                .map(|h| (h * EMU_PER_PT).round() as i64);
            if hidden {
                rows.push((r.r, 0));
            } else if let Some(h) = ht {
                rows.push((r.r, h));
            }
        });
        Grid {
            cols,
            col,
            row,
            rows,
        }
    }

    fn x(&self, col: u32) -> i64 {
        (1..=col)
            .map(|c| {
                self.cols
                    .iter()
                    .find(|(min, max, _)| (*min..=*max).contains(&c))
                    .map_or(self.col, |x| x.2)
            })
            .sum()
    }

    fn y(&self, row: u32) -> i64 {
        let above: Vec<&(u32, i64)> = self.rows.iter().filter(|(r, _)| *r <= row).collect();
        i64::from(row) * self.row + above.iter().map(|(_, h)| h - self.row).sum::<i64>()
    }

    fn corner(&self, end: &Element) -> Option<(i64, i64)> {
        let n = |k: &str| {
            end.elements()
                .find(|e| e.local() == k)
                .map(|e| e.text_of(&[e.name.as_str()]))
                .and_then(|t| t.trim().parse::<i64>().ok())
        };
        let col = u32::try_from(n("col")?).ok()?;
        let row = u32::try_from(n("row")?).ok()?;
        Some((self.x(col) + n("colOff")?, self.y(row) + n("rowOff")?))
    }

    fn place(&self, anchor: &mut Element, a: &str) {
        let Some(from) = child(anchor, "from").and_then(|f| self.corner(f)) else {
            return;
        };
        let size = match child(anchor, "to") {
            Some(to) => self
                .corner(to)
                .map(|to| ((to.0 - from.0).max(0), (to.1 - from.1).max(0))),
            None => child(anchor, "ext").and_then(|e| {
                Some((
                    e.get("cx")?.trim().parse::<i64>().ok()?,
                    e.get("cy")?.trim().parse::<i64>().ok()?,
                ))
            }),
        };
        let Some(size) = size else {
            return;
        };
        let Some(sp) = shapes::object_of_mut(anchor).and_then(|p| child_mut(p, "spPr")) else {
            return;
        };
        if child(sp, "xfrm").is_none() {
            sp.children
                .insert(0, Node::El(Element::new(&format!("{a}xfrm"))));
        }
        let Some(xfrm) = child_mut(sp, "xfrm") else {
            return;
        };
        let mut off = Element::new(&format!("{a}off"));
        off.set("x", &from.0.to_string());
        off.set("y", &from.1.to_string());
        let mut ext = Element::new(&format!("{a}ext"));
        ext.set("cx", &size.0.to_string());
        ext.set("cy", &size.1.to_string());
        for (local, new) in [("off", off), ("ext", ext)] {
            if let Some(e) = xfrm.elements_mut().find(|e| e.local() == local) {
                for k in ["x", "y", "cx", "cy"] {
                    if let Some(v) = new.get(k) {
                        e.set(k, &v);
                    }
                }
                continue;
            }
            xfrm.children.push(Node::El(new));
        }
    }
}

fn width_px(chars: f64) -> i64 {
    ((256.0 * chars + (128.0 / MAX_DIGIT_PX).trunc()) / 256.0 * MAX_DIGIT_PX).trunc() as i64
}
