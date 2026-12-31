//! hanji's preview (DESIGN.md §2 rules 4–5, §7, §7.1): renders the package
//! an export writes, one SVG per slide, with the fonts each slide draws
//! subset and embedded, an HTML viewer that marks substituted text, and PNG.
//! PPTX through rpptx, experimental DOCX through rdocx, experimental HWPX
//! through rhwp, and bounded read-only XLSX worksheet windows. XLSX windows
//! are grids, not printed pages.
//!
//! The pipeline: the export's bytes → the engine-compat transforms of
//! [`prep`] on a copy → rpptx resolves the slides → every run's font
//! request (the typeface rpptx would pick, and the script of its text) is
//! resolved by [`fonts`] and handed to rpptx's layout as a face of its own
//! ([`sfnt`]: renamed, 1.2 em lines) → the layout is lowered to SVG
//! ([`svg`], from rdocx) → the fonts report is read off the layout.
//!
//! [`render_pptx_with_fonts`] and [`render_pptx_with_resolver`] take bytes on
//! native and WASM targets. The default `host-fonts` feature retains the native
//! font-directory/system-font and stored-file adapters; disable it for a byte-only build.

pub mod docx;
pub mod fonts;
#[cfg(feature = "hwpx")]
pub mod hwpx;
mod images;
pub mod page;
#[cfg(feature = "hwpx")]
mod page_svg;
pub mod prep;
pub mod quality;
pub mod sfnt;
#[cfg(all(feature = "host-fonts", not(target_family = "wasm")))]
pub mod store;
pub mod subset;
mod svg;
pub mod xlsx;

pub use fonts::{FontData, FontResolver, ResolvedFont};
pub use images::ImageLimits;
/// A nonfatal rendering or font-embedding fallback and its source path.
pub use svg::SvgDiagnostic as Diagnostic;

use std::collections::{BTreeMap, BTreeSet, HashMap};
#[cfg(all(feature = "host-fonts", not(target_family = "wasm")))]
use std::path::PathBuf;
use std::sync::Arc;

use oxml_layout::{FontFile, FontId, LayoutResult, PositionedElement};
use rpptx_layout::{
    ResolvedBullet, ResolvedContent, ResolvedRunStyle, ResolvedTextBody, ResolvedTextRun,
};
use serde::Serialize;

use fonts::{Fonts, Metrics, Script, Source};

/// Caller fonts and alias policy. Assets remain inside the PPTX package.
/// The default uses only document-embedded and bundled fonts, with no host
/// discovery; [`FontOptions::with_system_fonts`] adds the installed fonts.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct FontOptions {
    pub fonts: Vec<FontData>,
    pub aliases: Option<fonts::Aliases>,
    /// Whether installed system fonts are searched, after `fonts` and the
    /// document's own and before the bundled faces.
    #[cfg(all(feature = "system-fonts", not(target_family = "wasm")))]
    pub system_fonts: bool,
}

impl FontOptions {
    pub fn from_fonts(fonts: Vec<FontData>) -> FontOptions {
        FontOptions {
            fonts,
            ..FontOptions::default()
        }
    }

    pub fn with_aliases(mut self, aliases: fonts::Aliases) -> FontOptions {
        self.aliases = Some(aliases);
        self
    }

    /// Search the installed system fonts too. They are scanned once per
    /// process, so a font installed later is found after a restart. The same
    /// document can then lay out differently on two machines, as it does in
    /// the application that made it.
    #[cfg(all(feature = "system-fonts", not(target_family = "wasm")))]
    pub fn with_system_fonts(mut self) -> FontOptions {
        self.system_fonts = true;
        self
    }
}

/// Where the preview finds fonts.
#[derive(Clone, Debug)]
#[cfg(all(feature = "host-fonts", not(target_family = "wasm")))]
#[non_exhaustive]
pub struct Options {
    /// Font files and directories, searched first (`--font-dir`, `HANJI_FONT_DIR`).
    pub font_dirs: Vec<PathBuf>,
    /// Whether installed system fonts are searched (after the font directories).
    pub system_fonts: bool,
}

#[cfg(all(feature = "host-fonts", not(target_family = "wasm")))]
impl Default for Options {
    fn default() -> Options {
        Options {
            font_dirs: vec![],
            system_fonts: true,
        }
    }
}

#[cfg(all(feature = "host-fonts", not(target_family = "wasm")))]
impl Options {
    /// Document-embedded and bundled fonts only: no extra directories, no
    /// system fonts.
    pub fn bundled_only() -> Options {
        Options {
            font_dirs: vec![],
            system_fonts: false,
        }
    }

    /// Extra font directories, without system fonts.
    pub fn font_dirs_only(font_dirs: Vec<PathBuf>) -> Options {
        Options {
            font_dirs,
            system_fonts: false,
        }
    }

    /// `font_dirs` (`--font-dir`), then `HANJI_FONT_DIR`, then system fonts.
    pub fn with_font_dirs(mut font_dirs: Vec<PathBuf>) -> Options {
        font_dirs.extend(fonts::env_font_dirs());
        Options {
            font_dirs,
            system_fonts: true,
        }
    }
}

/// A run's font as rpptx picks it (`rpptx-render` 0.13.0 `typeface_for_text`):
/// the symbol, East Asian, complex-script or Latin typeface by the text,
/// then any other. rpptx draws a run with none in Arial.
fn requested_typeface(style: &ResolvedRunStyle, text: &str) -> String {
    let preferred = if text.chars().any(|c| matches!(c as u32, 0xE000..=0xF8FF)) {
        style.symbol_typeface.as_deref()
    } else if text.chars().any(prep::is_east_asian) {
        style.east_asian_typeface.as_deref()
    } else if text
        .chars()
        .any(|c| matches!(c as u32, 0x0590..=0x10FF | 0x1780..=0x17FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF))
    {
        style.complex_script_typeface.as_deref()
    } else {
        style.latin_typeface.as_deref()
    };
    preferred
        .or(style.latin_typeface.as_deref())
        .or(style.east_asian_typeface.as_deref())
        .or(style.complex_script_typeface.as_deref())
        .or(style.symbol_typeface.as_deref())
        .unwrap_or("Arial")
        .to_string()
}

/// One font request: a requested face for one script's text, and the face
/// that draws it. rpptx sees it as the family `label`.
#[derive(Clone, Debug)]
struct Request {
    requested: String,
    script: Script,
    /// Metadata of each successfully loaded face, keyed by its actual style.
    /// A face's `drawn: None` means the script needed a Latin fallback.
    drawn: BTreeMap<(bool, bool), FaceInfo>,
    /// (bold, italic) variants the slides ask for.
    styles: BTreeSet<(bool, bool)>,
}

#[derive(Default)]
struct Requests {
    list: Vec<Request>,
    index: HashMap<(String, Script), usize>,
}

fn label(i: usize) -> String {
    format!("hanji-face-{i}")
}

impl Requests {
    /// The label for `requested` drawing `text`, noting the style.
    fn label(&mut self, requested: String, text: &str, bold: bool, italic: bool) -> String {
        let script = Script::of(text);
        let i = *self
            .index
            .entry((requested.clone(), script))
            .or_insert_with(|| {
                self.list.push(Request {
                    requested,
                    script,
                    drawn: BTreeMap::new(),
                    styles: BTreeSet::new(),
                });
                self.list.len() - 1
            });
        self.list[i].styles.insert((bold, italic));
        label(i)
    }

    fn relabel_style(&mut self, style: &mut ResolvedRunStyle, text: &str) {
        let l = self.label(
            requested_typeface(style, text),
            text,
            style.bold,
            style.italic,
        );
        style.latin_typeface = Some(l.clone());
        style.east_asian_typeface = Some(l.clone());
        style.complex_script_typeface = Some(l.clone());
        style.symbol_typeface = Some(l);
    }

    fn relabel_body(&mut self, body: &mut ResolvedTextBody) {
        for p in &mut body.paragraphs {
            let first = p.runs.iter().find_map(|r| match r {
                ResolvedTextRun::Text { style, .. } | ResolvedTextRun::Field { style, .. } => {
                    Some(style.clone())
                }
                ResolvedTextRun::Break => None,
            });
            let first = first.unwrap_or_else(|| p.end_style.clone());
            match &mut p.bullet {
                Some(ResolvedBullet::Character {
                    character,
                    font: Some(f),
                    ..
                }) => {
                    *f = self.label(f.clone(), character, first.bold, first.italic);
                }
                Some(ResolvedBullet::AutoNumber { font: Some(f), .. }) => {
                    *f = self.label(f.clone(), "1", first.bold, first.italic);
                }
                _ => {}
            }
            for r in &mut p.runs {
                match r {
                    ResolvedTextRun::Text { text, style }
                    | ResolvedTextRun::Field { text, style, .. } => self.relabel_style(style, text),
                    ResolvedTextRun::Break => {}
                }
            }
            self.relabel_style(&mut p.end_style, "");
        }
    }

    fn relabel_content(&mut self, content: &mut ResolvedContent) {
        match content {
            ResolvedContent::Text(body) => self.relabel_body(body),
            ResolvedContent::Table(t) => {
                for cell in t.rows.iter_mut().flat_map(|r| &mut r.cells) {
                    if let Some(body) = &mut cell.text {
                        self.relabel_body(body);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Glyph runs inside groups: rpptx lays out a group before the preview's
/// fonts apply, so their font ids are its deterministic manager's.
fn group_runs(elements: &mut [PositionedElement], f: &mut dyn FnMut(&mut FontId, &str)) {
    for e in elements {
        match e {
            PositionedElement::Text(r) => f(&mut r.font_id, &r.text),
            PositionedElement::MultilingualText(r) => f(&mut r.font_id, &r.logical_text),
            PositionedElement::Group(g) => group_runs(&mut g.children, f),
            PositionedElement::MarkedContent { children, .. } => group_runs(children, f),
            _ => {}
        }
    }
}

// Rebind complete ordinary runs, retaining authored spacing when the old and
// new glyph-to-character contracts agree. Rich runs retain their exact engine
// face and cluster/positioning vectors until that contract can be relaid out.
fn rebind_group_text(
    elements: &mut [PositionedElement],
    stock_fonts: &HashMap<FontId, (String, bool, bool)>,
    originals: &HashMap<FontId, FontId>,
    requests: &Requests,
    fonts: &mut oxml_layout::FontManager,
) -> Result<usize, String> {
    let mut retained = 0;
    for element in elements {
        match element {
            PositionedElement::Text(run) => {
                let old_id = run.font_id;
                let Some(&original) = originals.get(&old_id) else {
                    continue;
                };
                let Some((family, bold, italic)) = stock_fonts.get(&old_id) else {
                    continue;
                };
                let selected = requests
                    .index
                    .get(&(family.clone(), Script::of(&run.text)))
                    .and_then(|&i| fonts.resolve_font(Some(&label(i)), *bold, *italic).ok());
                let Some(selected) = selected else {
                    run.font_id = original;
                    retained += 1;
                    continue;
                };
                let before = fonts
                    .shape_text(original, &run.text, run.font_size)
                    .map_err(|e| format!("cannot inspect original group shaping: {e}"))?;
                let mut after = fonts
                    .shape_text(selected, &run.text, run.font_size)
                    .map_err(|e| format!("cannot shape group text with its drawing font: {e}"))?;
                let original_matches = before.glyph_ids == run.glyph_ids
                    && before.advances.len() == run.advances.len();
                let spacing: Vec<f64> = run
                    .advances
                    .iter()
                    .zip(&before.advances)
                    .map(|(a, b)| a - b)
                    .collect();
                let has_spacing = spacing.iter().any(|x| x.abs() > 1e-8);
                let same_character_mapping = run.text.chars().count() == before.glyph_ids.len()
                    && before.glyph_ids.len() == after.glyph_ids.len()
                    && run
                        .text
                        .chars()
                        .all(|c| c.is_ascii() || prep::is_east_asian(c));
                if !original_matches || (has_spacing && !same_character_mapping) {
                    run.font_id = original;
                    retained += 1;
                    continue;
                }
                if has_spacing {
                    for (advance, extra) in after.advances.iter_mut().zip(spacing) {
                        *advance += extra;
                    }
                }
                run.font_id = selected;
                run.glyph_ids = after.glyph_ids;
                run.advances = after.advances;
            }
            PositionedElement::MultilingualText(run) => {
                if let Some(&original) = originals.get(&run.font_id) {
                    run.font_id = original;
                    retained += 1;
                }
            }
            PositionedElement::Group(group) => {
                retained +=
                    rebind_group_text(&mut group.children, stock_fonts, originals, requests, fonts)?
            }
            PositionedElement::MarkedContent { children, .. } => {
                retained += rebind_group_text(children, stock_fonts, originals, requests, fonts)?
            }
            _ => {}
        }
    }
    Ok(retained)
}

/// What the layout's face `FontId` stands for.
#[derive(Clone, Debug)]
struct FaceInfo {
    requested: String,
    script: Script,
    /// The drawn face's family, `None` when nothing drew the script.
    drawn: Option<String>,
    source: Option<Source>,
    metrics: Metrics,
}

impl FaceInfo {
    fn substituted(&self) -> bool {
        self.metrics != Metrics::Original
    }

    fn tooltip(&self) -> String {
        match &self.drawn {
            Some(d) => format!(
                "{} → {d} (metrics: {})",
                self.requested,
                self.metrics.name()
            ),
            None => format!("{}: no font draws this text", self.requested),
        }
    }
}

/// A rendered deck.
pub struct Preview {
    layout: LayoutResult,
    image_limits: ImageLimits,
    image_plan: images::ImagePlan,
    faces: HashMap<FontId, FaceInfo>,
    /// Characters drawn per page and face.
    chars: Vec<BTreeMap<FontId, BTreeSet<char>>>,
    /// Identical character sets share the exact subset bytes across pages/viewer.
    page_subsets: Vec<PreparedSubsets>,
    document_subsets: PreparedSubsets,
    pub fonts: FontsReport,
    /// Missing fonts, font-directory problems, and summaries of rendering fallbacks.
    pub warnings: Vec<String>,
    /// Nonfatal renderer and font-embedding diagnostics, available before output is requested.
    /// Paths use zero-based page/element indices; document-wide paths are reported once.
    pub diagnostics: Vec<Diagnostic>,
}

/// One page's dimensions, in points (72 points per inch).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[non_exhaustive]
pub struct PageInfo {
    pub index: usize,
    pub width: f64,
    pub height: f64,
}

/// A page job's requested encoding. Raster DPI must be finite and positive.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum PageFormat {
    Svg,
    Png { dpi: f64 },
}

/// Use the same rounded, nonzero pixel dimensions for validation, allocation and drawing.
fn png_dimensions(width: f64, height: f64, dpi: f64) -> Result<(u32, u32), String> {
    if !dpi.is_finite() || dpi <= 0.0 {
        return Err("PNG DPI must be finite and positive".into());
    }
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return Err("PNG page dimensions must be finite and positive".into());
    }
    let scale = dpi / 72.0;
    let (width, height) = (
        (width * scale).round().max(1.0),
        (height * scale).round().max(1.0),
    );
    if !width.is_finite()
        || !height.is_finite()
        || width > u32::MAX as f64
        || height > u32::MAX as f64
    {
        return Err("PNG page dimensions cannot be rasterized at this DPI".into());
    }
    Ok((width as u32, height as u32))
}

/// Owned output buffers; adapters decide how to transfer/display them.
#[derive(Debug)]
#[non_exhaustive]
pub enum PageData {
    Svg(String),
    Png(Vec<u8>),
}

#[derive(Debug)]
#[non_exhaustive]
pub struct RenderedPage {
    pub page: PageInfo,
    pub data: PageData,
    /// Document-wide diagnostics and those for this page; paths are unchanged.
    pub diagnostics: Vec<Diagnostic>,
}

/// Paged document formats. XLSX uses the explicit worksheet-window API.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentKind {
    Pptx,
    Docx,
    Hwpx,
}

/// The common page-job interface over the two existing renderer outputs.
#[non_exhaustive]
pub enum DocumentPreview {
    Layout(Box<Preview>),
    #[cfg(feature = "hwpx")]
    Hwpx(hwpx::Preview),
}

/// Portable document job. Caller fonts are bytes, and no host fonts are searched.
pub fn render_document_with_fonts(
    kind: DocumentKind,
    bytes: &[u8],
    fonts: &FontOptions,
) -> Result<DocumentPreview, String> {
    match kind {
        DocumentKind::Pptx => render_pptx_with_fonts(bytes, fonts)
            .map(|preview| DocumentPreview::Layout(Box::new(preview))),
        DocumentKind::Docx => docx::render_with_fonts(bytes, fonts)
            .map(|preview| DocumentPreview::Layout(Box::new(preview))),
        #[cfg(feature = "hwpx")]
        DocumentKind::Hwpx => hwpx::render_with_fonts(bytes, fonts).map(DocumentPreview::Hwpx),
        #[cfg(not(feature = "hwpx"))]
        DocumentKind::Hwpx => Err("HWPX preview requires the hanji-preview hwpx feature".into()),
    }
}

impl DocumentPreview {
    /// Supply the same input kind used to construct this job. The report does
    /// not identify a format from warning text or assert native completeness.
    pub fn quality(&self, kind: DocumentKind) -> quality::QualityReport {
        match self {
            Self::Layout(p) => p.quality(kind),
            #[cfg(feature = "hwpx")]
            Self::Hwpx(p) => p.quality(),
        }
    }

    pub fn html_with_quality(&self, title: &str, kind: DocumentKind) -> String {
        quality::add_html_notice(self.html(title), &self.quality(kind))
    }
    pub fn page_count(&self) -> usize {
        match self {
            Self::Layout(p) => p.slide_count(),
            #[cfg(feature = "hwpx")]
            Self::Hwpx(p) => p.page_count(),
        }
    }
    pub fn page_info(&self, index: usize) -> Option<PageInfo> {
        match self {
            Self::Layout(p) => p.page_info(index),
            #[cfg(feature = "hwpx")]
            Self::Hwpx(p) => p.page_info(index),
        }
    }
    pub fn render_page(&self, index: usize, format: PageFormat) -> Result<RenderedPage, String> {
        match self {
            Self::Layout(p) => p.render_page(index, format),
            #[cfg(feature = "hwpx")]
            Self::Hwpx(p) => p.render_page(index, format),
        }
    }
    pub fn fonts(&self) -> &FontsReport {
        match self {
            Self::Layout(p) => &p.fonts,
            #[cfg(feature = "hwpx")]
            Self::Hwpx(p) => &p.fonts,
        }
    }
    pub fn warnings(&self) -> &[String] {
        match self {
            Self::Layout(p) => &p.warnings,
            #[cfg(feature = "hwpx")]
            Self::Hwpx(p) => &p.warnings,
        }
    }
    pub fn diagnostics(&self) -> &[Diagnostic] {
        match self {
            Self::Layout(p) => &p.diagnostics,
            #[cfg(feature = "hwpx")]
            Self::Hwpx(p) => &p.diagnostics,
        }
    }
    pub fn html(&self, title: &str) -> String {
        match self {
            Self::Layout(p) => p.html(title),
            #[cfg(feature = "hwpx")]
            Self::Hwpx(p) => p.html(title),
        }
    }
}
type Subsets = Vec<(FontId, Arc<[u8]>)>;
type PreparedSubsets = Vec<(FontId, Option<Arc<[u8]>>)>;
type SubsetCache = BTreeMap<FontId, BTreeMap<BTreeSet<char>, Result<Option<Arc<[u8]>>, String>>>;
// A performance cache, not an output limit: validated uncached subsets are recreated on demand.
const SUBSET_CACHE_BYTES: usize = 16 * 1024 * 1024;

/// `fonts` in the preview result (DESIGN.md §7.1).
#[derive(Clone, Debug, Default, Serialize)]
#[non_exhaustive]
pub struct FontsReport {
    pub substituted: Vec<Substituted>,
    pub drawn_as_requested: Vec<AsRequested>,
    pub missing_glyphs: Vec<MissingGlyph>,
    /// How many distinct characters are missing (`missing_glyphs` lists at most 100).
    #[serde(skip_serializing_if = "is_zero")]
    pub missing_glyphs_total: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

#[derive(Clone, Debug, Serialize)]
#[non_exhaustive]
pub struct Substituted {
    pub requested: String,
    pub script: Script,
    /// The face that draws it; `None` when no face draws this script.
    pub drawn: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    pub metrics: Metrics,
    pub chars: usize,
    pub pages: Vec<usize>,
}

#[derive(Clone, Debug, Serialize)]
#[non_exhaustive]
pub struct AsRequested {
    pub requested: String,
    pub script: Script,
    pub source: Source,
    pub chars: usize,
}

#[derive(Clone, Debug, Serialize)]
#[non_exhaustive]
pub struct MissingGlyph {
    /// `U+AC00`.
    pub char: String,
    pub requested: String,
    pub pages: Vec<usize>,
}

impl MissingGlyph {
    pub fn new(
        char: impl Into<String>,
        requested: impl Into<String>,
        pages: Vec<usize>,
    ) -> MissingGlyph {
        MissingGlyph {
            char: char.into(),
            requested: requested.into(),
            pages,
        }
    }
}

const MISSING_LISTED: usize = 100;

/// "1, 3–5".
fn page_list(pages: &[usize]) -> String {
    let mut out: Vec<String> = vec![];
    let mut i = 0;
    while i < pages.len() {
        let mut j = i;
        while j + 1 < pages.len() && pages[j + 1] == pages[j] + 1 {
            j += 1;
        }
        out.push(if j > i + 1 {
            format!("{}–{}", pages[i], pages[j])
        } else if j == i + 1 {
            format!("{}, {}", pages[i], pages[j])
        } else {
            pages[i].to_string()
        });
        i = j + 1;
    }
    out.join(", ")
}

/// 1380 → "1,380".
fn thousands(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

impl FontsReport {
    /// One line per substitution and missing glyph run (the §7.1 text form).
    pub fn lines(&self) -> Vec<String> {
        let mut out = vec![];
        for s in &self.substituted {
            let what = if s.script == Script::Latin {
                String::new()
            } else {
                format!(" ({} text)", s.script.name())
            };
            let pages = format!(
                "slide{} {}",
                if s.pages.len() == 1 { "" } else { "s" },
                page_list(&s.pages)
            );
            out.push(match &s.drawn {
                Some(d) => format!(
                    "{}{what} → {d}, {} chars, {pages} (metrics: {})",
                    s.requested,
                    thousands(s.chars),
                    s.metrics.name()
                ),
                None => format!(
                    "{}{what}: no font draws it, {} chars, {pages}",
                    s.requested,
                    thousands(s.chars)
                ),
            });
        }
        if self.missing_glyphs_total > 0 {
            let shown: Vec<&str> = self
                .missing_glyphs
                .iter()
                .take(8)
                .map(|m| m.char.as_str())
                .collect();
            out.push(format!(
                "{} characters have no usable glyph in the selected drawing fonts ({}{})",
                thousands(self.missing_glyphs_total),
                shown.join(" "),
                if self.missing_glyphs_total > shown.len() {
                    " …"
                } else {
                    ""
                }
            ));
        }
        out
    }

    /// The one-line summary the CLI prints.
    pub fn summary(&self) -> String {
        if self.substituted.is_empty() && self.missing_glyphs_total == 0 {
            return format!("fonts: all {} as requested", self.drawn_as_requested.len());
        }
        // One entry per requested and drawn face, whatever the script.
        let mut merged: Vec<(&str, Option<&str>, usize)> = vec![];
        for s in &self.substituted {
            match merged
                .iter_mut()
                .find(|m| m.0 == s.requested && m.1 == s.drawn.as_deref())
            {
                Some(m) => m.2 += s.chars,
                None => merged.push((&s.requested, s.drawn.as_deref(), s.chars)),
            }
        }
        let subs: Vec<String> = merged
            .iter()
            .map(|(r, d, n)| format!("{r} → {} ({} chars)", d.unwrap_or("nothing"), thousands(*n)))
            .collect();
        let mut s = format!("fonts: {} substituted: {}", subs.len(), subs.join(", "));
        if !self.drawn_as_requested.is_empty() {
            s.push_str(&format!("; {} as requested", self.drawn_as_requested.len()));
        }
        if self.missing_glyphs_total > 0 {
            s.push_str(&format!(
                "; {} characters missing",
                thousands(self.missing_glyphs_total)
            ));
        }
        s
    }
}

/// The message for Korean text no face here draws.
pub const NO_KOREAN_FONT: &str = "no Korean font was found, so Hangul is drawn as empty boxes. Install Noto Sans CJK KR (Linux: the fonts-noto-cjk package; or from https://github.com/notofonts/noto-cjk), or pass --font-dir DIR (or set HANJI_FONT_DIR) with a Korean font such as 맑은 고딕.";

/// User-visible warning when a pie or doughnut category legend does not fit.
pub const CHART_LEGEND_OMITTED_WARNING: &str =
    "chart too small, legend omitted; enlarge the chart to show it";

/// Map a renderer diagnostic message onto the warning text shown in preview/CLI.
pub(crate) fn warning_text_for_diagnostic(message: &str) -> &str {
    if rdocx::ChartLegendOmitted::from_diagnostic_message(message).is_some() {
        CHART_LEGEND_OMITTED_WARNING
    } else {
        message
    }
}

/// PowerPoint's single line, in em.
const LINE_EM: f64 = 1.2;

/// Renders a pptx package (the bytes export wrote).
#[cfg(all(feature = "host-fonts", not(target_family = "wasm")))]
pub fn render_pptx(package: &[u8], opts: &Options) -> Result<Preview, String> {
    render_pptx_with_limits(package, opts, ImageLimits::default())
}

/// Native PPTX preview with configurable embedded-image decoded-byte budgets.
#[cfg(all(feature = "host-fonts", not(target_family = "wasm")))]
pub fn render_pptx_with_limits(
    package: &[u8],
    opts: &Options,
    limits: ImageLimits,
) -> Result<Preview, String> {
    limits.validate()?;
    let p = {
        let (input, stock) = resolve_pptx(package)?;
        let fonts = Fonts::load(&opts.font_dirs, &input.fonts, opts.system_fonts);
        layout_preview(input, stock, &fonts)?
    };
    finish_preview_with_limits(p, limits)
}

/// One document job using caller fonts, package fonts, then bundled faces.
/// Neither this function nor its built-in resolver reads host files or environment variables.
pub fn render_pptx_with_fonts(package: &[u8], opts: &FontOptions) -> Result<Preview, String> {
    render_pptx_with_fonts_and_limits(package, opts, ImageLimits::default())
}

/// Portable PPTX preview with configurable embedded-image budgets. Over-budget
/// images are omitted consistently from SVG, HTML and PNG with path diagnostics.
pub fn render_pptx_with_fonts_and_limits(
    package: &[u8],
    opts: &FontOptions,
    limits: ImageLimits,
) -> Result<Preview, String> {
    limits.validate()?;
    let p = {
        let (input, stock) = resolve_pptx(package)?;
        let fonts = Fonts::from_options(opts, &input.fonts)?;
        layout_preview(input, stock, &fonts)?
    };
    finish_preview_with_limits(p, limits)
}

/// One document job with caller-defined font selection. The resolver owns its full
/// selection/fallback policy; use [`render_pptx_with_fonts`] for the built-in policy.
/// Resolver calls stay inside Rust, not at the platform/FFI boundary.
pub fn render_pptx_with_resolver(
    package: &[u8],
    resolver: &dyn FontResolver,
) -> Result<Preview, String> {
    render_pptx_with_resolver_and_limits(package, resolver, ImageLimits::default())
}

/// Caller-defined fonts and embedded-image budgets; no host/FFI decoding hooks.
pub fn render_pptx_with_resolver_and_limits(
    package: &[u8],
    resolver: &dyn FontResolver,
    limits: ImageLimits,
) -> Result<Preview, String> {
    limits.validate()?;
    let (input, stock) = resolve_pptx(package)?;
    finish_preview_with_limits(layout_preview(input, stock, resolver)?, limits)
}

/// A PPTX layout for [`page::Layout`]: [`render_pptx_with_fonts_and_limits`]'s
/// fonts and layout, prepared for the display list instead of SVG.
pub(crate) fn layout_pptx(
    package: &[u8],
    opts: &FontOptions,
    limits: ImageLimits,
) -> Result<Preview, String> {
    limits.validate()?;
    let p = {
        let (input, stock) = resolve_pptx(package)?;
        let fonts = Fonts::from_options(opts, &input.fonts)?;
        layout_preview(input, stock, &fonts)?
    };
    finish_layout(p, limits)
}

/// Counts and diagnoses a layout for [`page::Layout`]. No font is subset:
/// a display list carries glyph outlines, not fonts.
pub(crate) fn finish_layout(mut p: Preview, limits: ImageLimits) -> Result<Preview, String> {
    p.image_limits = limits;
    p.count();
    p.image_plan = images::ImagePlan::inspect(&p.layout, p.image_limits)?;
    let mut seen = BTreeSet::new();
    append_unique(
        &mut p.diagnostics,
        &mut seen,
        svg::layout_diagnostics(&p.layout),
    );
    for k in 0..p.page_count() {
        let diagnostics = page::page_diagnostics(&p.layout, &p.image_plan, k)
            .ok_or_else(|| format!("cannot lay out page {}: the layout page is absent", k + 1))?;
        append_unique(&mut p.diagnostics, &mut seen, diagnostics);
    }
    p.summarize_diagnostics();
    Ok(p)
}

fn append_unique(
    out: &mut Vec<Diagnostic>,
    seen: &mut BTreeSet<(String, String)>,
    ds: Vec<Diagnostic>,
) {
    for d in ds {
        if seen.insert((d.path.clone(), d.message.clone())) {
            out.push(d);
        }
    }
}

fn finish_preview_with_limits(mut p: Preview, limits: ImageLimits) -> Result<Preview, String> {
    p.image_limits = limits;
    finish_preview(p)
}

// Layout temporaries and built-in font databases have been released before preflight.
// A caller-owned resolver remains under the caller's lifetime policy.
fn finish_preview(mut p: Preview) -> Result<Preview, String> {
    p.count();
    p.prepare_output()?;
    Ok(p)
}

fn resolve_pptx(package: &[u8]) -> Result<(rpptx_render::RenderInput, LayoutResult), String> {
    let prepared = prep::prepare(package)?;
    let pres = rpptx::Presentation::from_bytes(&prepared)
        .map_err(|e| format!("rpptx cannot open the deck: {e}"))?;
    pres.render_deterministic()
        .map_err(|e| format!("rpptx cannot resolve the deck: {e}"))
}

fn layout_preview(
    mut input: rpptx_render::RenderInput,
    stock: LayoutResult,
    fonts: &dyn FontResolver,
) -> Result<Preview, String> {
    let mut warnings = fonts.warnings().to_vec();

    let mut req = Requests::default();
    for slide in &mut input.slides {
        for shape in &mut slide.shapes {
            req.relabel_content(&mut shape.content);
        }
    }
    // Group content was laid out with rpptx's deterministic fonts: its runs
    // ask for the face that drew them.
    let stock_fonts: HashMap<FontId, (String, bool, bool)> = stock
        .fonts
        .iter()
        .map(|f| (f.id, (f.family.clone(), f.bold, f.italic)))
        .collect();
    let mut grouped = 0;
    let mut group_faces = BTreeMap::new();
    for shape in input.slides.iter_mut().flat_map(|s| &mut s.shapes) {
        if let ResolvedContent::Group(g) = &mut shape.content {
            group_runs(&mut g.children, &mut |id, text| {
                if let Some((family, bold, italic)) = stock_fonts.get(id) {
                    req.label(family.clone(), text, *bold, *italic);
                    group_faces
                        .entry(*id)
                        .and_modify(|script| {
                            if Script::of(text) != Script::Latin {
                                *script = Script::of(text);
                            }
                        })
                        .or_insert(Script::of(text));
                    grouped += 1;
                }
            });
        }
    }
    if grouped > 0 {
        warnings.push(format!(
            "{grouped} text runs in groups retain rpptx's precomputed line breaks and origins; ordinary glyph runs use the selected drawing font's advances"
        ));
    }

    let mut files = vec![];
    let mut file_faces = vec![];
    for (i, r) in req.list.iter_mut().enumerate() {
        let mut seen = BTreeSet::new();
        for &(bold, italic) in &r.styles {
            let resolved = fonts.resolve_font(&r.requested, r.script, bold, italic);
            let draws_script = resolved.is_some();
            // Text no face draws still takes up room: lay it out in the Latin face.
            let Some(face) =
                resolved.or_else(|| fonts.resolve_font(&r.requested, Script::Latin, bold, italic))
            else {
                continue;
            };
            let (data, index) = (&face.font.data, face.font.face_index);
            let (b, it) = ttf_parser::Face::parse(data, index)
                .map(|f| (f.is_bold(), f.is_italic()))
                .unwrap_or_default();
            if seen.contains(&(b, it)) {
                continue;
            }
            let adj = sfnt::Adjust {
                family: label(i),
                bold: b,
                italic: it,
                line: Some(sfnt::Line::Height(LINE_EM)),
                ea_advance: face.ea_advance.filter(|_| draws_script),
            };
            match sfnt::build(data, index, &adj) {
                Ok(data) => {
                    seen.insert((b, it));
                    let info = FaceInfo {
                        requested: r.requested.clone(),
                        script: r.script,
                        drawn: draws_script.then(|| face.family.clone()),
                        source: draws_script.then_some(face.source),
                        metrics: if draws_script {
                            face.metrics
                        } else {
                            Metrics::Substitute
                        },
                    };
                    r.drawn.insert((b, it), info.clone());
                    file_faces.push(info);
                    files.push(FontFile {
                        family: label(i),
                        data: data.into(),
                    });
                }
                Err(e) => warnings.push(format!(
                    "the face {} for {} cannot be used: {e}",
                    face.family, r.requested
                )),
            }
        }
    }
    if req.list.iter().any(|r| {
        r.script == Script::Hangul
            && (r.drawn.is_empty() || r.drawn.values().any(|f| f.drawn.is_none()))
    }) {
        warnings.push(NO_KOREAN_FONT.to_string());
    }

    // Preserve exact engine faces for original-shaping comparisons and rich
    // runs. Unique labels avoid name/fallback differences and TTC face-index
    // ambiguity; no horizontal metrics are changed in these copies.
    let mut original_labels = HashMap::new();
    for (id, script) in group_faces {
        let Some(font) = stock.fonts.iter().find(|font| font.id == id) else {
            continue;
        };
        let face = ttf_parser::Face::parse(&font.data, font.face_index)
            .map_err(|e| format!("original group font {}: {e}", font.family))?;
        let family = format!("hanji-group-original-{}", id.0);
        let data = sfnt::build(
            &font.data,
            font.face_index,
            &sfnt::Adjust {
                family: family.clone(),
                bold: face.is_bold(),
                italic: face.is_italic(),
                line: None,
                ea_advance: None,
            },
        )?;
        original_labels.insert(id, family.clone());
        files.push(FontFile {
            family,
            data: data.into(),
        });
        file_faces.push(FaceInfo {
            requested: font.family.clone(),
            script,
            drawn: Some(font.family.clone()),
            source: Some(
                if input
                    .fonts
                    .iter()
                    .any(|f| f.data.as_ref() == font.data.as_ref())
                {
                    Source::Embedded
                } else {
                    Source::Bundled
                },
            ),
            metrics: Metrics::Original,
        });
    }
    let mut fm =
        oxml_layout::FontManager::new_deterministic().map_err(|e| format!("fonts: {e}"))?;
    fm.load_additional_fonts(&files);
    let originals: HashMap<_, _> = original_labels
        .into_iter()
        .map(|(old, family)| {
            fm.resolve_font(Some(&family), false, false)
                .map(|new| (old, new))
                .map_err(|e| format!("original group font: {e}"))
        })
        .collect::<Result<_, _>>()?;
    let mut retained = 0;
    for shape in input.slides.iter_mut().flat_map(|s| &mut s.shapes) {
        if let ResolvedContent::Group(g) = &mut shape.content {
            retained +=
                rebind_group_text(&mut g.children, &stock_fonts, &originals, &req, &mut fm)?;
        }
    }
    if retained > 0 {
        warnings.push(format!("{retained} grouped text runs retain the original engine font and positioning to preserve multilingual clusters or authored spacing; font substitution was not applied to these runs"));
    }
    let layout = rpptx_render::layout_presentation_with_font_manager(&input, fm)
        .map_err(|e| format!("rpptx cannot lay out the deck: {e}"))?;

    let faces: HashMap<FontId, FaceInfo> = layout
        .fonts
        .iter()
        .map(|f| {
            // FontManager can label a nearest regular face as bold/italic for
            // synthetic styling. Match the loaded bytes, not those request flags.
            let info = files
                .iter()
                .zip(&file_faces)
                .find(|(file, _)| file.family == f.family && file.data.as_ref() == f.data.as_ref())
                .map(|(_, info)| info.clone())
                // A face rpptx chose itself (a chart's, or a fallback for characters the requested face lacks).
                .unwrap_or_else(|| FaceInfo {
                    requested: f.family.clone(),
                    script: Script::Latin,
                    drawn: Some(f.family.clone()),
                    source: Some(Source::Bundled),
                    metrics: Metrics::Original,
                });
            (f.id, info)
        })
        .collect();
    let p = Preview {
        layout,
        image_limits: ImageLimits::default(),
        image_plan: images::ImagePlan::default(),
        faces,
        chars: vec![],
        page_subsets: vec![],
        document_subsets: vec![],
        fonts: FontsReport::default(),
        warnings,
        diagnostics: vec![],
    };
    Ok(p)
}

/// The glyph runs of `elements` (groups included): font, text.
fn runs<'a>(elements: &'a [PositionedElement], out: &mut Vec<(FontId, &'a str)>) {
    for e in elements {
        match e {
            PositionedElement::Text(r) => out.push((r.font_id, &r.text)),
            PositionedElement::MultilingualText(r) => out.push((r.font_id, &r.logical_text)),
            PositionedElement::Group(g) => runs(&g.children, out),
            PositionedElement::MarkedContent { children, .. } => runs(children, out),
            _ => {}
        }
    }
}

impl Preview {
    /// The budgets used to preflight this immutable job's embedded PNG/JPEG and GIF first frames.
    pub fn image_limits(&self) -> ImageLimits {
        self.image_limits
    }
    /// A separate, versioned report; the legacy diagnostic/result types stay
    /// source-compatible. `kind` must match this PPTX/DOCX input job.
    pub fn quality(&self, kind: DocumentKind) -> quality::QualityReport {
        quality::QualityReport::inspect(kind.into(), &self.diagnostics, &self.fonts, &self.warnings)
    }
    pub fn page_count(&self) -> usize {
        self.layout.pages.len()
    }

    pub fn slide_count(&self) -> usize {
        self.layout.pages.len()
    }

    pub fn page_info(&self, index: usize) -> Option<PageInfo> {
        self.layout.pages.get(index).map(|p| PageInfo {
            index,
            width: p.width,
            height: p.height,
        })
    }

    /// A coarse page job returning an owned buffer and stable diagnostics.
    /// Drop the [`Preview`] to release the document's layout/font caches.
    pub fn render_page(&self, index: usize, format: PageFormat) -> Result<RenderedPage, String> {
        let page = self
            .page_info(index)
            .ok_or_else(|| format!("page index {index} is out of range"))?;
        let data = match format {
            PageFormat::Svg => PageData::Svg(self.slide_svg(index)),
            PageFormat::Png { dpi } => PageData::Png(self.slide_png(index, dpi)?),
        };
        let prefix = format!("pages[{index}].");
        let diagnostics = self
            .diagnostics
            .iter()
            .filter(|d| !d.path.starts_with("pages[") || d.path.starts_with(&prefix))
            .cloned()
            .collect();
        Ok(RenderedPage {
            page,
            data,
            diagnostics,
        })
    }

    /// Characters per page and face, and the fonts report.
    fn count(&mut self) {
        type Key = (String, Script, Option<String>, Option<Source>, Metrics);
        let mut subs: BTreeMap<Key, (usize, BTreeSet<usize>)> = BTreeMap::new();
        let mut asked: BTreeMap<(String, Script, Source), usize> = BTreeMap::new();
        let mut missing: BTreeMap<char, (String, BTreeSet<usize>)> = BTreeMap::new();
        let data: HashMap<FontId, (Arc<[u8]>, u32)> = self
            .layout
            .fonts
            .iter()
            .map(|f| (f.id, (f.data.clone(), f.face_index)))
            .collect();
        for (k, page) in self.layout.pages.iter().enumerate() {
            let mut list = vec![];
            runs(&page.elements, &mut list);
            let mut per_font: BTreeMap<FontId, BTreeSet<char>> = BTreeMap::new();
            for (id, text) in list {
                let Some(info) = self.faces.get(&id) else {
                    continue;
                };
                // Spaces go into the subsets (a renderer without them draws `.notdef`), not into the counts.
                per_font
                    .entry(id)
                    .or_default()
                    .extend(text.chars().filter(|c| !c.is_control()));
                let drawn: Vec<char> = text.chars().filter(|c| fonts::requires_glyph(*c)).collect();
                if drawn.is_empty() {
                    continue;
                }
                let face = data
                    .get(&id)
                    .and_then(|(d, i)| ttf_parser::Face::parse(d, *i).ok());
                if face.as_ref().is_some_and(fonts::last_resort) {
                    self.diagnostics.push(Diagnostic {
                        path: format!("pages[{k}].fonts[{}]", id.0),
                        message: quality::GENERIC_FONT.into(),
                    });
                }
                for &c in &drawn {
                    if face.as_ref().is_none_or(|f| {
                        fonts::last_resort(f) || f.glyph_index(c).is_none_or(|g| g.0 == 0)
                    }) {
                        missing
                            .entry(c)
                            .or_insert_with(|| (info.requested.clone(), BTreeSet::new()))
                            .1
                            .insert(k + 1);
                    }
                }
                if info.substituted() || info.drawn.is_none() {
                    let key = (
                        info.requested.clone(),
                        info.script,
                        info.drawn.clone(),
                        info.source,
                        info.metrics.clone(),
                    );
                    let e = subs.entry(key).or_default();
                    e.0 += drawn.len();
                    e.1.insert(k + 1);
                } else if let Some(src) = info.source {
                    *asked
                        .entry((info.requested.clone(), info.script, src))
                        .or_default() += drawn.len();
                }
            }
            self.chars.push(per_font);
        }
        let mut substituted: Vec<Substituted> = subs
            .into_iter()
            .map(
                |((requested, script, drawn, source, metrics), (chars, pages))| Substituted {
                    requested,
                    script,
                    drawn,
                    source,
                    metrics,
                    chars,
                    pages: pages.into_iter().collect(),
                },
            )
            .collect();
        substituted.sort_by_key(|s| std::cmp::Reverse(s.chars));
        self.fonts = FontsReport {
            substituted,
            drawn_as_requested: asked
                .into_iter()
                .map(|((requested, script, source), chars)| AsRequested {
                    requested,
                    script,
                    source,
                    chars,
                })
                .collect(),
            missing_glyphs_total: missing.len(),
            missing_glyphs: missing
                .into_iter()
                .take(MISSING_LISTED)
                .map(|(c, (requested, pages))| MissingGlyph {
                    char: format!("U+{:04X}", c as u32),
                    requested,
                    pages: pages.into_iter().collect(),
                })
                .collect(),
        };
    }

    /// Subset failures remain nonfatal, but must be reported before any output is written.
    fn subsets(
        &self,
        chars: &BTreeMap<FontId, BTreeSet<char>>,
        path: &str,
        cache: &mut SubsetCache,
        cache_remaining: &mut usize,
    ) -> (PreparedSubsets, Vec<Diagnostic>) {
        let (mut subsets, mut diagnostics) = (vec![], vec![]);
        for (id, cs) in chars {
            let face_cache = cache.entry(*id).or_default();
            if !face_cache.contains_key(cs) {
                let result = self
                    .layout
                    .fonts
                    .iter()
                    .find(|f| f.id == *id)
                    .ok_or_else(|| "font data is absent from the layout".to_string())
                    .and_then(|f| subset::subset(&f.data, f.face_index, cs))
                    .map(|data| {
                        if data.len() <= *cache_remaining {
                            *cache_remaining -= data.len();
                            Some(Arc::from(data))
                        } else {
                            None
                        }
                    });
                face_cache.insert(cs.clone(), result);
            }
            match &face_cache[cs] {
                Ok(data) => subsets.push((*id, data.clone())),
                Err(e) => {
                    let requested = self
                        .faces
                        .get(id)
                        .map_or("unknown", |f| f.requested.as_str());
                    diagnostics.push(Diagnostic {
                        path: format!("{path}[{}].subset", id.0),
                        message: format!(
                            "font {requested:?} could not be subset for embedding; its text may be missing: {e}"
                        ),
                    });
                }
            }
        }
        (subsets, diagnostics)
    }

    /// Validate/cache unique font subsets and inspect pages without serializing SVG.
    /// Library consumers can inspect them before choosing HTML, SVG or PNG output.
    fn prepare_output(&mut self) -> Result<(), String> {
        self.prepare_output_with_cache_budget(SUBSET_CACHE_BYTES)
    }

    fn prepare_output_with_cache_budget(
        &mut self,
        mut cache_remaining: usize,
    ) -> Result<(), String> {
        self.image_plan = images::ImagePlan::inspect(&self.layout, self.image_limits)?;
        let mut seen = BTreeSet::new();
        let mut cache = SubsetCache::new();
        let mut all: BTreeMap<FontId, BTreeSet<char>> = BTreeMap::new();
        for (k, chars) in self.chars.iter().enumerate() {
            let (subsets, diagnostics) = self.subsets(
                chars,
                &format!("pages[{k}].fonts"),
                &mut cache,
                &mut cache_remaining,
            );
            self.page_subsets.push(subsets);
            append_unique(&mut self.diagnostics, &mut seen, diagnostics);
            for (id, cs) in chars {
                all.entry(*id).or_default().extend(cs);
            }
        }
        let (subsets, diagnostics) =
            self.subsets(&all, "viewer.fonts", &mut cache, &mut cache_remaining);
        self.document_subsets = subsets;
        drop(cache);
        append_unique(&mut self.diagnostics, &mut seen, diagnostics);
        append_unique(
            &mut self.diagnostics,
            &mut seen,
            svg::layout_diagnostics(&self.layout),
        );
        for k in 0..self.slide_count() {
            let diagnostics =
                svg::page_diagnostics(&self.layout, k, &self.image_plan).ok_or_else(|| {
                    format!("cannot render slide {}: the layout page is absent", k + 1)
                })?;
            append_unique(&mut self.diagnostics, &mut seen, diagnostics);
        }
        self.summarize_diagnostics();
        Ok(())
    }

    /// One warning per distinct diagnostic message, with its count.
    fn summarize_diagnostics(&mut self) {
        let mut summaries: BTreeMap<&str, (usize, &str)> = BTreeMap::new();
        for d in &self.diagnostics {
            let message = warning_text_for_diagnostic(&d.message);
            let summary = summaries.entry(message).or_insert((0, &d.path));
            summary.0 += 1;
        }
        for (message, (count, path)) in summaries {
            self.warnings.push(if count == 1 {
                format!("{path}: {message}")
            } else {
                format!("{message} ({count} occurrences; first at {path})")
            });
        }
    }

    /// Only successful preflight entries are present. Inputs stay immutable, so
    /// uncached subsets deterministically reproduce the already validated bytes.
    fn output_subsets(
        &self,
        prepared: &PreparedSubsets,
        chars: &BTreeMap<FontId, BTreeSet<char>>,
    ) -> Subsets {
        prepared
            .iter()
            .filter_map(|(id, cached)| {
                let data = cached.clone().or_else(|| {
                    let font = self.layout.fonts.iter().find(|f| f.id == *id)?;
                    subset::subset(&font.data, font.face_index, chars.get(id)?)
                        .ok()
                        .map(Arc::from)
                })?;
                Some((*id, data))
            })
            .collect()
    }

    fn font_css(subsets: &[(FontId, Arc<[u8]>)]) -> String {
        subsets
            .iter()
            .map(|(id, d)| {
                let (b, i) = ttf_parser::Face::parse(d, 0)
                    .map(|f| (f.is_bold(), f.is_italic()))
                    .unwrap_or_default();
                subset::font_face(id.0, d, b, i)
            })
            .collect()
    }

    fn page_svg(&self, k: usize, css: String, marks: bool) -> String {
        let hooks = PageHooks {
            preview: self,
            css,
            marks,
        };
        svg::render_page(&self.layout, k, &hooks, &self.image_plan)
            .expect("the slide's layout page exists")
            .svg
    }

    /// Slide `k` (0-based) as a standalone SVG with its fonts subset to the
    /// slide's characters and embedded.
    pub fn slide_svg(&self, k: usize) -> String {
        let subsets = self.output_subsets(&self.page_subsets[k], &self.chars[k]);
        self.page_svg(k, Self::font_css(&subsets), false)
    }

    /// Slide `k` (0-based) as PNG at `dpi`, drawn with the same subset faces.
    pub fn slide_png(&self, k: usize, dpi: f64) -> Result<Vec<u8>, String> {
        use resvg::{tiny_skia, usvg};
        let page = self
            .layout
            .pages
            .get(k)
            .ok_or_else(|| format!("page index {k} is out of range"))?;
        let (w, h) = png_dimensions(page.width, page.height, dpi)?;
        let subsets = self.output_subsets(&self.page_subsets[k], &self.chars[k]);
        let svg = self.page_svg(k, String::new(), false);
        let mut options = usvg::Options::default();
        let mut exact = HashMap::new();
        for (id, data) in &subsets {
            let ids = options
                .fontdb_mut()
                .load_font_source(usvg::fontdb::Source::Binary(Arc::new(data.clone())));
            if let Some(face) = ids.first() {
                exact.insert(format!("hanji-font-{}", id.0), *face);
            }
        }
        options.font_resolver = usvg::FontResolver {
            select_font: Box::new(move |font, _| {
                font.families()
                    .iter()
                    .find_map(|f| exact.get(f.to_string().trim_matches('"')).copied())
            }),
            select_fallback: Box::new(|_, _, _| None),
        };
        let tree = usvg::Tree::from_str(&svg, &options).map_err(|e| format!("usvg: {e}"))?;
        let mut pm = tiny_skia::Pixmap::new(w, h).ok_or("the slide is too large to draw")?;
        pm.fill(tiny_skia::Color::WHITE);
        let (sx, sy) = (
            w as f32 / tree.size().width(),
            h as f32 / tree.size().height(),
        );
        resvg::render(
            &tree,
            tiny_skia::Transform::from_scale(sx, sy),
            &mut pm.as_mut(),
        );
        pm.encode_png().map_err(|e| format!("png: {e}"))
    }

    /// The viewer: one self-contained HTML file, slides stacked, each face
    /// subset once for the whole deck, substituted text marked.
    pub fn html(&self, title: &str) -> String {
        let mut all: BTreeMap<FontId, BTreeSet<char>> = BTreeMap::new();
        for page in &self.chars {
            for (id, cs) in page {
                all.entry(*id).or_default().extend(cs);
            }
        }
        let css = Self::font_css(&self.output_subsets(&self.document_subsets, &all));
        let esc = hanji_package::xml::escape_text;
        let mut banner = String::new();
        let lines = self.fonts.lines();
        if lines.is_empty() && self.warnings.is_empty() {
            banner.push_str("<p>Every font is drawn as requested.</p>");
        } else {
            banner.push_str("<ul>");
            for l in self.warnings.iter().chain(&lines) {
                banner.push_str(&format!("<li>{}</li>", esc(l)));
            }
            banner.push_str("</ul>");
        }
        let mut slides = String::new();
        for k in 0..self.slide_count() {
            let svg = self.page_svg(k, String::new(), true);
            // Sized by the page's CSS, not in points.
            let svg = match (svg.find(" width=\""), svg.find(" viewBox=")) {
                (Some(a), Some(b)) if a < b => {
                    format!("{} class=\"slide-svg\"{}", &svg[..a], &svg[b..])
                }
                _ => svg,
            };
            slides.push_str(&format!(
                "<section class=\"slide\" id=\"slide-{n}\"><a class=\"num\" href=\"#slide-{n}\">{n}</a>{svg}</section>\n",
                n = k + 1
            ));
        }
        format!(
            r#"<!doctype html>
<html{lang}>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
{css}
:root {{ color-scheme: light; }}
body {{ margin: 0; background: #E8E8EC; font: 14px/1.5 system-ui, sans-serif; color: #1A1A1A; }}
header {{ position: sticky; top: 0; z-index: 1; background: #FFFFFF; border-bottom: 1px solid #C8C8D0; padding: 8px 16px; }}
header h1 {{ font-size: 15px; margin: 0 0 4px; }}
header ul {{ margin: 0; padding-left: 20px; }}
header label {{ display: inline-block; margin-top: 4px; }}
main {{ max-width: 1100px; margin: 0 auto; padding: 16px; }}
.slide {{ position: relative; margin: 0 0 20px; background: #FFFFFF; box-shadow: 0 1px 4px rgba(0, 0, 0, .25); }}
.slide-svg {{ display: block; width: 100%; height: auto; }}
.num {{ position: absolute; left: -2px; top: -2px; transform: translateX(-100%); font-size: 12px; color: #555; text-decoration: none; padding-right: 6px; }}
.hide-marks .hanji-mark {{ display: none; }}
</style>
</head>
<body>
<header>
<h1>{title}</h1>
{banner}
<label><input type="checkbox" checked onchange="document.body.classList.toggle('hide-marks', !this.checked)"> Mark substituted text (dotted underline; hover for the fonts)</label>
</header>
<main>
{slides}</main>
</body>
</html>
"#,
            title = esc(title),
            lang = if self.faces.values().any(|f| f.script == Script::Hangul) {
                " lang=\"ko\""
            } else {
                ""
            },
        )
    }
}

struct PageHooks<'a> {
    preview: &'a Preview,
    css: String,
    marks: bool,
}

impl svg::Hooks for PageHooks<'_> {
    fn font_css(&self, _used: &[FontId]) -> String {
        self.css.clone()
    }

    fn text_attributes(&self, font: FontId) -> String {
        let attr = hanji_package::xml::escape_attr;
        match self.preview.faces.get(&font) {
            Some(f) => format!(
                " data-font-requested=\"{}\" data-font-drawn=\"{}\"",
                attr(&f.requested),
                attr(f.drawn.as_deref().unwrap_or(""))
            ),
            None => String::new(),
        }
    }

    fn mark(&self, font: FontId) -> Option<String> {
        let f = self
            .preview
            .faces
            .get(&font)
            .filter(|f| self.marks && (f.substituted() || f.drawn.is_none()))?;
        Some(f.tooltip())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn red_page(width: f64, height: f64) -> Preview {
        let page = oxml_layout::PageFrame::new(
            1,
            width,
            height,
            vec![PositionedElement::FilledRect {
                rect: oxml_layout::Rect {
                    x: 0.0,
                    y: 0.0,
                    width,
                    height,
                },
                color: oxml_layout::Color::from_hex("FF0000"),
            }],
        );
        Preview {
            layout: LayoutResult::new(vec![Arc::new(page)], vec![], None, vec![]),
            image_limits: ImageLimits::default(),
            image_plan: images::ImagePlan::default(),
            faces: HashMap::new(),
            chars: vec![BTreeMap::new()],
            page_subsets: vec![vec![]],
            document_subsets: vec![],
            fonts: FontsReport::default(),
            warnings: vec![],
            diagnostics: vec![],
        }
    }

    #[test]
    fn minimum_png_pixel_retains_page_content() {
        for (width, height, dpi, size) in [
            (72.0, 72.0, 0.25, (1, 1)),
            (7.2, 72.0, 1.0, (1, 1)),
            (2.88, 72.0, 10.0, (1, 10)),
            (72.0, 2.88, 10.0, (10, 1)),
            (72.0, 72.0, f64::MIN_POSITIVE, (1, 1)),
        ] {
            let png = red_page(width, height).slide_png(0, dpi).unwrap();
            let image = resvg::tiny_skia::Pixmap::decode_png(&png).unwrap();
            assert_eq!((image.width(), image.height()), size);
            assert!(
                image
                    .data()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|pixel| *pixel == [255, 0, 0, 255]),
                "the red page fills every pixel at {dpi} DPI, including a rounded-up axis"
            );
        }
    }

    #[test]
    fn png_dimensions_are_refused_before_unrepresentable_raster_allocation() {
        let p = red_page(72.0, 72.0);
        for dpi in [u32::MAX as f64 + 1.0, 1e30, f64::MAX] {
            assert!(p
                .slide_png(0, dpi)
                .unwrap_err()
                .contains("dimensions cannot be rasterized"));
        }
        for width in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(red_page(width, 72.0)
                .slide_png(0, 72.0)
                .unwrap_err()
                .contains("dimensions must be finite"));
        }
    }

    const IMAGE_RED: &[u8] = include_bytes!("../tests/fixtures/images/red.png");
    const IMAGE_GRAY: &[u8] = include_bytes!("../tests/fixtures/images/gray.jpg");

    fn embedded_image(data: &[u8], x: f64) -> PositionedElement {
        PositionedElement::Image {
            rect: oxml_layout::Rect {
                x,
                y: 0.0,
                width: 1.0,
                height: 1.0,
            },
            data: data.into(),
            content_type: String::new(),
            media_id: oxml_layout::MediaId::from_bytes(data),
        }
    }

    fn image_job(pages: Vec<Vec<PositionedElement>>, limits: ImageLimits) -> Preview {
        let pages = pages
            .into_iter()
            .enumerate()
            .map(|(index, elements)| {
                Arc::new(oxml_layout::PageFrame::new(index + 1, 2.0, 1.0, elements))
            })
            .collect();
        finish_preview_with_limits(
            Preview {
                layout: LayoutResult::new(pages, vec![], None, vec![]),
                image_limits: ImageLimits::default(),
                image_plan: images::ImagePlan::default(),
                faces: HashMap::new(),
                chars: vec![],
                page_subsets: vec![],
                document_subsets: vec![],
                fonts: FontsReport::default(),
                warnings: vec![],
                diagnostics: vec![],
            },
            limits,
        )
        .unwrap()
    }

    fn image_pixels(preview: &Preview, page: usize) -> Vec<[u8; 4]> {
        let png = preview.slide_png(page, 72.0).unwrap();
        resvg::tiny_skia::Pixmap::decode_png(&png)
            .unwrap()
            .data()
            .as_chunks::<4>()
            .0
            .to_vec()
    }

    #[test]
    fn embedded_image_budget_refuses_large_metadata_before_all_formats() {
        // These files contain tiny payloads with adversarial dimensions. Their
        // source pixels must never be decoded; only the safe 2x1 output is drawn.
        for data in [
            include_bytes!("../tests/fixtures/images/huge.png").as_slice(),
            include_bytes!("../tests/fixtures/images/huge.jpg").as_slice(),
            include_bytes!("../tests/fixtures/images/overflow.png").as_slice(),
            include_bytes!("../tests/fixtures/images/zero.png").as_slice(),
            b"\x89PNG\r\n\x1a\n".as_slice(),
            b"\xff\xd8\xff".as_slice(),
        ] {
            let p = image_job(
                vec![vec![embedded_image(data, 0.0)]],
                ImageLimits::default(),
            );
            assert_eq!(p.diagnostics.len(), 1);
            assert_eq!(p.diagnostics[0].path, "pages[0].elements[0]");
            assert!(p.diagnostics[0].message.contains("embedded image"));
            assert!(!p.slide_svg(0).contains("<image"));
            let html = p.html("image budget");
            assert!(!html.contains("<image"));
            assert!(html.contains(&p.diagnostics[0].message));
            assert_eq!(image_pixels(&p, 0), [[255; 4]; 2]);
            let rendered = p.render_page(0, PageFormat::Svg).unwrap();
            assert_eq!(rendered.diagnostics, p.diagnostics);
            assert!(p
                .quality(DocumentKind::Pptx)
                .enforce(quality::Strictness::CriticalLosses)
                .is_err());
        }
    }

    fn owned_gif(animated: bool, transparent: bool, partial: bool) -> Vec<u8> {
        let mut bytes = Vec::new();
        {
            let mut encoder = gif::Encoder::new(
                &mut bytes,
                if partial { 2 } else { 1 },
                1,
                &[255, 0, 0, 0, 0, 255],
            )
            .unwrap();
            let mut frame = gif::Frame {
                width: 1,
                height: 1,
                buffer: std::borrow::Cow::Borrowed(&[0]),
                transparent: transparent.then_some(0),
                ..Default::default()
            };
            encoder.write_frame(&frame).unwrap();
            if animated {
                frame.buffer = std::borrow::Cow::Borrowed(&[1]);
                encoder.write_frame(&frame).unwrap();
            }
        }
        bytes
    }

    #[test]
    fn embedded_gif_normalizes_the_first_full_frame_for_every_format() {
        for animated in [false, true] {
            let bytes = owned_gif(animated, false, false);
            let original = bytes.clone();
            let p = image_job(
                vec![vec![embedded_image(&bytes, 0.0)]],
                ImageLimits::default(),
            );
            assert_eq!(
                p.diagnostics.len(),
                usize::from(animated),
                "{:?}",
                p.diagnostics
            );
            if animated {
                assert_eq!(p.diagnostics[0].message, quality::GIF_FIRST_FRAME);
                let report = p.quality(DocumentKind::Docx);
                let d = report
                    .diagnostics
                    .iter()
                    .find(|d| d.message == quality::GIF_FIRST_FRAME)
                    .unwrap();
                assert_eq!(d.code, quality::DiagnosticCode::ImageApproximation);
                assert_eq!(d.severity, quality::Severity::Warning);
                assert_eq!(d.consequence, quality::Consequence::Approximation);
                assert_eq!(d.location.page_index, Some(0));
                assert!(report.enforce(quality::Strictness::CriticalLosses).is_ok());
                assert!(p.html("static GIF").contains(quality::GIF_FIRST_FRAME));
            }
            let svg = p.slide_svg(0);
            assert!(svg.contains("data:image/png;base64,"));
            assert!(!svg.contains("data:image/gif"));
            assert!(p.html("static GIF").contains("data:image/png;base64,"));
            assert_eq!(image_pixels(&p, 0), [[255, 0, 0, 255], [255; 4]]);
            assert_eq!(p.slide_svg(0), svg);
            assert_eq!(bytes, original);
        }
        let p = image_job(
            vec![vec![embedded_image(&owned_gif(false, true, false), 0.0)]],
            ImageLimits::default(),
        );
        assert!(p.diagnostics.is_empty());
        assert_eq!(image_pixels(&p, 0), [[255; 4]; 2]);
    }

    #[test]
    fn embedded_gif_limits_and_malformed_frames_remain_explicit() {
        let bytes = owned_gif(false, false, false);
        let mut bad_tail = bytes.clone();
        assert_eq!(bad_tail.pop(), Some(b';'));
        bad_tail.push(0xff);
        for data in [
            b"GIF89a".as_slice(),
            owned_gif(false, false, true).as_slice(),
            &bytes[..bytes.len() - 5],
            bad_tail.as_slice(),
        ] {
            let p = image_job(
                vec![vec![embedded_image(data, 0.0)]],
                ImageLimits::default(),
            );
            assert_eq!(p.diagnostics.len(), 1);
            assert!(p.diagnostics[0].message.contains("GIF"));
            assert!(!p.slide_svg(0).contains("<image"));
            assert_eq!(image_pixels(&p, 0), [[255; 4]; 2]);
            let report = p.quality(DocumentKind::Docx);
            let d = report
                .diagnostics
                .iter()
                .find(|d| d.message == p.diagnostics[0].message)
                .unwrap();
            assert_eq!(d.code, quality::DiagnosticCode::ImageOmitted);
            assert_eq!(d.severity, quality::Severity::Error);
            assert_eq!(d.consequence, quality::Consequence::UnsupportedOmission);
            assert!(report.enforce(quality::Strictness::CriticalLosses).is_err());
        }
        let limits = ImageLimits {
            max_image_decoded_bytes: 3,
            ..ImageLimits::default()
        };
        let p = image_job(vec![vec![embedded_image(&bytes, 0.0)]], limits);
        assert!(p.diagnostics[0]
            .message
            .contains("decoded-image byte budget"));
        assert!(!p.html("limited GIF").contains("<image"));
        assert_eq!(image_pixels(&p, 0), [[255; 4]; 2]);
        let mut oversized = bytes;
        oversized[6..10].fill(0xff);
        let p = image_job(
            vec![vec![embedded_image(&oversized, 0.0)]],
            ImageLimits::default(),
        );
        assert!(p.diagnostics[0]
            .message
            .contains("decoded-image byte budget"));
        let report = p.quality(DocumentKind::Docx);
        assert!(report
            .diagnostics
            .iter()
            .any(|d| d.code == quality::DiagnosticCode::ImageResourceLimit));
        assert_eq!(image_pixels(&p, 0), [[255; 4]; 2]);
    }

    #[test]
    fn embedded_gif_animation_never_decodes_later_frames() {
        let mut bytes = owned_gif(true, false, false);
        let header = b",\0\0\0\0\x01\0\x01\0\0";
        let second = bytes
            .windows(header.len())
            .rposition(|window| window == header)
            .unwrap();
        // The second frame declares nearly 16 GiB of RGBA pixels and has no compressed
        // data. The static preview must only inspect its metadata, within 4 bytes.
        bytes[second + 5..second + 9].fill(0xff);
        bytes.truncate(second + header.len() + 2);
        let limits = ImageLimits {
            max_image_decoded_bytes: 4,
            max_page_decoded_bytes: 4,
            max_document_decoded_bytes: 4,
        };
        let p = image_job(vec![vec![embedded_image(&bytes, 0.0)]], limits);
        assert_eq!(p.diagnostics.len(), 1);
        assert_eq!(p.diagnostics[0].message, quality::GIF_FIRST_FRAME);
        assert_eq!(image_pixels(&p, 0), [[255, 0, 0, 255], [255; 4]]);
    }

    #[test]
    fn docx_gif_package_matches_the_existing_png_image_control() {
        let mut parts =
            hanji_package::package::read(include_bytes!("../tests/fixtures/images/owned.docx"))
                .unwrap();
        let document = parts
            .iter_mut()
            .find(|p| p.name == "word/document.xml")
            .unwrap();
        document.data = String::from_utf8(document.data.clone())
            .unwrap()
            .replace(
                "<w:body>",
                "<w:body><w:p><w:r><w:t>before</w:t></w:r></w:p>",
            )
            .replace(
                "<w:sectPr>",
                "<w:p><w:r><w:t>after</w:t></w:r></w:p><w:sectPr>",
            )
            .into_bytes();
        let original = hanji_package::package::write(&parts).unwrap();
        let media = parts
            .iter_mut()
            .find(|p| p.name.starts_with("word/media/"))
            .unwrap();
        media.name = "word/media/image.gif".into();
        media.data = owned_gif(false, false, false);
        for part in &mut parts {
            let replacement = match part.name.as_str() {
                "word/_rels/document.xml.rels" => Some(("media/image.png", "media/image.gif")),
                "[Content_Types].xml" => Some((
                    "</Types>",
                    "<Default Extension=\"gif\" ContentType=\"image/gif\"/></Types>",
                )),
                _ => None,
            };
            if let Some((from, to)) = replacement {
                part.data = String::from_utf8(part.data.clone())
                    .unwrap()
                    .replace(from, to)
                    .into_bytes();
            }
        }
        let bytes = hanji_package::package::write(&parts).unwrap();
        let before = bytes.clone();
        let gif = docx::render_with_fonts(&bytes, &FontOptions::default()).unwrap();
        let png = docx::render_with_fonts(&original, &FontOptions::default()).unwrap();
        assert_eq!(gif.page_count(), png.page_count());
        assert_eq!(gif.page_info(0), png.page_info(0));
        assert_eq!(gif.diagnostics, png.diagnostics);
        let PageData::Png(a) = gif
            .render_page(0, PageFormat::Png { dpi: 96.0 })
            .unwrap()
            .data
        else {
            panic!()
        };
        let PageData::Png(b) = png
            .render_page(0, PageFormat::Png { dpi: 96.0 })
            .unwrap()
            .data
        else {
            panic!()
        };
        assert_eq!(a, b);
        let PageData::Svg(svg) = gif.render_page(0, PageFormat::Svg).unwrap().data else {
            panic!()
        };
        assert!(svg.contains("data:image/png;base64,"));
        assert!(svg.contains("before") && svg.contains("after"));
        assert!(!gif.html("static GIF").contains("data:image/gif"));
        assert_eq!(bytes, before);
    }

    #[test]
    fn embedded_gif_occurrences_charge_page_and_document_budgets_after_decode() {
        let bytes = owned_gif(false, false, false);
        let group = PositionedElement::Group(oxml_layout::GroupElement {
            transform: oxml_layout::Transform::IDENTITY,
            clip: None,
            opacity: 1.0,
            effects: vec![],
            children: vec![embedded_image(&bytes, 0.0)],
        });
        let limits = ImageLimits {
            max_image_decoded_bytes: 4,
            max_page_decoded_bytes: 4,
            max_document_decoded_bytes: 8,
        };
        let page = vec![group, embedded_image(&bytes, 1.0)];
        let p = image_job(vec![page.clone(), page], limits);
        assert_eq!(p.diagnostics.len(), 2);
        assert!(p
            .diagnostics
            .iter()
            .all(|d| d.message.contains("page decoded-image")));
        for k in 0..2 {
            assert_eq!(image_pixels(&p, k), [[255, 0, 0, 255], [255; 4]]);
        }
        let limits = ImageLimits {
            max_page_decoded_bytes: 8,
            max_document_decoded_bytes: 4,
            ..limits
        };
        let p = image_job(
            vec![
                vec![embedded_image(&bytes, 0.0)],
                vec![embedded_image(&bytes, 0.0)],
            ],
            limits,
        );
        assert_eq!(p.diagnostics.len(), 1);
        assert!(p.diagnostics[0].message.contains("document decoded-image"));
        assert_eq!(image_pixels(&p, 1), [[255; 4]; 2]);
        let p = image_job(
            vec![vec![
                embedded_image(b"GIF89a", 0.0),
                embedded_image(&bytes, 1.0),
            ]],
            limits,
        );
        assert_eq!(p.diagnostics.len(), 1);
        assert_eq!(image_pixels(&p, 0), [[255; 4], [255, 0, 0, 255]]);
    }

    #[test]
    fn embedded_image_budget_preserves_ordinary_png_jpeg_pixels() {
        for (data, mime, pixel) in [
            (IMAGE_RED, "image/png", [255, 0, 0, 255]),
            (IMAGE_GRAY, "image/jpeg", [128, 128, 128, 255]),
        ] {
            let p = image_job(
                vec![vec![embedded_image(data, 0.0)]],
                ImageLimits::default(),
            );
            assert!(p.diagnostics.is_empty());
            assert!(p.slide_svg(0).contains(&format!("data:{mime};base64,")));
            assert!(p
                .html("owned images")
                .contains(&format!("data:{mime};base64,")));
            assert_eq!(image_pixels(&p, 0), [pixel, [255; 4]]);
        }
    }

    #[test]
    fn embedded_image_budget_counts_nested_occurrences_and_resets_pages() {
        let nested = PositionedElement::Group(oxml_layout::GroupElement {
            transform: oxml_layout::Transform::IDENTITY,
            clip: None,
            opacity: 1.0,
            effects: vec![],
            children: vec![embedded_image(IMAGE_RED, 0.0)],
        });
        let page = vec![nested, embedded_image(IMAGE_RED, 1.0)];
        let limits = ImageLimits {
            max_image_decoded_bytes: 4,
            max_page_decoded_bytes: 4,
            max_document_decoded_bytes: 8,
        };
        let p = image_job(vec![page.clone(), page], limits);
        assert_eq!(p.diagnostics.len(), 2);
        for index in 0..2 {
            assert_eq!(
                p.diagnostics[index].path,
                format!("pages[{index}].elements[1]")
            );
            assert!(p.diagnostics[index].message.contains("page decoded-image"));
            assert_eq!(image_pixels(&p, index), [[255, 0, 0, 255], [255; 4]]);
        }
        // An individually refused image consumes no budget for the next image.
        let p = image_job(
            vec![vec![
                embedded_image(include_bytes!("../tests/fixtures/images/huge.png"), 0.0),
                embedded_image(IMAGE_RED, 1.0),
            ]],
            limits,
        );
        assert_eq!(p.diagnostics.len(), 1);
        assert_eq!(image_pixels(&p, 0), [[255; 4], [255, 0, 0, 255]]);
    }

    #[test]
    fn embedded_image_budget_document_total_is_configurable_and_structured() {
        let pages = vec![vec![embedded_image(IMAGE_RED, 0.0)]; 2];
        let limits = ImageLimits {
            max_image_decoded_bytes: 4,
            max_page_decoded_bytes: 4,
            max_document_decoded_bytes: 4,
        };
        let p = image_job(pages.clone(), limits);
        assert_eq!(p.image_limits(), limits);
        assert_eq!(p.diagnostics.len(), 1);
        assert_eq!(p.diagnostics[0].path, "pages[1].elements[0]");
        assert!(p.diagnostics[0].message.contains("document decoded-image"));
        assert_eq!(image_pixels(&p, 1), [[255; 4]; 2]);
        let report = p.quality(DocumentKind::Docx);
        assert_eq!(
            report.diagnostics[0].code,
            quality::DiagnosticCode::ImageResourceLimit
        );
        assert_eq!(report.diagnostics[0].location.page_index, Some(1));
        let p = image_job(
            pages,
            ImageLimits {
                max_document_decoded_bytes: 8,
                ..limits
            },
        );
        assert!(p.diagnostics.is_empty());
        assert_eq!(image_pixels(&p, 1), [[255, 0, 0, 255], [255; 4]]);
    }

    #[test]
    fn embedded_image_budget_uses_exact_png_dimensions_and_checks_arithmetic() {
        let data = include_bytes!("../tests/fixtures/images/rounding.png");
        let p = image_job(
            vec![vec![embedded_image(data, 0.0)]],
            ImageLimits::default(),
        );
        assert_eq!(p.diagnostics.len(), 1); // 16,777,217 x 1 cannot round into the default allowance.
        let p = image_job(
            vec![vec![embedded_image(data, 0.0)]],
            ImageLimits {
                max_image_decoded_bytes: 67_108_868,
                max_page_decoded_bytes: 67_108_868,
                ..ImageLimits::default()
            },
        );
        assert!(p.diagnostics.is_empty());
        assert!(p.slide_svg(0).contains("<image")); // Metadata only: do not rasterize this fixture.
        let p = image_job(
            vec![vec![embedded_image(
                include_bytes!("../tests/fixtures/images/overflow.png"),
                0.0,
            )]],
            ImageLimits {
                max_image_decoded_bytes: u64::MAX,
                max_page_decoded_bytes: u64::MAX,
                max_document_decoded_bytes: u64::MAX,
            },
        );
        assert!(p.diagnostics[0].message.contains("overflow"));
        assert!(!p.slide_svg(0).contains("<image"));
    }

    #[test]
    fn embedded_image_budget_rejects_invalid_configuration_before_import() {
        let default = ImageLimits::default();
        for limits in [
            ImageLimits {
                max_image_decoded_bytes: 0,
                ..default
            },
            ImageLimits {
                max_page_decoded_bytes: 0,
                ..default
            },
            ImageLimits {
                max_document_decoded_bytes: 0,
                ..default
            },
        ] {
            assert_eq!(
                render_pptx_with_fonts_and_limits(
                    b"not a package",
                    &FontOptions::default(),
                    limits
                )
                .err()
                .unwrap(),
                "embedded image budgets must be positive"
            );
            assert_eq!(
                docx::render_with_fonts_and_limits(
                    b"not a package",
                    &FontOptions::default(),
                    limits
                )
                .err()
                .unwrap(),
                "embedded image budgets must be positive"
            );
        }
    }

    #[cfg(all(feature = "host-fonts", not(target_family = "wasm")))]
    #[test]
    fn actual_korean_chart_runs_match_their_full_drawing_font() {
        let bytes = include_bytes!(
            "../../../prototype/preview/baseline/14-pptx-untouched-korean-report-deck.pptx"
        );
        let p = render_pptx(bytes, &Options::default()).unwrap();
        if p.fonts.missing_glyphs_total > 0 {
            assert!(
                std::env::var_os("CI").is_none(),
                "CI needs its installed Korean font"
            );
            return;
        }
        let mut checked = 0;
        oxml_layout::walk(&p.layout.pages[5].elements, &mut |e, _| {
            let PositionedElement::Text(run) = e else {
                return;
            };
            if !["구독", "라이선스", "서비스"].contains(&run.text.as_str()) {
                return;
            }
            let font = p.layout.fonts.iter().find(|f| f.id == run.font_id).unwrap();
            let face = ttf_parser::Face::parse(&font.data, font.face_index).unwrap();
            assert_eq!(run.glyph_ids.len(), run.text.chars().count());
            for (i, c) in run.text.chars().enumerate() {
                let glyph = face.glyph_index(c).unwrap();
                assert_ne!(glyph.0, 0);
                assert_eq!(
                    run.glyph_ids[i], glyph.0,
                    "{c} uses the selected full font's glyph"
                );
                let advance = f64::from(face.glyph_hor_advance(glyph).unwrap()) * run.font_size
                    / f64::from(face.units_per_em());
                assert!(
                    (run.advances[i] - advance).abs() < 1e-6,
                    "{c} uses the selected font's advance"
                );
            }
            checked += 1;
        });
        assert_eq!(checked, 3);
    }

    #[test]
    fn group_rebinding_preserves_word_spacing_and_rich_clusters() {
        fn first_text(elements: &[PositionedElement]) -> Option<oxml_layout::GlyphRun> {
            elements.iter().find_map(|e| match e {
                PositionedElement::Text(r) => Some(r.clone()),
                PositionedElement::Group(g) => first_text(&g.children),
                _ => None,
            })
        }
        let mut fonts = oxml_layout::FontManager::new_deterministic().unwrap();
        let old = fonts.resolve_font(Some("Carlito"), false, false).unwrap();
        let selected = fonts.resolve_font(Some("Caladea"), false, false).unwrap();
        let mut requests = Requests::default();
        let requested = requests.label("Carlito".into(), "A A", false, false);
        let original = "original-group-test";
        let originals_data = [
            (fonts.font_data(old).unwrap(), original),
            (fonts.font_data(selected).unwrap(), requested.as_str()),
        ];
        let mut additions = vec![];
        for (font, family) in originals_data {
            let data = sfnt::build(
                &font.data,
                font.face_index,
                &sfnt::Adjust {
                    family: family.into(),
                    bold: false,
                    italic: false,
                    line: None,
                    ea_advance: None,
                },
            )
            .unwrap();
            additions.push(FontFile {
                family: family.into(),
                data: data.into(),
            });
        }
        fonts.load_additional_fonts(&additions);
        let old = fonts.resolve_font(Some("Carlito"), false, false).unwrap();
        let original = fonts.resolve_font(Some(original), false, false).unwrap();
        let selected = fonts.resolve_font(Some(&requested), false, false).unwrap();
        let mut run = first_text(&deck().layout.pages[0].elements).unwrap();
        run.font_id = old;
        run.text = "A A".into();
        run.font_size = 9.0;
        run.bold = false;
        run.italic = false;
        let shaped = fonts.shape_text(old, &run.text, run.font_size).unwrap();
        run.glyph_ids = shaped.glyph_ids;
        run.advances = shaped.advances;
        run.advances[1] += 3.0; // Authored extra word spacing survives substitution.
        let rich = oxml_layout::MultilingualGlyphRun {
            origin: run.origin,
            font_id: old,
            font_size: run.font_size,
            horizontal_scale: None,
            glyph_ids: run.glyph_ids.clone(),
            x_advances: run.advances.clone(),
            y_advances: vec![0.0; 3],
            x_offsets: vec![0.0, 0.25, 0.0],
            y_offsets: vec![0.0; 3],
            clusters: (0..3)
                .map(|i| oxml_layout::GlyphCluster {
                    glyph_start: i,
                    glyph_end: i + 1,
                    char_start: i,
                    char_end: i + 1,
                })
                .collect(),
            logical_text: run.text.clone(),
            logical_index: 7,
            source: run.source,
            script: oxml_layout::TextScript::Latin,
            language: Some("en".into()),
            direction: oxml_layout::TextDirection::LeftToRight,
            bidi_level: 0,
            color: run.color,
            bold: false,
            italic: false,
            field_kind: run.field_kind,
            field_source: run.field_source,
            note: run.note,
            note_reference_source: run.note_reference_source,
        };
        assert!(rich.is_valid());
        let mut children = vec![
            PositionedElement::Text(run.clone()),
            PositionedElement::MultilingualText(rich.clone()),
        ];
        let stock = HashMap::from([(old, ("Carlito".into(), false, false))]);
        let originals = HashMap::from([(old, original)]);
        assert_eq!(
            rebind_group_text(&mut children, &stock, &originals, &requests, &mut fonts).unwrap(),
            1
        );
        let PositionedElement::Text(rebound) = &children[0] else {
            panic!("text")
        };
        assert_eq!(rebound.origin, run.origin);
        assert_eq!(rebound.font_id, selected);
        let font = fonts.font_data(selected).unwrap();
        let face = ttf_parser::Face::parse(&font.data, font.face_index).unwrap();
        for (i, c) in run.text.chars().enumerate() {
            let glyph = face.glyph_index(c).unwrap();
            assert_eq!(rebound.glyph_ids[i], glyph.0);
            let width = f64::from(face.glyph_hor_advance(glyph).unwrap()) * 9.0
                / f64::from(face.units_per_em());
            assert!((rebound.advances[i] - width - if c == ' ' { 3.0 } else { 0.0 }).abs() < 1e-6);
        }
        let PositionedElement::MultilingualText(rebound) = &children[1] else {
            panic!("rich text")
        };
        let mut expected = rich;
        expected.font_id = original;
        assert_eq!(
            rebound, &expected,
            "rich glyph IDs, offsets, clusters, spacing and bidi metadata survive"
        );
        assert!(rebound.is_valid());
    }

    fn deck() -> Preview {
        let bytes = include_bytes!("../../hanji-pptx/corpus/shapes.pptx");
        render_pptx_with_fonts(bytes, &FontOptions::default()).unwrap()
    }

    // Exercise a fresh preparation after injecting malformed font/image data.
    fn reset_output(p: &mut Preview) {
        p.page_subsets.clear();
        p.document_subsets.clear();
        p.diagnostics.clear();
        p.warnings.clear();
    }

    #[test]
    fn a_font_subset_failure_is_a_warning_with_a_path_before_output() {
        let mut p = deck();
        let id = *p.chars[0].keys().next().unwrap();
        let font = p.layout.fonts.iter_mut().find(|f| f.id == id).unwrap();
        font.data = Arc::from(b"invalid font".as_slice());
        reset_output(&mut p);
        p.prepare_output().unwrap();
        let path = format!("pages[0].fonts[{}].subset", id.0);
        assert!(p
            .diagnostics
            .iter()
            .any(|d| d.path == path && d.message.contains("not a font")));
        assert!(p
            .diagnostics
            .iter()
            .any(|d| d.path == format!("viewer.fonts[{}].subset", id.0)));
        assert!(p
            .warnings
            .iter()
            .any(|w| w.contains("could not be subset") && w.contains("text may be missing")));
        assert!(p.html("preview").contains("could not be subset"));
        assert!(!p.page_subsets[0].iter().any(|(font, _)| *font == id));
    }

    #[test]
    fn chart_legend_omitted_layout_diagnostic_is_a_user_visible_warning() {
        let mut p = red_page(72.0, 72.0);
        p.layout.diagnostics = vec![oxml_layout::Diagnostic {
            message: format!(
                "{} reason=chart-too-small width_pt=200 height_pt=140 entries=10 source=word:rId4",
                rdocx::CHART_LEGEND_OMITTED
            ),
        }];
        reset_output(&mut p);
        p.prepare_output().unwrap();
        let diagnostic = p
            .diagnostics
            .iter()
            .find(|d| {
                d.path.starts_with("layout.diagnostics[")
                    && d.message.starts_with(rdocx::CHART_LEGEND_OMITTED)
            })
            .unwrap_or_else(|| panic!("layout diagnostic missing: {:?}", p.diagnostics));
        let notice =
            rdocx::ChartLegendOmitted::from_diagnostic_message(&diagnostic.message).unwrap();
        assert_eq!(notice.reason, rdocx::LegendOmissionReason::ChartTooSmall);
        assert_eq!(notice.reason.as_str(), "chart-too-small");
        assert_eq!(
            (notice.width_pt, notice.height_pt, notice.entry_count),
            (200.0, 140.0, 10)
        );
        assert!(diagnostic.message.contains("source=word:rId4"));
        assert!(p
            .warnings
            .iter()
            .any(|w| w.contains(CHART_LEGEND_OMITTED_WARNING) && w.contains(&diagnostic.path)));
        assert!(p.html("preview").contains(CHART_LEGEND_OMITTED_WARNING));
        let quality = p.quality(DocumentKind::Pptx);
        assert_eq!(
            quality
                .diagnostics
                .iter()
                .filter(|d| d.code == quality::DiagnosticCode::ChartLegendOmitted)
                .count(),
            1
        );
        assert!(!quality
            .diagnostics
            .iter()
            .any(|d| d.code == quality::DiagnosticCode::UnclassifiedWarning
                && d.message.contains(CHART_LEGEND_OMITTED_WARNING)));
    }

    #[test]
    fn svg_lowering_diagnostics_are_reported_with_the_page_and_element_path() {
        let mut p = deck();
        Arc::make_mut(&mut p.layout.pages[0])
            .elements
            .push(PositionedElement::Image {
                rect: oxml_layout::Rect {
                    x: 0.0,
                    y: 0.0,
                    width: 10.0,
                    height: 10.0,
                },
                data: b"GIF89a".to_vec().into(),
                content_type: "image/gif".into(),
                media_id: oxml_layout::MediaId::from_bytes(b"GIF89a"),
            });
        reset_output(&mut p);
        p.prepare_output().unwrap();
        let message = "embedded image GIF dimensions could not be read and the image was omitted";
        assert!(p
            .diagnostics
            .iter()
            .any(|d| d.path.starts_with("pages[0].elements[") && d.message == message));
        assert!(p.warnings.iter().any(|w| w.contains(message)));
        assert!(p.html("preview").contains(message));
    }

    #[test]
    fn many_pages_and_layout_diagnostics_keep_only_linear_storage() {
        const N: usize = 256;
        let mut p = deck();
        let mut page = (*p.layout.pages[0]).clone();
        page.elements = vec![PositionedElement::Image {
            rect: oxml_layout::Rect {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            },
            data: b"GIF89a".to_vec().into(),
            content_type: "image/gif".into(),
            media_id: oxml_layout::MediaId::from_bytes(b"GIF89a"),
        }];
        let page = Arc::new(page);
        p.layout.pages = vec![page; N];
        p.layout.diagnostics = (0..N)
            .map(|i| oxml_layout::Diagnostic {
                message: format!("layout fallback {i}"),
            })
            .collect();
        p.chars = vec![BTreeMap::new(); N];
        reset_output(&mut p);
        p.prepare_output().unwrap();
        assert_eq!(p.diagnostics.len(), N * 2);
        assert!(
            p.diagnostics.capacity() <= N * 4,
            "retained capacity {}",
            p.diagnostics.capacity()
        );
        assert_eq!(
            p.diagnostics
                .iter()
                .filter(|d| d.path.starts_with("layout.diagnostics["))
                .count(),
            N
        );
        assert_eq!(
            p.diagnostics
                .iter()
                .filter(|d| d.path.starts_with("pages["))
                .count(),
            N
        );
    }

    #[test]
    fn repeated_page_and_viewer_character_sets_share_subset_buffers() {
        let mut p = deck();
        p.layout.pages = vec![p.layout.pages[0].clone(); 128];
        p.chars = vec![p.chars[0].clone(); 128];
        reset_output(&mut p);
        p.prepare_output().unwrap();
        assert!(!p.page_subsets[0].is_empty());
        for page in &p.page_subsets {
            for (id, bytes) in page {
                let first = &p.page_subsets[0].iter().find(|(f, _)| f == id).unwrap().1;
                let viewer = &p.document_subsets.iter().find(|(f, _)| f == id).unwrap().1;
                assert!(Arc::ptr_eq(
                    bytes.as_ref().unwrap(),
                    first.as_ref().unwrap()
                ));
                assert!(Arc::ptr_eq(
                    bytes.as_ref().unwrap(),
                    viewer.as_ref().unwrap()
                ));
            }
        }
    }

    #[test]
    fn a_full_subset_cache_preserves_output_and_preflight_diagnostics() {
        let mut p = deck();
        let svg = p.slide_svg(0);
        let png = p.slide_png(0, 48.0).unwrap();
        let html = p.html("test");
        let diagnostics = p.diagnostics.clone();
        let warnings = p.warnings.clone();
        let budget = p.page_subsets[0][0].1.as_ref().unwrap().len();
        reset_output(&mut p);
        p.prepare_output_with_cache_budget(budget).unwrap();
        let buffers: BTreeMap<usize, usize> = p
            .page_subsets
            .iter()
            .chain(std::iter::once(&p.document_subsets))
            .flatten()
            .filter_map(|(_, data)| data.as_ref())
            .map(|data| (data.as_ptr() as usize, data.len()))
            .collect();
        let retained = buffers.values().sum::<usize>();
        assert!(retained > 0 && retained <= budget);
        reset_output(&mut p);
        p.prepare_output_with_cache_budget(0).unwrap();
        assert!(p
            .page_subsets
            .iter()
            .flatten()
            .all(|(_, data)| data.is_none()));
        assert!(p.document_subsets.iter().all(|(_, data)| data.is_none()));
        assert_eq!(p.diagnostics, diagnostics);
        assert_eq!(p.warnings, warnings);
        assert_eq!(p.slide_svg(0), svg);
        assert_eq!(p.slide_png(0, 48.0).unwrap(), png);
        assert_eq!(p.html("test"), html);
        let id = *p.chars[0].keys().next().unwrap();
        p.layout.fonts.iter_mut().find(|f| f.id == id).unwrap().data =
            Arc::from(b"invalid".as_slice());
        reset_output(&mut p);
        p.prepare_output_with_cache_budget(0).unwrap();
        assert!(p
            .diagnostics
            .iter()
            .any(|d| d.path.starts_with("pages[0].fonts") && d.message.contains("not a font")));
        assert!(p
            .diagnostics
            .iter()
            .any(|d| d.path.starts_with("viewer.fonts") && d.message.contains("not a font")));
    }

    #[test]
    fn diagnostic_inspection_matches_serialization_on_nested_fallbacks() {
        fn first_text(elements: &[PositionedElement]) -> Option<oxml_layout::GlyphRun> {
            elements.iter().find_map(|e| match e {
                PositionedElement::Text(r) => Some(r.clone()),
                PositionedElement::MultilingualText(r) => Some(r.legacy_projection()),
                PositionedElement::Group(g) => first_text(&g.children),
                PositionedElement::MarkedContent { children, .. } => first_text(children),
                _ => None,
            })
        }
        let mut p = deck();
        let mut text = p
            .layout
            .pages
            .iter()
            .find_map(|p| first_text(&p.elements))
            .unwrap();
        text.font_id = FontId(u32::MAX);
        text.text = "ab\0".into();
        text.glyph_ids.clear();
        text.advances.clear();
        let page = Arc::make_mut(&mut p.layout.pages[0]);
        page.background = Some(oxml_layout::Paint::Tile {
            image: oxml_layout::MediaId::from_bytes(b"missing"),
            tile: oxml_layout::Rect {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            },
            transform: oxml_layout::Transform::IDENTITY,
        });
        for scale in [0.0, 2.0] {
            page.elements
                .push(PositionedElement::Group(oxml_layout::GroupElement {
                    transform: oxml_layout::Transform {
                        a: scale,
                        d: 1.0,
                        ..oxml_layout::Transform::IDENTITY
                    },
                    clip: None,
                    opacity: 1.0,
                    effects: vec![oxml_layout::Effect::OuterShadow {
                        dx: 1.0,
                        dy: 1.0,
                        blur: 2.0,
                        color: oxml_layout::Color::BLACK,
                    }],
                    children: vec![PositionedElement::Text(text.clone())],
                }));
        }
        page.elements.push(PositionedElement::LinkAnnotation {
            rect: oxml_layout::Rect {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 10.0,
            },
            url: "javascript:alert(1)".into(),
        });
        let hooks = PageHooks {
            preview: &p,
            css: String::new(),
            marks: false,
        };
        for k in 0..p.slide_count() {
            let inspected = svg::page_diagnostics(&p.layout, k, &p.image_plan).unwrap();
            let rendered = svg::render_page(&p.layout, k, &hooks, &p.image_plan).unwrap();
            assert_eq!(inspected, rendered.diagnostics);
        }
        let inspected = svg::page_diagnostics(&p.layout, 0, &p.image_plan).unwrap();
        for message in [
            "tile paint",
            "complex shaping",
            "XML-invalid",
            "absent from the layout",
            "singular-transform",
            "anisotropic",
            "link target",
        ] {
            assert!(
                inspected.iter().any(|d| d.message.contains(message)),
                "missing {message}: {inspected:?}"
            );
        }
    }

    #[test]
    fn a_package_that_cannot_be_opened_is_still_a_fatal_error() {
        assert!(render_pptx_with_fonts(b"not a package", &FontOptions::default()).is_err());
    }

    #[test]
    fn page_lists_and_counts_read_well() {
        assert_eq!(page_list(&[1, 2, 3, 5, 7, 8]), "1–3, 5, 7, 8");
        assert_eq!(page_list(&[4]), "4");
        assert_eq!(thousands(1380), "1,380");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1_000_000), "1,000,000");
    }

    #[test]
    fn the_requested_typeface_follows_the_text() {
        let style = ResolvedRunStyle {
            latin_typeface: Some("Calibri".into()),
            east_asian_typeface: Some("맑은 고딕".into()),
            ..Default::default()
        };
        assert_eq!(requested_typeface(&style, "Q3"), "Calibri");
        assert_eq!(requested_typeface(&style, "매출"), "맑은 고딕");
        assert_eq!(
            requested_typeface(&ResolvedRunStyle::default(), "x"),
            "Arial"
        );
        let latin_only = ResolvedRunStyle {
            latin_typeface: Some("Calibri".into()),
            ..Default::default()
        };
        assert_eq!(requested_typeface(&latin_only, "매출"), "Calibri");
    }
}
