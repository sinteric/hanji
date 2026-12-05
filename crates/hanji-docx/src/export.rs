//! Resolved model + placed entries → `word/document.xml` (a port of the
//! prototype's exporter).

use std::collections::{BTreeMap, HashMap};

use hanji_core::{Block, Entry, Kind, ListPlan, Path, StyleSet};
use hanji_format::styled::{self, StyleTable};
use hanji_format::{Atom, Cell, FormField, Inline, Key, Marks, Props, TablePlace};

use crate::control::Stored;
use crate::format::{self, Theme};

use crate::numbering::Numbering;
use crate::ooxml::*;
use crate::track::Track;
use crate::xml::{self, assemble, fragment, Element, Node};

/// The characters a shown text-box wrap covers.
fn drawing_body(p: &Inline, w: &Entry) -> String {
    let (s, e) = (w.start.unwrap_or(0), w.end.unwrap_or(0));
    p.units[s.min(p.units.len())..e.min(p.units.len())]
        .iter()
        .filter_map(|u| match &u.atom {
            Atom::Char(c) => Some(*c),
            _ => None,
        })
        .collect()
}

fn drawing_xml(p: &Inline, w: &Entry) -> String {
    let s = w.start.unwrap_or(0);
    if w.end == Some(s + 1) {
        if let Some(Atom::TextBox(ps)) = p.units.get(s).map(|u| &u.atom) {
            return crate::drawing::with_paras(&w.xml[0], ps);
        }
    }
    crate::drawing::with_body(&w.xml[0], &drawing_body(p, w))
}

/// What a run writes in place of its atoms: its drawings with text,
/// symbols and pictures, and the paragraph's path.
#[derive(Clone, Copy)]
struct Objects<'b, 'e> {
    drawings: &'b [&'e Entry],
    symbols: &'b [&'e Entry],
    pictures: &'b [&'e Entry],
    charts: &'b [&'e Entry],
    lines: &'b [&'e Entry],
    path: &'b [usize],
}

pub struct Exporter<'a> {
    styles: &'a StyleSet,
    by: HashMap<(Vec<usize>, Kind), Vec<&'a Entry>>,
    /// Field wraps that close in a different paragraph: end path → wrap.
    close_at: HashMap<Path, Vec<&'a Entry>>,
    /// Block content controls (`w:sdt` around paragraphs/tables).
    block_sdts: Vec<&'a Entry>,
    keep: HashMap<&'a str, &'a Entry>,
    tail: Vec<&'a Entry>,
    numbering: &'a Numbering,
    lists: HashMap<usize, ListPlan>,
    /// A tracked-change export (§10.2): what each unit, paragraph mark and
    /// row is against the imported revision.
    track: Option<&'a Track>,
    /// Formatting (§5.2), where the file shows it.
    fmt: Option<Fmt>,
    entries: &'a [Entry],
    /// The write's pictures, resolved against the package (§5.2).
    pictures: Option<&'a crate::picture::Plan<'a>>,
    wrote_math: std::cell::Cell<bool>,
}

/// What export writes formatting against: the theme, and each paragraph
/// style's values as the text's style section says.
pub struct Fmt {
    pub theme: Theme,
    pub values: HashMap<String, Props>,
    default: Props,
}

impl Fmt {
    pub fn new(styles: &StyleSet, theme: Theme) -> Fmt {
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
            theme,
            values,
            default: table.default_values(),
        }
    }

    fn of(&self, style: &str) -> &Props {
        self.values.get(style).unwrap_or(&self.default)
    }
}

fn el(name: &str) -> Element {
    Element::new(name)
}

fn node(e: Element) -> Node {
    Node::El(e)
}

fn untracked(name: &str) -> String {
    format!(
        "the content control {name:?}'s value cannot be a tracked change; export without tracked_changes"
    )
}

fn sdt_content_mut(sdt: &mut Element) -> &mut Element {
    if sdt.child("w:sdtContent").is_none() {
        sdt.children.push(node(el("w:sdtContent")));
    }
    sdt.child_mut("w:sdtContent").unwrap()
}

/// Runs and markers gathered as children of `w:sdt` go into `sdtContent`.
fn nest_sdt_content(sdt: &mut Element) {
    let mut extra = vec![];
    sdt.children.retain(|n| match n {
        Node::El(e) if e.is("w:sdtPr") || e.is("w:sdtEndPr") || e.is("w:sdtContent") => true,
        _ => {
            extra.push(n.clone());
            false
        }
    });
    if extra.is_empty() {
        return;
    }
    sdt_content_mut(sdt).children.extend(extra);
}

fn push_body_node(stack: &mut [(u64, Element)], out: &mut Vec<Node>, n: Node) {
    if let Some((_, sdt)) = stack.last_mut() {
        sdt_content_mut(sdt).children.push(n);
    } else {
        out.push(n);
    }
}

impl<'a> Exporter<'a> {
    pub fn new(
        styles: &'a StyleSet,
        entries: &'a [Entry],
        numbering: &'a Numbering,
        lists: HashMap<usize, ListPlan>,
    ) -> Self {
        let mut ex = Exporter {
            styles,
            by: HashMap::new(),
            close_at: HashMap::new(),
            block_sdts: vec![],
            keep: HashMap::new(),
            tail: vec![],
            numbering,
            lists,
            track: None,
            fmt: None,
            entries,
            pictures: None,
            wrote_math: std::cell::Cell::new(false),
        };
        for e in entries {
            match e.kind {
                Kind::Tail => ex.tail.push(e),
                Kind::Keep | Kind::Bkeep => {
                    ex.keep.insert(e.meta.keep.as_ref().unwrap().id.as_str(), e);
                }
                _ if is_block_sdt(e) => ex.block_sdts.push(e),
                _ => {
                    if let Some(p) = &e.meta.end_path {
                        ex.close_at.entry(p.clone()).or_default().push(e);
                    }
                    ex.by.entry((e.path.clone(), e.kind)).or_default().push(e);
                }
            }
        }
        ex
    }

    /// Write the text's pictures as `plan` resolved them.
    pub fn pictures(mut self, plan: &'a crate::picture::Plan<'a>) -> Self {
        self.pictures = Some(plan);
        self
    }

    /// Write formatting (§5.2) against `fmt`.
    pub fn formatted(mut self, fmt: Fmt) -> Self {
        self.fmt = Some(fmt);
        self
    }

    /// Whether the text states the properties of the paragraph at `path`:
    /// it has text (in a tracked export, its paragraph in the current text).
    fn stated(&self, content: &Inline, path: &[usize]) -> bool {
        match self.track {
            Some(t) => t.stated.contains(path),
            None => styled::shows(content),
        }
    }

    /// The name of the style a paragraph at `path` is written in.
    fn style_at(&self, style: Option<&str>, path: &[usize]) -> String {
        match style {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => {
                let id = self
                    .at(path, Kind::Ppr)
                    .first()
                    .and_then(|e| e.meta.style.clone());
                let id = id.unwrap_or_else(|| self.styles.default_paragraph_id().to_string());
                self.styles
                    .paragraph_name(&id)
                    .unwrap_or(&self.styles.default_paragraph)
                    .to_string()
            }
        }
    }

    /// Write revisions as `track` says (a merged model of the imported and
    /// the current revision: see `track.rs`).
    pub(crate) fn tracked(mut self, track: &'a Track) -> Self {
        self.track = Some(track);
        self
    }

    fn at(&self, path: &[usize], kind: Kind) -> Vec<&'a Entry> {
        self.by
            .get(&(path.to_vec(), kind))
            .cloned()
            .unwrap_or_default()
    }

    fn keep_entry(&self, id: &str) -> Result<&'a Entry, String> {
        self.keep
            .get(id)
            .copied()
            .ok_or_else(|| format!("placeholder {id} has no remainder entry"))
    }

    /// The body's children.
    pub fn body(&self, blocks: &[Block]) -> Result<Vec<Node>, String> {
        let n = blocks.len();
        let mut opens: HashMap<usize, Vec<&Entry>> = HashMap::new();
        let mut closes: HashMap<usize, Vec<&Entry>> = HashMap::new();
        for e in &self.block_sdts {
            let a = e
                .path
                .first()
                .copied()
                .unwrap_or(0)
                .min(n.saturating_sub(1));
            let b = e
                .meta
                .end_path
                .as_ref()
                .and_then(|p| p.first().copied())
                .unwrap_or(a)
                .min(n.saturating_sub(1));
            if n == 0 {
                continue;
            }
            opens.entry(a).or_default().push(e);
            closes.entry(b).or_default().push(e);
        }
        for v in opens.values_mut() {
            v.sort_by_key(|e| {
                let a = e.path.first().copied().unwrap_or(0);
                let b = e
                    .meta
                    .end_path
                    .as_ref()
                    .and_then(|p| p.first().copied())
                    .unwrap_or(a);
                (std::cmp::Reverse(b.saturating_sub(a)), e.seq)
            });
        }
        for v in closes.values_mut() {
            v.sort_by_key(|e| {
                let a = e.path.first().copied().unwrap_or(0);
                let b = e
                    .meta
                    .end_path
                    .as_ref()
                    .and_then(|p| p.first().copied())
                    .unwrap_or(a);
                (b.saturating_sub(a), e.meta.seq_close)
            });
        }
        let mut stack: Vec<(u64, Element)> = vec![];
        let mut out = vec![];
        for (bi, b) in blocks.iter().enumerate() {
            let mut holder = el("x");
            self.bmarkers(&mut holder, &[bi]);
            for n in holder.children {
                push_body_node(&mut stack, &mut out, n);
            }
            for w in opens.get(&bi).into_iter().flatten() {
                let mut shell = fragment(&w.xml[0]);
                self.control_block(&mut shell, blocks, bi)?;
                stack.push((w.id, shell));
            }
            match b {
                Block::Para(p) => {
                    let style = (!p.style.is_empty()).then_some(p.style.as_str());
                    let props = self.stated(&p.content, &[bi]).then_some(&p.props);
                    let mut pel = self.para(&p.content, style, &[bi], props)?;
                    if let Some(plan) = self.lists.get(&bi) {
                        self.apply_list(&mut pel, *plan, bi);
                    }
                    if let Some(t) = self.track {
                        t.mark(&mut pel, &[bi])?;
                    }
                    push_body_node(&mut stack, &mut out, node(pel));
                }
                Block::Table(t) => {
                    push_body_node(&mut stack, &mut out, node(self.table(t, bi)?));
                }
                Block::Keep(id) => {
                    for x in &self.keep_entry(id)?.xml {
                        push_body_node(&mut stack, &mut out, node(fragment(x)));
                    }
                }
                Block::Head(_) => return Err("a Document has no slides, slots or shapes".into()),
                _ => {}
            }
            for w in closes.get(&bi).into_iter().flatten() {
                if stack.last().is_none_or(|s| s.0 != w.id) {
                    return Err("a content control closes before it opens".into());
                }
                let (_, mut sdt) = stack.pop().unwrap();
                for x in &w.meta.aux {
                    sdt_content_mut(&mut sdt).children.push(node(fragment(x)));
                }
                push_body_node(&mut stack, &mut out, node(sdt));
            }
        }
        if !stack.is_empty() {
            return Err("a content control is not closed".into());
        }
        let mut tail = self.tail.clone();
        tail.sort_by_key(|e| e.seq);
        for e in tail {
            out.push(node(fragment(&e.xml[0])));
        }
        Ok(out)
    }

    fn control_block(
        &self,
        shell: &mut Element,
        blocks: &[Block],
        bi: usize,
    ) -> Result<(), String> {
        let Some(pr) = shell.child("w:sdtPr") else {
            return Ok(());
        };
        if !crate::control::is_field_pr(pr) {
            return Ok(());
        }
        let stored = self
            .at(&[bi], Kind::Wrap)
            .into_iter()
            .filter(|e| e.start == Some(0))
            .filter_map(Stored::of)
            .find(|s| s.block_pr() == Some(pr));
        let new = match blocks.get(bi) {
            Some(Block::Para(p)) if p.content.units.len() == 1 => match &p.content.units[0].atom {
                Atom::Field(f) => Some(f),
                _ => None,
            },
            _ => None,
        };
        let name = pr
            .child("w:alias")
            .and_then(|a| a.get("w:val"))
            .unwrap_or_default();
        let (Some(stored), Some(new)) = (stored, new) else {
            return Err(match new {
                Some(f) if f.name != name => format!(
                    "the content control {name:?} keeps its name, type, format and options as the file gives them; only its value is written"
                ),
                _ => format!(
                    "the content control {name:?} is its paragraph's only content: keep its <field> alone on its line, or delete the line to delete the control"
                ),
            });
        };
        if let Some(w) = stored.write(new)? {
            if self.track.is_some() {
                return Err(untracked(&new.name));
            }
            for n in &mut shell.children {
                if matches!(n, Node::El(e) if e.is("w:sdtPr")) {
                    *n = Node::El(w.pr.clone());
                }
            }
        }
        Ok(())
    }

    fn control_field(
        &self,
        k: &Entry,
        new: &FormField,
        path: &[usize],
    ) -> Result<Vec<Element>, String> {
        let stored = Stored::of(k).ok_or("a stored content control no longer reads as one")?;
        let written = stored.write(new)?;
        if self.track.is_some() && written.is_some() {
            return Err(untracked(&new.name));
        }
        match (&stored, written) {
            (Stored::Inline(sdt), Some(w)) => Ok(vec![w.sdt(sdt)]),
            (Stored::Inline(_), None) => Ok(vec![fragment(&k.xml[0])]),
            (Stored::Block { pr, .. }, w) => {
                let inside = path.len() == 1
                    && self.block_sdts.iter().any(|b| {
                        b.path == path && fragment(&b.xml[0]).child("w:sdtPr") == Some(pr)
                    });
                if !inside {
                    return Err(format!(
                        "the content control {:?} wraps its own paragraph: its <field> cannot move out of it",
                        new.name
                    ));
                }
                Ok(match w {
                    Some(w) => w.parts,
                    None => k.xml[1..].iter().map(|x| fragment(x)).collect(),
                })
            }
        }
    }

    // ------------------------------------------------------------ paragraph

    /// `w:p` with its properties. `style: None` (a table cell) keeps the
    /// style the remainder has.
    fn ppr(
        &self,
        style: Option<&str>,
        path: &[usize],
        props: Option<&Props>,
    ) -> Result<Element, String> {
        let mut pel = self.ppr_style(style, path)?;
        let (Some(f), Some(want)) = (&self.fmt, props) else {
            return Ok(pel);
        };
        // A paragraph that had no text keeps what it had until the text says.
        if want.is_empty()
            && self
                .at(path, Kind::Ppr)
                .first()
                .is_some_and(|e| e.meta.unshown)
        {
            return Ok(pel);
        }
        let base = f.of(&self.style_at(style, path)).clone();
        let size = base.get(Key::Size).and_then(|v| v.length()).unwrap_or(1000);
        let stored = pel
            .child("w:pPr")
            .map(|x| format::ppr_props(x, size))
            .unwrap_or_default();
        let shown = stored.only(&styled::PARA_OWN).diff(&base);
        if shown == *want {
            return Ok(pel);
        }
        if pel.child("w:pPr").is_none() {
            pel.children.insert(0, node(el("w:pPr")));
        }
        let ppr = pel.child_mut("w:pPr").unwrap();
        format::apply(ppr, &shown, want, format::set_ppr, &f.theme)?;
        if ppr.children.is_empty() && ppr.attrs.is_empty() {
            remove_child(&mut pel, "w:pPr");
        }
        Ok(pel)
    }

    fn ppr_style(&self, style: Option<&str>, path: &[usize]) -> Result<Element, String> {
        let pp = self.at(path, Kind::Ppr);
        let want_id = match style {
            Some(s) => Some(
                self.styles
                    .paragraph_id(s)
                    .ok_or_else(|| format!("unknown paragraph style {s:?}"))?
                    .to_string(),
            ),
            None => None,
        };
        let default_id = self.styles.default_paragraph_id().to_string();
        let (mut pel, mut ppr) = match pp.first() {
            Some(e) => {
                let mut ppr = e.xml.get(1).map(|x| fragment(x));
                let old = e.meta.style.clone().unwrap_or_else(|| default_id.clone());
                if let Some(want) = want_id.filter(|w| *w != old) {
                    let mut x = ppr.take().unwrap_or_else(|| el("w:pPr"));
                    remove_child(&mut x, "w:pStyle");
                    if want != default_id {
                        x.children
                            .insert(0, node(el("w:pStyle").with_attr("w:val", &want)));
                    }
                    ppr = Some(x);
                }
                (fragment(&e.xml[0]), ppr)
            }
            None => {
                let ppr = want_id.filter(|w| *w != default_id).map(|w| {
                    let mut x = el("w:pPr");
                    x.children.push(node(el("w:pStyle").with_attr("w:val", &w)));
                    x
                });
                (el("w:p"), ppr)
            }
        };
        if let Some(x) = ppr.take() {
            pel.children.push(node(x));
        }
        Ok(pel)
    }

    /// Writes a paragraph's numbering (`w:numPr`) as planned.
    fn apply_list(&self, pel: &mut Element, plan: ListPlan, bi: usize) {
        if plan == ListPlan::Keep {
            return;
        }
        if pel.child("w:pPr").is_none() {
            let mut ppr = el("w:pPr");
            // A new item: Word's own list paragraph style, where the file has
            // it (where the text shows formatting, it names the item's style).
            let new = self.at(&[bi], Kind::Ppr).is_empty() && !self.styles.formatting;
            if let (Some(s), true) = (&self.numbering.list_paragraph, new) {
                ppr.children
                    .push(node(el("w:pStyle").with_attr("w:val", s)));
            }
            pel.children.insert(0, node(ppr));
        }
        let ppr = pel.child_mut("w:pPr").unwrap();
        remove_child(ppr, "w:numPr");
        let num_pr = |num: u32, ilvl: Option<u32>| {
            let mut np = el("w:numPr");
            if let Some(l) = ilvl {
                np.children
                    .push(node(el("w:ilvl").with_attr("w:val", &l.to_string())));
            }
            np.children
                .push(node(el("w:numId").with_attr("w:val", &num.to_string())));
            np
        };
        match plan {
            ListPlan::Set { num, ilvl } => insert_ordered(ppr, num_pr(num, Some(ilvl)), PPR_ORDER),
            ListPlan::Strip => {
                // Numbering the paragraph style still gives is switched off.
                let sid = ppr.child("w:pStyle").and_then(|s| s.get("w:val"));
                let sid = sid.unwrap_or_else(|| self.styles.default_paragraph_id().to_string());
                if self.numbering.of_style(&sid).is_some() {
                    insert_ordered(ppr, num_pr(0, None), PPR_ORDER);
                }
                if ppr.children.is_empty() && ppr.attrs.is_empty() {
                    remove_child(pel, "w:pPr");
                }
            }
            ListPlan::Keep => {}
            _ => {}
        }
    }

    fn para(
        &self,
        p: &Inline,
        style: Option<&str>,
        path: &[usize],
        props: Option<&Props>,
    ) -> Result<Element, String> {
        let mut pel = self.ppr(style, path, props)?;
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
        // at a mark's edge, a page break) keeps what its run had.
        let revs = self.track.and_then(|t| t.units.get(path));
        if revs.is_some_and(|r| r.len() != n) {
            return Err(format!(
                "the tracked model of paragraph {path:?} does not match its text"
            ));
        }
        let eff = match revs {
            Some(r) => r.iter().map(|u| u.eff).collect(),
            None => p.written_marks(&|c| owner[c].map_or(Marks::NONE, |o| o.meta.marks)),
        };
        let mut pkeep: BTreeMap<usize, &Entry> = BTreeMap::new();
        for (c, u) in p.units.iter().enumerate() {
            if let Atom::Keep(k) = &u.atom {
                let ke = self.keep_entry(&k.id)?;
                if ke.meta.run.is_none() {
                    pkeep.insert(c, ke);
                }
            }
        }
        let markers = self.at(path, Kind::Marker);
        let wraps = self.at(path, Kind::Wrap);
        let drawings: Vec<&Entry> = wraps
            .iter()
            .copied()
            .filter(|e| is_drawing(e) && e.meta.run.is_some())
            .collect();
        let symbols: Vec<&Entry> = wraps
            .iter()
            .copied()
            .filter(|e| is_symbol(e) && e.meta.run.is_some())
            .collect();
        let pictures: Vec<&Entry> = wraps.iter().copied().filter(|e| is_picture(e)).collect();
        let charts: Vec<&Entry> = wraps.iter().copied().filter(|e| is_chart(e)).collect();
        let lines: Vec<&Entry> = wraps.iter().copied().filter(|e| is_line(e)).collect();
        let maths: BTreeMap<usize, Option<&Entry>> = p
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| matches!(u.atom, Atom::Math(_)))
            .map(|(c, _)| {
                let w = wraps
                    .iter()
                    .copied()
                    .find(|w| crate::math::is_math(w) && w.start == Some(c));
                (c, w)
            })
            .collect();
        if wraps.iter().any(|w| {
            is_drawing(w)
                && maths
                    .keys()
                    .any(|c| w.start.is_some_and(|s| s <= *c) && w.end.is_some_and(|e| *c < e))
        }) {
            return Err(
                "an equation cannot be written inside a text box: write it in a paragraph of the body".into(),
            );
        }
        for w in &wraps {
            if is_comment(w) || is_revision(w) || is_note(w) || is_form_field(w) {
                pkeep.insert(w.start.unwrap(), w);
            }
            if is_drawing(w) && w.meta.run.is_none() {
                let (s, e) = (w.start.unwrap(), w.end.unwrap());
                for c in s..e.min(n) {
                    pkeep.insert(c, w);
                }
            }
        }
        let closing = self.close_at.get(path).cloned().unwrap_or_default();
        let mut bounds: std::collections::HashSet<usize> =
            markers.iter().map(|m| m.start.unwrap()).collect();
        bounds.extend(zruns.iter().map(|z| z.start.unwrap()));
        for w in &wraps {
            if is_drawing(w)
                || is_symbol(w)
                || is_picture(w)
                || is_chart(w)
                || is_line(w)
                || crate::math::is_math(w)
            {
                continue;
            }
            bounds.insert(w.start.unwrap());
            if w.meta.end_path.is_none() {
                bounds.insert(w.end.unwrap());
            }
        }
        for w in &closing {
            bounds.insert(w.end.unwrap());
        }
        // Text properties as exported: a unit the text states none for (a
        // space, an atom) takes what the rest of its run takes when that
        // agrees (it keeps what its run had when the run has nothing else);
        // a new one takes its neighbours' when they agree.
        let text_base = self
            .fmt
            .as_ref()
            .map(|f| f.of(&self.style_at(style, path)).only(&Key::TEXT));
        let stored = |o: &Entry| -> Props {
            let (Some(f), Some(b)) = (&self.fmt, &text_base) else {
                return Props::new();
            };
            o.xml
                .get(1)
                .map(|x| {
                    format::rpr_props(&fragment(x), &f.theme)
                        .only(&Key::TEXT)
                        .diff(b)
                })
                .unwrap_or_default()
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
                                (Some(a), Some(b)) if a == b => a.clone(),
                                (Some(a), _) | (None, Some(a)) => a.clone(),
                                _ => Props::new(),
                            }
                        }
                    })
                    .collect()
            }
        };
        let key = |c: usize| {
            (
                owner[c].map(|o| o.id),
                eff[c],
                revs.map(|r| (r[c].st, &r[c].old_rpr)),
                &want[c],
            )
        };
        let mut segs: Vec<(usize, usize, Option<&Entry>)> = vec![];
        let mut c = 0;
        while c < n {
            if pkeep.contains_key(&c) || maths.contains_key(&c) {
                c += 1;
                continue;
            }
            let a = c;
            c += 1;
            while c < n
                && !pkeep.contains_key(&c)
                && !maths.contains_key(&c)
                && !bounds.contains(&c)
                && key(c) == key(a)
            {
                c += 1;
            }
            segs.push((a, c, owner[a]));
        }
        // Run-internal markers go into the segment of their own run when it still covers them.
        let mut rm_at: HashMap<Target, Vec<&Entry>> = HashMap::new();
        for m in self.at(path, Kind::Rmarker) {
            let s = m.start.unwrap();
            let own = |seg: &(usize, usize, Option<&Entry>)| seg.2.map(|o| o.id) == m.meta.run;
            let t = segs
                .iter()
                .position(|g| own(g) && g.0 <= s && s <= g.1)
                .or_else(|| segs.iter().position(|g| g.0 <= s && s < g.1))
                .or_else(|| (segs.last().is_some_and(|g| g.1 == s)).then(|| segs.len() - 1))
                .map(Target::Seg)
                .or_else(|| {
                    zruns
                        .iter()
                        .find(|z| Some(z.id) == m.meta.run)
                        .map(|z| Target::Zrun(z.id))
                });
            match t {
                Some(t) => rm_at.entry(t).or_default().push(m),
                None => {
                    return Err(format!(
                        "a run-internal marker at {path:?}:{s} has no run to live in"
                    ))
                }
            }
        }
        #[derive(Clone, Copy)]
        enum It<'b> {
            Open(&'b Entry),
            Close(&'b Entry),
            Marker(&'b Entry),
            Zrun(&'b Entry),
            Pkeep(&'b Entry),
            Math(usize),
            Seg(usize),
        }
        let mut items: Vec<(usize, u8, u64, It)> = vec![];
        for w in &wraps {
            if is_comment(w)
                || is_revision(w)
                || is_note(w)
                || is_drawing(w)
                || is_symbol(w)
                || is_picture(w)
                || is_chart(w)
                || is_line(w)
                || is_form_field(w)
                || crate::math::is_math(w)
            {
                continue;
            }
            items.push((w.start.unwrap(), 0, w.seq, It::Open(w)));
            if w.meta.end_path.is_none() {
                items.push((w.end.unwrap(), 0, w.meta.seq_close, It::Close(w)));
            }
        }
        for w in &closing {
            items.push((w.end.unwrap(), 0, w.meta.seq_close, It::Close(w)));
        }
        for m in &markers {
            items.push((m.start.unwrap(), 0, m.seq, It::Marker(m)));
        }
        for z in &zruns {
            items.push((z.start.unwrap(), 0, z.seq, It::Zrun(z)));
        }
        for (c, k) in &pkeep {
            items.push((*c, 1, k.seq, It::Pkeep(k)));
        }
        for (c, w) in &maths {
            items.push((*c, 1, w.map_or(u64::MAX, |w| w.seq), It::Math(*c)));
        }
        for (si, s) in segs.iter().enumerate() {
            items.push((s.0, 1, s.2.map_or(u64::MAX, |o| o.seq), It::Seg(si)));
        }
        items.sort_by_key(|t| (t.0, t.1, t.2));
        let mut stack: Vec<(Option<u64>, Element)> = vec![(None, std::mem::take(&mut pel))];
        for (at, _, _, it) in items {
            match it {
                // A complex field's parts are siblings of its result's runs:
                // they are gathered in a holder that closing unwraps.
                It::Open(w) if is_spanning_field(w) => {
                    let parent = &mut stack.last_mut().unwrap().1.children;
                    for x in &w.xml {
                        parent.push(node(fragment(x)));
                    }
                }
                It::Open(w) if is_field(w) => {
                    let mut holder = el("w:fldChar");
                    holder.children = w.xml.iter().map(|x| node(fragment(x))).collect();
                    stack.push((Some(w.id), holder));
                }
                It::Open(w) => stack.push((Some(w.id), fragment(&w.xml[0]))),
                It::Close(w) if is_spanning_field(w) => {
                    let parent = &mut stack.last_mut().unwrap().1.children;
                    for x in &w.meta.aux {
                        parent.push(node(fragment(x)));
                    }
                }
                It::Close(w) => {
                    if !stack.iter().any(|s| s.0 == Some(w.id)) {
                        return Err("a wrapper closes before it opens".into());
                    }
                    let (id, mut e) = stack.pop().unwrap();
                    if id != Some(w.id) {
                        return Err("wrappers are mis-nested".into());
                    }
                    let parent = &mut stack.last_mut().unwrap().1.children;
                    if is_field(w) {
                        e.children
                            .extend(w.meta.aux.iter().map(|x| node(fragment(x))));
                        parent.append(&mut e.children);
                    } else {
                        if is_inline_sdt(w) {
                            nest_sdt_content(&mut e);
                        }
                        parent.push(node(e));
                    }
                }
                It::Marker(m) => stack
                    .last_mut()
                    .unwrap()
                    .1
                    .children
                    .push(node(fragment(&m.xml[0]))),
                It::Pkeep(k) => {
                    if is_form_field(k) && Stored::of(k).is_some() {
                        let new = match p.units.get(k.start.unwrap()).map(|u| &u.atom) {
                            Some(Atom::Field(f)) => f,
                            _ => return Err("a content control is missing from the text".into()),
                        };
                        for x in self.control_field(k, new, path)? {
                            stack.last_mut().unwrap().1.children.push(node(x));
                        }
                    } else if is_form_field(k) {
                        let new = match p.units.get(k.start.unwrap()).map(|u| &u.atom) {
                            Some(Atom::Field(f)) => f,
                            _ => return Err("a form field is missing from the text".into()),
                        };
                        let old = crate::form::read(
                            &k.xml
                                .iter()
                                .map(|x| fragment(x))
                                .collect::<Vec<_>>()
                                .iter()
                                .collect::<Vec<_>>(),
                        )
                        .ok_or("a stored form field no longer reads as one")?;
                        if self.track.is_some() && old != **new {
                            return Err(format!(
                                "the form field {:?}'s value cannot be a tracked change; export without tracked_changes",
                                new.name
                            ));
                        }
                        for x in crate::form::write(&k.xml, &old, new)? {
                            stack
                                .last_mut()
                                .unwrap()
                                .1
                                .children
                                .push(node(fragment(&x)));
                        }
                    } else if is_revision(k) {
                        let body = match p.units.get(k.start.unwrap()).map(|u| &u.atom) {
                            Some(Atom::Ins(s) | Atom::Del(s)) => s.as_str(),
                            _ => return Err("a tracked change is missing from the text".into()),
                        };
                        let x = crate::revision::with_body(&k.xml[0], body);
                        stack
                            .last_mut()
                            .unwrap()
                            .1
                            .children
                            .push(node(fragment(&x)));
                    } else if is_drawing(k) {
                        if k.start != Some(at) {
                            continue;
                        }
                        let x = drawing_xml(p, k);
                        stack
                            .last_mut()
                            .unwrap()
                            .1
                            .children
                            .push(node(fragment(&x)));
                    } else {
                        for x in &k.xml {
                            stack.last_mut().unwrap().1.children.push(node(fragment(x)));
                        }
                    }
                }
                It::Math(c) => {
                    let Some(Atom::Math(body)) = p.units.get(c).map(|u| &u.atom) else {
                        return Err("an equation is missing from the text".into());
                    };
                    let live = match revs {
                        Some(r) => r.iter().filter(|u| u.st != crate::track::St::Del).count(),
                        None => n,
                    };
                    let x = self.equation(body, live == 1, maths.get(&c).copied().flatten())?;
                    stack.last_mut().unwrap().1.children.push(node(x));
                }
                It::Zrun(z) => {
                    let mut r = assemble(&z.xml);
                    for m in rm_at.get(&Target::Zrun(z.id)).into_iter().flatten() {
                        r.children.push(node(fragment(&m.xml[0])));
                    }
                    // Its own empty `w:t`s (a run with text is never zero-width).
                    for t in z.meta.aux.iter().map(|x| fragment(x)) {
                        if t.text_of(&["w:t"]).is_empty() {
                            r.children.push(node(t));
                        }
                    }
                    stack.last_mut().unwrap().1.children.push(node(r));
                }
                It::Seg(si) => {
                    let mut r = self.run_el(
                        p,
                        &eff,
                        segs[si],
                        rm_at
                            .get(&Target::Seg(si))
                            .map(Vec::as_slice)
                            .unwrap_or(&[]),
                        &Objects {
                            drawings: &drawings,
                            symbols: &symbols,
                            pictures: &pictures,
                            charts: &charts,
                            lines: &lines,
                            path,
                        },
                    )?;
                    if let Some(f) = &self.fmt {
                        let (a, _, own) = segs[si];
                        let shown = own.map(stored).unwrap_or_default();
                        if shown != want[a] {
                            if r.child("w:rPr").is_none() {
                                r.children.insert(0, node(el("w:rPr")));
                            }
                            let rpr = r.child_mut("w:rPr").unwrap();
                            format::apply(rpr, &shown, &want[a], format::set_rpr, &f.theme)?;
                            if rpr.children.is_empty() && rpr.attrs.is_empty() {
                                remove_child(&mut r, "w:rPr");
                            }
                        }
                    }
                    if let (Some(t), Some(revs)) = (self.track, revs) {
                        r = t.run(r, &revs[segs[si].0]);
                    }
                    stack.last_mut().unwrap().1.children.push(node(r));
                }
            }
        }
        if stack.len() != 1 {
            return Err("a wrapper is not closed".into());
        }
        Ok(stack.pop().unwrap().1)
    }

    pub(crate) fn wrote_math(&self) -> bool {
        self.wrote_math.get()
    }

    fn equation(&self, body: &str, display: bool, wrap: Option<&Entry>) -> Result<Element, String> {
        let why = |e: String| {
            format!(
                "the equation ${}$ cannot be written to Word: {e}",
                hanji_package::clip(body, 40)
            )
        };
        crate::math::check(body).map_err(why)?;
        let stored = wrap.map(|w| (fragment(&w.xml[0]), crate::math::shown_display(w)));
        if let Some((s, was)) = &stored {
            if crate::math::same(s, body) && *was == display {
                return Ok(s.clone());
            }
        }
        if self.track.is_some() {
            return Err(
                "the edit changes an equation, which cannot be a tracked change; export without tracked_changes"
                    .into(),
            );
        }
        let look = stored
            .as_ref()
            .map_or_else(crate::math::Look::word, |(s, _)| crate::math::Look::of(s));
        self.wrote_math.set(true);
        crate::math::omml(body, display, &look).map_err(why)
    }

    fn run_el(
        &self,
        p: &Inline,
        eff: &[Marks],
        seg: (usize, usize, Option<&Entry>),
        rmarkers: &[&Entry],
        objs: &Objects<'_, '_>,
    ) -> Result<Element, String> {
        let Objects {
            drawings,
            symbols,
            pictures,
            charts,
            lines,
            path,
        } = *objs;
        let (a, b, own) = seg;
        let (mut r, mut rpr, t_attrs): (Element, Option<Element>, Vec<Element>) = match own {
            Some(o) => (
                fragment(&o.xml[0]),
                o.xml.get(1).map(|x| fragment(x)),
                o.meta.aux.iter().map(|x| fragment(x)).collect(),
            ),
            None => (el("w:r"), None, vec![]),
        };
        if let Some(x) = with_marks(rpr.take(), eff[a]) {
            r.children.push(node(x));
        }
        let mut rm: BTreeMap<usize, Vec<&Entry>> = BTreeMap::new();
        for m in rmarkers {
            rm.entry(m.start.unwrap()).or_default().push(m);
        }
        for v in rm.values_mut() {
            v.sort_by_key(|e| e.seq);
        }
        let mut buf = String::new();
        let mut tcount = 0;
        let flush = |buf: &mut String, r: &mut Element, tcount: &mut usize| {
            if buf.is_empty() {
                return;
            }
            let (mut t, orig) = match t_attrs.get(*tcount).or(t_attrs.last()) {
                Some(x) => (
                    x.shell(),
                    (*tcount < t_attrs.len()).then(|| x.text_of(&["w:t"])),
                ),
                None => (el("w:t"), None),
            };
            // A w:t keeps its attributes as they were; changed text that needs it gets preserve.
            let needs = buf.trim() != buf || buf.contains("  ");
            if orig.as_deref() != Some(buf.as_str()) && needs && t.attr("xml:space").is_none() {
                t.set("xml:space", "preserve");
            }
            t.children = vec![Node::Text(xml::escape_text(buf))];
            r.children.push(node(t));
            *tcount += 1;
            buf.clear();
        };
        for c in a..b {
            if let Some(w) = drawings
                .iter()
                .copied()
                .find(|e| e.start.is_some_and(|s| s <= c) && e.end.is_some_and(|en| c < en))
            {
                if Some(c) == w.start {
                    flush(&mut buf, &mut r, &mut tcount);
                    let x = drawing_xml(p, w);
                    r.children.push(node(fragment(&x)));
                }
                continue;
            }
            if let Some(w) = symbols
                .iter()
                .copied()
                .find(|e| e.start.is_some_and(|s| s <= c) && e.end.is_some_and(|en| c < en))
            {
                if Some(c) == w.start {
                    let body = drawing_body(p, w);
                    match crate::symbol::with_body(&w.xml[0], &body) {
                        Some(x) => {
                            flush(&mut buf, &mut r, &mut tcount);
                            r.children.push(node(fragment(&x)));
                        }
                        None => buf.push_str(&body),
                    }
                }
                continue;
            }
            for m in rm.get(&c).into_iter().flatten() {
                flush(&mut buf, &mut r, &mut tcount);
                r.children.push(node(fragment(&m.xml[0])));
            }
            match &p.units[c].atom {
                Atom::Char('\t') => {
                    flush(&mut buf, &mut r, &mut tcount);
                    r.children.push(node(el("w:tab")));
                }
                Atom::Char(ch) => buf.push(*ch),
                Atom::Break => {
                    flush(&mut buf, &mut r, &mut tcount);
                    r.children.push(node(el("w:br")));
                }
                Atom::PageBreak => {
                    flush(&mut buf, &mut r, &mut tcount);
                    r.children
                        .push(node(el("w:br").with_attr("w:type", "page")));
                }
                Atom::ColumnBreak => {
                    flush(&mut buf, &mut r, &mut tcount);
                    r.children
                        .push(node(el("w:br").with_attr("w:type", "column")));
                }
                Atom::Keep(k) => {
                    flush(&mut buf, &mut r, &mut tcount);
                    for x in &self.keep_entry(&k.id)?.xml {
                        r.children.push(node(fragment(x)));
                    }
                }
                Atom::Comment(_) => {
                    return Err("a <comment> that was not in the file cannot be created".into())
                }
                Atom::TextBox(_) => return Err(crate::drawing::NO_NEW_TEXTBOX.into()),
                Atom::Ins(_) | Atom::Del(_) => {
                    return Err(
                        "an <ins> or <del> that was not in the file cannot be created".into(),
                    )
                }
                Atom::NoteRef(_) => {
                    return Err("a footnote that was not in the file cannot be created".into())
                }
                Atom::Math(_) => return Err("an equation is written outside a run".into()),
                Atom::Field(f) => {
                    return Err(format!(
                        "<field name=\"{}\"> is not a form field of this file: form fields come from the file, and only their values change",
                        f.name
                    ))
                }
                Atom::Picture(pic) => {
                    flush(&mut buf, &mut r, &mut tcount);
                    let plan = self
                        .pictures
                        .ok_or_else(|| "pictures are written with their plan".to_string())?;
                    let x = match pictures.iter().find(|w| w.start == Some(c)) {
                        Some(w) => plan.apply(&w.xml[0], pic)?,
                        None => plan
                            .new_drawing(pic, crate::picture::room(self.entries, &path.to_vec()))?,
                    };
                    r.children.push(node(fragment(&x)));
                }
                Atom::Line => {
                    flush(&mut buf, &mut r, &mut tcount);
                    let w = lines.iter().find(|w| w.start == Some(c)).ok_or(
                        "a line cannot be added in a document; hanji can keep, move or delete the file's own lines",
                    )?;
                    r.children.push(node(fragment(&w.xml[0])));
                }
                Atom::Chart(ch) => {
                    flush(&mut buf, &mut r, &mut tcount);
                    let plan = self
                        .pictures
                        .ok_or_else(|| "charts are written with their plan".to_string())?;
                    let x = match charts.iter().find(|w| w.start == Some(c)) {
                        Some(w) => plan.apply_chart(&w.xml[0], ch)?,
                        None => plan.new_chart(ch)?,
                    };
                    r.children.push(node(fragment(&x)));
                }
                &_ => {}
            }
        }
        flush(&mut buf, &mut r, &mut tcount);
        for m in rm.get(&b).into_iter().flatten() {
            r.children.push(node(fragment(&m.xml[0])));
        }
        Ok(r)
    }

    // ------------------------------------------------------------ table

    fn table(&self, t: &hanji_core::Table, bi: usize) -> Result<Element, String> {
        let te = self.at(&[bi], Kind::Tbl);
        let mut tbl = match te.first() {
            Some(e) => {
                let mut tbl = assemble(&e.xml);
                let old = e
                    .meta
                    .style
                    .as_deref()
                    .and_then(|id| self.styles.table_style_name(id));
                if old != t.style {
                    self.set_table_style(&mut tbl, t.style.as_deref())?;
                }
                tbl
            }
            None => {
                let mut tbl = el("w:tbl");
                let mut pr = el("w:tblPr");
                pr.children.push(node(
                    el("w:tblW")
                        .with_attr("w:w", "0")
                        .with_attr("w:type", "auto"),
                ));
                tbl.children.push(node(pr));
                let mut grid = el("w:tblGrid");
                for _ in &t.rows[0] {
                    grid.children
                        .push(node(el("w:gridCol").with_attr("w:w", "2000")));
                }
                tbl.children.push(node(grid));
                self.set_table_style(&mut tbl, t.style.as_deref())?;
                tbl
            }
        };
        self.set_table_place(&mut tbl, &t.place);
        for (ri, row) in t.rows.iter().enumerate() {
            self.bmarkers(&mut tbl, &[bi, ri]);
            let mut tr = self
                .at(&[bi, ri], Kind::Tr)
                .first()
                .map_or_else(|| el("w:tr"), |e| assemble(&e.xml));
            let mut ci = 0;
            while ci < row.len() {
                let cell = &row[ci];
                if *cell == Cell::Left {
                    return Err(format!("row {}: || with no cell to its left", ri + 1));
                }
                let mut span = 1;
                while ci + span < row.len() && row[ci + span] == Cell::Left {
                    span += 1;
                }
                let path = [bi, ri, ci];
                self.bmarkers(&mut tr, &path);
                let (mut tc, tcpr, cell_sdt) = match self.at(&path, Kind::Tc).first() {
                    Some(e) => {
                        let sdt = (e.meta.tag == "w:sdt/cell")
                            .then(|| e.xml.last().map(|x| fragment(x)))
                            .flatten();
                        let tcpr = match (e.meta.tag.as_str(), e.xml.len()) {
                            ("w:sdt/cell", 3) => Some(fragment(&e.xml[1])),
                            ("w:sdt/cell", _) => None,
                            (_, n) if n >= 2 => Some(fragment(&e.xml[1])),
                            _ => None,
                        };
                        (fragment(&e.xml[0]), tcpr, sdt)
                    }
                    None => (el("w:tc"), None, None),
                };
                let below_up = t.rows.get(ri + 1).and_then(|r| r.get(ci)) == Some(&Cell::Up);
                let mut tcpr = merge_props(tcpr, span, *cell == Cell::Up, below_up);
                if let (Some(f), Cell::Text(_)) = (&self.fmt, cell) {
                    let shown = tcpr
                        .as_ref()
                        .map(format::tcpr_props)
                        .unwrap_or_default()
                        .diff(&styled::box_default());
                    let want = t
                        .boxes
                        .get(ri)
                        .and_then(|r| r.get(ci))
                        .cloned()
                        .unwrap_or_default();
                    if shown != want {
                        let mut x = tcpr.take().unwrap_or_else(|| el("w:tcPr"));
                        format::apply(&mut x, &shown, &want, format::set_tcpr, &f.theme)?;
                        tcpr = (!x.children.is_empty() || !x.attrs.is_empty()).then_some(x);
                    }
                }
                if let Some(x) = tcpr {
                    tc.children.push(node(x));
                }
                let n_paras = match cell {
                    Cell::Text(ps) => {
                        for (k, p) in ps.iter().enumerate() {
                            self.bmarkers(&mut tc, &[bi, ri, ci, k]);
                            let style =
                                p.style.as_deref().unwrap_or(&self.styles.default_paragraph);
                            let props = self
                                .stated(&p.content, &[bi, ri, ci, k])
                                .then_some(&p.props);
                            let mut pel =
                                self.para(&p.content, Some(style), &[bi, ri, ci, k], props)?;
                            if let Some(t) = self.track {
                                t.mark(&mut pel, &[bi, ri, ci, k])?;
                            }
                            tc.children.push(node(pel));
                        }
                        ps.len()
                    }
                    _ => {
                        // A covered cell keeps the paragraphs the remainder has.
                        let n = self
                            .by
                            .keys()
                            .filter(|(p, k)| *k == Kind::Ppr && p.len() == 4 && p[..3] == path)
                            .map(|(p, _)| p[3] + 1)
                            .max()
                            .unwrap_or(1);
                        for k in 0..n {
                            self.bmarkers(&mut tc, &[bi, ri, ci, k]);
                            tc.children.push(node(self.para(
                                &Inline::default(),
                                None,
                                &[bi, ri, ci, k],
                                None,
                            )?));
                        }
                        n
                    }
                };
                self.bmarkers(&mut tc, &[bi, ri, ci, n_paras]);
                let cell = if let Some(mut sdt) = cell_sdt {
                    sdt_content_mut(&mut sdt).children.push(node(tc));
                    sdt
                } else {
                    tc
                };
                tr.children.push(node(cell));
                ci += span;
            }
            self.bmarkers(&mut tr, &[bi, ri, row.len()]);
            if let Some(t) = self.track {
                t.row(&mut tr, &[bi, ri]);
            }
            tbl.children.push(node(tr));
        }
        self.bmarkers(&mut tbl, &[bi, t.rows.len()]);
        Ok(tbl)
    }

    /// Markers stored before the block, row, cell or cell paragraph at `path`.
    fn bmarkers(&self, parent: &mut Element, path: &[usize]) {
        let mut ms = self.at(path, Kind::Bmarker);
        ms.sort_by_key(|e| e.seq);
        for m in ms {
            parent.children.push(node(fragment(&m.xml[0])));
        }
    }

    /// Sets the table's own position (`w:jc`, `w:tblInd`) where the text's
    /// differs from what the stored `w:tblPr` shows; an unchanged one keeps
    /// its XML.
    fn set_table_place(&self, tbl: &mut Element, want: &TablePlace) {
        let shown = tbl
            .child("w:tblPr")
            .map(format::tblpr_place)
            .unwrap_or_default();
        if shown == *want {
            return;
        }
        if tbl.child("w:tblPr").is_none() {
            tbl.children.insert(0, node(el("w:tblPr")));
        }
        format::set_tblpr_place(tbl.child_mut("w:tblPr").unwrap(), want);
    }

    /// Sets the table style the text names; no name is the default table
    /// style, written out so that every application draws it.
    fn set_table_style(&self, tbl: &mut Element, style: Option<&str>) -> Result<(), String> {
        let id = match style.or(self.styles.default_table.as_deref()) {
            Some(s) => Some(
                self.styles
                    .table_id(s)
                    .ok_or_else(|| format!("unknown table style {s:?}"))?
                    .to_string(),
            ),
            None => None,
        };
        if tbl.child("w:tblPr").is_none() {
            tbl.children.insert(0, node(el("w:tblPr")));
        }
        let pr = tbl.child_mut("w:tblPr").unwrap();
        remove_child(pr, "w:tblStyle");
        if let Some(id) = id {
            pr.children
                .insert(0, node(el("w:tblStyle").with_attr("w:val", &id)));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Target {
    Seg(usize),
    Zrun(u64),
}

/// A run's properties with the marks the text states: `rpr` as stored, or
/// a new `w:rPr` when a mark needs one.
pub(crate) fn with_marks(rpr: Option<Element>, want: Marks) -> Option<Element> {
    let mut rpr = rpr.or_else(|| (!want.is_empty()).then(|| el("w:rPr")))?;
    set_flag(&mut rpr, "w:b", want.has(Marks::BOLD));
    set_flag(&mut rpr, "w:i", want.has(Marks::ITALIC));
    set_flag(&mut rpr, "w:strike", want.has(Marks::STRIKE));
    set_underline(&mut rpr, want.has(Marks::UNDERLINE));
    Some(rpr)
}

fn set_flag(rpr: &mut Element, name: &str, want: bool) {
    let cur = rpr.child(name);
    if on(cur) == want {
        return;
    }
    if cur.is_some() {
        remove_child(rpr, name);
    }
    if want {
        insert_ordered(rpr, el(name), RPR_ORDER);
    }
}

fn set_underline(rpr: &mut Element, want: bool) {
    let cur = rpr.child("w:u");
    if underline_on(cur) == want {
        return;
    }
    if cur.is_some() {
        remove_child(rpr, "w:u");
    }
    if want {
        insert_ordered(rpr, el("w:u").with_attr("w:val", "single"), RPR_ORDER);
    }
}

/// `gridSpan` and `vMerge` regenerated from the `||` / `^^` markers.
fn merge_props(tcpr: Option<Element>, span: usize, covered: bool, top: bool) -> Option<Element> {
    let cur_span = grid_span(tcpr.as_ref());
    let has_vm = tcpr.as_ref().is_some_and(|t| t.child("w:vMerge").is_some());
    let cur_v = has_vm.then(|| {
        if v_merged(tcpr.as_ref()) {
            "continue"
        } else {
            "restart"
        }
    });
    let want_v = if covered {
        Some("continue")
    } else if top {
        Some("restart")
    } else {
        None
    };
    if cur_span == span && cur_v == want_v {
        return tcpr;
    }
    let mut x = tcpr.unwrap_or_else(|| el("w:tcPr"));
    if cur_span != span {
        remove_child(&mut x, "w:gridSpan");
        if span > 1 {
            insert_ordered(
                &mut x,
                el("w:gridSpan").with_attr("w:val", &span.to_string()),
                TCPR_ORDER,
            );
        }
    }
    if cur_v != want_v {
        remove_child(&mut x, "w:vMerge");
        match want_v {
            Some("continue") => insert_ordered(&mut x, el("w:vMerge"), TCPR_ORDER),
            Some(_) => insert_ordered(
                &mut x,
                el("w:vMerge").with_attr("w:val", "restart"),
                TCPR_ORDER,
            ),
            None => {}
        }
    }
    Some(x)
}
