//! Typed AST of a Document file (§5.1, §5.2).
//!
//! Inline content is flat: a sequence of [`Unit`]s, each one character or one
//! atom with its emphasis [`Marks`], plus non-overlapping [`Span`]s for links
//! and fields. Canonical form is a function of this structure alone.

use std::fmt;

pub use crate::props::{Key, Props, Value};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Document {
    pub front: FrontMatter,
    /// The style section (§5.2): one line per paragraph style the text
    /// uses, the default style first. Empty where the file's formatting is
    /// not shown.
    pub styles: Vec<StyleLine>,
    pub blocks: Vec<Block>,
}

/// `<style name="Name" …/>`: the default style's line holds every property
/// (one it leaves out is 0pt, none, off or `align=left`); any other holds
/// what differs from the default style.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StyleLine {
    pub name: String,
    pub props: Props,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FrontMatter {
    pub doc_type: String,
    pub format: String,
    pub template: Option<String>,
    pub schema: u32,
    /// A Presentation's slide size, width and height in EMU (`size: 720 x 540 pt`).
    pub size: Option<(i64, i64)>,
}

impl FrontMatter {
    pub fn document(format: &str, template: Option<&str>) -> Self {
        Self::of("document", format, template)
    }

    pub fn presentation(format: &str, template: Option<&str>) -> Self {
        Self::of("presentation", format, template)
    }

    pub fn spreadsheet(format: &str, template: Option<&str>) -> Self {
        Self::of("spreadsheet", format, template)
    }

    fn of(doc_type: &str, format: &str, template: Option<&str>) -> Self {
        FrontMatter {
            doc_type: doc_type.into(),
            format: format.into(),
            template: template.map(str::to_string),
            schema: crate::SCHEMA_VERSION,
            size: None,
        }
    }
}

/// A Presentation file (§5.3): slides, each a canvas of objects in z-order.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Presentation {
    pub front: FrontMatter,
    pub slides: Vec<Slide>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Slide {
    /// `layout: Name`, as the file lists it.
    pub layout: String,
    /// Slots, shapes and objects in the order written (the slide's z-order); notes last.
    pub items: Vec<SlideItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SlideItem {
    /// `::name box="…"::` and the lines after it: paragraphs, list items,
    /// empty paragraphs and placeholders, or one picture, table or chart.
    Slot(Slot),
    /// `<shape id="…" name="…" box="…">text</shape>`: a shape that is not a
    /// layout placeholder; `<p/>` starts another paragraph. Without text it
    /// is `<shape … />`; a new text box has no id or name.
    Shape(ShapeText),
    /// A `<keep … box="…"/>` line outside a slot: a picture, chart, table or
    /// other object of the slide the text does not model (rule 8). It can be
    /// moved, resized or deleted, never created or changed.
    Object(ObjectItem),
    /// `<line id="…" name="…" from="x y" to="x y"/>`: a line or connector.
    Line(LineItem),
    /// `<group id="…" name="…" box="…">`, its objects, `</group>`.
    Group(GroupItem),
    /// `<picture id="…" name="…" box="…" src="…"/>`: a picture, with its
    /// image, crop, mask and alternative text; a new one has no id or name.
    Picture(PictureItem),
    /// `<table id="…" name="…" box="…" cols="…" style="…" look="…">`, its
    /// pipe rows, `</table>`: a table; a new one has no id or name.
    Table(TableItem),
    /// `<chart id="…" name="…" box="…" type=… title="…" categories="…"
    /// series="…"/>`: a chart and its data (round 11 B); a new one has no
    /// id or name.
    Chart(ChartItem),
    /// `<diagram id="…" name="…" box="…" layout=…>`, one `- text` line per
    /// node (a child indented by two spaces), `</diagram>`: a SmartArt
    /// graphic's nodes (round 16 A).
    Diagram(DiagramItem),
}

/// Where an object is (§5.3): its box in EMU as written (the text shows
/// whole points, 1 pt = 12,700 EMU), its rotation in 60,000ths of a degree
/// clockwise, and its flips.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct Geom {
    pub x: i64,
    pub y: i64,
    pub w: i64,
    pub h: i64,
    pub rot: i64,
    pub flip_h: bool,
    pub flip_v: bool,
}

/// A line's two ends in EMU, as written, and the connection sites they are
/// attached to (§5.3): an attached end is where its site is.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct Ends {
    pub from: (i64, i64),
    pub to: (i64, i64),
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_at: Option<Attach>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_at: Option<Attach>,
}

/// A connector end's attachment: the object (`s3`, a group `g5`) by its
/// shape id, and the index of its connection site, written `s3.2`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Attach {
    pub group: bool,
    pub id: u32,
    pub site: u32,
}

impl Attach {
    /// `s3.2` or `g5.0` → the attachment.
    pub fn parse(v: &str) -> Option<Attach> {
        let v = v.trim();
        let group = v.starts_with('g');
        let (id, site) = v.strip_prefix(['s', 'g'])?.split_once('.')?;
        let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
        if !digits(id) || !digits(site) {
            return None;
        }
        Some(Attach {
            group,
            id: id.parse().ok()?,
            site: site.parse().ok()?,
        })
    }
}

impl std::fmt::Display for Attach {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}{}.{}",
            if self.group { 'g' } else { 's' },
            self.id,
            self.site
        )
    }
}

/// EMU per point.
pub const EMU_PER_PT: i64 = 12_700;

/// A length in EMU as the text shows it: whole points.
pub fn shown_pt(emu: i64) -> i64 {
    (emu as f64 / EMU_PER_PT as f64).round() as i64
}

/// A rotation in 60,000ths of a degree as the text shows it: whole degrees.
pub fn shown_deg(rot: i64) -> i64 {
    (rot as f64 / 60_000.0).round() as i64
}

/// A full turn in 60,000ths of a degree.
pub const FULL_TURN: i64 = 21_600_000;

/// Whether two rotations (60,000ths of a degree) turn an object the same
/// way: -90° is 270°, 360° is 0°. Files store either form.
pub fn same_turn(a: i64, b: i64) -> bool {
    (a - b).rem_euclid(FULL_TURN) == 0
}

/// `written` where it differs from how `stored` is shown, else `stored`:
/// a number left as shown keeps its exact value (§5.3).
pub fn keep_or(stored: i64, written: i64) -> i64 {
    if shown_pt(stored) * EMU_PER_PT == written {
        stored
    } else {
        written
    }
}

impl Geom {
    /// The same box as `other` as the text shows them (whole points and degrees, same flips).
    pub fn shows_as(&self, other: &Geom) -> bool {
        let p = |a: i64, b: i64| shown_pt(a) == shown_pt(b);
        p(self.x, other.x)
            && p(self.y, other.y)
            && p(self.w, other.w)
            && p(self.h, other.h)
            && same_turn(shown_deg(self.rot) * 60_000, shown_deg(other.rot) * 60_000)
            && self.flip_h == other.flip_h
            && self.flip_v == other.flip_v
    }

    /// `written`, with each number left as `self` shows it kept exact. A
    /// rotation that turns the way `self` is shown keeps its stored value,
    /// whatever its sign or range (`rot="-5400000"`, shown 270, stays); a
    /// changed one is from 0 up to a full turn, as the parse reads it.
    pub fn merged(&self, written: &Geom) -> Geom {
        let rot = if same_turn(shown_deg(self.rot) * 60_000, written.rot) {
            self.rot
        } else {
            written.rot.rem_euclid(FULL_TURN)
        };
        Geom {
            x: keep_or(self.x, written.x),
            y: keep_or(self.y, written.y),
            w: keep_or(self.w, written.w),
            h: keep_or(self.h, written.h),
            rot,
            flip_h: written.flip_h,
            flip_v: written.flip_v,
        }
    }

    /// As the text shows it: every number rounded.
    pub fn shown(&self) -> Geom {
        let r = |v: i64| shown_pt(v) * EMU_PER_PT;
        Geom {
            x: r(self.x),
            y: r(self.y),
            w: r(self.w),
            h: r(self.h),
            rot: shown_deg(self.rot) * 60_000,
            ..*self
        }
    }
}

impl Ends {
    pub fn shows_as(&self, other: &Ends) -> bool {
        let p = |a: (i64, i64), b: (i64, i64)| {
            shown_pt(a.0) == shown_pt(b.0) && shown_pt(a.1) == shown_pt(b.1)
        };
        p(self.from, other.from) && p(self.to, other.to)
    }

    pub fn merged(&self, written: &Ends) -> Ends {
        let k = |a: (i64, i64), b: (i64, i64)| (keep_or(a.0, b.0), keep_or(a.1, b.1));
        Ends {
            from: k(self.from, written.from),
            to: k(self.to, written.to),
            ..*written
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Slot {
    pub name: String,
    /// Where the slot is; `None` (a bare marker) is where its layout puts it.
    pub geom: Option<Geom>,
    /// Its fill (§5.3).
    pub look: crate::look::Look,
    pub blocks: Vec<Block>,
    /// The object the slot holds instead of text; its box is the slot's.
    pub object: Option<SlotObject>,
}

/// A picture, table or chart filling a layout placeholder (§5.3, Slots):
/// the line after its slot's marker, without id, name or box.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SlotObject {
    Picture(PictureItem),
    Table(Box<TableItem>),
    Chart(Box<ChartItem>),
    Diagram(Box<DiagramItem>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ShapeText {
    /// Empty for a new text box (the write gives it an id and a name).
    pub id: String,
    pub name: String,
    pub geom: Option<Geom>,
    /// Its fill (§5.3).
    pub look: crate::look::Look,
    pub paras: Vec<Inline>,
}

/// A slide object's `<keep/>` line and its box.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ObjectItem {
    pub keep: Keep,
    pub geom: Option<Geom>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LineItem {
    /// Empty for a new line.
    pub id: String,
    pub name: String,
    pub ends: Ends,
    /// Its outline and arrowheads (§5.3).
    pub look: crate::look::Look,
}

/// A picture (§5.3): where it is, the image it shows (`src`, a part of the
/// package such as `media/image1.png`, or a file the host hands the write),
/// its crop, the preset shape it is cut to (`mask`, none for a rectangle)
/// and its alternative text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PictureItem {
    /// Empty for a new picture (the write gives it an id and a name).
    pub id: String,
    pub name: String,
    pub geom: Option<Geom>,
    pub src: String,
    pub crop: Option<Crop>,
    pub mask: Option<String>,
    pub alt: Option<String>,
}

/// A slide's chart (round 11 B): its frame, its type, its title and the
/// data its embedded workbook holds.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ChartItem {
    /// Empty for a new chart (the write gives it an id and a name).
    pub id: String,
    pub name: String,
    pub geom: Option<Geom>,
    /// One of [`crate::chart::CHART_TYPES`].
    pub ty: String,
    pub title: Option<String>,
    pub data: crate::chart::ChartData,
}

/// A slide's SmartArt graphic (round 16 A): its frame, its layout's short
/// name and its nodes, at most two levels of plain paragraphs.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DiagramItem {
    /// Empty in a slot (its marker holds its box).
    pub id: String,
    pub name: String,
    pub geom: Option<Geom>,
    /// The last segment of the layout's `uniqueId` (`vList5`).
    pub layout: String,
    pub nodes: Vec<DiagramNode>,
}

/// A diagram's node: its paragraphs (none for an empty node) and, at the
/// top level, its children.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct DiagramNode {
    pub paras: Vec<String>,
    pub children: Vec<DiagramNode>,
}

/// A slide's table (§5.3): its frame, column widths, table style and the
/// style options that are on, and its grid as a Document's pipe table
/// (`table.style` and `table.place` unused). Cell text carries its own
/// formatting; what every cell shares is the tag's when written.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TableItem {
    /// Empty for a new table (the write gives it an id and a name).
    pub id: String,
    pub name: String,
    pub geom: Option<Geom>,
    /// Each column's width in EMU, left to right.
    pub cols: Vec<i64>,
    /// The table style's name; `None` is no table style.
    pub style: Option<String>,
    /// The style options that are on, in [`TABLE_LOOK`]'s order.
    pub look: Vec<String>,
    pub table: Table,
}

/// A table's style options (`a:tblPr` firstRow, lastRow, bandRow, firstCol,
/// lastCol, bandCol), as `look` names them, in the order it writes them.
pub const TABLE_LOOK: [&str; 6] = [
    "header-row",
    "total-row",
    "banded-rows",
    "first-column",
    "last-column",
    "banded-columns",
];

/// How much of the image is cut off at each edge, left, top, right and
/// bottom, in thousandths of a percent of its size (`a:srcRect`); the text
/// shows percent. A negative value leaves space beside the image.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct Crop {
    pub l: i64,
    pub t: i64,
    pub r: i64,
    pub b: i64,
}

/// Thousandths of a percent per percent (`a:srcRect` units).
pub const PER_PERCENT: i64 = 1_000;

/// A crop value (thousandths of a percent) as the text shows it: percent, at most one decimal.
pub fn shown_pct(v: i64) -> String {
    let tenths = (v as f64 / 100.0).round() as i64;
    let (sign, a) = if tenths < 0 {
        ("-", -tenths)
    } else {
        ("", tenths)
    };
    if a % 10 == 0 {
        format!("{sign}{}", a / 10)
    } else {
        format!("{sign}{}.{}", a / 10, a % 10)
    }
}

impl From<[i64; 4]> for Crop {
    fn from([l, t, r, b]: [i64; 4]) -> Crop {
        Crop { l, t, r, b }
    }
}

impl From<Crop> for [i64; 4] {
    fn from(c: Crop) -> [i64; 4] {
        c.vals()
    }
}

impl Crop {
    pub fn is_zero(&self) -> bool {
        (self.l, self.t, self.r, self.b) == (0, 0, 0, 0)
    }

    fn vals(&self) -> [i64; 4] {
        [self.l, self.t, self.r, self.b]
    }

    /// The same crop as `other` as the text shows them.
    pub fn shows_as(&self, other: &Crop) -> bool {
        self.vals()
            .iter()
            .zip(other.vals())
            .all(|(a, b)| shown_pct(*a) == shown_pct(b))
    }

    /// `written`, each value left as `self` shows it keeping its exact value.
    pub fn merged(&self, written: &Crop) -> Crop {
        let k = |s: i64, w: i64| if shown_pct(s) == shown_pct(w) { s } else { w };
        Crop {
            l: k(self.l, written.l),
            t: k(self.t, written.t),
            r: k(self.r, written.r),
            b: k(self.b, written.b),
        }
    }

    /// As the text shows it: every value rounded to a tenth of a percent.
    pub fn shown(&self) -> Crop {
        let r = |v: i64| (v as f64 / 100.0).round() as i64 * 100;
        Crop {
            l: r(self.l),
            t: r(self.t),
            r: r(self.r),
            b: r(self.b),
        }
    }
}

/// A group: its box (the box around its objects) and its objects, in slide
/// coordinates. A member `<keep/>` stands for the member by its shape id.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GroupItem {
    pub id: String,
    pub name: String,
    pub geom: Option<Geom>,
    pub items: Vec<SlideItem>,
}

impl Presentation {
    /// Canonical shapes, as [`Document::normalize`] gives a document's blocks.
    pub fn normalize(&mut self) {
        fn cells(t: &mut TableItem) {
            for row in &mut t.table.rows {
                for c in row {
                    if let Cell::Text(ps) = c {
                        for p in ps.iter_mut() {
                            p.content.normalize();
                        }
                    }
                }
            }
        }
        fn items(its: &mut [SlideItem]) {
            for it in its {
                match it {
                    SlideItem::Slot(slot) => {
                        normalize_blocks(&mut slot.blocks);
                        if let Some(SlotObject::Table(t)) = &mut slot.object {
                            cells(t);
                        }
                    }
                    SlideItem::Shape(sh) => sh.paras.iter_mut().for_each(Inline::normalize),
                    SlideItem::Group(g) => items(&mut g.items),
                    SlideItem::Table(t) => cells(t),
                    SlideItem::Object(_)
                    | SlideItem::Line(_)
                    | SlideItem::Picture(_)
                    | SlideItem::Chart(_)
                    | SlideItem::Diagram(_) => {}
                }
            }
        }
        for s in &mut self.slides {
            items(&mut s.items);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Block {
    Para(Para),
    Table(Table),
    /// A line holding only a placeholder. Whether it stands for a block
    /// entry or an inline object alone in a default-style paragraph is the
    /// engine's call (it knows the placeholder registry).
    Keep(Keep),
    PageBreak,
    FootnoteDef(FootnoteDef),
    /// Consecutive list item lines (`- ` / `1. `); a blank line ends the list.
    List(Vec<Item>),
    /// `<chart width=… height=… type=… title="…" categories="…" series="…"/>`
    /// on its own line: a chart alone in its paragraph (round 11 B).
    Chart(DocChart),
}

/// A list item: one paragraph at a nesting level (0 = the margin).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Item {
    /// `1.` (ordered) or `-` (bullet).
    pub ordered: bool,
    pub level: usize,
    pub content: Inline,
    /// `style="Name"` in the item's `{…}`; `None` where the text names none.
    pub style: Option<String>,
    /// The paragraph's own properties (§5.2), as for [`Para::props`].
    pub props: Props,
}

impl Item {
    /// Canonical marker and the content column it gives nested items.
    pub fn marker(&self) -> &'static str {
        if self.ordered {
            "1."
        } else {
            "-"
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Para {
    pub style: ParaStyle,
    pub content: Inline,
    /// What the paragraph sets beyond its style: paragraph keys, and its
    /// shading and borders (` {…}` at the end of its line). Text keys are on
    /// the units.
    pub props: Props,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ParaStyle {
    /// A plain line: the file's default paragraph style.
    Plain,
    /// `#`–`######`: the file's own Heading 1–6.
    Heading(u8),
    /// `<div style="Name">`.
    Named(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Table {
    /// `{style="Name"}` line before the header row; `None` is the default table style.
    pub style: Option<String>,
    /// Every row has one cell per column; row 0 is the header row.
    pub rows: Vec<Vec<Cell>>,
    /// Each cell's own box properties (fill, borders, valign), by row and
    /// column like `rows`; empty for `^^` and `||` cells. Empty altogether
    /// when no cell has any. Row and table lines are a way of writing them
    /// (lifting, §5.2).
    pub boxes: Vec<Vec<Props>>,
    /// The table's own position, from its table line.
    pub place: TablePlace,
}

/// Where a table itself sits between the margins (§5.2): `table-align`
/// and `table-indent` on its table line. `None` is what the file's table
/// style (or the application) gives.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct TablePlace {
    /// `left`, `center` or `right` ([`crate::vocab::TABLE_ALIGN`]).
    pub align: Option<String>,
    /// The indent from the leading margin, hundredths of a point (negative
    /// reaches into the margin).
    pub indent: Option<i64>,
}

impl TablePlace {
    pub fn is_empty(&self) -> bool {
        self.align.is_none() && self.indent.is_none()
    }

    /// Canonical text, no braces: `table-align=… table-indent=…`.
    pub fn write(&self) -> String {
        let a = self.align.as_ref().map(|a| format!("table-align={a}"));
        let i = self
            .indent
            .map(|n| format!("table-indent={}", crate::vocab::length_text(n)));
        a.into_iter().chain(i).collect::<Vec<_>>().join(" ")
    }
}

impl Table {
    /// The box properties of the cell at `r`, `c`.
    pub fn box_at(&self, r: usize, c: usize) -> &Props {
        self.boxes
            .get(r)
            .and_then(|row| row.get(c))
            .unwrap_or(&NO_PROPS)
    }
}

/// An empty property set.
pub static NO_PROPS: Props = Props::EMPTY;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Cell {
    /// One or more paragraphs (§5.2: `<p/>` starts another).
    Text(Vec<CellPara>),
    /// `^^`: merged into the cell above.
    Up,
    /// `||`: the cell to the left extends into this column.
    Left,
}

impl Cell {
    /// A cell of one default-style paragraph.
    pub fn text(content: Inline) -> Cell {
        Cell::Text(vec![CellPara {
            style: None,
            content,
            props: Props::default(),
        }])
    }
}

/// A paragraph in a table cell; `None` is the default paragraph style.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CellPara {
    pub style: Option<String>,
    pub content: Inline,
    /// As [`Para::props`].
    pub props: Props,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FootnoteDef {
    pub label: String,
    pub content: Inline,
}

/// A footnote or endnote: `[^label]` at the mark, `[^label]: body` for the
/// definition (DESIGN.md §5.1). Endnotes are labelled `e1`, `e2`, … so they
/// do not collide with footnotes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Note {
    pub label: String,
    /// The definition's text. Empty at parse; resolve fills it from the
    /// matching `[^label]:` line; import fills it from the note part.
    pub body: String,
    pub kind: NoteKind,
}

/// Whether a [`Note`] is a footnote or an endnote. The text does not
/// distinguish except by label (`e1` for an endnote); import sets this
/// from the package, and export writes the wrap the remainder already has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NoteKind {
    Footnote,
    Endnote,
}

impl NoteKind {
    pub fn as_str(self) -> &'static str {
        match self {
            NoteKind::Footnote => "footnote",
            NoteKind::Endnote => "endnote",
        }
    }

    /// Endnote labels are `e` then digits (`e1`), so they do not collide
    /// with footnotes numbered `1`, `2`, ….
    pub fn from_label(label: &str) -> NoteKind {
        match label.strip_prefix('e') {
            Some(rest) if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) => {
                NoteKind::Endnote
            }
            _ => NoteKind::Footnote,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Inline {
    pub units: Vec<Unit>,
    /// Sorted, non-overlapping, over `units` indices `[start, end)`.
    pub spans: Vec<Span>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Unit {
    pub atom: Atom,
    pub marks: Marks,
    /// Text properties beyond the paragraph's style (font, size, color):
    /// what `[text]{…}` and a paragraph's `{…}` state. Always empty on a
    /// space or an atom, whose run the text cannot state (they take their
    /// neighbours' on export).
    pub props: Props,
}

impl Unit {
    pub fn new(atom: Atom, marks: Marks) -> Unit {
        Unit {
            atom,
            marks,
            props: Props::default(),
        }
    }

    /// A character the text states text properties for: not a space.
    pub fn takes_props(&self) -> bool {
        matches!(self.atom, Atom::Char(c) if !c.is_whitespace())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Atom {
    Char(char),
    /// `<br/>`.
    Break,
    /// Inline `<keep/>`. Boxed, as [`Atom::NoteRef`] is, because an atom is
    /// held once per character: unboxed, these two made every character's
    /// [`Unit`] 104 bytes.
    Keep(Box<Keep>),
    /// `[^label]`; the definition's body is stored so canonical form can
    /// emit `[^label]: body` (DESIGN.md §5.1).
    NoteRef(Box<Note>),
    /// `$…$`, kept opaque.
    Math(String),
    /// `<comment>…</comment>`: a DOCX comment body's text (DESIGN.md §5.1).
    Comment(String),
    /// `<ins>…</ins>`: a DOCX tracked insertion's text (DESIGN.md §5.1).
    Ins(String),
    /// `<del>…</del>`: a DOCX tracked deletion's text (DESIGN.md §5.1).
    Del(String),
    /// `<textbox>…<p/>…</textbox>`: a DOCX text box's paragraphs, each plain
    /// text, at the object's anchor (DESIGN.md §5.1).
    TextBox(Vec<String>),
    /// `<pagebreak/>`: a page break at this point. As the whole content of a
    /// default-style paragraph it is the block line `<pagebreak/>`.
    PageBreak,
    /// `<columnbreak/>`: a column break at this point. A line holding only
    /// this tag is a paragraph whose only content is a column break.
    ColumnBreak,
    /// `![alt](src){width=… height=…}`: a picture in a Document (§5.2).
    /// Boxed, as [`Atom::Keep`] is.
    Picture(Box<Picture>),
    /// A legacy form field in a Document (§5.2): its name, its kind and
    /// what it takes, and its value. Boxed, as [`Atom::Keep`] is.
    Field(Box<FormField>),
    /// A chart in a Document (§5.2), the whole content of its paragraph: as
    /// the paragraph's only unit it is the block line [`Block::Chart`].
    /// Boxed, as [`Atom::Keep`] is.
    Chart(Box<DocChart>),
    /// `<field type=slidenum/>`: a Presentation's text field (a slide
    /// number, a date) with no result yet, which the application computes;
    /// its type is one of [`TEXT_FIELD_TYPES`] (§5.2, Fields (pptx)).
    TextField(String),
    /// `<line/>`: a line drawn on a Document's page (§5.1), standing for one
    /// of the file's own lines; where it is and how it looks stay in the
    /// file, so it takes no attributes and a new one is refused.
    Line,
}

impl Atom {
    pub fn is_space(&self) -> bool {
        matches!(self, Atom::Char(c) if c.is_whitespace())
    }
}

/// The text field types PowerPoint computes, as its `a:fld type` names
/// them: a slide number and the dates of its *Header & Footer* dialog. A
/// Presentation's `<field type=…/>` takes one of these.
pub const TEXT_FIELD_TYPES: [&str; 16] = [
    "slidenum",
    "datetime",
    "datetime1",
    "datetime2",
    "datetime3",
    "datetime4",
    "datetime5",
    "datetime6",
    "datetime7",
    "datetime8",
    "datetime9",
    "datetime10",
    "datetime11",
    "datetime12",
    "datetime13",
    "datetimeFigureOut",
];

/// Whether PowerPoint computes a text field of type `ty`.
pub fn is_text_field_type(ty: &str) -> bool {
    TEXT_FIELD_TYPES.contains(&ty)
}

/// A legacy form field (Word's `FORMTEXT`, `FORMCHECKBOX`, `FORMDROPDOWN`;
/// §5.2): what the text shows of it. Only its value is written; the rest is
/// what the file holds.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FormField {
    /// The field's name (its bookmark in Word); empty for a field the file
    /// leaves unnamed.
    pub name: String,
    pub kind: FieldKind,
    /// The status text the application shows while the field is active.
    pub hint: Option<String>,
    /// A field a reader cannot fill.
    pub disabled: bool,
}

/// What a form field holds and takes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FieldKind {
    /// A text field: its value, the most characters it takes, what it
    /// takes, and the format the application applies (`UPPERCASE`, a number
    /// or date picture).
    Text {
        value: String,
        max: Option<u32>,
        ty: TextType,
        format: Option<String>,
    },
    /// A check box, checked or not.
    Check { checked: bool },
    /// A drop-down: its options and the one chosen.
    Drop { options: Vec<String>, value: String },
}

/// What a text field takes, as Word's `w:textInput/w:type` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TextType {
    /// Any text.
    #[default]
    Regular,
    /// A number.
    Number,
    /// A date.
    Date,
    /// The date Word fills in.
    CurrentDate,
    /// The time Word fills in.
    CurrentTime,
    /// What Word computes from the field's expression.
    Calculated,
}

impl TextType {
    /// Word's name, which the text also writes (`type=number`).
    pub fn name(self) -> &'static str {
        match self {
            TextType::Regular => "regular",
            TextType::Number => "number",
            TextType::Date => "date",
            TextType::CurrentDate => "currentDate",
            TextType::CurrentTime => "currentTime",
            TextType::Calculated => "calculated",
        }
    }

    /// The type Word names `s`.
    pub fn from_name(s: &str) -> Option<TextType> {
        [
            TextType::Regular,
            TextType::Number,
            TextType::Date,
            TextType::CurrentDate,
            TextType::CurrentTime,
            TextType::Calculated,
        ]
        .into_iter()
        .find(|t| t.name() == s)
    }
}

/// The text formats a text field applies to its value, as Word names them.
pub const CASE_FORMATS: [&str; 4] = ["UPPERCASE", "LOWERCASE", "FIRST CAPITAL", "TITLE CASE"];

impl FormField {
    /// Why `self`'s value cannot be what the field takes, if it cannot.
    pub fn value_problem(&self) -> Option<String> {
        match &self.kind {
            FieldKind::Text { value, max, ty, .. } => {
                if let Some(m) = max {
                    let n = value.chars().count();
                    if n > *m as usize {
                        return Some(format!(
                            "the field {:?} takes at most {m} characters; this value has {n}",
                            self.name
                        ));
                    }
                }
                match ty {
                    TextType::Number if !value.is_empty() && !is_number(value) => Some(format!(
                        "the field {:?} takes a number; {value:?} is not one",
                        self.name
                    )),
                    TextType::Date if !value.is_empty() && !is_date(value) => Some(format!(
                        "the field {:?} takes a date; {value:?} is not one",
                        self.name
                    )),
                    _ => None,
                }
            }
            FieldKind::Drop { options, value } if !options.contains(value) => Some(format!(
                "the field {:?} takes one of its options ({}); {value:?} is not one",
                self.name,
                options.join(", ")
            )),
            _ => None,
        }
    }

    /// The value with the field's case format applied, as the application
    /// applies it.
    pub fn formatted(&self) -> Option<String> {
        let FieldKind::Text {
            value,
            format: Some(f),
            ..
        } = &self.kind
        else {
            return None;
        };
        Some(match f.as_str() {
            "UPPERCASE" => value.to_uppercase(),
            "LOWERCASE" => value.to_lowercase(),
            "FIRST CAPITAL" => {
                let mut c = value.chars();
                match c.next() {
                    Some(h) => h.to_uppercase().chain(c).collect(),
                    None => String::new(),
                }
            }
            "TITLE CASE" => value
                .split(' ')
                .map(|w| {
                    let mut c = w.chars();
                    match c.next() {
                        Some(h) => h.to_uppercase().chain(c).collect(),
                        None => String::new(),
                    }
                })
                .collect::<Vec<String>>()
                .join(" "),
            _ => return None,
        })
    }
}

fn is_date(v: &str) -> bool {
    v.chars().any(|c| c.is_ascii_digit())
        && v.chars()
            .all(|c| c.is_ascii_alphanumeric() || c.is_whitespace() || "-./,:년월일".contains(c))
}

fn is_number(v: &str) -> bool {
    let t: String = v.chars().filter(|c| *c != ',').collect();
    let t = t.trim();
    let t = t.strip_prefix(['-', '+']).unwrap_or(t);
    !t.is_empty()
        && t.chars().all(|c| c.is_ascii_digit() || c == '.')
        && t.matches('.').count() <= 1
}

/// A picture in a Document's text (§5.2): the image it shows, its size and
/// its alternative text. Where it floats on the page, its crop and its
/// other properties are not in the text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Picture {
    /// The alternative text as stored, empty where there is none.
    pub alt: String,
    /// The image: a part of the package named from the document's folder
    /// (`media/image1.png`, `BinData/image1.png`), or a file the host hands
    /// the write, by its name.
    pub src: String,
    /// Width and height in tenths of a point; `None` for a new picture that
    /// takes its image's own size.
    pub size: Option<(i64, i64)>,
}

impl Picture {
    /// A size in tenths of a point as the text writes it: `113.4pt`, `9pt`.
    pub fn length_text(d: i64) -> String {
        if d % 10 == 0 {
            format!("{}pt", d / 10)
        } else {
            format!("{}.{}pt", d / 10, d % 10)
        }
    }

    /// `{width=… height=…}`, empty without a size.
    pub fn size_text(&self) -> String {
        match self.size {
            Some((w, h)) => format!(
                "{{width={} height={}}}",
                Picture::length_text(w),
                Picture::length_text(h)
            ),
            None => String::new(),
        }
    }
}

/// A chart in a Document's text (§5.2, round 11 B): its size as a picture's
/// is, its type, its title and the data its embedded workbook holds. Where
/// its paragraph is and how it is styled are not in the text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DocChart {
    /// Width and height in tenths of a point, as [`Picture::size`]; `None`
    /// for a new chart that takes Word's default size.
    pub size: Option<(i64, i64)>,
    /// One of [`crate::chart::CHART_TYPES`].
    pub ty: String,
    pub title: Option<String>,
    pub data: crate::chart::ChartData,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Keep {
    pub id: String,
    pub kind: String,
    pub summary: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: SpanKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SpanKind {
    Link(String),
    /// A Presentation's text formatting (§5.3): the effective font, size
    /// and colour of the units it covers.
    Style(crate::inline_style::TextStyle),
}

/// Emphasis flags of one unit.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize,
)]
pub struct Marks(pub u8);

impl Marks {
    pub const NONE: Marks = Marks(0);
    pub const BOLD: Marks = Marks(1);
    pub const ITALIC: Marks = Marks(2);
    pub const STRIKE: Marks = Marks(4);
    pub const UNDERLINE: Marks = Marks(8);
    /// Opening order when several marks start together (outermost first).
    pub const ALL: [Marks; 4] = [Marks::BOLD, Marks::ITALIC, Marks::STRIKE, Marks::UNDERLINE];

    pub fn has(self, m: Marks) -> bool {
        self.0 & m.0 == m.0 && m.0 != 0
    }
    pub fn with(self, m: Marks, on: bool) -> Marks {
        if on {
            Marks(self.0 | m.0)
        } else {
            Marks(self.0 & !m.0)
        }
    }
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl fmt::Display for Marks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = ["bold", "italic", "strike", "underline"];
        let on: Vec<&str> = Marks::ALL
            .iter()
            .zip(names)
            .filter(|(m, _)| self.has(**m))
            .map(|(_, n)| n)
            .collect();
        write!(
            f,
            "{}",
            if on.is_empty() {
                "plain".into()
            } else {
                on.join("+")
            }
        )
    }
}

impl Inline {
    pub fn plain(text: &str) -> Inline {
        Inline {
            units: text
                .chars()
                .map(|c| {
                    Unit::new(
                        if c == '\n' {
                            Atom::Break
                        } else {
                            Atom::Char(c)
                        },
                        Marks::NONE,
                    )
                })
                .collect(),
            spans: vec![],
        }
    }

    pub fn is_empty(&self) -> bool {
        self.units.is_empty() && self.spans.is_empty()
    }

    /// Spaces only (no tab, break or atom): a plain line cannot hold it.
    pub fn spaces_only(&self) -> bool {
        !self.units.is_empty()
            && self.spans.is_empty()
            && self
                .units
                .iter()
                .all(|u| matches!(u.atom, Atom::Char(c) if c.is_whitespace() && c != '\t'))
    }

    /// The text with atoms shown as `\u{FFFC}` (for summaries and messages).
    pub fn text(&self) -> String {
        self.units
            .iter()
            .map(|u| match &u.atom {
                Atom::Char(c) => *c,
                Atom::Break => '\n',
                _ => '\u{FFFC}',
            })
            .collect()
    }

    /// Segment boundaries: span edges split a paragraph into independently
    /// marked stretches.
    pub(crate) fn segments(&self) -> Vec<(usize, usize, Option<&Span>)> {
        let mut out = vec![];
        let mut at = 0;
        for s in &self.spans {
            if s.start > at {
                out.push((at, s.start, None));
            }
            out.push((s.start, s.end, Some(s)));
            at = s.end;
        }
        if at < self.units.len() || out.is_empty() {
            out.push((at, self.units.len(), None));
        }
        out
    }

    /// Canonical marks: every stretch of a mark starts and ends on a
    /// non-space unit inside its segment. Text cannot express a mark that
    /// starts or ends on a space (`**fox **` is not emphasis), so boundary
    /// spaces go outside.
    pub fn normalize(&mut self) {
        // Spaces and atoms state no text properties (their neighbours' apply).
        for u in &mut self.units {
            if !u.takes_props() && !u.props.is_empty() {
                u.props = Props::default();
            }
        }
        let segs: Vec<(usize, usize)> = self.segments().iter().map(|s| (s.0, s.1)).collect();
        for (a, b) in segs {
            for m in Marks::ALL {
                let mut i = a;
                while i < b {
                    if !self.units[i].marks.has(m) {
                        i += 1;
                        continue;
                    }
                    let mut e = i;
                    while e < b && self.units[e].marks.has(m) {
                        e += 1;
                    }
                    let (mut s, mut t) = (i, e);
                    while s < t && self.units[s].atom.is_space() {
                        self.units[s].marks = self.units[s].marks.with(m, false);
                        s += 1;
                    }
                    while t > s && self.units[t - 1].atom.is_space() {
                        self.units[t - 1].marks = self.units[t - 1].marks.with(m, false);
                        t -= 1;
                    }
                    i = e;
                }
            }
        }
    }

    /// The marks to write for each unit: the text's own, except where the
    /// text cannot state a mark. A page break carries none, and a space at a
    /// mark's edge cannot carry it (see [`Inline::normalize`]): there
    /// `fallback(i)` (what the unit's run had) is kept, as long as the text
    /// reads back the same. The one case it would not is a stretch of spaces
    /// between two units with the mark that all get it back: the text shows
    /// those spaces without the mark, so they are written without it.
    pub fn written_marks(&self, fallback: &dyn Fn(usize) -> Marks) -> Vec<Marks> {
        let mut out: Vec<Marks> = self.units.iter().map(|u| u.marks).collect();
        for (a, b, _) in self.segments() {
            for m in Marks::ALL {
                let unstated = |i: usize| !self.units[i].marks.has(m);
                for (i, x) in out.iter_mut().enumerate().take(b).skip(a) {
                    if matches!(self.units[i].atom, Atom::PageBreak | Atom::ColumnBreak)
                        && unstated(i)
                    {
                        *x = x.with(m, fallback(i).has(m));
                    }
                }
                let mut i = a;
                while i < b {
                    if !(self.units[i].atom.is_space() && unstated(i)) {
                        i += 1;
                        continue;
                    }
                    let s = i;
                    while i < b && self.units[i].atom.is_space() && unstated(i) {
                        out[i] = out[i].with(m, fallback(i).has(m));
                        i += 1;
                    }
                    let marked = |k: Option<usize>| {
                        k.is_some_and(|k| {
                            !self.units[k].atom.is_space() && self.units[k].marks.has(m)
                        })
                    };
                    let (left, right) =
                        (s.checked_sub(1).filter(|&k| k >= a), (i < b).then_some(i));
                    if marked(left) && marked(right) && out[s..i].iter().all(|x| x.has(m)) {
                        for x in &mut out[s..i] {
                            *x = x.with(m, false);
                        }
                    }
                }
            }
        }
        out
    }
}

impl Document {
    /// Canonical block shapes: a plain paragraph holding only an unmarked
    /// placeholder is a keep line, one holding only a page break is
    /// `<pagebreak/>`, a plain one of spaces only is empty (`<p/>`), and every
    /// inline is normalized.
    pub fn normalize(&mut self) {
        normalize_blocks(&mut self.blocks);
    }
}

/// [`Document::normalize`] over a list of blocks (a document body, a presentation slot).
pub(crate) fn normalize_blocks(blocks: &mut [Block]) {
    for b in blocks {
        match b {
            Block::Para(p) => {
                // A plain paragraph of spaces only has no line form (engines
                // write it as `<div style="Name">`, naming the file's style).
                if p.style == ParaStyle::Plain && p.content.spaces_only() {
                    p.content.units.clear();
                }
                p.content.normalize();
                // A paragraph without text shows no formatting (§5.2).
                if !crate::styled::shows(&p.content) {
                    p.props = Props::default();
                }
                if p.style == ParaStyle::Plain
                    && p.content.spans.is_empty()
                    && p.content.units.len() == 1
                {
                    let u = &p.content.units[0];
                    match &u.atom {
                        Atom::Keep(k) if u.marks.is_empty() => *b = Block::Keep((**k).clone()),
                        Atom::PageBreak => *b = Block::PageBreak,
                        Atom::Chart(c) => *b = Block::Chart((**c).clone()),
                        _ => {}
                    }
                }
            }
            Block::Table(t) => {
                for row in &mut t.rows {
                    for c in row {
                        if let Cell::Text(ps) = c {
                            for p in ps {
                                p.content.normalize();
                                if !crate::styled::shows(&p.content) {
                                    p.props = Props::default();
                                }
                            }
                        }
                    }
                }
            }
            Block::FootnoteDef(f) => f.content.normalize(),
            Block::List(items) => {
                // A list starts at the margin and nests one level at a time.
                let mut prev: Option<usize> = None;
                for it in items {
                    it.level = it.level.min(prev.map_or(0, |p| p + 1));
                    prev = Some(it.level);
                    it.content.normalize();
                    if !crate::styled::shows(&it.content) {
                        it.props = Props::default();
                    }
                }
            }
            Block::Keep(_) | Block::PageBreak | Block::Chart(_) => {}
        }
    }
}
