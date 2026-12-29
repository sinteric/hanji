//! The hwpx engine (OWPML, KS X 6101): splits `Contents/section*.xml` into
//! model text and remainder entries at the XML level, and puts them back.
//! Every other part is copied through byte for byte, except `header.xml`
//! when the text needs a shape, border fill, font or style the file does
//! not have yet, or its style section changed a style (§5.2). No I/O:
//! package bytes in, package bytes out.
//!
//! rhwp is not on the import/export path: it parses into its own document
//! model and writes the package from it, which drops what that model does
//! not hold (tracked changes, without a loss report). The remainder needs
//! the section XML as written. rhwp validates exports in the tests, and
//! with the `hwp` feature it converts binary HWP to HWPX and back at the
//! container boundary ([`hwp`]), outside the engine.

pub mod compose;
pub mod export;
pub mod form;
pub mod format;
pub mod header;
pub mod hwp;
pub mod import;
mod link;
pub mod owpml;
pub mod picture;
pub mod safety;

use std::collections::{BTreeSet, HashMap};

use hanji_core::{
    Block, Capabilities, DocumentModel, Engine, EngineError, ImportOptions, ImportReport, Imported,
    Kind, Remainder, Report, Resolved, TextModel,
};
use hanji_format::{self as fmt, Diagnostic, FrontMatter};
use serde::{Deserialize, Serialize};

pub use hanji_package::{package, xml};

use crate::header::Header;
use crate::owpml::{section_number, HEADER_PART};

pub struct HwpxEngine;

/// One section part around its paragraphs, stored once.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SectionShell {
    pub part: String,
    pub prolog: String,
    /// `<hs:sec …>` start tag.
    pub root_open: String,
    pub root_name: String,
    pub epilog: String,
    /// The run holding the section's `hp:secPr`, which leads its first paragraph.
    pub start_run: Option<String>,
    /// The start run was the head of the paragraph's first run: its children
    /// go back into that run.
    #[serde(default)]
    pub start_merged: bool,
}

/// What export needs besides the entries: the sections, and the tracked
/// changes the sections refer to (id, what it is).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PackageShell {
    pub sections: Vec<SectionShell>,
    pub tracked: Vec<(String, String)>,
    /// The manifest items the document's pictures showed at import: the
    /// ones a write may drop once no picture shows them (§5.2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<String>,
}

/// The package's section parts, in section order.
fn section_parts(parts: &[hanji_core::Part]) -> Vec<String> {
    let mut v: Vec<(u32, String)> = parts
        .iter()
        .filter_map(|p| section_number(&p.name).map(|n| (n, p.name.clone())))
        .collect();
    v.sort();
    v.into_iter().map(|x| x.1).collect()
}

impl HwpxEngine {
    /// Model text for resolved blocks and a remainder. It takes the blocks
    /// (`hanji_core::model::unresolve`).
    pub fn text_of(blocks: Vec<Block>, rem: &Remainder, template: Option<&str>) -> String {
        let front = FrontMatter::document("hwpx", template);
        let d = hanji_core::model::unresolve(blocks, &rem.styles, front, &|id| {
            rem.keep(id).cloned().expect("keep in remainder")
        });
        fmt::serialize(&d)
    }

    /// Model blocks of an import (for tests and tools).
    pub fn split(
        package: &[u8],
        opts: &ImportOptions,
    ) -> Result<(Vec<Block>, Remainder, ImportReport, import::Stats), EngineError> {
        let pkg = |m: String| EngineError::Package(m);
        let mut parts = package::read(package).map_err(pkg)?;
        if package::get(&parts, "mimetype").is_none_or(|m| !m.starts_with(b"application/hwp+zip")) {
            return Err(pkg(
                "not an hwpx package: it has no mimetype part saying application/hwp+zip".into(),
            ));
        }
        let names = section_parts(&parts);
        if names.is_empty() {
            return Err(pkg("the package has no Contents/section0.xml".into()));
        }
        let mut sections = vec![];
        for n in &names {
            let d = xml::parse(package::get(&parts, n).unwrap())
                .map_err(|e| pkg(format!("{n}: {e}")))?;
            if d.root.name != "hs:sec" || !d.root.attrs.iter().any(|a| a.0 == "xmlns:hp") {
                return Err(pkg(format!(
                    "{n}: the section must be <hs:sec> with the paragraph namespace as hp: (other prefixes are not supported yet)"
                )));
            }
            sections.push((n.clone(), d));
        }
        let mut report = ImportReport::default();
        if opts.neutralise {
            safety::neutralise(&mut parts, &mut sections, &mut report).map_err(pkg)?;
        }
        safety::surface(&parts, &sections, &mut report);
        let header = Header::read(package::get(&parts, HEADER_PART)).map_err(pkg)?;
        let mut imp = import::Importer::new(&header).with_images(picture::images(&parts));
        let mut blocks = vec![];
        let mut shells = vec![];
        for (k, (name, d)) in sections.iter().enumerate() {
            let start = imp
                .section(k, &d.root, &mut blocks)
                .map_err(|e| pkg(format!("{name}: {e}")))?;
            shells.push(SectionShell {
                part: name.clone(),
                prolog: d.prolog.clone(),
                root_open: d.root.open_tag(),
                root_name: d.root.name.clone(),
                epilog: d.epilog.clone(),
                start_merged: start.as_ref().is_some_and(|s| s.1),
                start_run: start.map(|s| s.0.to_xml()),
            });
        }
        let mut split = imp.finish(blocks);
        hanji_core::model::mark_shown(&mut split.styles, &split.blocks);
        let namespaces = sections[0]
            .1
            .root
            .attrs
            .iter()
            .filter_map(|(k, v)| xml::ns_prefix(k).map(|p| (p.to_string(), v.clone())))
            .collect();
        for p in &mut parts {
            if names.contains(&p.name) {
                p.data.clear();
            }
        }
        let shell = PackageShell {
            sections: shells,
            tracked: split.tracked,
            images: picture_items(&split.entries),
        };
        let rem = Remainder {
            format: "hwpx".into(),
            namespaces,
            shell: vec![serde_json::to_string(&shell).unwrap()],
            styles: split.styles,
            entries: split.entries,
            parts,
            next_id: split.next_id,
        };
        Ok((split.blocks, rem, report, split.stats))
    }
}

/// The Document grammar against an hwpx remainder, with what Hancom does
/// to an edit that placement alone does not (overlaid characters, §5.2).
pub struct HwpxModel;

impl TextModel for HwpxModel {
    fn resolve(
        &self,
        text: &str,
        rem: &Remainder,
        caps: Capabilities,
    ) -> Result<Resolved, Vec<Diagnostic>> {
        DocumentModel.resolve(text, rem, caps)
    }

    fn restyle(&self, new: &Resolved, rem: &mut Remainder) {
        DocumentModel.restyle(new, rem);
    }

    fn settle(
        &self,
        before: &Remainder,
        _old: &[Block],
        new: &[Block],
        after: &mut Remainder,
        report: &mut Report,
    ) {
        compose::settle(before, new, after, report);
    }
}

impl Engine for HwpxEngine {
    fn format(&self) -> &'static str {
        "hwpx"
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities::FORMATTING
    }

    fn import(&self, package: &[u8], opts: &ImportOptions) -> Result<Imported, EngineError> {
        let (blocks, remainder, report, _) = Self::split(package, opts)?;
        let text = Self::text_of(blocks, &remainder, opts.template.as_deref());
        Ok(Imported::new(text, remainder, report))
    }

    fn export(&self, text: &str, rem: &Remainder) -> Result<Vec<u8>, EngineError> {
        self.export_with_files(text, rem, &picture::Files::new())
    }
}

impl HwpxEngine {
    /// [`Engine::export`] with the files the host hands the write, by the
    /// name a picture's `src` gives them (§5.2, a picture from a file).
    pub fn export_with_files(
        &self,
        text: &str,
        rem: &Remainder,
        files: &picture::Files,
    ) -> Result<Vec<u8>, EngineError> {
        let hanji_core::Resolved {
            mut blocks, styles, ..
        } = hanji_core::model_of(text, rem, self.capabilities()).map_err(EngineError::Invalid)?;
        let mut rem = rem.clone();
        hanji_core::model::restyle(&mut rem.styles, &styles, &blocks);
        complete_pictures(&mut blocks, &rem, files);
        let refused = link::apply(&mut blocks, &mut rem);
        if !refused.is_empty() {
            return Err(EngineError::Refused(refused.join("\n")));
        }
        write_package(&rem, export_sections_with(&blocks, &rem, files)?)
    }
}

/// New pictures' sizes and 개체 설명문 where the text leaves them out (§5.2).
fn complete_pictures(blocks: &mut [Block], rem: &Remainder, files: &picture::Files) {
    if let Ok(shell) = shell_of(rem) {
        let width = |k: usize| shell.sections.get(k).map(|s| export::text_width(s) as i64);
        picture::complete_sizes(blocks, rem, files, &width);
    }
}

/// The manifest items the picture wraps of `entries` show.
fn picture_items(entries: &[hanji_core::Entry]) -> Vec<String> {
    let mut out: Vec<String> = entries
        .iter()
        .filter(|e| e.kind == Kind::Wrap && e.meta.tag == hanji_core::place::PICTURE)
        .filter_map(|e| picture::shown(&xml::fragment(e.xml.first()?)).map(|s| s.item))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The package shell of a remainder.
fn shell_of(rem: &Remainder) -> Result<PackageShell, EngineError> {
    serde_json::from_str(
        rem.shell
            .first()
            .ok_or_else(|| EngineError::Package("remainder has no package shell".into()))?,
    )
    .map_err(|e| EngineError::Package(e.to_string()))
}

impl HwpxEngine {
    /// A new revision's blocks with what its text could not show (§5.2): a
    /// paragraph that had no text, and has now without writing its own
    /// `{…}`, keeps the formatting it had, and the text shows it from now
    /// on; a new table whose text gives its cells no box takes the look of
    /// the file's first table cell (Hancom's, solid 0.12 mm lines and
    /// centred, in a file without one); and values as hwpx holds them
    /// (border widths snapped to Hancom's, line spacing in whole percents).
    /// `rem`'s entries stop marking a paragraph whose text shows it. A new
    /// link moves from the text into `rem`; one that cannot be written stays
    /// in the text, and the export says why.
    pub fn complete(blocks: &mut [Block], rem: &mut Remainder) {
        Self::complete_with_files(blocks, rem, &picture::Files::new());
    }

    /// [`HwpxEngine::complete`] with the files the host hands the write, by
    /// the name a picture's `src` gives them (§5.2, a picture from a file):
    /// a new picture of a host's image shows the size and 개체 설명문 the
    /// write gives it, as [`HwpxEngine::export_with_files`] writes them.
    /// Pass the same files to both.
    pub fn complete_with_files(blocks: &mut [Block], rem: &mut Remainder, files: &picture::Files) {
        use hanji_format::{styled, Cell, Inline, Props};
        complete_pictures(blocks, rem, files);
        link::apply(blocks, rem);
        if !rem.styles.formatting {
            return;
        }
        for s in &mut rem.styles.paragraph {
            format::snap_props(&mut s.props);
        }
        let Ok(header) = Header::read(package::get(&rem.parts, HEADER_PART)) else {
            return;
        };
        let f = export::Fmt::new(&rem.styles);
        // A new table's cells, as export draws them.
        let look = match rem.entries.iter().find(|e| e.kind == Kind::Tc) {
            Some(e) => header.cell_box(&xml::fragment(&e.xml[0]), &xml::fragment(&e.xml[1])),
            None => {
                let mut p = Props::new();
                let line = hanji_format::Key::BorderTop
                    .parse(Some("0.34pt solid #000000"))
                    .unwrap();
                for k in hanji_format::Key::SIDES {
                    p.set(k, line.clone());
                }
                p.set(
                    hanji_format::Key::Valign,
                    hanji_format::Value::Choice("middle".into()),
                );
                p
            }
        }
        .diff(&styled::box_default());
        for (bi, b) in blocks.iter_mut().enumerate() {
            let Block::Table(t) = b else { continue };
            let new = !rem
                .entries
                .iter()
                .any(|e| e.kind == Kind::Tbl && e.path == [bi] && e.meta.tag.is_empty());
            if new && t.boxes.iter().flatten().all(Props::is_empty) {
                t.boxes = t
                    .rows
                    .iter()
                    .map(|r| {
                        r.iter()
                            .map(|c| {
                                if matches!(c, Cell::Text(_)) {
                                    look.clone()
                                } else {
                                    Props::new()
                                }
                            })
                            .collect()
                    })
                    .collect();
            }
        }
        let unshown = rem.first_by_path(|e| e.kind == Kind::Ppr && e.meta.unshown);
        let mut fill = |path: Vec<usize>, style: &str, content: &mut Inline, props: &mut Props| {
            format::snap_props(props);
            for u in &mut content.units {
                format::snap_props(&mut u.props);
            }
            if !styled::shows(content) {
                return;
            }
            // Each path comes once, so the first unshown entry is still unshown.
            let Some(&i) = unshown.get(&path) else {
                return;
            };
            let e = &mut rem.entries[i];
            e.meta.unshown = false;
            if !props.is_empty() {
                return;
            }
            let x = xml::fragment(&e.xml[0]);
            let sid = e.meta.style.clone().unwrap_or_else(|| "0".into());
            let style = if style.is_empty() {
                rem.styles
                    .paragraph_name(&sid)
                    .unwrap_or(&rem.styles.default_paragraph)
                    .to_string()
            } else {
                style.to_string()
            };
            let ppr = x
                .get("paraPrIDRef")
                .and_then(|v| v.parse().ok())
                .or_else(|| {
                    sid.parse()
                        .ok()
                        .and_then(|id| header.style(id))
                        .map(|st| st.para_pr)
                });
            if let Some(ppr) = ppr {
                let base = f.of(&style);
                *props = header.para_values(ppr).only(&styled::PARA_OWN).diff(base);
            }
        };
        for (bi, b) in blocks.iter_mut().enumerate() {
            match b {
                Block::Para(p) => fill(vec![bi], &p.style, &mut p.content, &mut p.props),
                Block::Table(t) => {
                    for bx in t.boxes.iter_mut().flatten() {
                        format::snap_props(bx);
                    }
                    for (ri, row) in t.rows.iter_mut().enumerate() {
                        for (ci, c) in row.iter_mut().enumerate() {
                            if let Cell::Text(ps) = c {
                                for (k, p) in ps.iter_mut().enumerate() {
                                    let style = p.style.clone().unwrap_or_default();
                                    fill(vec![bi, ri, ci, k], &style, &mut p.content, &mut p.props);
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        Self::level_indents(blocks, rem, &header, &f);
    }

    /// A new list item, or one the text moved to another level, takes its
    /// level's indent (§5.2) from the nearest item at that level, of its
    /// kind, that is where it was (in its own list first), as export takes
    /// its shape; unless its text writes an indent of its own.
    fn level_indents(blocks: &mut [Block], rem: &Remainder, header: &Header, f: &export::Fmt) {
        let ind = import::LIST_INDENT;
        let ppr = rem.first_by_path(|e| e.kind == Kind::Ppr);
        let own = |bi: usize| ppr.get([bi].as_slice()).map(|&i| &rem.entries[i]);
        fn item_of(b: &Block) -> Option<(hanji_core::ListItem, &hanji_core::Para)> {
            match b {
                Block::Para(p) => p.item.map(|i| (i, p)),
                _ => None,
            }
        }
        let style_of = |p: &hanji_core::Para| {
            if p.style.is_empty() {
                rem.styles.item_style().to_string()
            } else {
                p.style.clone()
            }
        };
        let stable = |k: usize| {
            item_of(&blocks[k]).is_some_and(|(i, _)| {
                own(k)
                    .and_then(|e| e.meta.item)
                    .is_some_and(|w| w.level == i.level)
            })
        };
        // Where each run of items begins and ends, and the stable items of
        // each level and kind in order: one pass each, since a search from
        // every new item would be quadratic in a text of many.
        let n = blocks.len();
        let is_item = |k: usize| item_of(&blocks[k]).is_some();
        let mut lo_of = vec![0; n];
        for k in 0..n {
            lo_of[k] = if k > 0 && is_item(k - 1) {
                lo_of[k - 1]
            } else {
                k
            };
        }
        let mut hi_of = vec![0; n];
        for k in (0..n).rev() {
            hi_of[k] = if k + 1 < n && is_item(k + 1) {
                hi_of[k + 1]
            } else {
                k
            };
        }
        let mut stable_at: HashMap<(usize, bool), Vec<usize>> = HashMap::new();
        for k in (0..n).filter(|&k| stable(k)) {
            if let Some((i, _)) = item_of(&blocks[k]) {
                stable_at.entry((i.level, i.ordered)).or_default().push(k);
            }
        }
        let mut fixes = vec![];
        for bi in 0..n {
            let Some((it, p)) = item_of(&blocks[bi]) else {
                continue;
            };
            let e = own(bi);
            let moved = e
                .and_then(|e| e.meta.item)
                .is_some_and(|w| w.level != it.level);
            if e.is_some() && !moved {
                continue;
            }
            let base = f.of(&style_of(p)).only(&ind);
            if let Some(e) = e {
                // Moved: an indent it had is carried, not written.
                let x = xml::fragment(&e.xml[0]);
                let ppr = x.get("paraPrIDRef").and_then(|v| v.parse().ok());
                let had = ppr
                    .map(|id| header.para_values(id).only(&ind).diff(&base))
                    .unwrap_or_default();
                if p.props.only(&ind) != had {
                    continue;
                }
            } else if !p.props.only(&ind).is_empty() {
                continue;
            }
            let (lo, hi) = (lo_of[bi], hi_of[bi]);
            // In its own list first, then the nearest, then the earlier: the
            // stable neighbour on either side is the one, since its own list
            // is the run around it.
            let at = stable_at
                .get(&(it.level, it.ordered))
                .map_or(&[][..], Vec::as_slice);
            let split = at.partition_point(|&k| k < bi);
            let before = split.checked_sub(1).map(|i| at[i]);
            let after = at[split..].iter().copied().find(|&k| k != bi);
            let near = [before, after]
                .into_iter()
                .flatten()
                .min_by_key(|&k| (!(lo..=hi).contains(&k), k.abs_diff(bi), k));
            let Some((_, q)) = near.and_then(|k| item_of(&blocks[k])) else {
                continue;
            };
            let eff = f.of(&style_of(q)).only(&ind).overlay(&q.props.only(&ind));
            fixes.push((bi, eff.diff(&base)));
        }
        for (bi, want) in fixes {
            if let Block::Para(p) = &mut blocks[bi] {
                p.props = p.props.without(&ind).overlay(&want);
            }
        }
    }
}

/// What export writes: the section parts, and `header.xml` when it gained shapes.
#[non_exhaustive]
pub struct Exported {
    pub sections: Vec<(String, Vec<u8>)>,
    pub header: Option<Vec<u8>>,
    /// New images, their manifest items, and images no picture shows.
    pub pictures: picture::Changes,
}

/// The package: `rem`'s parts, with the exported ones in place.
pub fn write_package(rem: &Remainder, out: Exported) -> Result<Vec<u8>, EngineError> {
    let mut parts = rem.parts.clone();
    let by: HashMap<&str, &Vec<u8>> = out.sections.iter().map(|(n, d)| (n.as_str(), d)).collect();
    for p in &mut parts {
        if let Some(d) = by.get(p.name.as_str()) {
            p.data = (*d).clone();
        } else if p.name == HEADER_PART {
            if let Some(h) = &out.header {
                p.data = h.clone();
            }
        }
    }
    parts.retain(|p| !out.pictures.remove.contains(&p.name));
    for (name, data, deflate) in out.pictures.put {
        match parts.iter_mut().find(|p| p.name == name) {
            Some(p) => p.data = data,
            None => parts.push(hanji_core::Part {
                name,
                data,
                dos_time: parts.first().map_or(0, |p| p.dos_time),
                external_attr: 0,
                deflate,
            }),
        }
    }
    package::write(&parts).map_err(EngineError::Package)
}

/// Every paragraph of a package whose layout cache points past its end
/// ([`owpml::stale_layout`]), by section part: the check the corpus test
/// and the Office kit run on every hwpx export (rhwp lays the paragraphs
/// out again and does not see it; Hancom asks to repair the file).
pub fn layout_problems(package: &[u8]) -> Result<Vec<String>, String> {
    let parts = package::read(package)?;
    let mut out = vec![];
    for name in section_parts(&parts) {
        let d =
            xml::parse(package::get(&parts, &name).unwrap()).map_err(|e| format!("{name}: {e}"))?;
        out.extend(
            owpml::layout_problems(&d.root)
                .into_iter()
                .map(|p| format!("{name}: {p}")),
        );
    }
    Ok(out)
}

/// The section parts (and header) for resolved blocks placed against `rem`.
pub fn export_sections(blocks: &[Block], rem: &Remainder) -> Result<Exported, EngineError> {
    export_sections_with(blocks, rem, &picture::Files::new())
}

/// [`export_sections`] with the files the host hands the write.
pub fn export_sections_with(
    blocks: &[Block],
    rem: &Remainder,
    files: &picture::Files,
) -> Result<Exported, EngineError> {
    let refused = EngineError::Refused;
    let shell = shell_of(rem)?;
    let plan = picture::Plan::new(blocks, rem, files).map_err(refused)?;
    let mut header =
        Header::read(package::get(&rem.parts, HEADER_PART)).map_err(EngineError::Package)?;
    let lists = hanji_core::plan_lists(blocks, &rem.entries, &mut header).map_err(refused)?;
    tracked_groups_intact(blocks, rem).map_err(refused)?;
    // The style section (§5.2): changed styles point at new shapes, new ones are written.
    let mut styles = rem.styles.clone();
    if styles.formatting {
        header.write_styles(&mut styles).map_err(refused)?;
    }
    let mut ex =
        export::Exporter::new(&styles, header, &shell, &rem.entries, lists).pictures(&plan);
    if styles.formatting {
        ex = ex.formatted(export::Fmt::new(&styles));
    }
    let body = ex.body(blocks).map_err(refused)?;
    // Every tracked change the file had is still referred to (§10.2: never dropped).
    let mut seen = BTreeSet::new();
    for (_, paras) in &body {
        for p in paras {
            owpml::tracked_ids(p, &mut |v| {
                seen.insert(v);
            });
        }
    }
    if let Some((_, what)) = shell.tracked.iter().find(|(id, _)| !seen.contains(id)) {
        return Err(refused(format!(
            "the edit removes a {what}; tracked changes cannot be dropped on export. Keep its placeholder, or accept or reject the change in Hancom first"
        )));
    }
    let mut names: Vec<&str> = shell.sections.iter().map(|s| s.part.as_str()).collect();
    names.sort_by_key(|n| section_number(n));
    let mut sections = vec![];
    for ((s, paras), name) in body.into_iter().zip(names) {
        let mut x = s.prolog.clone();
        x.push_str(&s.root_open);
        for mut p in paras {
            // Never a layout cache that points past its paragraph: Hancom
            // asks to repair such a file. A cache counts the section's start
            // run (`hp:secPr` and its controls) in the paragraph that held
            // it; when an edit puts another paragraph first, the run moves
            // there and the old first paragraph's lines can start past its
            // end. Without its cache Hancom lays the paragraph out again. A
            // cache still inside its paragraph stays: Hancom opens those.
            owpml::drop_stale_layouts(&mut p);
            xml::write_element(&p, &mut x);
        }
        x.push_str(&format!("</{}>", s.root_name));
        x.push_str(&s.epilog);
        sections.push((name.to_string(), x.into_bytes()));
    }
    let pictures = plan.changes(&sections, &shell.images).map_err(refused)?;
    Ok(Exported {
        sections,
        header: ex.header.part(),
        pictures,
    })
}

/// The paragraphs of one tracked change stay together, all of them and in
/// their order: a change that spans paragraphs cannot be cut, shortened or
/// reordered. (A paragraph inside the change holds no mark of it, so the
/// census of tracked-change ids alone would not see it go.)
fn tracked_groups_intact(blocks: &[Block], rem: &Remainder) -> Result<(), String> {
    let mut last: HashMap<&str, (usize, u64)> = HashMap::new();
    let mut count: HashMap<&str, (usize, Option<usize>, &str)> = HashMap::new();
    // Page breaks are paragraph properties in hwpx: they do not part a change.
    let is_break = |b: &Block| matches!(b, Block::Para(p) if export::is_page_break(&p.content));
    for (bi, b) in blocks.iter().filter(|b| !is_break(b)).enumerate() {
        let Block::Keep(id) = b else { continue };
        let Some(e) = rem
            .entries
            .iter()
            .find(|e| e.kind == Kind::Bkeep && e.meta.keep.as_ref().is_some_and(|k| &k.id == id))
        else {
            continue;
        };
        if e.meta
            .keep
            .as_ref()
            .is_none_or(|k| k.kind != "tracked-change")
        {
            continue;
        }
        let g = e.meta.aux[0].as_str();
        let s = e.meta.keep.as_ref().unwrap().summary.as_str();
        if let Some((pb, pseq)) = last.get(g) {
            if *pb + 1 != bi || *pseq > e.seq {
                return Err(format!("a tracked change that spans paragraphs was cut or reordered ({s}); keep its placeholders together and in order"));
            }
        }
        last.insert(g, (bi, e.seq));
        let total = e.meta.aux.get(1).and_then(|n| n.parse().ok());
        count.entry(g).or_insert((0, total, s)).0 += 1;
    }
    if let Some((_, _, s)) = count
        .values()
        .find(|(n, total, _)| total.is_some_and(|t| *n != t))
    {
        return Err(format!("the edit removes a paragraph of a tracked change that spans paragraphs ({s}); tracked changes cannot be dropped on export. Keep its placeholders, or accept or reject the change in Hancom first"));
    }
    Ok(())
}
