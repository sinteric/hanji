//! Resolved model + placed entries → `Contents/section*.xml` (and
//! `header.xml` when the text needs a character or paragraph shape the file
//! does not have yet).

use std::collections::{BTreeMap, HashMap};

use hanji_core::{Block, Entry, Kind, ListPlan, StyleSet};
use hanji_format::styled::{self, StyleTable};
use hanji_format::{Atom, Cell, FormField, Inline, Key, Marks, Note, Picture, Props, Unit, Value};
use hanji_package::xml::{assemble, escape_text, fragment, is_blank, Element, Node};

use crate::header::{list_heading, list_num, Header, Style};
use crate::import::{char_key, dims, layout_key, spaces_only};
use crate::owpml::{self, char_element, ctrl_kind, keep_kind, MARKER_CTRLS};
use crate::picture::{self, Plan};
use crate::{PackageShell, SectionShell};

pub struct Exporter<'a> {
    styles: &'a StyleSet,
    pub header: Header,
    shell: &'a PackageShell,
    by: HashMap<(Vec<usize>, Kind), Vec<&'a Entry>>,
    keep: HashMap<&'a str, &'a Entry>,
    tail: Vec<&'a Entry>,
    lists: HashMap<usize, ListPlan>,
    /// Anchor paragraph of each table group.
    anchors: HashMap<&'a str, &'a Entry>,
    /// The first table of the file, for a new table's properties.
    table_template: Option<&'a Entry>,
    cell_template: Option<&'a Entry>,
    /// Formatting (§5.2), where the file shows it.
    fmt: Option<Fmt>,
    /// Next `hp:equation` `id` / `zOrder` for a `$…$` that was not in the file.
    eq_id: std::cell::Cell<u32>,
    eq_z: std::cell::Cell<u32>,
    /// An existing equation to copy size, font and placement from.
    eq_template: Option<String>,
    entries: &'a [Entry],
    /// The write's pictures, resolved against the package (§5.2).
    pictures: Option<&'a Plan<'a>>,
}

/// What a paragraph's runs write in place of their atoms: its equations,
/// notes, drawings with text, numbers, overlaid characters, pictures and
/// form objects, by unit.
struct Objects<'b> {
    eqs: HashMap<usize, &'b Entry>,
    notes: HashMap<usize, &'b Entry>,
    drawings: Vec<&'b Entry>,
    char_wraps: Vec<&'b Entry>,
    pics: HashMap<usize, &'b Entry>,
    forms: HashMap<usize, &'b Entry>,
    path: &'b [usize],
}

/// Each paragraph style's values as the text's style section says.
pub struct Fmt {
    values: HashMap<String, Props>,
    default: Props,
}

impl Fmt {
    pub fn new(styles: &StyleSet) -> Fmt {
        let table = StyleTable {
            default: Some(styles.default_paragraph.clone()),
            lines: styles.lines(),
        };
        let values = styles
            .paragraph
            .iter()
            .map(|d| (d.name.clone(), table.values(Some(&d.name))))
            .collect();
        Fmt {
            values,
            default: table.default_values(),
        }
    }

    /// The values of paragraph style `style`.
    pub fn of(&self, style: &str) -> &Props {
        self.values.get(style).unwrap_or(&self.default)
    }
}

/// The flags of a set of values.
fn flags_of(p: &Props) -> Marks {
    let on = |k: Key| p.get(k).and_then(Value::flag).unwrap_or(false);
    Marks::NONE
        .with(Marks::BOLD, on(Key::Bold))
        .with(Marks::ITALIC, on(Key::Italic))
        .with(Marks::UNDERLINE, on(Key::Underline))
        .with(Marks::STRIKE, on(Key::Strike))
}

fn node(e: Element) -> Node {
    Node::El(e)
}

/// An empty run in character shape `char_pr`.
fn empty_run(char_pr: u32) -> Element {
    Element::new("hp:run").with_attr("charPrIDRef", &char_pr.to_string())
}

fn num_attr(e: &Element, k: &str) -> Option<u32> {
    e.get(k).and_then(|v| v.parse().ok())
}

/// One emitted section: which stored section it is, and its paragraphs.
struct Section {
    shell: usize,
    paras: Vec<Element>,
}

/// The body being written.
struct Out {
    sections: Vec<Section>,
    /// The section's `hp:secPr` run for its first paragraph, and whether
    /// it heads that paragraph's first run.
    start: Option<(Element, bool)>,
    /// Durable markers whose paragraph went, for the next paragraph.
    runs: Vec<Element>,
    page_break: bool,
}

/// Where a zero-width item goes: into a text run segment, a zero-width run,
/// or a new run at its position.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Target {
    Seg(usize),
    Zrun(u64),
    New(usize),
}

impl<'a> Exporter<'a> {
    pub fn new(
        styles: &'a StyleSet,
        header: Header,
        shell: &'a PackageShell,
        entries: &'a [Entry],
        lists: HashMap<usize, ListPlan>,
    ) -> Self {
        let mut ex = Exporter {
            styles,
            header,
            shell,
            by: HashMap::new(),
            keep: HashMap::new(),
            tail: vec![],
            lists,
            anchors: HashMap::new(),
            table_template: None,
            cell_template: None,
            fmt: None,
            eq_id: std::cell::Cell::new(0),
            eq_z: std::cell::Cell::new(0),
            eq_template: None,
            entries,
            pictures: None,
        };
        for e in entries {
            match e.kind {
                Kind::Tail => ex.tail.push(e),
                Kind::Keep | Kind::Bkeep => {
                    ex.keep.insert(e.meta.keep.as_ref().unwrap().id.as_str(), e);
                }
                _ => ex.by.entry((e.path.clone(), e.kind)).or_default().push(e),
            }
            if e.kind == Kind::Tbl && e.meta.tag == "hwpx:anchor" {
                ex.anchors.insert(e.meta.aux[0].as_str(), e);
            }
            if e.kind == Kind::Tbl && e.meta.tag.is_empty() && ex.table_template.is_none() {
                ex.table_template = Some(e);
            }
            if e.kind == Kind::Tc && ex.cell_template.is_none() {
                ex.cell_template = Some(e);
            }
            if e.kind == Kind::Wrap && e.meta.tag == "hp:equation" {
                if ex.eq_template.is_none() {
                    ex.eq_template = e.xml.first().cloned();
                }
                if let Some(x) = e.xml.first() {
                    let el = fragment(x);
                    if let Some(id) = el.get("id").and_then(|s| s.parse().ok()) {
                        ex.eq_id.set(ex.eq_id.get().max(id));
                    }
                    if let Some(z) = el.get("zOrder").and_then(|s| s.parse().ok()) {
                        ex.eq_z.set(ex.eq_z.get().max(z));
                    }
                }
            }
        }
        ex
    }

    /// Write formatting (§5.2) against `fmt`.
    /// Write pictures against `plan`.
    pub fn pictures(mut self, plan: &'a Plan<'a>) -> Self {
        self.pictures = Some(plan);
        self
    }

    pub fn formatted(mut self, fmt: Fmt) -> Self {
        self.fmt = Some(fmt);
        self
    }

    fn at(&self, path: &[usize], kind: Kind) -> Vec<&'a Entry> {
        self.by
            .get(&(path.to_vec(), kind))
            .cloned()
            .unwrap_or_default()
    }

    fn tbl_tag(&self, k: usize, t: &str) -> Option<&'a Entry> {
        self.at(&[k], Kind::Tbl)
            .into_iter()
            .find(|e| e.meta.tag == t)
    }

    fn mixed_text(e: &Entry) -> bool {
        e.meta.aux.get(2).map(|s| s.as_str()) == Some("text")
    }

    fn text_ppr(&self, k: usize) -> Option<&'a Entry> {
        self.at(&[k], Kind::Ppr)
            .into_iter()
            .find(|e| e.meta.tag == "hwpx:text")
    }

    /// A paragraph that was the text before the pipe tables it shared its
    /// original paragraph with: it still carries the group tag, and the
    /// next block is that group's first table.
    fn leading_mixed_text(&self, blocks: &[Block], bi: usize) -> bool {
        let Some(w) = self.text_ppr(bi) else {
            return false;
        };
        matches!(blocks.get(bi + 1), Some(Block::Table(_)))
            && self
                .tbl_tag(bi + 1, "hwpx:anchor")
                .is_some_and(|a| a.meta.aux.first() == w.meta.aux.first() && Self::mixed_text(a))
    }

    fn keep_entry(&self, id: &str) -> Result<&'a Entry, String> {
        self.keep
            .get(id)
            .copied()
            .ok_or_else(|| format!("placeholder {id} has no remainder entry"))
    }

    /// A style by its name in the text; a style missing from header.xml is
    /// named by its id (see [`Header::style_or_missing`]).
    fn style_named(&self, name: &str) -> Result<Style, String> {
        if let Some(s) = self.header.style_named(name) {
            return Ok(s.clone());
        }
        let missing = self
            .styles
            .paragraph
            .iter()
            .find(|d| d.name == name)
            .and_then(|d| d.id.parse().ok());
        missing
            .map(|id| self.header.style_or_missing(id))
            .ok_or_else(|| format!("unknown paragraph style {name:?}"))
    }

    fn default_style(&self) -> Result<Style, String> {
        self.style_named(&self.styles.default_paragraph)
    }

    // ------------------------------------------------------------ body

    /// The sections: `(stored section, paragraphs)` in text order.
    pub fn body(
        &mut self,
        blocks: &[Block],
    ) -> Result<Vec<(&'a SectionShell, Vec<Element>)>, String> {
        let shell = self.shell;
        let first = shell
            .sections
            .first()
            .ok_or("the remainder has no section")?;
        let mut out = Out {
            sections: vec![Section {
                shell: 0,
                paras: vec![],
            }],
            start: first
                .start_run
                .as_deref()
                .map(|r| (fragment(r), first.start_merged)),
            runs: vec![],
            page_break: false,
        };
        let mut bi = 0;
        while bi < blocks.len() {
            let mut ms = self.at(&[bi], Kind::Bmarker);
            ms.sort_by_key(|e| e.seq);
            for m in ms {
                if m.meta.tag == "hwpx:section" {
                    self.start_section(&mut out, m)?;
                } else {
                    out.runs.push(wrap_run(m));
                }
            }
            let step = match &blocks[bi] {
                Block::Para(p) if is_page_break(&p.content) => {
                    if std::mem::replace(&mut out.page_break, true) {
                        return Err("two page breaks in a row cannot be written to hwpx: a page break there is a property of the paragraph after it. Put a paragraph between them.".into());
                    }
                    1
                }
                Block::Para(p) => {
                    if self.leading_mixed_text(blocks, bi) {
                        let section = out.sections.last().map_or(0, |s| s.shell);
                        let (pel, n) = self.table_group(blocks, bi, section)?;
                        self.emit(&mut out, pel);
                        n
                    } else {
                        // A list item keeps the paragraph style the remainder
                        // has, unless the text shows formatting (and its style).
                        let style =
                            (p.item.is_none() || self.fmt.is_some()).then_some(p.style.as_str());
                        let pel = self.para(
                            &p.content,
                            style,
                            Some(&p.props),
                            &[bi],
                            Some((bi, blocks)),
                        )?;
                        self.emit(&mut out, pel);
                        1
                    }
                }
                Block::Table(_) => {
                    let section = out.sections.last().map_or(0, |s| s.shell);
                    let (pel, n) = self.table_group(blocks, bi, section)?;
                    self.emit(&mut out, pel);
                    n
                }
                Block::Keep(id) => {
                    let e = self.keep_entry(id)?;
                    let x = fragment(&e.xml[0]);
                    if !x.is("hp:p") {
                        return Err(format!("placeholder {id} is not a paragraph"));
                    }
                    self.emit(&mut out, x);
                    1
                }
                Block::Head(_) => return Err("a Document has no slides, slots or shapes".into()),
                _ => return Err("a Document has no slides, slots or shapes".into()),
            };
            bi += step;
        }
        if out.page_break {
            return Err("a page break at the end cannot be written to hwpx: a page break there is a property of the paragraph after it. Add a paragraph after it.".into());
        }
        // What follows the last block: markers go into the last paragraph; a
        // section whose blocks all went starts after it, with an empty paragraph.
        let mut tail = self.tail.clone();
        tail.sort_by_key(|e| e.seq);
        for e in tail {
            if e.meta.tag == "hwpx:section" {
                self.start_section(&mut out, e)?;
                continue;
            }
            self.close_section(&mut out)?;
            let last = out.sections.last_mut().unwrap().paras.last_mut().unwrap();
            let at = last
                .children
                .iter()
                .position(|n| matches!(n, Node::El(e) if e.is("hp:linesegarray")));
            last.children
                .insert(at.unwrap_or(last.children.len()), node(wrap_run(e)));
        }
        self.close_section(&mut out)?;
        let mut used: Vec<usize> = out.sections.iter().map(|s| s.shell).collect();
        used.sort();
        if let Some(k) = (0..shell.sections.len()).find(|k| used.binary_search(k).is_err()) {
            return Err(format!(
                "section {} has no place in the text any more (its start was refused by the edit)",
                k + 1
            ));
        }
        if used.windows(2).any(|w| w[0] == w[1]) {
            return Err("a section starts twice".into());
        }
        for (i, s) in out.sections.iter().enumerate() {
            if s.paras
                .first()
                .is_none_or(|p| p.descendants("hp:secPr").is_empty())
            {
                return Err(format!(
                    "section {} lost its section settings (hp:secPr) with the paragraph that held them",
                    i + 1
                ));
            }
        }
        Ok(out
            .sections
            .into_iter()
            .map(|s| (&shell.sections[s.shell], s.paras))
            .collect())
    }

    /// Section `m` starts here: the one before it is closed.
    fn start_section(&self, out: &mut Out, m: &Entry) -> Result<(), String> {
        let k: usize = m.meta.aux[0]
            .parse()
            .map_err(|_| "a section marker without its section")?;
        self.close_section(out)?;
        let s = self
            .shell
            .sections
            .get(k)
            .ok_or_else(|| format!("section {k} is not in the remainder"))?;
        out.sections.push(Section {
            shell: k,
            paras: vec![],
        });
        out.start = s
            .start_run
            .as_deref()
            .map(|r| (fragment(r), s.start_merged));
        Ok(())
    }

    /// A section with no paragraph left gets an empty one for its settings.
    fn close_section(&self, out: &mut Out) -> Result<(), String> {
        if out.sections.last().is_some_and(|s| s.paras.is_empty()) {
            let p = self.new_para(&self.default_style()?);
            self.emit(out, p);
        }
        Ok(())
    }

    /// A top-level paragraph: its page break, the section start and moved markers.
    fn emit(&self, out: &mut Out, mut p: Element) {
        if std::mem::take(&mut out.page_break) {
            p.set("pageBreak", "1");
        } else if p.get("pageBreak").as_deref() == Some("1") {
            p.set("pageBreak", "0");
        }
        let mut start = out.start.take();
        let first_run = p.children.iter_mut().find_map(|n| match n {
            Node::El(r) if r.is("hp:run") => Some(r),
            _ => None,
        });
        if let (Some((run, true)), Some(r)) = (&start, first_run) {
            if r.attrs == run.attrs {
                r.children.splice(0..0, run.children.iter().cloned());
                start = None;
            }
        }
        let lead: Vec<Node> = start
            .map(|s| s.0)
            .into_iter()
            .chain(out.runs.drain(..))
            .map(node)
            .collect();
        if !lead.is_empty() {
            let at = p
                .children
                .iter()
                .position(|n| matches!(n, Node::El(_)))
                .unwrap_or(p.children.len());
            p.children.splice(at..at, lead);
        }
        out.sections.last_mut().unwrap().paras.push(p);
    }

    fn new_para(&self, style: &Style) -> Element {
        let mut p = Element::new("hp:p")
            .with_attr("id", "0")
            .with_attr("paraPrIDRef", &style.para_pr.to_string())
            .with_attr("styleIDRef", &style.id.to_string())
            .with_attr("pageBreak", "0")
            .with_attr("columnBreak", "0")
            .with_attr("merged", "0");
        p.children.push(node(empty_run(style.char_pr)));
        p
    }

    // ------------------------------------------------------------ paragraph

    /// The paragraph shape a new list item starts from: that of the nearest
    /// item of its text list at its level that has one, else of the nearest
    /// item. A level's shape holds its indent (`hh:margin`) and bullet, which
    /// Hancom shows; a shape from another level with only the heading level
    /// changed shows the item at that other level.
    fn list_template(&self, blocks: &[Block], bi: usize) -> Option<&'a Entry> {
        let item = |k: usize| match &blocks[k] {
            Block::Para(p) => p.item,
            _ => None,
        };
        let lo = (0..=bi)
            .rev()
            .take_while(|&k| item(k).is_some())
            .last()
            .unwrap_or(bi);
        let hi = (bi..blocks.len())
            .take_while(|&k| item(k).is_some())
            .last()
            .unwrap_or(bi);
        let level = item(bi).map(|i| i.level);
        let mut near: Vec<usize> = (lo..=hi).filter(|&k| k != bi).collect();
        near.sort_by_key(|&k| (item(k).map(|i| i.level) != level, k.abs_diff(bi), k));
        near.into_iter()
            .find_map(|k| self.at(&[k], Kind::Ppr).first().copied())
    }

    /// The paragraph shape for a list item whose level the text changed (an
    /// item moved under another, or out to the margin): that of the nearest
    /// item at its new level, of its kind, that is still at the level it
    /// had in the file; one in its own text list first, then anywhere. The
    /// shape holds the level's indent and bullet: with only its heading
    /// level changed, Hancom shows the item where it was.
    fn level_template(&self, blocks: &[Block], bi: usize) -> Option<&'a Entry> {
        let item = |k: usize| match &blocks[k] {
            Block::Para(p) => p.item,
            _ => None,
        };
        let it = item(bi)?;
        let lo = (0..=bi)
            .rev()
            .take_while(|&k| item(k).is_some())
            .last()
            .unwrap_or(bi);
        let hi = (bi..blocks.len())
            .take_while(|&k| item(k).is_some())
            .last()
            .unwrap_or(bi);
        let mut near: Vec<usize> = (0..blocks.len())
            .filter(|&k| {
                k != bi && item(k).is_some_and(|i| i.level == it.level && i.ordered == it.ordered)
            })
            .collect();
        near.sort_by_key(|&k| (!(lo..=hi).contains(&k), k.abs_diff(bi), k));
        near.into_iter().find_map(|k| {
            let e = self.at(&[k], Kind::Ppr).first().copied()?;
            e.meta
                .item
                .is_some_and(|was| was.level == it.level && was.ordered == it.ordered)
                .then_some(e)
        })
    }

    /// `hp:p` with its runs. `style: None` keeps the style the remainder has.
    /// `props`: what the paragraph sets beyond its style (§5.2). `list`: the
    /// block index and blocks of a top-level paragraph.
    fn para(
        &mut self,
        content: &Inline,
        style: Option<&str>,
        props: Option<&Props>,
        path: &[usize],
        list: Option<(usize, &[Block])>,
    ) -> Result<Element, String> {
        let pp = self.at(path, Kind::Ppr).first().copied();
        let template = match (pp, list) {
            (None, Some((bi, blocks))) if self.lists.contains_key(&bi) => {
                self.list_template(blocks, bi)
            }
            _ => None,
        };
        let default = self.default_style()?;
        let (mut p, old_style, lines, layout) = match pp.or(template) {
            Some(e) => {
                let p = fragment(&e.xml[0]);
                let old = e
                    .meta
                    .style
                    .as_deref()
                    .and_then(|s| s.parse().ok())
                    .map(|id| self.header.style_or_missing(id));
                let own = pp.is_some();
                let lines = e.xml.get(1).filter(|_| own).map(|x| fragment(x));
                let layout = own.then(|| {
                    let at = e.meta.aux[3].parse::<usize>().unwrap_or(usize::MAX);
                    (e.meta.aux[2].clone(), at, e.meta.aux.get(4).cloned())
                });
                (p, old, lines, layout)
            }
            None => {
                let mut p = self.new_para(&default);
                p.children.clear();
                (p, None, None, None)
            }
        };
        let now = match style {
            Some(name) => self.style_named(name)?,
            None => old_style.clone().unwrap_or_else(|| default.clone()),
        };
        let mut ppr = num_attr(&p, "paraPrIDRef").unwrap_or(now.para_pr);
        if old_style.as_ref().map(|s| s.id) != Some(now.id) {
            p.set("styleIDRef", &now.id.to_string());
            if old_style.as_ref().is_none_or(|s| s.para_pr == ppr) {
                // A list item restyled keeps its list: the heading its shape had.
                let is_item = list
                    .is_some_and(|(bi, b)| matches!(&b[bi], Block::Para(x) if x.item.is_some()));
                let heading = self
                    .header
                    .heading(ppr)
                    .filter(|h| is_item && list_num(*h).is_some());
                ppr = now.para_pr;
                if heading.is_some() {
                    ppr = self.header.para_pr_with(ppr, heading)?;
                }
            }
        }
        if let Some((bi, blocks)) = list {
            // An item at a new level takes that level's shape from an item there.
            let now_item = match &blocks[bi] {
                Block::Para(p) => p.item,
                _ => None,
            };
            let moved = pp
                .and_then(|e| e.meta.item)
                .zip(now_item)
                .filter(|(was, now)| was.level != now.level)
                .and_then(|_| self.level_template(blocks, bi));
            let level_ppr = moved.and_then(|t| num_attr(&fragment(&t.xml[0]), "paraPrIDRef"));
            match self.lists.get(&bi) {
                // A bullet takes the level's shape as it is, bullet and all.
                Some(ListPlan::Set { .. })
                    if level_ppr.is_some() && now_item.is_some_and(|i| !i.ordered) =>
                {
                    ppr = level_ppr.unwrap()
                }
                Some(ListPlan::Set { num, ilvl }) => {
                    ppr = self
                        .header
                        .para_pr_with(level_ppr.unwrap_or(ppr), Some(list_heading(*num, *ilvl)))?
                }
                Some(ListPlan::Strip) => ppr = self.header.para_pr_with(ppr, None)?,
                Some(ListPlan::Keep) | None => {}
                _ => {}
            }
        }
        // What the paragraph sets (§5.2): its style's values and its own. A
        // paragraph that had no text keeps what it had until the text says.
        let unshown = props.is_some_and(Props::is_empty) && pp.is_some_and(|e| e.meta.unshown);
        if let (Some(f), Some(want), false) = (&self.fmt, props, unshown) {
            let base = f.of(&now.name).only(&styled::PARA_OWN);
            let cur = base.overlay(&self.header.para_values(ppr));
            let target = base.overlay(want);
            ppr = self.header.para_pr_set(ppr, &target.diff(&cur))?;
        }
        if p.attr("paraPrIDRef").is_some() || ppr != now.para_pr {
            p.set("paraPrIDRef", &ppr.to_string());
        }
        let unit_cp = self.runs(&mut p, content, path, &now, old_style.as_ref())?;
        if pp.is_none() && p.child("hp:run").is_none() {
            // A paragraph holds at least one run.
            p.children.push(node(empty_run(now.char_pr)));
        }
        if let (Some(l), Some((k, at, ck))) = (lines, layout) {
            let same_chars = ck.is_none_or(|ck| char_key(&unit_cp) == ck);
            if layout_key(now.id, ppr, content) == k && same_chars {
                p.children.insert(at.min(p.children.len()), node(l));
            }
        }
        Ok(p)
    }

    /// A paragraph's runs, in `pel`; the character shape of each unit
    /// (`u32::MAX` outside a run).
    fn runs(
        &mut self,
        pel: &mut Element,
        p: &Inline,
        path: &[usize],
        style: &Style,
        old_style: Option<&Style>,
    ) -> Result<Vec<u32>, String> {
        let n = p.units.len();
        let runs = self.at(path, Kind::Run);
        let mut owner: Vec<Option<&Entry>> = vec![None; n];
        let mut zruns = vec![];
        for r in &runs {
            let (s, e) = (r.start.unwrap(), r.end.unwrap());
            if s == e {
                zruns.push(*r);
            }
            for slot in owner.iter_mut().take(e.min(n)).skip(s) {
                *slot = Some(r);
            }
        }
        // Marks as exported: a unit the text cannot state a mark on (a space
        // at a mark's edge) keeps what its run had.
        let eff = p.written_marks(&|c| owner[c].map_or(Marks::NONE, |o| o.meta.marks));
        let mut pkeep: BTreeMap<usize, &Entry> = BTreeMap::new();
        for (c, u) in p.units.iter().enumerate() {
            if let Atom::Keep(k) = &u.atom {
                let ke = self.keep_entry(&k.id)?;
                if ke.meta.run.is_none() {
                    pkeep.insert(c, ke);
                }
            }
        }
        let eqs: HashMap<usize, &Entry> = self
            .at(path, Kind::Wrap)
            .into_iter()
            .filter(|e| e.meta.tag == "hp:equation")
            .filter_map(|e| Some((e.start?, e)))
            .collect();
        let drawings: Vec<&Entry> = self
            .at(path, Kind::Wrap)
            .into_iter()
            .filter(|e| keep_kind(&e.meta.tag) == "drawing")
            .collect();
        let char_wraps: Vec<&Entry> = self
            .at(path, Kind::Wrap)
            .into_iter()
            .filter(|e| matches!(e.meta.tag.as_str(), "hp:autoNum" | crate::compose::TAG))
            .collect();
        let notes: HashMap<usize, &Entry> = self
            .at(path, Kind::Wrap)
            .into_iter()
            .filter(|e| matches!(e.meta.tag.as_str(), "hp:footNote" | "hp:endNote"))
            .filter_map(|e| Some((e.start?, e)))
            .collect();
        let pics: HashMap<usize, &Entry> = self
            .at(path, Kind::Wrap)
            .into_iter()
            .filter(|e| e.meta.tag == hanji_core::place::PICTURE)
            .filter_map(|e| Some((e.start?, e)))
            .collect();
        let forms: HashMap<usize, &Entry> = self
            .at(path, Kind::Wrap)
            .into_iter()
            .filter(|e| e.meta.tag == hanji_core::place::FORM_FIELD)
            .filter_map(|e| Some((e.start?, e)))
            .collect();
        let objs = Objects {
            eqs,
            notes,
            drawings,
            char_wraps,
            pics,
            forms,
            path,
        };
        let bounds: std::collections::HashSet<usize> =
            zruns.iter().map(|z| z.start.unwrap()).collect();
        // Text properties as exported (§5.2): a unit the text states none for
        // (a space, an atom) takes what the rest of its run takes when that
        // agrees (it keeps what its run had when the run has nothing else);
        // a new one takes its neighbours' when they agree.
        let style_values = self.fmt.as_ref().map(|f| f.of(&style.name).clone());
        let text_base = style_values.as_ref().map(|v| v.only(&Key::TEXT));
        let stored = |o: &Entry| -> Props {
            let Some(b) = &text_base else {
                return Props::new();
            };
            let cp = self.base_char_pr(&fragment(&o.xml[0]), style, old_style);
            self.header.char_values(cp).only(&Key::TEXT).diff(b)
        };
        let want: Vec<Props> = match &text_base {
            None => vec![Props::new(); n],
            Some(_) => {
                let takes: Vec<Option<&Props>> = p
                    .units
                    .iter()
                    .map(|u| u.takes_props().then_some(&u.props))
                    .collect();
                let mut mates: HashMap<u64, Option<Option<&Props>>> = HashMap::new();
                for c in 0..n {
                    if let (Some(pr), Some(o)) = (takes[c], owner[c]) {
                        let m = mates.entry(o.id).or_insert(Some(Some(pr)));
                        if *m != Some(Some(pr)) {
                            *m = Some(None);
                        }
                    }
                }
                (0..n)
                    .map(|c| match (takes[c], owner[c]) {
                        (Some(pr), _) => pr.clone(),
                        (None, Some(o)) => match mates.get(&o.id) {
                            Some(Some(Some(pr))) => (*pr).clone(),
                            _ => stored(o),
                        },
                        (None, None) => {
                            let prev = takes[..c].iter().rev().find_map(|x| *x);
                            let next = takes[c + 1..].iter().find_map(|x| *x);
                            match (prev, next) {
                                (Some(a), _) | (None, Some(a)) => a.clone(),
                                _ => Props::new(),
                            }
                        }
                    })
                    .collect()
            }
        };
        let key = |c: usize| (owner[c].map(|o| o.id), eff[c], &want[c]);
        let mut segs: Vec<(usize, usize, Option<&Entry>)> = vec![];
        let mut c = 0;
        while c < n {
            if pkeep.contains_key(&c) {
                c += 1;
                continue;
            }
            let a = c;
            c += 1;
            while c < n && !pkeep.contains_key(&c) && !bounds.contains(&c) && key(c) == key(a) {
                c += 1;
            }
            segs.push((a, c, owner[a]));
        }
        // Zero-width items (markers, `hp:t` starts, marks inside `hp:t`) go
        // into their own run when it still covers them.
        let mut zw: Vec<&Entry> = self.at(path, Kind::Marker);
        zw.extend(self.at(path, Kind::Rmarker));
        zw.sort_by_key(|e| e.seq);
        let mut at: HashMap<Target, Vec<&Entry>> = HashMap::new();
        for m in zw {
            let s = m.start.unwrap();
            let own = |g: &(usize, usize, Option<&Entry>)| {
                m.meta.run.is_some() && g.2.map(|o| o.id) == m.meta.run
            };
            let t = segs
                .iter()
                .position(|g| own(g) && g.0 <= s && s <= g.1)
                .map(Target::Seg)
                .or_else(|| {
                    zruns
                        .iter()
                        .find(|z| Some(z.id) == m.meta.run && z.start == Some(s))
                        .map(|z| Target::Zrun(z.id))
                })
                .or_else(|| {
                    segs.iter()
                        .position(|g| g.0 <= s && s < g.1)
                        .map(Target::Seg)
                })
                .or_else(|| segs.iter().rposition(|g| g.1 == s).map(Target::Seg))
                .unwrap_or(Target::New(s));
            at.entry(t).or_default().push(m);
        }
        #[derive(Clone, Copy)]
        enum It<'b> {
            Zrun(&'b Entry),
            New(usize),
            Pkeep(&'b Entry),
            Seg(usize),
        }
        let mut items: Vec<(usize, u8, u64, It)> = vec![];
        for z in &zruns {
            items.push((z.start.unwrap(), 0, z.seq, It::Zrun(z)));
        }
        for t in at.keys() {
            if let Target::New(s) = t {
                let seq = at[t].first().map_or(0, |e| e.seq);
                items.push((*s, 0, seq, It::New(*s)));
            }
        }
        for (c, k) in &pkeep {
            items.push((*c, 1, k.seq, It::Pkeep(k)));
        }
        for (si, s) in segs.iter().enumerate() {
            items.push((s.0, 1, s.2.map_or(u64::MAX, |o| o.seq), It::Seg(si)));
        }
        items.sort_by_key(|t| (t.0, t.1, t.2));
        let mut tabs: HashMap<u64, usize> = HashMap::new();
        let none: Vec<&Entry> = vec![];
        let mut out = vec![];
        let mut unit_cp = vec![u32::MAX; n];
        for (_, _, _, it) in items {
            match it {
                It::Pkeep(k) => out.extend(k.xml.iter().map(|x| node(fragment(x)))),
                It::Zrun(z) => {
                    let mut r = fragment(&z.xml[0]);
                    let base = self.base_char_pr(&r, style, old_style);
                    self.set_char_pr(&mut r, base, old_style, style);
                    let ms = at.get(&Target::Zrun(z.id)).unwrap_or(&none);
                    self.fill_run(
                        &mut r,
                        p,
                        z.start.unwrap(),
                        z.start.unwrap(),
                        ms,
                        None,
                        &mut tabs,
                        &objs,
                    )?;
                    out.push(node(r));
                }
                It::New(s) => {
                    let ms = &at[&Target::New(s)];
                    let mut r = ms
                        .iter()
                        .find_map(|m| m.xml.get(1))
                        .map_or_else(|| empty_run(style.char_pr), |x| fragment(x));
                    r.children.clear();
                    self.fill_run(&mut r, p, s, s, ms, None, &mut tabs, &objs)?;
                    out.push(node(r));
                }
                It::Seg(si) => {
                    let (a, b, own) = segs[si];
                    let mut r = match own {
                        Some(o) => fragment(&o.xml[0]),
                        None => empty_run(style.char_pr),
                    };
                    let base = self.base_char_pr(&r, style, old_style);
                    let sflags = self.header.flags(style.char_pr);
                    let bflags = self.header.flags(base);
                    // A flag of the style that the text cannot state (a mark
                    // is what a run adds) stays as the run has it; one the
                    // style section added to the style is on.
                    let marks = match &style_values {
                        None => Marks(eff[a].0 | (sflags.0 & bflags.0)),
                        Some(v) => {
                            let now = flags_of(v);
                            Marks(eff[a].0 | (now.0 & sflags.0 & bflags.0) | (now.0 & !sflags.0))
                        }
                    };
                    let mut cp = self.header.char_pr_with(base, marks)?;
                    if let Some(tb) = &text_base {
                        let cur = tb.overlay(&self.header.char_values(cp).only(&Key::TEXT));
                        cp = self
                            .header
                            .char_pr_set(cp, &tb.overlay(&want[a]).diff(&cur))?;
                    }
                    unit_cp[a..b].fill(cp);
                    self.set_char_pr(&mut r, cp, old_style, style);
                    let ms = at.get(&Target::Seg(si)).unwrap_or(&none);
                    self.fill_run(&mut r, p, a, b, ms, own, &mut tabs, &objs)?;
                    out.push(node(r));
                }
            }
        }
        pel.children.extend(out);
        Ok(unit_cp)
    }

    /// The character shape a run starts from: its own, or, when its
    /// paragraph changed style and the run had the old style's shape, the new one's.
    fn base_char_pr(&self, r: &Element, style: &Style, old_style: Option<&Style>) -> u32 {
        let cur = num_attr(r, "charPrIDRef").unwrap_or(old_style.unwrap_or(style).char_pr);
        match old_style {
            Some(o) if o.id != style.id && o.char_pr == cur => style.char_pr,
            _ => cur,
        }
    }

    /// Writes `charPrIDRef` when the run has one or its shape changed.
    fn set_char_pr(&self, r: &mut Element, cp: u32, old_style: Option<&Style>, style: &Style) {
        let cur = num_attr(r, "charPrIDRef").unwrap_or(old_style.unwrap_or(style).char_pr);
        if r.attr("charPrIDRef").is_some() || cp != cur {
            r.set("charPrIDRef", &cp.to_string());
        }
    }

    /// A run's children: units `a..b` and the zero-width items placed in it.
    #[allow(clippy::too_many_arguments)]
    fn fill_run(
        &self,
        r: &mut Element,
        p: &Inline,
        a: usize,
        b: usize,
        zw: &[&Entry],
        own: Option<&Entry>,
        tabs: &mut HashMap<u64, usize>,
        objs: &Objects<'_>,
    ) -> Result<(), String> {
        let Objects {
            eqs,
            notes,
            drawings,
            char_wraps,
            ..
        } = objs;
        let mut by_pos: BTreeMap<usize, Vec<&Entry>> = BTreeMap::new();
        for m in zw {
            by_pos
                .entry(m.start.unwrap().clamp(a, b))
                .or_default()
                .push(m);
        }
        let mut t: Option<Element> = None;
        let close = |t: &mut Option<Element>, r: &mut Element| {
            if let Some(x) = t.take() {
                r.children.push(node(x));
            }
        };
        let open = |t: &mut Option<Element>| {
            t.get_or_insert_with(|| Element::new("hp:t"));
        };
        for c in a..=b {
            for m in by_pos.get(&c).into_iter().flatten() {
                match (m.kind, m.meta.aux.first().map(String::as_str)) {
                    (Kind::Rmarker, _) if m.meta.tag == "hp:t" => {
                        close(&mut t, r);
                        t = Some(fragment(&m.xml[0]));
                    }
                    (Kind::Rmarker, Some("in-t")) => {
                        open(&mut t);
                        t.as_mut().unwrap().children.push(node(fragment(&m.xml[0])));
                    }
                    _ => {
                        close(&mut t, r);
                        r.children.push(node(fragment(&m.xml[0])));
                    }
                }
            }
            if c == b {
                break;
            }
            if let Some(w) = drawings
                .iter()
                .copied()
                .find(|e| e.start.is_some_and(|s| s <= c) && e.end.is_some_and(|en| c < en))
            {
                if Some(c) == w.start {
                    close(&mut t, r);
                    let span = &p.units[w.start.unwrap()..w.end.unwrap().min(p.units.len())];
                    r.children.push(node(fragment(&owpml::with_draw_contents(
                        &w.xml[0],
                        &draw_out(span),
                    ))));
                }
                continue;
            }
            if let Some(w) = char_wraps
                .iter()
                .copied()
                .find(|e| e.start.is_some_and(|s| s <= c) && e.end.is_some_and(|en| c < en))
            {
                if Some(c) == w.start {
                    let body: String = p.units[w.start.unwrap()..w.end.unwrap().min(p.units.len())]
                        .iter()
                        .filter_map(|u| match &u.atom {
                            Atom::Char(ch) => Some(*ch),
                            _ => None,
                        })
                        .collect();
                    let stored = if w.meta.tag == crate::compose::TAG {
                        crate::compose::with_text(&w.xml[0], &body)
                    } else {
                        owpml::with_auto_num(&w.xml[0], &body)
                    };
                    match stored {
                        Some(xml) => {
                            close(&mut t, r);
                            r.children.push(node(fragment(&xml)));
                        }
                        None => {
                            open(&mut t);
                            let x = t.as_mut().unwrap();
                            for ch in body.chars() {
                                match char_element(ch) {
                                    Some(name) => {
                                        x.children.push(node(Element::new(name)));
                                    }
                                    None => match x.children.last_mut() {
                                        Some(Node::Text(s)) => {
                                            s.push_str(&escape_text(&ch.to_string()))
                                        }
                                        _ => x
                                            .children
                                            .push(Node::Text(escape_text(&ch.to_string()))),
                                    },
                                }
                            }
                        }
                    }
                }
                continue;
            }
            match &p.units[c].atom {
                Atom::Char(ch) => {
                    open(&mut t);
                    let x = t.as_mut().unwrap();
                    match char_element(*ch) {
                        Some(name) => {
                            let stored = (*ch == '\t')
                                .then(|| {
                                    let o = own?;
                                    if !o.meta.aux_at.is_empty() {
                                        // The tab's own stored element, by its place in the run.
                                        let at = c.checked_sub(o.start?)?;
                                        let i = o.meta.aux_at.iter().position(|&x| x == at)?;
                                        return o.meta.aux.get(i).map(|s| fragment(s));
                                    }
                                    // An older remainder: its tabs in order.
                                    let k = tabs.entry(o.id).or_default();
                                    *k += 1;
                                    o.meta.aux.get(*k - 1).map(|s| fragment(s))
                                })
                                .flatten();
                            x.children.push(node(stored.unwrap_or_else(|| Element::new(name))));
                        }
                        None => match x.children.last_mut() {
                            Some(Node::Text(s)) => s.push_str(&escape_text(&ch.to_string())),
                            _ => x.children.push(Node::Text(escape_text(&ch.to_string()))),
                        },
                    }
                }
                Atom::Break => {
                    open(&mut t);
                    t.as_mut().unwrap().children.push(node(Element::new("hp:lineBreak")));
                }
                Atom::Keep(k) => {
                    close(&mut t, r);
                    for x in &self.keep_entry(&k.id)?.xml {
                        r.children.push(node(fragment(x)));
                    }
                }
                Atom::Math(script) => {
                    close(&mut t, r);
                    r.children.push(node(self.equation(script, eqs.get(&c).copied())));
                }
                Atom::NoteRef(n) => {
                    close(&mut t, r);
                    r.children
                        .push(node(self.note_ctrl(n, notes.get(&c).copied())?));
                }
                Atom::Picture(pic) => {
                    close(&mut t, r);
                    r.children.push(node(self.picture(pic, objs.pics.get(&c).copied(), objs.path)?));
                }
                Atom::Field(f) => {
                    close(&mut t, r);
                    let x = self.form_field(f, objs.forms.get(&c).copied())?;
                    r.children.push(node(fragment(&x)));
                }
                Atom::PageBreak => {
                    return Err(
                        "a page break inside a paragraph cannot be written to hwpx; write <pagebreak/> on its own line"
                            .into(),
                    )
                }
                Atom::ColumnBreak => {
                    return Err("a column break cannot be written to hwpx".into())
                }
                Atom::Comment(_) | Atom::Ins(_) | Atom::Del(_) => {
                    return Err(
                        "comments and tracked changes are not supported by the hwpx engine yet"
                            .into(),
                    )
                }
                Atom::TextBox(_) => {
                    return Err(
                        "<textbox> is a Word document's text box with several paragraphs; in hwpx a text box's paragraphs are joined with <br/>: write the text without the tag."
                            .into(),
                    )
                }
                &_ => {
                    return Err("comments are not supported by the hwpx engine yet".into())
                }
            }
        }
        close(&mut t, r);
        Ok(())
    }

    /// An existing footnote or endnote with its (maybe edited) body.
    /// A `[^label]` that was not in the file cannot be created.
    fn note_ctrl(&self, n: &Note, wrap: Option<&Entry>) -> Result<Element, String> {
        let Some(e) = wrap else {
            return Err("a footnote that was not in the file cannot be created".into());
        };
        let mut ctrl = fragment(&e.xml[0]);
        owpml::set_note_body(&mut ctrl, &n.body);
        Ok(ctrl)
    }

    fn form_field(&self, f: &FormField, wrap: Option<&Entry>) -> Result<String, String> {
        let Some(e) = wrap else {
            return Err(format!(
                "<field name=\"{}\"> is not a form field of this file: form fields come from the file, and only their values change",
                f.name
            ));
        };
        let old = crate::form::read(&fragment(&e.xml[0]))
            .ok_or("a stored form field no longer reads as one")?;
        crate::form::write(&e.xml[0], &old, f)
    }

    /// A picture (§5.2): a kept one with the text's image, size and alt
    /// text written into its own XML, or a new one as a character.
    fn picture(
        &self,
        pic: &Picture,
        wrap: Option<&Entry>,
        path: &[usize],
    ) -> Result<Element, String> {
        let plan = self
            .pictures
            .ok_or("pictures need the package's images to be written")?;
        match wrap {
            Some(e) => plan.apply(&e.xml[0], pic),
            None => {
                let width = |k: usize| self.shell.sections.get(k).map(|s| text_width(s) as i64);
                plan.new_pic(pic, picture::room(self.entries, path, &width))
            }
        }
    }

    /// An existing equation with its (maybe edited) script, or a new one.
    /// An edit keeps `hp:sz` as stored: Hancom's cached box, which it
    /// replaces when it lays the formula out.
    fn equation(&self, script: &str, wrap: Option<&Entry>) -> Element {
        if let Some(e) = wrap {
            let mut eq = fragment(&e.xml[0]);
            owpml::set_script(&mut eq, script);
            return eq;
        }
        let id = self.eq_id.get() + 1;
        self.eq_id.set(id);
        let z = self.eq_z.get() + 1;
        self.eq_z.set(z);
        match &self.eq_template {
            Some(x) => {
                let mut eq = fragment(x);
                eq.set("id", &id.to_string());
                eq.set("zOrder", &z.to_string());
                owpml::set_script(&mut eq, script);
                eq
            }
            None => owpml::new_equation(id, z, script),
        }
    }

    // ------------------------------------------------------------ tables

    /// The paragraph holding the table at `bi` and the side-by-side tables
    /// (and, when they shared it with text, that paragraph) after it that
    /// shared its paragraph; how many blocks it took.
    fn table_group(
        &mut self,
        blocks: &[Block],
        bi: usize,
        section: usize,
    ) -> Result<(Element, usize), String> {
        let from_para = matches!(blocks.get(bi), Some(Block::Para(_)));
        let (mut anchor, group, mixed) = if from_para {
            match self.tbl_tag(bi + 1, "hwpx:anchor") {
                Some(a) => (fragment(&a.xml[0]), Some(a.meta.aux[0].clone()), true),
                None => {
                    return Err("a mixed-paragraph table has no remainder".into());
                }
            }
        } else {
            match self.tbl_tag(bi, "hwpx:anchor") {
                Some(a) => (
                    fragment(&a.xml[0]),
                    Some(a.meta.aux[0].clone()),
                    Self::mixed_text(a),
                ),
                None => (
                    self.fresh_anchor(self.tbl_tag(bi, "hwpx:join"))?,
                    None,
                    false,
                ),
            }
        };
        let mut members = if from_para {
            vec![bi, bi + 1]
        } else {
            vec![bi]
        };
        if let Some(g) = &group {
            let mut k = members.last().copied().unwrap() + 1;
            while k < blocks.len()
                && self.at(&[k], Kind::Bmarker).is_empty()
                && self
                    .tbl_tag(k, "hwpx:join")
                    .is_some_and(|j| &j.meta.aux[0] == g)
                && matches!(blocks[k], Block::Table(_))
            {
                members.push(k);
                k += 1;
            }
            if mixed
                && !from_para
                && matches!(blocks.get(k), Some(Block::Para(_)))
                && self
                    .text_ppr(k)
                    .is_some_and(|w| w.meta.aux.first() == Some(g))
            {
                members.push(k);
            }
        }
        let mut tables = vec![];
        let mut text = None;
        for &k in &members {
            match &blocks[k] {
                Block::Table(t) => tables.push(self.table(t, k, section)?),
                Block::Para(p) => text = Some((k, p)),
                _ => {}
            }
        }
        if let Some((ti, p)) = text {
            let style = (p.item.is_none() || self.fmt.is_some()).then_some(p.style.as_str());
            let mut pel =
                self.para(&p.content, style, Some(&p.props), &[ti], Some((ti, blocks)))?;
            let lead = tables_lead(&anchor);
            let tail = empty_t_after_tables(&anchor);
            splice_tables(&mut pel, tables, lead, tail);
            Ok((pel, members.len()))
        } else {
            if mixed {
                clear_modelled_text(&mut anchor);
            }
            fill_tbl_slots(&mut anchor, tables);
            Ok((anchor, members.len()))
        }
    }

    /// A paragraph for one table: the shell of its group's paragraph, or a
    /// new one.
    fn fresh_anchor(&self, join: Option<&Entry>) -> Result<Element, String> {
        let from = join
            .and_then(|j| self.anchors.get(j.meta.aux[0].as_str()))
            .map(|a| fragment(&a.xml[0]));
        let default = self.default_style()?;
        let (mut p, run) = match from {
            Some(a) => {
                let run = a
                    .elements()
                    .find(|r| r.is("hp:run") && r.child("hp:tbl").is_some())
                    .map(|r| r.shell());
                (a.shell(), run)
            }
            None => (self.new_para(&default), None),
        };
        p.children.clear();
        let mut run = run.unwrap_or_else(|| empty_run(default.char_pr));
        run.children = vec![node(Element::new("hp:tbl")), node(Element::new("hp:t"))];
        p.children.push(node(run));
        Ok(p)
    }

    /// The table at `bi`, in section `section`.
    fn table(
        &mut self,
        t: &hanji_core::Table,
        bi: usize,
        section: usize,
    ) -> Result<Element, String> {
        if t.style.is_some() {
            return Err("hwpx has no table styles; remove the {style=…} line".into());
        }
        let (rows_n, cols_n) = (t.rows.len(), t.rows.first().map_or(0, Vec::len));
        let own = self
            .at(&[bi], Kind::Tbl)
            .into_iter()
            .find(|e| e.meta.tag.is_empty());
        // A new table takes the first table's layout, not its caption; in a
        // file with no table, Hancom's default layout across the text width.
        let mut fresh = None;
        let mut tbl = match own.or(self.table_template) {
            Some(e) => assemble(&e.xml),
            None => {
                let border = self.header.table_border_fill()?;
                let width = text_width(&self.shell.sections[section]);
                let col = (width - 2 * OUT_MARGIN) / cols_n.max(1) as u32;
                fresh = Some((border, col));
                new_table(bi, border, col * cols_n as u32, rows_n as u32)
            }
        };
        if own.is_none() {
            tbl.children
                .retain(|n| !matches!(n, Node::El(x) if x.is("hp:caption")));
        }
        let (r0, c0) = dims(&tbl);
        tbl.set("rowCnt", &rows_n.to_string());
        tbl.set("colCnt", &cols_n.to_string());
        if own.is_none() || (r0, c0) != (rows_n, cols_n) {
            // Cell zones address the old grid.
            tbl.children
                .retain(|n| !matches!(n, Node::El(x) if x.is("hp:cellzoneList")));
        }
        for (ri, row) in t.rows.iter().enumerate() {
            let mut tr = self
                .at(&[bi, ri], Kind::Tr)
                .first()
                .map_or_else(|| Element::new("hp:tr"), |e| assemble(&e.xml));
            for (ci, cell) in row.iter().enumerate() {
                let path = [bi, ri, ci];
                let ps = match cell {
                    Cell::Left if ci == 0 => {
                        return Err(format!("row {}: || with no cell to its left", ri + 1))
                    }
                    Cell::Text(ps) => ps,
                    _ => {
                        // hwpx has no cell where a merge covers one: what the old cell held would go.
                        let held = self.by.iter().any(|((p, _), es)| {
                            p.len() >= 3 && p[..3] == path && es.iter().any(|e| !e.is_trivial())
                        });
                        if held {
                            return Err(format!("the cell at row {}, column {} is now covered by a merge, and hwpx keeps no cell there, so its properties and content would be lost; merge cells in Hancom, or write the merged table as a new one", ri + 1, ci + 1));
                        }
                        continue;
                    }
                };
                let span = 1 + row[ci + 1..]
                    .iter()
                    .take_while(|c| **c == Cell::Left)
                    .count();
                let down = 1 + t.rows[ri + 1..]
                    .iter()
                    .take_while(|r| r.get(ci) == Some(&Cell::Up))
                    .count();
                let te = self
                    .at(&path, Kind::Tc)
                    .first()
                    .copied()
                    .or_else(|| self.cell_neighbour(t, bi, ri, ci));
                let xml = match (te, fresh) {
                    (Some(e), _) => e.xml.clone(),
                    (None, Some((border, col))) => new_cell(border, col * span as u32),
                    (None, None) => {
                        return Err(
                            "this file has no table cell to take a new cell's properties from"
                                .into(),
                        )
                    }
                };
                let mut tc = fragment(&xml[0]);
                let mut sub = fragment(&xml[1]);
                if self.fmt.is_some() {
                    // The cell's box (§5.2): its border fill and vertical alignment.
                    let full = self.header.cell_box(&tc, &sub);
                    let want = t
                        .boxes
                        .get(ri)
                        .and_then(|r| r.get(ci))
                        .cloned()
                        .unwrap_or_default();
                    let target = styled::box_default().overlay(&want);
                    let delta = target.diff(&full);
                    if let Some(v) = delta.get(Key::Valign).and_then(Value::choice) {
                        crate::format::set_valign(&mut sub, v);
                    }
                    let lines = delta.without(&[Key::Valign]);
                    if !lines.is_empty() {
                        let bf = self.header.cell_border_fill(&tc, &lines)?;
                        tc.set("borderFillIDRef", &bf.to_string());
                    }
                }
                let styles = self.styles;
                for (k, p) in ps.iter().enumerate() {
                    let style = p.style.as_deref().unwrap_or(&styles.default_paragraph);
                    let props = Some(&p.props);
                    sub.children.push(node(self.para(
                        &p.content,
                        Some(style),
                        props,
                        &[bi, ri, ci, k],
                        None,
                    )?));
                }
                if !self.at(&[bi, ri, ci, ps.len()], Kind::Bmarker).is_empty() {
                    return Err("a marker between cell paragraphs cannot be written to hwpx".into());
                }
                tc.children.push(node(sub));
                let mut rest: Vec<Element> = xml[2..].iter().map(|x| fragment(x)).collect();
                // The cell's place, written after its address (which goes first).
                for (name, attrs, after) in [
                    ("hp:cellAddr", [("colAddr", ci), ("rowAddr", ri)], None),
                    (
                        "hp:cellSpan",
                        [("colSpan", span), ("rowSpan", down)],
                        Some("hp:cellAddr"),
                    ),
                ] {
                    let k = rest.iter().position(|x| x.is(name)).unwrap_or_else(|| {
                        let at = after
                            .and_then(|a| rest.iter().position(|x| x.is(a)))
                            .map_or(0, |k| k + 1);
                        rest.insert(at, Element::new(name));
                        at
                    });
                    for (a, v) in attrs {
                        rest[k].set(a, &v.to_string());
                    }
                }
                tc.children.extend(rest.into_iter().map(node));
                tr.children.push(node(tc));
            }
            tbl.children.push(node(tr));
        }
        // `hp:label` is stored with the table head; OWPML writes it after the rows.
        let mut trailing = vec![];
        tbl.children.retain(|n| {
            let label = matches!(n, Node::El(e) if e.is("hp:label"));
            if label {
                trailing.push(n.clone());
            }
            !label
        });
        tbl.children.extend(trailing);
        Ok(tbl)
    }

    /// Properties for a new cell: the nearest cell above, then to the left,
    /// in the same table, then the file's first cell.
    fn cell_neighbour(
        &self,
        t: &hanji_core::Table,
        bi: usize,
        ri: usize,
        ci: usize,
    ) -> Option<&'a Entry> {
        let find = |r: usize, c: usize| self.at(&[bi, r, c], Kind::Tc).first().copied();
        (0..ri)
            .rev()
            .find_map(|r| find(r, ci))
            .or_else(|| (0..ci).rev().find_map(|c| find(ri, c)))
            .or_else(|| {
                (0..t.rows.len()).find_map(|r| (0..t.rows[r].len()).find_map(|c| find(r, c)))
            })
            .or(self.cell_template)
    }
}

/// A new table's outer margin (each side), in HWPUNIT, as Hancom inserts one.
const OUT_MARGIN: u32 = 283;

/// The text width of a section's columns (page width less the left and
/// right margins and the gutter, less the gaps, over the columns), in
/// HWPUNIT; A4 with 30 mm margins when the section does not say.
pub(crate) fn text_width(s: &SectionShell) -> u32 {
    let run = s.start_run.as_deref().map(fragment);
    let n = |e: &Element, k: &str| num_attr(e, k).unwrap_or(0);
    let width = run
        .as_ref()
        .and_then(|r| r.descendants("hp:pagePr").first().copied())
        .map_or(0, |p| {
            // A landscape page (`NARROWLY`) keeps its portrait sizes.
            let w = if p.get("landscape").as_deref() == Some("NARROWLY") {
                n(p, "height")
            } else {
                n(p, "width")
            };
            let m = p.child("hp:margin");
            w.saturating_sub(m.map_or(0, |m| n(m, "left") + n(m, "right") + n(m, "gutter")))
        });
    let cols = run
        .as_ref()
        .and_then(|r| r.descendants("hp:colPr").first().copied());
    let (count, gap) = cols.map_or((1, 0), |c| (n(c, "colCount").max(1), n(c, "sameGap")));
    let width = width.saturating_sub(gap * (count - 1)) / count;
    if width > 2 * OUT_MARGIN + 1000 {
        width
    } else {
        42520
    }
}

/// A new table at block `bi`: its shell and head, Hancom's defaults:
/// `width` wide, a line of 10 pt text per row, its border fill `border`.
/// Its id is made from `bi`, so new tables do not share one.
fn new_table(bi: usize, border: u32, width: u32, rows: u32) -> Element {
    let m = OUT_MARGIN;
    let id = 1_900_000_000 + bi as u64;
    assemble(&[
        format!(r#"<hp:tbl id="{id}" zOrder="0" numberingType="TABLE" textWrap="TOP_AND_BOTTOM" textFlow="BOTH_SIDES" lock="0" dropcapstyle="None" pageBreak="CELL" repeatHeader="1" rowCnt="0" colCnt="0" cellSpacing="0" borderFillIDRef="{border}" noAdjust="0"/>"#),
        format!(r#"<hp:sz width="{width}" widthRelTo="ABSOLUTE" height="{}" heightRelTo="ABSOLUTE" protect="0"/>"#, rows * 1282),
        r#"<hp:pos treatAsChar="0" affectLSpacing="0" flowWithText="1" allowOverlap="0" holdAnchorAndSO="0" vertRelTo="PARA" horzRelTo="COLUMN" vertAlign="TOP" horzAlign="LEFT" vertOffset="0" horzOffset="0"/>"#.into(),
        format!(r#"<hp:outMargin left="{m}" right="{m}" top="{m}" bottom="{m}"/>"#),
        r#"<hp:inMargin left="510" right="510" top="141" bottom="141"/>"#.into(),
    ])
}

/// A new cell's properties as a `Tc` entry stores them (cell shell, list
/// shell, the elements after the list; its address and span are set where
/// it goes): Hancom's defaults, `width` wide.
fn new_cell(border: u32, width: u32) -> Vec<String> {
    vec![
        format!(r#"<hp:tc name="" header="0" hasMargin="0" protect="0" editable="0" dirty="0" borderFillIDRef="{border}"/>"#),
        r#"<hp:subList id="" textDirection="HORIZONTAL" lineWrap="BREAK" vertAlign="CENTER" linkListIDRef="0" linkListNextIDRef="0" textWidth="0" textHeight="0" hasTextRef="0" hasNumRef="0"/>"#.into(),
        format!(r#"<hp:cellSz width="{width}" height="282"/>"#),
        r#"<hp:cellMargin left="510" right="510" top="141" bottom="141"/>"#.into(),
    ]
}

/// Fill empty `hp:tbl` slots in order; slots of tables that went are dropped.
fn fill_tbl_slots(anchor: &mut Element, tables: Vec<Element>) {
    let mut tables = tables.into_iter();
    for r in anchor.elements_mut().filter(|r| r.is("hp:run")) {
        let mut kids = vec![];
        for n in std::mem::take(&mut r.children) {
            match n {
                Node::El(e) if e.is("hp:tbl") && e.children.is_empty() => {
                    if let Some(t) = tables.next() {
                        kids.push(node(t));
                    }
                }
                n => kids.push(n),
            }
        }
        r.children = kids;
    }
}

/// Put `tables` at the start of the first run (`lead`) or at the end of the
/// last run, so a table that shared its paragraph with text keeps that order;
/// at the end, before up to `tail` empty `hp:t` that followed them.
fn splice_tables(p: &mut Element, tables: Vec<Element>, lead: bool, tail: usize) {
    if tables.is_empty() {
        return;
    }
    let nodes: Vec<Node> = tables.into_iter().map(node).collect();
    if lead {
        if let Some(i) = p
            .children
            .iter()
            .position(|n| matches!(n, Node::El(e) if e.is("hp:run")))
        {
            if let Node::El(r) = &mut p.children[i] {
                let mut kids = nodes;
                kids.append(&mut r.children);
                r.children = kids;
                return;
            }
        }
        let mut r = empty_run(0);
        r.children = nodes;
        p.children.insert(0, node(r));
        return;
    }
    if let Some(i) = p
        .children
        .iter()
        .rposition(|n| matches!(n, Node::El(e) if e.is("hp:run")))
    {
        if let Node::El(r) = &mut p.children[i] {
            let mut at = r.children.len();
            let mut left = tail;
            while left > 0 && at > 0 {
                match &r.children[at - 1] {
                    Node::El(t) if t.is("hp:t") && t.children.is_empty() => left -= 1,
                    n if is_blank(n) => {}
                    _ => break,
                }
                at -= 1;
            }
            r.children.splice(at..at, nodes);
            return;
        }
    }
    let mut r = empty_run(0);
    r.children = nodes;
    let at = p
        .children
        .iter()
        .position(|n| matches!(n, Node::El(e) if e.is("hp:linesegarray")))
        .unwrap_or(p.children.len());
    p.children.insert(at, node(r));
}

/// Whether the original paragraph held its tables before its modelled text.
fn tables_lead(p: &Element) -> bool {
    for r in p.elements().filter(|e| e.is("hp:run")) {
        for c in &r.children {
            match c {
                Node::El(t) if t.is("hp:tbl") => return true,
                Node::El(t) if t.is("hp:t") && !spaces_only(t) => return false,
                Node::El(e) if e.is("hp:secPr") => {}
                Node::El(c)
                    if c.is("hp:ctrl")
                        && ctrl_kind(c)
                            .is_some_and(|k| MARKER_CTRLS.contains(&k.name.as_str())) => {}
                n if is_blank(n) => {}
                Node::El(_) => return false,
                _ => {}
            }
        }
    }
    true
}

/// How many empty `hp:t` follow the last table in its run, with nothing else
/// after it there.
fn empty_t_after_tables(p: &Element) -> usize {
    let Some(r) = p
        .elements()
        .filter(|r| r.is("hp:run") && r.child("hp:tbl").is_some())
        .last()
    else {
        return 0;
    };
    let Some(i) = r
        .children
        .iter()
        .rposition(|n| matches!(n, Node::El(t) if t.is("hp:tbl")))
    else {
        return 0;
    };
    let mut n = 0;
    for c in &r.children[i + 1..] {
        match c {
            Node::El(t) if t.is("hp:t") && t.children.is_empty() => n += 1,
            c if is_blank(c) => {}
            _ => return 0,
        }
    }
    n
}

/// Drop the modelled text of a mixed paragraph whose text block went.
fn clear_modelled_text(p: &mut Element) {
    p.walk_mut(&mut |e| {
        if e.is("hp:t") {
            e.children.clear();
        }
    });
}

fn draw_out(span: &[Unit]) -> Vec<owpml::DrawOut> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let flush = |out: &mut Vec<owpml::DrawOut>, buf: &mut String| {
        if !buf.is_empty() {
            out.push(owpml::DrawOut::Text(std::mem::take(buf)));
        }
    };
    for u in span {
        match &u.atom {
            Atom::Char(ch) => buf.push(*ch),
            Atom::Break => {
                flush(&mut out, &mut buf);
                out.push(owpml::DrawOut::Break);
            }
            Atom::NoteRef(n) => {
                flush(&mut out, &mut buf);
                out.push(owpml::DrawOut::Note(n.body.clone()));
            }
            _ => {}
        }
    }
    flush(&mut out, &mut buf);
    out
}

/// A zero-width item whose paragraph went, as a run of its own: a marker
/// in its old run's shell, an `hp:t` start or mark in a run and `hp:t`, a
/// zero-width run as itself.
fn wrap_run(m: &Entry) -> Element {
    let el = fragment(&m.xml[0]);
    if el.is("hp:run") {
        return el.shell();
    }
    let mut r = m.xml.get(1).map_or_else(|| empty_run(0), |x| fragment(x));
    let el = if m.meta.aux.first().is_some_and(|a| a == "in-t") {
        let mut t = Element::new("hp:t");
        t.children.push(node(el));
        t
    } else {
        el
    };
    r.children = vec![node(el)];
    r
}

pub(crate) fn is_page_break(i: &Inline) -> bool {
    i.units.len() == 1 && i.units[0].atom == Atom::PageBreak
}
