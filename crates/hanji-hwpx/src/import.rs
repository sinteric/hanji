//! `Contents/section*.xml` → resolved model blocks + remainder entries.
//! Entry kinds are those of `hanji_core::remainder::Kind`; what each OWPML
//! element becomes is listed on [`Importer`].

use std::collections::{BTreeSet, HashMap};

use hanji_core::{
    Block, Entry, KeepIds, Kind, ListDefs, ListItem, Meta, Para, StyleDef, StyleSet, Table,
};
use hanji_format::styled::{self, StyleTable};
use hanji_format::{
    Atom, Cell, CellPara, FormField, Inline, Keep, Key, Marks, Note, NoteKind, Picture, Props, Unit,
};
use hanji_package::clip;
use hanji_package::xml::{canon, fp, is_blank, unescape, Element, Node, Scope};

use crate::header::{list_num, Header, Style};
use crate::owpml::*;

pub struct Split {
    pub blocks: Vec<Block>,
    pub entries: Vec<Entry>,
    pub styles: StyleSet,
    pub next_id: u64,
    pub stats: Stats,
    /// Track-change ids the sections refer to, with what each change is.
    pub tracked: Vec<(String, String)>,
}

#[derive(Default, Debug, Clone)]
pub struct Stats {
    pub tables_modelled: usize,
    pub tables_kept: usize,
    pub kept_reasons: Vec<String>,
    /// Paragraphs imported as list items.
    pub list_items: usize,
    /// Paragraphs holding two or more tables, imported as separate table blocks.
    pub side_by_side: usize,
    /// Paragraphs kept whole because they hold or lie inside a tracked change.
    pub tracked_paragraphs: usize,
}

/// Section content → blocks and entries:
///
/// - `hp:p`: a paragraph (`Ppr`: its shell and `hp:linesegarray`). A
///   `pageBreak="1"` paragraph is `<pagebreak/>` then the paragraph. It
///   shows what its `hh:paraPr` sets beyond its style's (§5.2).
/// - `hp:run`: `Run` (its shell; bold, italic, underline and strikeout come
///   from its `hh:charPr`, and the font, size and colour it sets beyond the
///   paragraph style's). Its `hp:t` text is the paragraph's text.
/// - `hp:ctrl` for columns, header, footer, page numbers, bookmarks and
///   field begin/end: a durable `Marker` in its run.
/// - Objects in a run (tables in text, pictures, shapes, form controls the
///   text cannot show, footnotes whose body is not ordinary text): inline
///   `Keep`. An edit box, a check box or a combo box the text can show
///   ([`crate::form::read`]) is `<field …>` with a `Wrap`. An
///   `hp:equation` whose script the math grammar can hold is `$…$` /
///   `<math>…</math>` with a `Wrap`. A drawing whose `hp:drawText` is
///   ordinary text (one or more paragraphs, shown notes as `[^n]`) is
///   that text with a `Wrap`; `<br/>` joins paragraphs. A
///   footnote or endnote whose body is ordinary text in one paragraph is
///   `[^label]` / `[^label]: body` with a `Wrap`. An `hp:autoNum` whose
///   format is `DIGIT` is `prefix + num + suffix` with a `Wrap`. An
///   `hp:compose` (글자 겹치기) is its `composeText` with a `Wrap`.
/// - A paragraph holding pipe tables, alone or with one run of other
///   content (text before the tables, or after): one table block per
///   table, and a paragraph block for the other content when it is there;
///   the original paragraph is a `Tbl` entry of the first. Nested tables
///   and a table interleaved with text on both sides stay inline `Keep`.
/// - A paragraph with a tracked change, or inside one: a block `Bkeep`.
/// - The run holding a section's `hp:secPr` goes with the section, so it
///   stays at the start of the section whatever happens to its paragraph.
pub struct Importer<'a> {
    scope: Scope,
    header: &'a Header,
    styles: StyleSet,
    entries: Vec<Entry>,
    next_id: u64,
    next_seq: u64,
    keep_ids: KeepIds,
    buf: Vec<Unit>,
    stats: Stats,
    /// The open text list: the list number (numbering or bullet) of its
    /// items at the margin, and its levels (a stack of `hh:heading` levels).
    list: Option<(u32, Vec<u32>)>,
    /// Tracked regions open at the end of the last paragraph (mark `Id`s).
    open_tracked: BTreeSet<String>,
    /// Group of the tracked paragraphs of the open region.
    tracked_group: u64,
    tracked_ids: BTreeSet<String>,
    next_group: u64,
    /// Each paragraph style's values (§5.2), by name.
    values: HashMap<String, Props>,
    table: StyleTable,
    /// The open paragraph's style's text values.
    text_base: Props,
    /// The character shape of each unit of the open paragraph (`u32::MAX`
    /// outside a run), for its layout cache's key.
    unit_cp: Vec<u32>,
    /// Next footnote / endnote label (`1`, `2`, … / `e1`, `e2`, …).
    fn_n: u32,
    en_n: u32,
    /// The package's images: manifest item → `src` (§5.2, pictures).
    images: HashMap<String, String>,
}

/// A list item's indent: its level's, which a new item, or one the text
/// moved to another level, takes from an item at that level (§5.2).
pub const LIST_INDENT: [Key; 2] = [Key::IndentLeft, Key::FirstLine];

/// Import-time checkpoint, so tables that turn out not to be pipe tables
/// can be kept whole instead.
struct Mark(usize, u64, u64);

impl<'a> Importer<'a> {
    pub fn new(header: &'a Header) -> Self {
        let styles = header.style_set();
        let table = StyleTable {
            default: Some(styles.default_paragraph.clone()),
            lines: styles.lines(),
        };
        Importer {
            scope: Scope::new(),
            header,
            styles,
            values: HashMap::new(),
            table,
            text_base: Props::new(),
            unit_cp: vec![],
            fn_n: 0,
            en_n: 0,
            images: HashMap::new(),
            entries: vec![],
            next_id: 1,
            next_seq: 1000,
            keep_ids: KeepIds::default(),
            buf: vec![],
            stats: Stats::default(),
            list: None,
            open_tracked: BTreeSet::new(),
            tracked_group: 0,
            tracked_ids: BTreeSet::new(),
            next_group: 1,
        }
    }

    /// The package's images a picture may show (manifest item → `src`).
    pub fn with_images(mut self, images: HashMap<String, String>) -> Self {
        self.images = images;
        self
    }

    pub fn finish(mut self, blocks: Vec<Block>) -> Split {
        // Each tracked paragraph also records how many paragraphs its change has.
        let is_tracked = |e: &Entry| {
            e.kind == Kind::Bkeep
                && e.meta
                    .keep
                    .as_ref()
                    .is_some_and(|k| k.kind == "tracked-change")
        };
        let mut sizes: std::collections::HashMap<String, usize> = Default::default();
        for e in self.entries.iter().filter(|e| is_tracked(e)) {
            *sizes.entry(e.meta.aux[0].clone()).or_default() += 1;
        }
        for e in self.entries.iter_mut().filter(|e| is_tracked(e)) {
            let n = sizes[&e.meta.aux[0]];
            e.meta.aux.push(n.to_string());
        }
        let tracked = self
            .tracked_ids
            .iter()
            .map(|id| {
                (
                    id.clone(),
                    self.header
                        .tracked
                        .get(id)
                        .cloned()
                        .unwrap_or_else(|| format!("tracked change {id}")),
                )
            })
            .collect();
        Split {
            blocks,
            entries: self.entries,
            styles: self.styles,
            next_id: self.next_id,
            stats: self.stats,
            tracked,
        }
    }

    fn checkpoint(&self) -> Mark {
        Mark(self.entries.len(), self.next_id, self.next_seq)
    }

    fn rollback(&mut self, m: Mark) {
        for e in self.entries.drain(m.0..) {
            if let Some(k) = e.meta.keep {
                self.keep_ids.release(&k.id);
            }
        }
        (self.next_id, self.next_seq) = (m.1, m.2);
    }

    fn seq(&mut self) -> u64 {
        let s = self.next_seq;
        self.next_seq += 1000;
        s
    }

    /// The values of paragraph style `name` (§5.2).
    fn style_values(&mut self, name: &str) -> Props {
        if let Some(v) = self.values.get(name) {
            return v.clone();
        }
        let v = self.table.values(Some(name));
        self.values.insert(name.to_string(), v.clone());
        v
    }

    fn fp(&self, els: &[Option<&Element>]) -> String {
        fp(&self.scope, els)
    }

    #[allow(clippy::too_many_arguments)]
    fn entry(
        &mut self,
        kind: Kind,
        xml: Vec<String>,
        fp: String,
        path: &[usize],
        start: Option<usize>,
        end: Option<usize>,
        meta: Meta,
    ) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        let seq = self.seq();
        self.entries.push(Entry {
            id,
            kind,
            xml,
            fp,
            path: path.to_vec(),
            start,
            end,
            seq,
            meta,
        });
        self.entries.len() - 1
    }

    fn keep_entry(
        &mut self,
        kind: Kind,
        el: &Element,
        path: &[usize],
        pos: Option<usize>,
        run: Option<u64>,
        kind_name: &str,
    ) -> Keep {
        let fpv = self.fp(&[Some(el)]);
        let id = self.keep_ids.next(&fpv);
        let keep = Keep {
            id,
            kind: kind_name.to_string(),
            summary: self.summary(el),
        };
        let meta = Meta {
            keep: Some(keep.clone()),
            run,
            ..Default::default()
        };
        self.entry(
            kind,
            vec![el.to_xml()],
            fpv,
            path,
            pos,
            pos.map(|p| p + 1),
            meta,
        );
        keep
    }

    fn summary(&self, el: &Element) -> String {
        let text = |e: &Element, n: usize| clip(&e.text_of(&["hp:t"]), n);
        let described = |e: &Element| {
            e.child("hp:shapeComment")
                .map(|c| clip(&c.text_of(&["hp:shapeComment"]), 40))
                .filter(|s| !s.is_empty())
        };
        let s = match el.local() {
            "tbl" => {
                let (r, c) = (
                    el.get("rowCnt").unwrap_or_default(),
                    el.get("colCnt").unwrap_or_default(),
                );
                format!("table {r}×{c}: {}", text(el, 40))
            }
            "pic" => {
                let image = el
                    .child("hc:img")
                    .and_then(|i| i.get("binaryItemIDRef"))
                    .is_some_and(|r| !r.trim().is_empty());
                match (described(el), image) {
                    (Some(d), true) => d,
                    (None, true) => "picture".into(),
                    (d, false) => {
                        let pt = |k: &str| {
                            let v = el.child("hp:sz").and_then(|z| z.get(k)).unwrap_or_default();
                            let v = v.trim().parse::<f64>().unwrap_or(0.0) / 100.0;
                            format!("{:.1}", v).trim_end_matches(".0").to_string()
                        };
                        let what =
                            format!("picture with no image, {}×{}pt", pt("width"), pt("height"));
                        match d {
                            Some(d) => format!("{what}: {d}"),
                            None => what,
                        }
                    }
                }
            }
            "btn" | "radioBtn" => match el.get("caption").filter(|c| !c.trim().is_empty()) {
                Some(c) => format!("{}: {}", el.local(), clip(&c, 40)),
                None => el.local().into(),
            },
            "equation" => format!("equation: {}", clip(&el.text_of(&["hp:script"]), 40)),
            "ctrl" => match ctrl_kind(el) {
                Some(k) if k.is("hp:footNote") => format!("footnote: {}", text(k, 40)),
                Some(k) if k.is("hp:endNote") => format!("endnote: {}", text(k, 40)),
                Some(k) => k.local().to_string(),
                None => "control".into(),
            },
            "p" => {
                let mut first = None;
                tracked_ids(el, &mut |id| {
                    first.get_or_insert(id);
                });
                let what = first.and_then(|id| self.header.tracked.get(&id).cloned());
                let what = what.unwrap_or_else(|| {
                    if has_tracked_change(el) {
                        "tracked change".into()
                    } else {
                        "paragraph".into()
                    }
                });
                format!("{what}: {}", text(el, 40))
            }
            local => {
                let t = described(el).unwrap_or_else(|| text(el, 40));
                let mut pictures = false;
                el.walk(&mut |x| pictures |= x.is("hp:pic") && !std::ptr::eq(x, el));
                let what = if pictures {
                    format!("{local} with a picture")
                } else {
                    local.to_string()
                };
                if t.is_empty() {
                    what
                } else {
                    format!("{what}: {t}")
                }
            }
        };
        clip(&s, 80)
    }

    // ------------------------------------------------------------ sections

    /// One section's paragraphs into `blocks`. Returns the run holding its
    /// `hp:secPr`, taken out of its first paragraph, and whether it was the
    /// start of a longer run.
    pub fn section(
        &mut self,
        k: usize,
        sec: &Element,
        blocks: &mut Vec<Block>,
    ) -> Result<Option<(Element, bool)>, String> {
        self.scope = hanji_package::xml::scope_of(sec);
        if k > 0 {
            // The section starts before its first block, wherever that goes.
            let meta = Meta {
                tag: "hwpx:section".into(),
                aux: vec![k.to_string()],
                ..Default::default()
            };
            let f = format!("section {k}|{}", self.fp(&[Some(&sec.shell())]));
            self.entry(Kind::Bmarker, vec![], f, &[blocks.len()], None, None, meta);
        }
        let mut start = None;
        let mut first = true;
        for n in &sec.children {
            let p = match n {
                Node::El(p) if p.is("hp:p") => p,
                Node::El(p) => return Err(format!("<{}> directly inside <hs:sec> is not supported yet", p.name)),
                n if is_blank(n) => continue,
                _ => {
                    return Err(
                        "text, a comment or a processing instruction inside <hs:sec> is not supported yet".into()
                    )
                }
            };
            check_namespaces(p)?;
            if std::mem::take(&mut first) {
                if let Some((run, merged, rest)) = split_section_start(p) {
                    start = Some((run, merged));
                    self.top_para(&rest, blocks)?;
                    continue;
                }
            }
            self.top_para(p, blocks)?;
        }
        if first {
            return Err(format!("section {k} has no paragraph"));
        }
        Ok(start)
    }

    fn top_para(&mut self, p: &Element, blocks: &mut Vec<Block>) -> Result<(), String> {
        if p.get("pageBreak").as_deref() == Some("1") {
            let content = Inline {
                units: vec![Unit::new(Atom::PageBreak, Marks::NONE)],
                spans: vec![],
            };
            blocks.push(Block::Para(Para {
                props: Default::default(),
                style: self.styles.default_paragraph.clone(),
                content,
                item: None,
            }));
            self.list = None;
        }
        let bi = blocks.len();
        let tracked = has_tracked_change(p) || !self.open_tracked.is_empty();
        let b = if tracked {
            self.tracked(p, bi)
        } else if !p.descendants("hp:secPr").is_empty() {
            // Section settings that are not the section's first run: the paragraph stays whole.
            let k = self.keep_entry(Kind::Bkeep, p, &[bi], None, None, "section");
            Block::Keep(k.id)
        } else if let Some(tables) = self.tables_only(p, bi)? {
            blocks.extend(tables);
            self.list = None;
            return Ok(());
        } else {
            Block::Para(self.para(p, &[bi])?)
        };
        if !matches!(b, Block::Para(Para { item: Some(_), .. })) {
            self.list = None;
        }
        blocks.push(b);
        Ok(())
    }

    /// A paragraph that holds a tracked change or lies inside one: a block
    /// placeholder, grouped with the other paragraphs of a change that spans several.
    fn tracked(&mut self, p: &Element, bi: usize) -> Block {
        if self.open_tracked.is_empty() {
            self.tracked_group = self.next_group;
            self.next_group += 1;
        }
        p.walk(&mut |x| {
            let id = x.get("Id").unwrap_or_default();
            match x.name.as_str() {
                "hp:insertBegin" | "hp:deleteBegin" => {
                    self.open_tracked.insert(id);
                }
                "hp:insertEnd" | "hp:deleteEnd" => {
                    self.open_tracked.remove(&id);
                }
                _ => {}
            }
        });
        tracked_ids(p, &mut |t| {
            self.tracked_ids.insert(t);
        });
        self.stats.tracked_paragraphs += 1;
        let k = self.keep_entry(Kind::Bkeep, p, &[bi], None, None, "tracked-change");
        let e = self.entries.last_mut().unwrap();
        e.meta.aux = vec![self.tracked_group.to_string()];
        if !has_tracked_change(p) {
            // A paragraph that lies inside a change holds none of its marks.
            let keep = e.meta.keep.as_mut().unwrap();
            keep.summary = clip(
                &format!(
                    "inside a tracked change: {}",
                    clip(&p.text_of(&["hp:t"]), 40)
                ),
                80,
            );
        }
        Block::Keep(k.id)
    }

    // ------------------------------------------------------------ tables

    /// A paragraph whose pipe tables the text can hold: one table block per
    /// table, and a paragraph block for the other content when the tables
    /// share the paragraph with one run of text (before them or after).
    fn tables_only(&mut self, p: &Element, bi: usize) -> Result<Option<Vec<Block>>, String> {
        let Some(flow) = para_flow(p) else {
            return Ok(None);
        };
        let (tbls, text_first, mixed) = match flow {
            Flow::TablesOnly(tbls) => (tbls, false, false),
            Flow::Mixed { tbls, text_first } => (tbls, text_first, true),
        };
        let mark = self.checkpoint();
        let group = self.next_group;
        let mut out = vec![];
        let emit_tables = |imp: &mut Self, out: &mut Vec<Block>| -> Result<bool, String> {
            for t in &tbls {
                let at = bi + out.len();
                match imp.table(t, at)? {
                    Some(table) => out.push(Block::Table(table)),
                    None => return Ok(false),
                }
            }
            Ok(true)
        };
        if mixed && text_first {
            let stripped = strip_ok_tables(p);
            let para = self.para(&stripped, &[bi])?;
            out.push(Block::Para(para));
        }
        if !emit_tables(self, &mut out)? {
            self.rollback(mark);
            return Ok(None);
        }
        if mixed && !text_first {
            let at = bi + out.len();
            let stripped = strip_ok_tables(p);
            let para = self.para(&stripped, &[at])?;
            out.push(Block::Para(para));
        }
        // Group tags live on table blocks only: a Kind::Tbl on a paragraph
        // would not re-anchor (placement maps Tbl onto Table). The mixed
        // text is the paragraph before the first table, or after the last.
        let mut table_i = 0usize;
        for (k, b) in out.iter().enumerate() {
            if !matches!(b, Block::Table(_)) {
                continue;
            }
            let at = bi + k;
            let (tag, xml, f) = if table_i == 0 {
                // The paragraph, its pipe tables left as empty `hp:tbl` slots.
                let mut anchor = p.clone();
                empty_ok_tbl_slots(&mut anchor);
                // Its fingerprint leaves out the page break (a block of the
                // text) and the layout cache (export may drop it).
                let mut shown = anchor.clone();
                shown.remove_attr("pageBreak");
                shown
                    .children
                    .retain(|n| !matches!(n, Node::El(e) if e.is("hp:linesegarray")));
                let f = self.fp(&[Some(&shown)]);
                ("hwpx:anchor", vec![anchor.to_xml()], f)
            } else {
                ("hwpx:join", vec![], "hwpx:join".into())
            };
            let mut aux = vec![group.to_string(), table_i.to_string()];
            if mixed {
                aux.push("text".into());
            }
            let meta = Meta {
                tag: tag.into(),
                aux,
                ..Default::default()
            };
            self.entry(Kind::Tbl, xml, f, &[at], None, None, meta);
            table_i += 1;
        }
        if mixed {
            // On the text paragraph, so a later edit that splits it from the
            // tables does not join the tables to a neighbour. A second Ppr
            // re-anchors with the paragraph; Kind::Tbl only maps onto a table.
            let para_k = if text_first { 0 } else { out.len() - 1 };
            let meta = Meta {
                tag: "hwpx:text".into(),
                aux: vec![group.to_string()],
                ..Default::default()
            };
            self.entry(
                Kind::Ppr,
                vec![],
                "hwpx:text".into(),
                &[bi + para_k],
                None,
                None,
                meta,
            );
        }
        self.next_group += 1;
        self.stats.tables_modelled += tbls.len();
        self.stats.side_by_side += (tbls.len() > 1) as usize;
        Ok(Some(out))
    }

    fn table(&mut self, tbl: &Element, bi: usize) -> Result<Option<Table>, String> {
        let shell = tbl.shell();
        let head: Vec<&Element> = tbl.elements().filter(|e| !e.is("hp:tr")).collect();
        let mut fshell = shell.clone();
        fshell.remove_attr("rowCnt");
        fshell.remove_attr("colCnt");
        let f = self.fp(&std::iter::once(Some(&fshell))
            .chain(head.iter().map(|e| Some(*e)))
            .collect::<Vec<_>>());
        let xml = std::iter::once(shell.to_xml())
            .chain(head.iter().map(|e| e.to_xml()))
            .collect();
        let (rows_n, cols_n) = dims(tbl);
        let meta = Meta {
            aux: vec![rows_n.to_string(), cols_n.to_string()],
            ..Default::default()
        };
        self.entry(Kind::Tbl, xml, f, &[bi], None, None, meta);
        let mut rows: Vec<Vec<Option<Cell>>> = vec![vec![None; cols_n]; rows_n];
        let mut boxes: Vec<Vec<Props>> = vec![vec![Props::new(); cols_n]; rows_n];
        for (ri, tr) in tbl.elements().filter(|e| e.is("hp:tr")).enumerate() {
            let trs = tr.shell();
            let f = self.fp(&[Some(&trs)]);
            self.entry(
                Kind::Tr,
                vec![trs.to_xml()],
                f,
                &[bi, ri],
                None,
                None,
                Meta::default(),
            );
            for tc in tr.elements().filter(|e| e.is("hp:tc")) {
                let (c, r, cs, rs) = cell_place(tc).expect("checked by table_reason");
                let sub = tc.child("hp:subList").expect("checked by table_reason");
                let rest: Vec<&Element> = tc.elements().filter(|e| !e.is("hp:subList")).collect();
                let sub_shell = sub.shell();
                let tcs = tc.shell();
                let xml = [tcs.to_xml(), sub_shell.to_xml()]
                    .into_iter()
                    .chain(rest.iter().map(|e| e.to_xml()))
                    .collect();
                // The fingerprint leaves out what the text shows: the cell's box.
                let mut tcs_rest = tcs.clone();
                tcs_rest.remove_attr("borderFillIDRef");
                let mut sub_rest = sub_shell.clone();
                sub_rest.remove_attr("vertAlign");
                let kept: Vec<Option<&Element>> = [Some(&tcs_rest), Some(&sub_rest)]
                    .into_iter()
                    .chain(
                        rest.iter()
                            .filter(|e| !e.is("hp:cellAddr") && !e.is("hp:cellSpan"))
                            .map(|e| Some(*e)),
                    )
                    .collect();
                let f = self.fp(&kept);
                self.entry(Kind::Tc, xml, f, &[bi, r, c], None, None, Meta::default());
                let mut paras = vec![];
                for p in sub.elements() {
                    let k = paras.len();
                    let para = self.para(p, &[bi, r, c, k])?;
                    let style = (para.style != self.styles.default_paragraph).then_some(para.style);
                    paras.push(CellPara {
                        props: para.props,
                        style,
                        content: para.content,
                    });
                }
                rows[r][c] = Some(Cell::Text(paras));
                boxes[r][c] = self.header.cell_box(tc, sub).diff(&styled::box_default());
                for (y, row) in rows.iter_mut().enumerate().skip(r).take(rs) {
                    for (x, slot) in row.iter_mut().enumerate().skip(c).take(cs) {
                        if (y, x) != (r, c) {
                            *slot = Some(if x == c { Cell::Up } else { Cell::Left });
                        }
                    }
                }
            }
        }
        let rows: Vec<Vec<Cell>> = rows
            .into_iter()
            .map(|r| r.into_iter().map(|c| c.expect("covered")).collect())
            .collect();
        if boxes.iter().flatten().all(Props::is_empty) {
            boxes.clear();
        }
        Ok(Some(Table {
            boxes,
            style: None,
            rows,
            place: Default::default(),
        }))
    }

    // ------------------------------------------------------------ paragraphs

    fn para(&mut self, p: &Element, path: &[usize]) -> Result<Para, String> {
        let n = |k: &str| p.get(k).and_then(|v| v.parse::<u32>().ok());
        let sid = n("styleIDRef").unwrap_or(0);
        let style = self.header.style_or_missing(sid);
        if self.header.style(sid).is_none()
            && self.styles.paragraph_name(&sid.to_string()).is_none()
        {
            // A style id missing from header.xml: the text names it by its id.
            self.styles
                .paragraph
                .push(StyleDef::new(sid.to_string(), sid.to_string()));
        }
        let ppr = n("paraPrIDRef").unwrap_or(style.para_pr);
        let shell = p.shell();
        let lines = p.child("hp:linesegarray");
        let top = path.len() == 1;
        // What the text does not show: the paragraph shape when it is not the
        // style's, and attributes other than the ones the text states.
        let mut rest = shell.clone();
        for a in ["id", "styleIDRef", "paraPrIDRef"] {
            rest.remove_attr(a);
        }
        if top {
            rest.remove_attr("pageBreak");
        }
        rest.attrs.retain(|a| a.1 != "0");
        // A list paragraph at the top level is a list item; a heading keeps
        // its numbering in the remainder, and so does a cell paragraph.
        let is_heading = self.styles.heading_level(&style.name).is_some();
        let item = (top && !is_heading).then(|| self.list_item(ppr)).flatten();
        // The fingerprint leaves out what the text shows (§5.2).
        let hidden = |id: u32| self.header.para_rest_hidden(id);
        let f = if hidden(ppr) == hidden(style.para_pr) && rest.attrs.is_empty() {
            String::new()
        } else {
            format!("{}|{}", canon(&rest, &self.scope), hidden(ppr))
        };
        let xml = std::iter::once(shell.to_xml())
            .chain(lines.map(|x| x.to_xml()))
            .collect();
        let aux = match item {
            Some((_, num, lvl)) => vec![num.to_string(), lvl.to_string()],
            None => vec![String::new(), String::new()],
        };
        let meta = Meta {
            style: Some(sid.to_string()),
            item: item.map(|i| i.0),
            aux,
            ..Default::default()
        };
        let pidx = self.entry(Kind::Ppr, xml, f, path, None, None, meta);
        // What the paragraph sets beyond its style (§5.2).
        let name = self
            .styles
            .paragraph_name(&sid.to_string())
            .unwrap_or(&style.name)
            .to_string();
        let base = self.style_values(&name);
        let props = self
            .header
            .para_values(ppr)
            .only(&styled::PARA_OWN)
            .diff(&base);
        self.text_base = base.only(&Key::TEXT);
        self.buf.clear();
        self.unit_cp.clear();
        for c in &p.children {
            match c {
                Node::El(e) if e.is("hp:run") => self.run(e, path, &style)?,
                Node::El(e) if e.is("hp:linesegarray") => {}
                Node::El(e) => {
                    let pos = self.buf.len();
                    let keep =
                        self.keep_entry(Kind::Keep, e, path, Some(pos), None, &keep_kind(&e.name));
                    self.buf
                        .push(Unit::new(Atom::Keep(Box::new(keep)), Marks::NONE));
                    self.unit_cp.push(u32::MAX);
                }
                n if is_blank(n) => {}
                _ => {
                    return Err(
                        "text or a comment directly inside <hp:p> is not supported yet".into(),
                    )
                }
            }
        }
        let mut content = Inline {
            units: std::mem::take(&mut self.buf),
            spans: vec![],
        };
        content.normalize();
        // The layout cache, and where it sits among the paragraph's children.
        let lines_at = p
            .elements()
            .position(|e| e.is("hp:linesegarray"))
            .unwrap_or(0);
        let key = layout_key(sid, ppr, &content);
        self.entries[pidx]
            .meta
            .aux
            .extend([key, lines_at.to_string(), char_key(&self.unit_cp)]);
        // A paragraph without text shows none of it, and keeps it (§5.2).
        self.entries[pidx].meta.unshown = !styled::shows(&content) && !props.is_empty();
        self.stats.list_items += item.is_some() as usize;
        let item = item.map(|i| i.0);
        Ok(Para {
            style: name,
            content,
            item,
            props,
        })
    }

    /// The list item a paragraph shape makes: the item, its list and level.
    fn list_item(&mut self, ppr: u32) -> Option<(ListItem, u32, u32)> {
        let (num, lvl) = list_num(self.header.heading(ppr)?)?;
        let ordered = self.header.ordered(num, lvl)?;
        // A list is one numbering or bullet at the margin (as a numId is in
        // docx): an item back at the margin with another one starts a new
        // list. A nested item may use another one (a bullet under a number).
        if let Some((margin, stack)) = &mut self.list {
            while stack.last().is_some_and(|&t| t >= lvl) {
                stack.pop();
            }
            if !stack.is_empty() || *margin == num {
                stack.push(lvl);
                return Some((
                    ListItem {
                        ordered,
                        level: stack.len() - 1,
                        first: false,
                    },
                    num,
                    lvl,
                ));
            }
        }
        self.list = Some((num, vec![lvl]));
        Some((
            ListItem {
                ordered,
                level: 0,
                first: true,
            },
            num,
            lvl,
        ))
    }

    fn push(&mut self, atom: Atom, marks: Marks) {
        self.buf.push(Unit::new(atom, marks));
    }

    fn run(&mut self, r: &Element, path: &[usize], style: &Style) -> Result<(), String> {
        let cp = r
            .get("charPrIDRef")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(style.char_pr);
        let marks = Marks(self.header.flags(cp).0 & !self.header.flags(style.char_pr).0);
        let text_props = self
            .header
            .char_values(cp)
            .only(&Key::TEXT)
            .diff(&self.text_base);
        let shell = r.shell();
        let mut rest = shell.clone();
        rest.remove_attr("charPrIDRef");
        let trivial = rest.attrs.is_empty()
            && self.header.char_rest(cp) == self.header.char_rest(style.char_pr);
        let f = if trivial {
            String::new()
        } else {
            format!(
                "{}|{}",
                canon(&rest, &self.scope),
                self.header.char_rest(cp)
            )
        };
        let start = self.buf.len();
        let run_xml = shell.to_xml();
        let idx = self.entry(
            Kind::Run,
            vec![run_xml.clone()],
            f,
            path,
            Some(start),
            None,
            Meta {
                marks,
                ..Default::default()
            },
        );
        let run_id = self.entries[idx].id;
        let mut tabs = vec![];
        let mut prev_t = false;
        for n in &r.children {
            let c = match n {
                Node::El(c) => c,
                n if is_blank(n) => continue,
                _ => {
                    return Err(
                        "text or a comment directly inside <hp:run> is not supported yet".into(),
                    )
                }
            };
            let is_t = c.is("hp:t") && t_modellable(c);
            if is_t {
                // A new `hp:t` where the export would not start one by itself.
                if prev_t || !c.attrs.is_empty() || c.children.is_empty() {
                    let ts = c.shell();
                    let f = if c.attrs.is_empty() {
                        String::new()
                    } else {
                        self.fp(&[Some(&ts)])
                    };
                    let meta = Meta {
                        run: Some(run_id),
                        tag: "hp:t".into(),
                        ..Default::default()
                    };
                    let at = self.buf.len();
                    self.entry(
                        Kind::Rmarker,
                        vec![ts.to_xml()],
                        f,
                        path,
                        Some(at),
                        Some(at),
                        meta,
                    );
                }
                for n in &c.children {
                    match n {
                        Node::Text(t) => {
                            for ch in unescape(t).chars() {
                                self.push(Atom::Char(ch), marks);
                            }
                        }
                        Node::El(x) if x.is("hp:lineBreak") => self.push(Atom::Break, marks),
                        Node::El(x) => match t_char(&x.name) {
                            Some(ch) => {
                                if ch == '\t' {
                                    tabs.push((self.buf.len() - start, x.to_xml()));
                                }
                                self.push(Atom::Char(ch), marks);
                            }
                            None => {
                                let meta = Meta {
                                    run: Some(run_id),
                                    tag: x.name.clone(),
                                    aux: vec!["in-t".into()],
                                    ..Default::default()
                                };
                                let (at, f) = (self.buf.len(), self.fp(&[Some(x)]));
                                self.entry(
                                    Kind::Rmarker,
                                    vec![x.to_xml()],
                                    f,
                                    path,
                                    Some(at),
                                    Some(at),
                                    meta,
                                );
                            }
                        },
                        _ => unreachable!("t_modellable"),
                    }
                }
            } else if let Some(k) = c
                .is("hp:ctrl")
                .then(|| ctrl_kind(c))
                .flatten()
                .filter(|k| MARKER_CTRLS.contains(&k.name.as_str()))
            {
                let meta = Meta {
                    run: Some(run_id),
                    tag: k.name.clone(),
                    durable: true,
                    opens: k.is("hp:fieldBegin"),
                    ..Default::default()
                };
                let (at, f) = (self.buf.len(), self.fp(&[Some(c)]));
                self.entry(
                    Kind::Marker,
                    vec![c.to_xml(), run_xml.clone()],
                    f,
                    path,
                    Some(at),
                    Some(at),
                    meta,
                );
            } else if c.is("hp:ctrl") && shown_note(c).is_some() {
                self.note(c, path, run_id, marks);
            } else if shown_auto_num(c).is_some() {
                self.auto_num(c, path, run_id, marks);
            } else if let Some(body) = crate::compose::shown(c) {
                let fp_el = crate::compose::fingerprint(c);
                self.char_wrap(c, &fp_el, crate::compose::TAG, &body, path, run_id, marks);
            } else if c.is("hp:equation") {
                self.equation(c, path, run_id, marks);
            } else if let Some((sh, src)) = self.shown_picture(c) {
                self.picture(c, sh, src, path, run_id, marks);
            } else if let Some(bits) = draw_bits(c) {
                self.draw_text(c, bits, path, run_id, marks);
            } else if let Some(f) = crate::form::read(c) {
                self.form_field(c, f, path, run_id, marks);
            } else {
                let kind = match c.name.as_str() {
                    "hp:ctrl" => ctrl_kind(c).map_or("control".into(), |k| keep_kind(&k.name)),
                    n => keep_kind(n),
                };
                if c.is("hp:tbl") {
                    self.stats.tables_kept += 1;
                    let why = table_reason(c)
                        .unwrap_or_else(|| "shares its paragraph with text or objects".into());
                    self.stats.kept_reasons.push(why);
                }
                let pos = self.buf.len();
                let keep = self.keep_entry(Kind::Keep, c, path, Some(pos), Some(run_id), &kind);
                self.push(Atom::Keep(Box::new(keep)), marks);
            }
            prev_t = is_t;
        }
        let end = self.buf.len();
        for u in &mut self.buf[start..end] {
            if u.takes_props() {
                u.props = text_props.clone();
            }
        }
        self.unit_cp.resize(end, cp);
        let e = &mut self.entries[idx];
        e.end = Some(end);
        (e.meta.aux_at, e.meta.aux) = tabs.into_iter().unzip();
        Ok(())
    }

    /// An `hp:autoNum` whose formatted number the model shows: a wrap over
    /// those characters, holding the original control (DESIGN.md §5.1).
    /// Format, sequence and the rest stay in the wrap.
    fn auto_num(&mut self, e: &Element, path: &[usize], run_id: u64, marks: Marks) {
        let Some(body) = shown_auto_num(e) else {
            let pos = self.buf.len();
            let keep = self.keep_entry(Kind::Keep, e, path, Some(pos), Some(run_id), "number");
            self.push(Atom::Keep(Box::new(keep)), marks);
            return;
        };
        let fp_el = fingerprint_auto_num(e);
        self.char_wrap(e, &fp_el, "hp:autoNum", &body, path, run_id, marks);
    }

    /// A control shown as the characters `body`: a wrap over them, holding
    /// the original element, fingerprinted as `fp_el` (DESIGN.md §5.1).
    #[allow(clippy::too_many_arguments)]
    fn char_wrap(
        &mut self,
        e: &Element,
        fp_el: &Element,
        tag: &str,
        body: &str,
        path: &[usize],
        run_id: u64,
        marks: Marks,
    ) {
        let f = self.fp(&[Some(fp_el)]);
        let at = self.buf.len();
        let idx = self.entry(
            Kind::Wrap,
            vec![e.to_xml()],
            f,
            path,
            Some(at),
            None,
            Meta {
                run: Some(run_id),
                tag: tag.into(),
                ..Default::default()
            },
        );
        for ch in body.chars() {
            self.push(Atom::Char(ch), marks);
        }
        let end = self.buf.len();
        let close = self.seq();
        let w = &mut self.entries[idx];
        w.end = Some(end);
        w.meta.seq_close = close;
    }

    /// A drawing whose `hp:drawText` the model shows: a wrap over the inner
    /// characters, notes and paragraph breaks, holding the original object
    /// (DESIGN.md §5.1). Geometry, anchoring and styling stay in the wrap.
    fn draw_text(
        &mut self,
        e: &Element,
        bits: Vec<DrawBit<'_>>,
        path: &[usize],
        run_id: u64,
        marks: Marks,
    ) {
        let fp_el = fingerprint_drawing(e);
        let f = self.fp(&[Some(&fp_el)]);
        let at = self.buf.len();
        let idx = self.entry(
            Kind::Wrap,
            vec![e.to_xml()],
            f,
            path,
            Some(at),
            None,
            Meta {
                run: Some(run_id),
                tag: e.name.clone(),
                ..Default::default()
            },
        );
        for b in bits {
            match b {
                DrawBit::Text(s) => {
                    for ch in s.chars() {
                        self.push(Atom::Char(ch), marks);
                    }
                }
                DrawBit::Break => self.push(Atom::Break, marks),
                DrawBit::Note(c) => self.note(c, path, run_id, marks),
            }
        }
        let end = self.buf.len();
        let close = self.seq();
        let w = &mut self.entries[idx];
        w.end = Some(end);
        w.meta.seq_close = close;
    }

    /// An `hp:equation` whose script the math grammar can hold: a length-1
    /// wrap over a [`Atom::Math`], holding the original object (DESIGN.md
    /// §5.1). Size, baseline, font and the rest stay in the wrap.
    fn equation(&mut self, e: &Element, path: &[usize], run_id: u64, marks: Marks) {
        let Some(script) = shown_script(e) else {
            let pos = self.buf.len();
            let keep = self.keep_entry(Kind::Keep, e, path, Some(pos), Some(run_id), "math");
            self.push(Atom::Keep(Box::new(keep)), marks);
            return;
        };
        let mut fp_el = e.clone();
        if let Some(s) = fp_el.child_mut("hp:script") {
            s.children.clear();
        }
        let f = self.fp(&[Some(&fp_el)]);
        let at = self.buf.len();
        let idx = self.entry(
            Kind::Wrap,
            vec![e.to_xml()],
            f,
            path,
            Some(at),
            None,
            Meta {
                run: Some(run_id),
                tag: "hp:equation".into(),
                ..Default::default()
            },
        );
        self.push(Atom::Math(script), marks);
        let end = self.buf.len();
        let close = self.seq();
        let w = &mut self.entries[idx];
        w.end = Some(end);
        w.meta.seq_close = close;
    }

    /// An `hp:pic` the text shows, and its image's `src`.
    fn shown_picture(&self, e: &Element) -> Option<(crate::picture::Shown, String)> {
        let sh = crate::picture::shown(e)?;
        let src = self.images.get(&sh.item)?.clone();
        Some((sh, src))
    }

    /// A picture (§5.2), as a character or floating: a length-1 wrap over
    /// an [`Atom::Picture`] where it is anchored, holding the original
    /// object. Placement, crop and look stay in the wrap.
    fn picture(
        &mut self,
        e: &Element,
        sh: crate::picture::Shown,
        src: String,
        path: &[usize],
        run_id: u64,
        marks: Marks,
    ) {
        let f = self.fp(&[Some(&crate::picture::fingerprint_el(e))]);
        let at = self.buf.len();
        let idx = self.entry(
            Kind::Wrap,
            vec![e.to_xml()],
            f,
            path,
            Some(at),
            None,
            Meta {
                run: Some(run_id),
                tag: hanji_core::place::PICTURE.into(),
                ..Default::default()
            },
        );
        self.push(
            Atom::Picture(Box::new(Picture {
                alt: sh.alt,
                src,
                size: Some((crate::picture::tenths(sh.w), crate::picture::tenths(sh.h))),
            })),
            marks,
        );
        let end = self.buf.len();
        let close = self.seq();
        let w = &mut self.entries[idx];
        w.end = Some(end);
        w.meta.seq_close = close;
    }

    fn form_field(&mut self, e: &Element, f: FormField, path: &[usize], run_id: u64, marks: Marks) {
        let fp = self.fp(&[Some(&crate::form::fingerprint(e))]);
        let at = self.buf.len();
        let idx = self.entry(
            Kind::Wrap,
            vec![e.to_xml()],
            fp,
            path,
            Some(at),
            None,
            Meta {
                run: Some(run_id),
                tag: hanji_core::place::FORM_FIELD.into(),
                ..Default::default()
            },
        );
        self.push(Atom::Field(Box::new(f)), marks);
        let end = self.buf.len();
        let close = self.seq();
        let w = &mut self.entries[idx];
        w.end = Some(end);
        w.meta.seq_close = close;
    }

    /// An `hp:ctrl` whose footnote or endnote body the text can show: a
    /// length-1 wrap over a [`Atom::NoteRef`], holding the original control
    /// (DESIGN.md §5.1). Number, suffix and layout stay in the wrap.
    fn note(&mut self, c: &Element, path: &[usize], run_id: u64, marks: Marks) {
        let Some((kind, body)) = shown_note(c) else {
            let pos = self.buf.len();
            let keep = self.keep_entry(Kind::Keep, c, path, Some(pos), Some(run_id), "footnote");
            self.push(Atom::Keep(Box::new(keep)), marks);
            return;
        };
        let label = match kind {
            NoteKind::Footnote => {
                self.fn_n += 1;
                self.fn_n.to_string()
            }
            NoteKind::Endnote => {
                self.en_n += 1;
                format!("e{}", self.en_n)
            }
        };
        let mut fp_el = c.clone();
        fp_el.walk_mut(&mut |e| {
            if e.local() == "t" {
                e.children.clear();
            }
        });
        let f = self.fp(&[Some(&fp_el)]);
        let at = self.buf.len();
        let tag = match kind {
            NoteKind::Footnote => "hp:footNote",
            NoteKind::Endnote => "hp:endNote",
        };
        let idx = self.entry(
            Kind::Wrap,
            vec![c.to_xml()],
            f,
            path,
            Some(at),
            None,
            Meta {
                run: Some(run_id),
                tag: tag.into(),
                ..Default::default()
            },
        );
        self.push(Atom::NoteRef(Box::new(Note { label, body, kind })), marks);
        let end = self.buf.len();
        let close = self.seq();
        let w = &mut self.entries[idx];
        w.end = Some(end);
        w.meta.seq_close = close;
    }
}

/// Section content cut into fragments must not declare namespaces of its
/// own: fragments are resolved against the section root's declarations.
fn check_namespaces(p: &Element) -> Result<(), String> {
    let mut bad = None;
    p.walk(&mut |e| {
        if bad.is_none()
            && e.attrs
                .iter()
                .any(|a| hanji_package::xml::ns_prefix(&a.0).is_some())
        {
            bad = Some(e.name.clone());
        }
    });
    match bad {
        Some(n) => Err(format!(
            "a namespace declaration on <{n}> inside a section is not supported yet"
        )),
        None => Ok(()),
    }
}

/// The part of a section's first run that holds its `hp:secPr` (and the
/// controls around it): a run of those, whether it was only the start of a
/// run that goes on with other content, and the paragraph without it.
fn split_section_start(p: &Element) -> Option<(Element, bool, Element)> {
    let k = p.children.iter().position(|n| matches!(n, Node::El(_)))?;
    let Node::El(run) = &p.children[k] else {
        return None;
    };
    if !run.is("hp:run") {
        return None;
    }
    let settings =
        |n: &Node| matches!(n, Node::El(e) if e.is("hp:secPr") || e.is("hp:ctrl")) || is_blank(n);
    let n = run.children.iter().take_while(|n| settings(n)).count();
    if !run.children[..n]
        .iter()
        .any(|n| matches!(n, Node::El(e) if e.is("hp:secPr")))
    {
        return None;
    }
    let rest_empty = run.children[n..]
        .iter()
        .all(|n| is_blank(n) || matches!(n, Node::El(e) if e.is("hp:t") && e.children.is_empty()));
    let mut rest = p.clone();
    if rest_empty {
        rest.children.remove(k);
        return Some((run.clone(), false, rest));
    }
    let mut start = run.shell();
    start.children = run.children[..n].to_vec();
    if let Node::El(r) = &mut rest.children[k] {
        r.children.drain(..n);
    }
    Some((start, true, rest))
}

/// An `hp:t` whose content the model can hold: text without control
/// characters or the characters its child elements stand for, line breaks,
/// tabs, fixed and non-breaking spaces, and zero-width marks.
fn t_modellable(t: &Element) -> bool {
    t.children.iter().all(|n| match n {
        Node::Text(s) => unescape(s)
            .chars()
            .all(|c| c as u32 >= 0x20 && char_element(c).is_none()),
        Node::El(x) if x.is("hp:lineBreak") => x.attrs.is_empty() && x.children.is_empty(),
        Node::El(x) if t_char(&x.name).is_some() => {
            x.children.is_empty() && (x.is("hp:tab") || x.attrs.is_empty())
        }
        Node::El(x) => T_MARKERS.contains(&x.name.as_str()) && x.children.is_empty(),
        _ => false,
    })
}

/// How a paragraph's pipe tables sit among its other content.
enum Flow<'a> {
    /// Only pipe tables (and spaces or zero-width controls).
    TablesOnly(Vec<&'a Element>),
    /// Pipe tables and one run of other content, which leads or follows.
    Mixed {
        tbls: Vec<&'a Element>,
        text_first: bool,
    },
}

/// A paragraph whose pipe tables can be blocks: they stand alone, or they
/// share the paragraph with one run of other content (text before them, or
/// after). Nested tables, and a table with text on both sides, stay in the
/// paragraph as `<keep/>`.
fn para_flow(p: &Element) -> Option<Flow<'_>> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum St {
        Start,
        Text,
        Tables,
        TablesAfterText,
        TextAfterTables,
        Bad,
    }
    let skip = |n: &Node| match n {
        Node::El(t) if t.is("hp:t") && t.attrs.is_empty() && spaces_only(t) => true,
        Node::El(c)
            if c.is("hp:ctrl")
                && ctrl_kind(c).is_some_and(|k| MARKER_CTRLS.contains(&k.name.as_str())) =>
        {
            true
        }
        n if is_blank(n) => true,
        _ => false,
    };
    let bump = |st: St, table: bool| match (st, table) {
        (St::Bad, _) => St::Bad,
        (St::Start, true) => St::Tables,
        (St::Start, false) => St::Text,
        (St::Text, false) => St::Text,
        (St::Text, true) => St::TablesAfterText,
        (St::Tables, true) => St::Tables,
        (St::Tables, false) => St::TextAfterTables,
        (St::TablesAfterText, true) => St::TablesAfterText,
        (St::TablesAfterText, false) => St::Bad,
        (St::TextAfterTables, false) => St::TextAfterTables,
        (St::TextAfterTables, true) => St::Bad,
    };
    let mut st = St::Start;
    let mut tbls = vec![];
    let mut saw_other = false;
    for n in &p.children {
        match n {
            Node::El(r) if r.is("hp:run") => {
                for c in &r.children {
                    if skip(c) {
                        continue;
                    }
                    if let Node::El(t) = c {
                        if t.is("hp:tbl") && table_reason(t).is_none() {
                            tbls.push(t);
                            st = bump(st, true);
                            continue;
                        }
                    }
                    saw_other = true;
                    st = bump(st, false);
                }
            }
            Node::El(l) if l.is("hp:linesegarray") => {}
            n if is_blank(n) => {}
            _ => return None,
        }
    }
    if tbls.is_empty() || matches!(st, St::Bad | St::Start) {
        return None;
    }
    if !saw_other {
        return Some(Flow::TablesOnly(tbls));
    }
    Some(Flow::Mixed {
        tbls,
        text_first: matches!(st, St::TablesAfterText),
    })
}

/// The paragraph without its pipe tables, so the remaining text (and any
/// nested table kept inline) is one paragraph block.
fn strip_ok_tables(p: &Element) -> Element {
    let mut q = p.clone();
    for r in q.elements_mut().filter(|r| r.is("hp:run")) {
        r.children
            .retain(|n| !matches!(n, Node::El(t) if t.is("hp:tbl") && table_reason(t).is_none()));
    }
    q
}

/// Empty `hp:tbl` slots for pipe tables; a nested table stays as it is.
fn empty_ok_tbl_slots(p: &mut Element) {
    for r in p.elements_mut().filter(|r| r.is("hp:run")) {
        for c in r.elements_mut().filter(|c| c.is("hp:tbl")) {
            if table_reason(c).is_none() {
                *c = Element::new("hp:tbl");
            }
        }
    }
}

/// An `hp:t` of spaces, or empty.
pub(crate) fn spaces_only(t: &Element) -> bool {
    t.children
        .iter()
        .all(|n| matches!(n, Node::Text(s) if unescape(s).chars().all(|c| c == ' ')))
}

/// `rowCnt` × `colCnt` of a table.
pub fn dims(tbl: &Element) -> (usize, usize) {
    let n = |k: &str| tbl.get(k).and_then(|v| v.parse().ok()).unwrap_or(0);
    (n("rowCnt"), n("colCnt"))
}

/// A cell's column, row, column span and row span.
pub fn cell_place(tc: &Element) -> Option<(usize, usize, usize, usize)> {
    let n = |e: &Element, k: &str| e.get(k).and_then(|v| v.parse::<usize>().ok());
    let addr = tc.child("hp:cellAddr")?;
    let span = tc.child("hp:cellSpan");
    Some((
        n(addr, "colAddr")?,
        n(addr, "rowAddr")?,
        span.and_then(|s| n(s, "colSpan")).unwrap_or(1).max(1),
        span.and_then(|s| n(s, "rowSpan")).unwrap_or(1).max(1),
    ))
}

/// Why an `hp:tbl` cannot be a pipe table.
pub fn table_reason(tbl: &Element) -> Option<String> {
    let (rows_n, cols_n) = dims(tbl);
    if rows_n == 0 || cols_n == 0 {
        return Some("empty table".into());
    }
    let mut past_rows = false;
    for n in &tbl.children {
        match n {
            Node::El(e) if e.is("hp:tr") => past_rows = true,
            // Mailing-label geometry sits after the rows; the text cannot
            // show it, so it stays with the table's other unshown properties.
            Node::El(e) if e.is("hp:label") => {}
            Node::El(e) if past_rows => {
                return Some(format!("table-level {} after a row", e.local()))
            }
            Node::El(_) => {}
            n if is_blank(n) => {}
            _ => return Some("text or comment in a table".into()),
        }
    }
    let trs: Vec<&Element> = tbl.elements().filter(|e| e.is("hp:tr")).collect();
    if trs.len() != rows_n {
        return Some("row count differs from rowCnt".into());
    }
    let mut grid = vec![vec![false; cols_n]; rows_n];
    for (ri, tr) in trs.iter().enumerate() {
        for n in &tr.children {
            match n {
                Node::El(tc) if tc.is("hp:tc") => {
                    let Some((c, r, cs, rs)) = cell_place(tc) else {
                        return Some("cell without an address".into());
                    };
                    if r != ri {
                        return Some("cell address outside its row".into());
                    }
                    if r + rs > rows_n || c + cs > cols_n {
                        return Some("cell outside the grid".into());
                    }
                    for row in grid.iter_mut().skip(r).take(rs) {
                        for slot in row.iter_mut().skip(c).take(cs) {
                            if std::mem::replace(slot, true) {
                                return Some("cells overlap".into());
                            }
                        }
                    }
                    let subs: Vec<&Element> =
                        tc.elements().filter(|e| e.is("hp:subList")).collect();
                    if subs.len() != 1 {
                        return Some("cell without one subList".into());
                    }
                    if subs[0]
                        .children
                        .iter()
                        .any(|n| !matches!(n, Node::El(p) if p.is("hp:p")) && !is_blank(n))
                    {
                        return Some("cell holds something other than paragraphs".into());
                    }
                    if subs[0].elements().next().is_none() {
                        return Some("cell without a paragraph".into());
                    }
                }
                n if is_blank(n) => {}
                _ => return Some("row holds something other than cells".into()),
            }
        }
    }
    if grid.iter().flatten().any(|x| !x) {
        return Some("grid slot without a cell".into());
    }
    if tbl.descendants("hp:tbl").len() > 1 && !has_own_text(tbl) {
        return Some("cells hold only tables".into());
    }
    None
}

/// Whether `el` holds text outside the tables nested in it.
fn has_own_text(el: &Element) -> bool {
    el.elements().any(|c| {
        if c.is("hp:t") {
            !c.text_of(&["hp:t"]).trim().is_empty()
        } else {
            !c.is("hp:tbl") && has_own_text(c)
        }
    })
}

/// What the layout cache (`hp:linesegarray`) of a paragraph was computed
/// for: its character shapes, unit by unit ([`layout_key`] is the rest).
pub fn char_key(unit_cp: &[u32]) -> String {
    let bytes = unit_cp.iter().flat_map(|c| c.to_le_bytes());
    format!("{:016x}", hanji_core::remainder::fnv1a(bytes))
}

/// What the layout cache (`hp:linesegarray`) of a paragraph was computed
/// for: its style, paragraph shape, text and marks. Export drops the cache
/// when any of them, or its character shapes ([`char_key`]), changed.
pub fn layout_key(style: u32, para_pr: u32, content: &Inline) -> String {
    let units = content
        .units
        .iter()
        .flat_map(|u| [hanji_core::model::key(&u.atom) as u64, u.marks.0 as u64]);
    let values = [style as u64, para_pr as u64].into_iter().chain(units);
    format!(
        "{:016x}",
        hanji_core::remainder::fnv1a(values.flat_map(u64::to_le_bytes))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use hanji_package::xml::fragment;

    #[test]
    fn section_start_run_is_split_off() {
        let p = fragment("<hp:p><hp:run charPrIDRef=\"0\"><hp:secPr/><hp:ctrl><hp:colPr/></hp:ctrl></hp:run><hp:run charPrIDRef=\"1\"><hp:t>a</hp:t></hp:run></hp:p>");
        let (run, merged, rest) = split_section_start(&p).unwrap();
        assert!(run.child("hp:secPr").is_some() && !merged);
        assert_eq!(
            rest.to_xml(),
            "<hp:p><hp:run charPrIDRef=\"1\"><hp:t>a</hp:t></hp:run></hp:p>"
        );
        let p = fragment("<hp:p><hp:run><hp:secPr/><hp:ctrl><hp:colPr/></hp:ctrl><hp:tbl/><hp:t/></hp:run></hp:p>");
        let (run, merged, rest) = split_section_start(&p).unwrap();
        assert_eq!(
            run.to_xml(),
            "<hp:run><hp:secPr/><hp:ctrl><hp:colPr/></hp:ctrl></hp:run>"
        );
        assert!(merged);
        assert_eq!(
            rest.to_xml(),
            "<hp:p><hp:run><hp:tbl/><hp:t/></hp:run></hp:p>"
        );
        let p = fragment("<hp:p><hp:run><hp:t>a</hp:t><hp:secPr/></hp:run></hp:p>");
        assert!(split_section_start(&p).is_none());
    }

    #[test]
    fn shown_script_rejects_empty_and_math_close() {
        let ok = fragment("<hp:equation><hp:script>x^2</hp:script></hp:equation>");
        assert_eq!(shown_script(&ok).as_deref(), Some("x^2"));
        let empty = fragment("<hp:equation><hp:script></hp:script></hp:equation>");
        assert!(shown_script(&empty).is_none());
        let close = fragment("<hp:equation><hp:script>a&lt;/math&gt;b</hp:script></hp:equation>");
        assert!(shown_script(&close).is_none());
    }

    #[test]
    fn t_with_colliding_characters_is_not_modellable() {
        assert!(t_modellable(&fragment(
            "<hp:t>a<hp:tab width=\"4000\"/>b<hp:lineBreak/><hp:nbSpace/></hp:t>"
        )));
        assert!(!t_modellable(&fragment("<hp:t>a\u{a0}b</hp:t>")));
        assert!(!t_modellable(&fragment(
            "<hp:t>a<hp:insertBegin Id=\"1\"/></hp:t>"
        )));
    }
}
