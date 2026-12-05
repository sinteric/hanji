//! Re-anchoring (§10.3, design C): block alignment, then per-paragraph and
//! document-level character mapping. Every entry comes out placed, removed
//! with its text (reported), or refused with a reason.

use std::collections::{HashMap, HashSet};

use hanji_format::{Atom, Cell, Inline};

use crate::diff::{self, Op, Tag};
use crate::model::{content_at, keys, paras, Block, Path};
use crate::remainder::{Entry, Kind};

#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)] // short-lived; one per entry
#[non_exhaustive]
pub enum Status {
    /// Placed; a run may land in several pieces `(path, start, end)`.
    Placed {
        entry: Entry,
        pieces: Vec<(Path, usize, usize)>,
    },
    /// Removed together with its text or block; reported.
    Removed(String),
    /// Refused: it cannot be placed without guessing.
    Refused(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub status: Status,
    /// Paragraph properties of a split or joined paragraph: no single right answer.
    pub lenient: bool,
}

impl From<Status> for Outcome {
    fn from(status: Status) -> Outcome {
        Outcome {
            status,
            lenient: false,
        }
    }
}

impl Outcome {
    pub fn placed(&self) -> Option<&Entry> {
        match &self.status {
            Status::Placed { entry, .. } => Some(entry),
            _ => None,
        }
    }
}

// ------------------------------------------------------------------ block alignment

fn cell_keys(cell: &Cell, out: &mut Vec<u32>) {
    match cell {
        Cell::Text(ps) => {
            for (k, p) in ps.iter().enumerate() {
                if k > 0 {
                    out.push(4);
                }
                out.extend(likeness(&p.content));
            }
        }
        Cell::Up => out.extend([0x5e, 0x5e]),
        Cell::Left => out.extend([0x7c, 0x7c]),
        _ => {}
    }
}

fn row_keys(row: &[Cell], out: &mut Vec<u32>) {
    for (c, cell) in row.iter().enumerate() {
        if c > 0 {
            out.push(2);
        }
        cell_keys(cell, out);
    }
}

/// A paragraph's keys for how alike two blocks are: a picture counts as a
/// picture whatever its image, so a paragraph whose image changed is still
/// that paragraph.
fn likeness(i: &Inline) -> Vec<u32> {
    i.units
        .iter()
        .map(|u| match &u.atom {
            Atom::Picture(_) => 0x0011_0000,
            a => crate::model::key(a),
        })
        .collect()
}

fn content(b: &Block) -> Vec<u32> {
    match b {
        Block::Para(p) => likeness(&p.content),
        Block::Table(t) => {
            let mut out = vec![];
            for (r, row) in t.rows.iter().enumerate() {
                if r > 0 {
                    out.push(1);
                }
                row_keys(row, &mut out);
            }
            out
        }
        Block::Keep(id) => std::iter::once(3)
            .chain(id.chars().map(|c| c as u32))
            .collect(),
        // What a head is, not its label: a slide whose layout changed has the same content.
        Block::Head(h) => [5, h.level as u32]
            .into_iter()
            .chain(h.key.chars().map(|c| c as u32))
            .collect(),
    }
}

pub(crate) fn same_kind(a: &Block, b: &Block) -> bool {
    match (a, b) {
        (Block::Head(x), Block::Head(y)) => x.level == y.level && x.key == y.key,
        _ => matches!(
            (a, b),
            (Block::Para(_), Block::Para(_)) | (Block::Table(_), Block::Table(_))
        ),
    }
}

/// Old block index → new block index. Diff on whole blocks, then pair moved
/// (identical) blocks, then restyled blocks (same content), then edited
/// blocks inside each replaced stretch, then similar blocks anywhere.
pub fn align(old: &[Block], new: &[Block]) -> Vec<Option<usize>> {
    align_ambiguous(old, new).0
}

/// [`align`], plus the old blocks whose pairing had to choose among
/// identical blocks: matched only through a run of repeated blocks, or
/// moved while an identical block exists.
pub fn align_ambiguous(old: &[Block], new: &[Block]) -> (Vec<Option<usize>>, HashSet<usize>) {
    let (bmap, ambiguous, _) = align_full(old, new);
    (bmap, ambiguous)
}

/// [`align_ambiguous`], and the heads left `unsure`: unplaced, with a new
/// head they could be (see [`follow_heads`]).
pub fn align_full(
    old: &[Block],
    new: &[Block],
) -> (Vec<Option<usize>>, HashSet<usize>, HashSet<usize>) {
    // Nothing changed: every block is where it was, identical ones included.
    if old == new {
        return (
            (0..old.len()).map(Some).collect(),
            HashSet::new(),
            HashSet::new(),
        );
    }
    let mut bmap: Vec<Option<usize>> = vec![None; old.len()];
    let mut used: HashSet<usize> = HashSet::new();
    let mut stretches: Vec<(Vec<usize>, Vec<usize>)> = vec![];
    let mut count_old: HashMap<&Block, usize> = HashMap::new();
    let mut count_new: HashMap<&Block, usize> = HashMap::new();
    for b in old {
        *count_old.entry(b).or_default() += 1;
    }
    for b in new {
        *count_new.entry(b).or_default() += 1;
    }
    let unique = |b: &Block| count_old.get(b) == Some(&1) && count_new.get(b) == Some(&1);
    let mut ambiguous = HashSet::new();
    for op in diff::opcodes(old, new) {
        if op.tag == Tag::Equal {
            for k in 0..op.i2 - op.i1 {
                bmap[op.i1 + k] = Some(op.j1 + k);
                used.insert(op.j1 + k);
                if !unique(&old[op.i1 + k]) {
                    ambiguous.insert(op.i1 + k);
                }
            }
        } else {
            stretches.push(((op.i1..op.i2).collect(), (op.j1..op.j2).collect()));
        }
    }
    let free_new: Vec<usize> = stretches.iter().flat_map(|s| s.1.clone()).collect();
    let pair = |bmap: &mut Vec<Option<usize>>, used: &mut HashSet<usize>, i: usize, j: usize| {
        bmap[i] = Some(j);
        used.insert(j);
    };
    // Moves: unique blocks first, then repeated blocks next to an already
    // paired neighbour, then the rest (first come, ambiguous).
    let moved: Vec<usize> = stretches.iter().flat_map(|s| s.0.clone()).collect();
    for &i in &moved {
        if unique(&old[i]) {
            if let Some(&j) = free_new
                .iter()
                .find(|&&j| !used.contains(&j) && new[j] == old[i])
            {
                pair(&mut bmap, &mut used, i, j);
            }
        }
    }
    loop {
        let mut changed = false;
        for &i in &moved {
            if bmap[i].is_some() {
                continue;
            }
            let next_to = |j: usize| {
                (i > 0 && j > 0 && bmap[i - 1] == Some(j - 1))
                    || (i + 1 < old.len() && bmap[i + 1] == Some(j + 1))
            };
            if let Some(&j) = free_new
                .iter()
                .find(|&&j| !used.contains(&j) && new[j] == old[i] && next_to(j))
            {
                pair(&mut bmap, &mut used, i, j);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for &i in &moved {
        // A head is not paired by chance among identical heads: it follows what it holds (below).
        if bmap[i].is_none() && old[i].head().is_none() {
            if let Some(&j) = free_new
                .iter()
                .find(|&&j| !used.contains(&j) && new[j] == old[i])
            {
                pair(&mut bmap, &mut used, i, j);
            }
        }
        if bmap[i].is_some() && !unique(&old[i]) {
            ambiguous.insert(i);
        }
    }
    let contents_old: Vec<Vec<u32>> = old.iter().map(content).collect();
    let contents_new: Vec<Vec<u32>> = new.iter().map(content).collect();
    let pairable = |i: usize, j: usize| same_kind(&old[i], &new[j]) && old[i].head().is_none();
    let ratio = |i: usize, j: usize| diff::ratio(&contents_old[i], &contents_new[j]);
    for (olds, _) in &stretches {
        for &i in olds {
            if bmap[i].is_some() {
                continue;
            }
            if let Some(&j) = free_new.iter().find(|&&j| {
                !used.contains(&j) && pairable(i, j) && contents_old[i] == contents_new[j]
            }) {
                pair(&mut bmap, &mut used, i, j);
            }
        }
    }
    for (olds, news) in &stretches {
        let o: Vec<usize> = olds
            .iter()
            .copied()
            .filter(|&i| bmap[i].is_none())
            .collect();
        let n: Vec<usize> = news.iter().copied().filter(|j| !used.contains(j)).collect();
        if o.len() == n.len() {
            for (&i, &j) in o.iter().zip(&n) {
                if pairable(i, j) && ratio(i, j) >= 0.4 {
                    pair(&mut bmap, &mut used, i, j);
                }
            }
        }
    }
    let left_o: Vec<usize> = stretches
        .iter()
        .flat_map(|s| s.0.clone())
        .filter(|&i| bmap[i].is_none())
        .collect();
    let left_n: Vec<usize> = free_new
        .iter()
        .copied()
        .filter(|j| !used.contains(j))
        .collect();
    let mut cands: Vec<(f64, usize, usize)> = vec![];
    for &i in &left_o {
        for &j in &left_n {
            if pairable(i, j) {
                cands.push((ratio(i, j), i, j));
            }
        }
    }
    cands.sort_by(|a, b| b.partial_cmp(a).unwrap());
    for (r, i, j) in cands {
        if r < 0.5 {
            break;
        }
        if bmap[i].is_none() && !used.contains(&j) {
            pair(&mut bmap, &mut used, i, j);
        }
    }
    for (olds, news) in &stretches {
        let o: Vec<usize> = olds
            .iter()
            .copied()
            .filter(|&i| bmap[i].is_none())
            .collect();
        let n: Vec<usize> = news.iter().copied().filter(|j| !used.contains(j)).collect();
        if o.len() == n.len() {
            for (&i, &j) in o.iter().zip(&n) {
                if matches!((&old[i], &new[j]), (Block::Para(_), Block::Para(_))) {
                    pair(&mut bmap, &mut used, i, j);
                }
            }
        }
    }
    // Block placeholders are found by id wherever they went (before heads
    // follow them: an object's head goes where its placeholder went).
    for (i, b) in old.iter().enumerate() {
        if let Block::Keep(id) = b {
            bmap[i] = new
                .iter()
                .position(|x| matches!(x, Block::Keep(y) if y == id));
            ambiguous.remove(&i);
        }
    }
    let mut unsure = HashSet::new();
    follow_heads(old, new, &mut bmap, &mut used, &mut ambiguous, &mut unsure);
    // A repeated block is pinned by a run of consecutive pairs (i → j,
    // i+1 → j+1, …) that holds a block paired without ambiguity.
    let mut k = 0;
    while k < old.len() {
        let mut e = k + 1;
        while e < old.len()
            && bmap[k].is_some()
            && bmap[e].is_some()
            && bmap[e] == bmap[e - 1].map(|j| j + 1)
        {
            e += 1;
        }
        if bmap[k].is_some() && (k..e).any(|i| !ambiguous.contains(&i)) {
            for i in k..e {
                ambiguous.remove(&i);
            }
        }
        k = e;
    }
    (bmap, ambiguous, unsure)
}

/// Heads follow what they hold. Each head pairs with the new head its
/// contents mostly went under (slots and shapes first, then slides, whose
/// contents include their slots). A slide none of whose contents survived
/// keeps the pairing the diff gave it where it stood; else it was deleted,
/// or, when a new slide no other took could be it, it is `unsure` (with the
/// heads it holds): §10.3 refuses an ambiguous alignment rather than guess. A slot,
/// shape or object none of whose contents survived pairs with the head of
/// its key on the slide its slide went to. A head is ambiguous when every
/// block that placed it is.
fn follow_heads(
    old: &[Block],
    new: &[Block],
    bmap: &mut [Option<usize>],
    used: &mut HashSet<usize>,
    ambiguous: &mut HashSet<usize>,
    unsure: &mut HashSet<usize>,
) {
    let heads: Vec<usize> = (0..old.len())
        .filter(|&i| old[i].head().is_some())
        .collect();
    if heads.is_empty() {
        return;
    }
    let diff: HashMap<usize, usize> = heads
        .iter()
        .filter_map(|&i| bmap[i].map(|j| (i, j)))
        .collect();
    let diff_ambiguous: HashSet<usize> = heads
        .iter()
        .copied()
        .filter(|i| ambiguous.contains(i))
        .collect();
    for &i in &heads {
        if let Some(j) = bmap[i].take() {
            used.remove(&j);
        }
        ambiguous.remove(&i);
    }
    let level = |b: &Block| b.head().map(|h| h.level);
    let end = |xs: &[Block], i: usize, lv: u8| {
        (i + 1..xs.len())
            .find(|&k| level(&xs[k]).is_some_and(|l| l <= lv))
            .unwrap_or(xs.len())
    };
    // `unders[lv][j]`: the new head of level `lv` or above that new block `j` sits under.
    let top = old.iter().chain(new).filter_map(level).max().unwrap_or(0);
    let unders: Vec<Vec<Option<usize>>> = (0..=top)
        .map(|lv| {
            let mut last = None;
            (0..new.len())
                .map(|j| {
                    let u = last;
                    if level(&new[j]).is_some_and(|l| l <= lv) {
                        last = Some(j);
                    }
                    u
                })
                .collect()
        })
        .collect();
    let under = |j: usize, lv: u8| unders[lv as usize][j];
    let pair =
        |bmap: &mut [Option<usize>], used: &mut HashSet<usize>, i: usize, j: usize| -> bool {
            let fits = j < new.len() && !used.contains(&j) && same_kind(&old[i], &new[j]);
            if fits {
                bmap[i] = Some(j);
                used.insert(j);
            }
            fits
        };
    // A head that holds nothing (a line, a group, a shape without text) has
    // no contents to follow: it pairs with the new head identical to it,
    // place and name included, when each is the only one of its kind on
    // its side. It then votes for its slide like any content.
    for &i in &heads {
        if level(&old[i]) != Some(1) || end(old, i, 1) != i + 1 {
            continue;
        }
        let twins = |xs: &[Block]| {
            (0..xs.len())
                .filter(|&k| xs[k] == old[i])
                .collect::<Vec<_>>()
        };
        if let ([_], [j]) = (twins(old).as_slice(), twins(new).as_slice()) {
            pair(bmap, used, i, *j);
        }
    }
    for lv in [1, 0] {
        // Every head's votes: (old head, new head, count, every voter ambiguous).
        let mut votes: Vec<(usize, usize, usize, bool)> = vec![];
        for &i in heads.iter().filter(|&&i| level(&old[i]) == Some(lv)) {
            let contents = i + 1..end(old, i, lv);
            for (k, to) in contents.clone().zip(&bmap[contents]) {
                let Some(x) = to.and_then(|jk| under(jk, lv)) else {
                    continue;
                };
                match votes.iter_mut().find(|v| v.0 == i && v.1 == x) {
                    Some(v) => {
                        v.2 += 1;
                        v.3 &= ambiguous.contains(&k);
                    }
                    None => votes.push((i, x, 1, ambiguous.contains(&k))),
                }
            }
        }
        // Two heads wanting one new head: the one with more votes gets it,
        // then the one the diff paired there, then the earlier; the other
        // takes its next choice, or none.
        votes.sort_by_key(|&(i, x, n, _)| (std::cmp::Reverse(n), diff.get(&i) != Some(&x), i, x));
        for (i, x, _, amb) in votes {
            if bmap[i].is_none() && pair(bmap, used, i, x) && amb {
                ambiguous.insert(i);
            }
        }
        if lv == 0 {
            let unvoted: Vec<usize> = heads
                .iter()
                .copied()
                .filter(|&i| level(&old[i]) == Some(0) && bmap[i].is_none())
                .collect();
            // Where a slide stood: after where the last placed block before it went.
            let there = |bmap: &[Option<usize>], i: usize| {
                (0..i).rev().find_map(|p| bmap[p]).map_or(0, |j| j + 1)
            };
            // The diff's pairing, when it keeps the slide where it stood (a
            // slide whose text all changed in place). One elsewhere is no
            // evidence: the slide may as well have been deleted and another added.
            for &i in &unvoted {
                let Some(&j) = diff.get(&i) else { continue };
                if j == there(bmap, i) && pair(bmap, used, i, j) && diff_ambiguous.contains(&i) {
                    ambiguous.insert(i);
                }
            }
            // A slide still unplaced was deleted, unless there is a new slide
            // nobody took. That is not guessed: its entries are refused.
            let free: Vec<usize> = (0..new.len())
                .filter(|&x| level(&new[x]) == Some(0) && !used.contains(&x))
                .collect();
            for &i in unvoted.iter().filter(|&&i| bmap[i].is_none()) {
                // None of its text is left: any new slide no other took could be it, rewritten.
                let could_be = free.iter().any(|&x| same_kind(&old[i], &new[x]));
                if could_be {
                    unsure.insert(i);
                    unsure.extend((i + 1..end(old, i, 0)).filter(|&k| old[k].head().is_some()));
                }
            }
        }
    }
    for &i in &heads {
        if level(&old[i]) != Some(1) || bmap[i].is_some() || unsure.contains(&i) {
            continue;
        }
        let Some(js) = (0..i)
            .rev()
            .find(|&s| level(&old[s]) == Some(0))
            .and_then(|s| bmap[s])
        else {
            continue;
        };
        if let Some(x) =
            (js + 1..end(new, js, 0)).find(|&x| !used.contains(&x) && same_kind(&old[i], &new[x]))
        {
            pair(bmap, used, i, x);
        }
    }
}

type CellMap = Box<dyn Fn(usize, usize) -> Option<(usize, usize)>>;

/// `(row, col)` in the old table → the new one.
fn cell_map(ot: &[Vec<Cell>], nt: &[Vec<Cell>]) -> CellMap {
    if ot.len() == nt.len() && ot.iter().zip(nt).all(|(a, b)| a.len() == b.len()) {
        return Box::new(|r, c| Some((r, c)));
    }
    let sig = |row: &Vec<Cell>| -> Vec<u32> {
        let mut out = vec![];
        row_keys(row, &mut out);
        out
    };
    let os: Vec<Vec<u32>> = ot.iter().map(sig).collect();
    let ns: Vec<Vec<u32>> = nt.iter().map(sig).collect();
    let mut rm: HashMap<usize, usize> = HashMap::new();
    for op in diff::opcodes(&os, &ns) {
        if op.tag == Tag::Equal || (op.tag == Tag::Replace && op.i2 - op.i1 == op.j2 - op.j1) {
            for k in 0..op.i2 - op.i1 {
                rm.insert(op.i1 + k, op.j1 + k);
            }
        }
    }
    let widths: HashSet<usize> = ot.iter().chain(nt).map(Vec::len).collect();
    let same_cols = widths.len() == 1;
    Box::new(move |r, c| {
        if same_cols {
            rm.get(&r).map(|&nr| (nr, c))
        } else {
            None
        }
    })
}

// ------------------------------------------------------------------ character mapping

/// Position `p` in the old text → the new text; `right` for range starts.
pub fn map_pos(ops: &[Op], p: usize, right: bool) -> usize {
    let mut cands = vec![];
    for o in ops {
        if !(o.i1 <= p && p <= o.i2) {
            continue;
        }
        match o.tag {
            Tag::Equal => cands.push(o.j1 + (p - o.i1)),
            Tag::Insert => cands.extend([o.j1, o.j2]),
            _ if p == o.i1 => cands.push(o.j1),
            _ if p == o.i2 => cands.push(o.j2),
            _ => cands.push(if right { o.j2 } else { o.j1 }),
        }
    }
    let pick = if right {
        cands.iter().max()
    } else {
        cands.iter().min()
    };
    pick.copied().unwrap_or(0)
}

/// Per new character: `(old char it comes from, equal?)`. Replaced text
/// takes the run of the first replaced character; inserted text joins the
/// run on its left, or on its right where it is at an old position in
/// `right` (the start of a wrap it joins).
fn owners_after(ops: &[Op], new_len: usize, right: &HashSet<usize>) -> Vec<Option<(usize, bool)>> {
    let mut out = vec![None; new_len];
    for o in ops {
        for (j, slot) in out.iter_mut().enumerate().take(o.j2).skip(o.j1) {
            *slot = match o.tag {
                Tag::Equal => Some((o.i1 + (j - o.j1), true)),
                Tag::Replace => Some((o.i1, false)),
                Tag::Insert if right.contains(&o.i1) => Some((o.i1, false)),
                Tag::Insert => Some((o.i1.saturating_sub(1), false)),
                Tag::Delete => None,
            };
        }
    }
    out
}

/// Owner of old char `k`; a character outside any run (a placeholder)
/// defers to the nearest run on its left, then on its right.
fn resolve_owner(owner: &[Option<u64>], k: usize) -> Option<u64> {
    if owner.is_empty() {
        return None;
    }
    resolve_in(owner, k, 0, owner.len())
}

fn resolve_in(owner: &[Option<u64>], k: usize, lo: usize, hi: usize) -> Option<u64> {
    if hi <= lo {
        return None;
    }
    let k = k.clamp(lo, hi - 1);
    (lo..=k).rev().chain(k + 1..hi).find_map(|x| owner[x])
}

/// Paragraph separator in a stream (U+2029, as in the prototype).
pub const SEP: u32 = 0x2029;

/// Paragraphs concatenated into one stream, `SEP` between them.
#[derive(Clone, Debug, Default)]
pub struct Stream {
    pub text: Vec<u32>,
    pub order: Vec<Path>,
    pub base: HashMap<Path, usize>,
    pub lens: HashMap<Path, usize>,
    starts: Vec<usize>,
}

impl Stream {
    pub fn new<'a>(items: impl IntoIterator<Item = (Path, &'a Inline)>) -> Stream {
        let mut s = Stream::default();
        for (path, i) in items {
            let k = keys(i);
            s.base.insert(path.clone(), s.text.len());
            s.starts.push(s.text.len());
            s.lens.insert(path.clone(), k.len());
            s.order.push(path);
            s.text.extend(k);
            s.text.push(SEP);
        }
        s
    }

    /// Global gap → `(path, local offset)`.
    pub fn locate(&self, g: usize) -> Option<(Path, usize)> {
        let k = self.starts.partition_point(|&s| s <= g).saturating_sub(1);
        let path = self.order.get(k)?;
        let loc = g.saturating_sub(self.base[path]).min(self.lens[path]);
        Some((path.clone(), loc))
    }

    /// Global character → `(path, local)`, `None` on a separator.
    pub fn char_at(&self, g: usize) -> Option<(Path, usize)> {
        let k = self.starts.partition_point(|&s| s <= g).checked_sub(1)?;
        let path = &self.order[k];
        let loc = g - self.base[path];
        (loc < self.lens[path]).then(|| (path.clone(), loc))
    }
}

/// A document-level character map over some paragraphs (design C, or
/// derived from an exact edit span).
#[derive(Clone, Debug, Default)]
pub struct Global {
    pub old: Stream,
    pub new: Stream,
    pub ops: Vec<Op>,
    /// Shortest equal stretch that shows a paragraph's text survived (a diff
    /// matches stray characters; an exact span does not).
    pub min_equal: usize,
}

/// How the old model maps onto the new one.
#[derive(Clone, Debug, Default)]
pub struct Alignment {
    pub bmap: Vec<Option<usize>>,
    /// True per-paragraph opcodes (old path → ops), e.g. from an exact span.
    pub para_ops: HashMap<Path, Vec<Op>>,
    /// Split/join map: old path → `[(lo, hi, new path, shift)]`.
    pub cross: HashMap<Path, Vec<(usize, usize, Path, usize)>>,
    pub global: Option<Global>,
    /// Paths whose paragraph properties have no single right answer.
    pub lenient: HashSet<Path>,
    /// Old blocks paired by choosing among identical blocks.
    pub ambiguous: HashSet<usize>,
    /// Old heads the alignment cannot place without guessing (their entries are refused).
    pub unsure: HashSet<usize>,
    /// Text inserted at either end of a wrap the text does not delimit (a
    /// text box, a field's result, a content control) joins it when it
    /// continues the word there: what an exact edit does, whose span is
    /// widened to whole words. A whole-text diff (design C) sets it.
    pub words_join_wraps: bool,
}

impl Alignment {
    /// Design C: block alignment, then one character diff over every
    /// top-level paragraph that did not align unchanged.
    pub fn design_c(old: &[Block], new: &[Block]) -> Alignment {
        let (bmap, ambiguous, unsure) = align_full(old, new);
        let (mut same_old, mut same_new) = (HashSet::new(), HashSet::new());
        for (i, j) in bmap.iter().enumerate() {
            let Some(j) = *j else { continue };
            let same = match (&old[i], &new[j]) {
                (Block::Para(a), Block::Para(b)) => {
                    a.style == b.style && keys(&a.content) == keys(&b.content)
                }
                (Block::Para(_), _) => false,
                _ => true,
            };
            if same {
                same_old.insert(i);
                same_new.insert(j);
            }
        }
        let o = Stream::new(top_paras(old, &same_old));
        let n = Stream::new(top_paras(new, &same_new));
        let global = (!o.order.is_empty()).then(|| {
            let ops = diff::opcodes(&o.text, &n.text);
            Global {
                old: o,
                new: n,
                ops,
                min_equal: 3,
            }
        });
        Alignment {
            bmap,
            global,
            ambiguous,
            unsure,
            words_join_wraps: true,
            ..Default::default()
        }
    }
}

// ------------------------------------------------------------------ placement

/// A new character's run, and its offset among the old characters when kept.
type Owned = (Option<u64>, Option<usize>);

pub struct Placer<'a> {
    old: &'a [Block],
    new: &'a [Block],
    entries: &'a [Entry],
    al: &'a Alignment,
    out: HashMap<u64, Outcome>,
    handled: HashSet<u64>,
    by_path: HashMap<Path, Vec<&'a Entry>>,
    owners: HashMap<(Path, Path), Vec<Owned>>,
    /// Old paragraph path → new, for wraps that span paragraphs.
    para_map: HashMap<Path, Path>,
}

fn top_paras<'b>(blocks: &'b [Block], same: &HashSet<usize>) -> Vec<(Path, &'b Inline)> {
    blocks
        .iter()
        .enumerate()
        .filter_map(|(j, b)| match b {
            Block::Para(p) if !same.contains(&j) => Some((vec![j], &p.content)),
            _ => None,
        })
        .collect()
}

/// Place every entry of `entries` (anchored to `old`) against `new`.
pub fn place(
    old: &[Block],
    new: &[Block],
    entries: &[Entry],
    al: &Alignment,
) -> HashMap<u64, Outcome> {
    let mut by_path: HashMap<Path, Vec<&Entry>> = HashMap::new();
    for e in entries {
        by_path.entry(e.path.clone()).or_default().push(e);
    }
    let mut p = Placer {
        old,
        new,
        entries,
        al,
        out: HashMap::new(),
        handled: HashSet::new(),
        by_path,
        owners: HashMap::new(),
        para_map: HashMap::new(),
    };
    p.run();
    keep_marker_order(entries, &mut p.out);
    p.out
}

/// Markers of one paragraph stay in their order, so a bookmark or comment
/// range never ends before it starts. A start keeps right affinity and an
/// end left affinity; where both sat at one place (an empty bookmark) or
/// only deleted text lay between them, a split there would put the end in
/// the first paragraph and the start in the second. A marker that would
/// land before one that preceded it goes where that one went.
fn keep_marker_order(entries: &[Entry], out: &mut HashMap<u64, Outcome>) {
    let mut by_para: HashMap<&Path, Vec<&Entry>> = HashMap::new();
    for e in entries.iter().filter(|e| e.kind == Kind::Marker) {
        by_para.entry(&e.path).or_default().push(e);
    }
    for list in by_para.values_mut() {
        list.sort_by_key(|e| (e.start, e.seq));
        let mut last: Option<(Path, Option<usize>)> = None;
        for e in list.iter() {
            let Some(Outcome {
                status: Status::Placed { entry: x, .. },
                ..
            }) = out.get_mut(&e.id)
            else {
                continue;
            };
            if x.kind != Kind::Marker {
                continue;
            }
            match &last {
                Some((path, at)) if (&x.path, x.start) < (path, *at) => {
                    (x.path, x.start, x.end) = (path.clone(), *at, *at);
                }
                _ => last = Some((x.path.clone(), x.start)),
            }
        }
    }
}

impl<'a> Placer<'a> {
    fn set(&mut self, e: &Entry, status: Status) {
        if self.handled.contains(&e.id) && self.out.contains_key(&e.id) {
            return;
        }
        self.out.insert(e.id, status.into());
    }

    fn put(&mut self, e: &Entry, path: Path, start: Option<usize>, end: Option<usize>) {
        self.set(
            e,
            Status::Placed {
                entry: moved(e, path, start, end),
                pieces: vec![],
            },
        );
    }

    fn entries_at(&self, path: &Path) -> Vec<&'a Entry> {
        self.by_path.get(path).cloned().unwrap_or_default()
    }

    fn next_surviving(&self, i: usize) -> Option<usize> {
        (i + 1..self.old.len()).find_map(|k| self.al.bmap[k])
    }

    /// A durable marker whose paragraph is gone moves to the next surviving block.
    fn relocate(&mut self, e: &Entry, i: usize) {
        let mut x = moved(e, vec![], None, None);
        match self.next_surviving(i) {
            Some(j) => {
                x.kind = Kind::Bmarker;
                x.path = vec![j];
            }
            None => x.kind = Kind::Tail,
        }
        self.set(
            e,
            Status::Placed {
                entry: x,
                pieces: vec![],
            },
        );
    }

    fn run(&mut self) {
        let mut where_keep: HashMap<String, (Path, Option<usize>)> = HashMap::new();
        for (j, b) in self.new.iter().enumerate() {
            if let Block::Keep(id) = b {
                where_keep.insert(id.clone(), (vec![j], None));
            }
        }
        for (path, inl) in paras(self.new) {
            for (c, u) in inl.into_iter().flat_map(|i| i.units.iter()).enumerate() {
                if let hanji_format::Atom::Keep(k) = &u.atom {
                    where_keep.insert(k.id.clone(), (path.clone(), Some(c)));
                }
            }
        }
        for e in self.entries {
            match e.kind {
                Kind::Keep | Kind::Bkeep => {
                    let id = &e
                        .meta
                        .keep
                        .as_ref()
                        .expect("keep entry without placeholder")
                        .id;
                    match where_keep.get(id).cloned() {
                        Some((path, c)) => self.put(e, path, c, c.map(|c| c + 1)),
                        None => self.set(
                            e,
                            Status::Removed(format!("placeholder {id} deleted by the edit")),
                        ),
                    }
                }
                Kind::Tail => self.put(e, e.path.clone(), e.start, e.end),
                _ => {}
            }
        }
        self.refuse_ambiguous();
        self.refuse_unsure();
        if !self.al.cross.is_empty() {
            self.cross_map();
        }
        if let Some(g) = &self.al.global {
            self.global_map(g);
        }
        for i in 0..self.old.len() {
            let j = self.al.bmap[i];
            for e in self.entries_at(&vec![i]) {
                if e.kind == Kind::Bmarker {
                    match j {
                        None => self.relocate(e, i),
                        Some(j) => self.put(e, vec![j], None, None),
                    }
                }
            }
            let (old, new) = (self.old, self.new);
            if matches!(old[i], Block::Keep(_)) {
                continue;
            }
            let Some(j) = j else {
                self.deleted_block(i);
                continue;
            };
            match (&old[i], &new[j]) {
                (Block::Para(op), Block::Para(np)) => {
                    self.para(&op.content, vec![i], &np.content, vec![j], &[])
                }
                (Block::Table(ot), Block::Table(nt)) => self.table(ot, i, nt, j),
                (Block::Head(_), Block::Head(_)) => {
                    for e in self.entries_at(&vec![i]) {
                        if !matches!(e.kind, Kind::Keep | Kind::Bkeep | Kind::Bmarker) {
                            self.put(e, vec![j], None, None);
                        }
                    }
                }
                _ => self.deleted_block(i),
            }
        }
        self.spanning_wraps();
        self.picture_anchors();
        self.textbox_anchors();
        self.line_anchors();
        self.chart_anchors();
        self.field_anchors();
        self.comment_anchors();
        self.revision_anchors();
        self.equation_anchors();
        self.note_anchors();
        let al = self.al;
        for p in &al.lenient {
            for e in self.entries_at(p) {
                if e.kind == Kind::Ppr {
                    if let Some(o) = self.out.get_mut(&e.id) {
                        o.lenient = true;
                    }
                }
            }
        }
    }

    /// Entries of a block paired among identical blocks are refused, unless
    /// every identical block carries the same entries (then any pairing is right).
    fn refuse_ambiguous(&mut self) {
        type Sig = Vec<(Kind, String, Vec<usize>, Option<usize>, Option<usize>)>;
        // Entries that make one of the identical blocks different from the
        // others: by their fingerprint, or by their XML where they hold
        // properties the text cannot show (an empty paragraph's, §5.2).
        let carried = |e: &Entry, i: usize| {
            e.path.first() == Some(&i)
                && (!e.fp.is_empty() || e.meta.unshown)
                && !matches!(e.kind, Kind::Keep | Kind::Bkeep)
        };
        let id = |e: &Entry| {
            if e.meta.unshown {
                e.xml.concat()
            } else {
                e.fp.clone()
            }
        };
        let sig = |p: &Placer, i: usize| -> Sig {
            let mut v: Vec<_> = p
                .entries
                .iter()
                .filter(|e| carried(e, i))
                .map(|e| (e.kind, id(e), e.path[1..].to_vec(), e.start, e.end))
                .collect();
            v.sort();
            v
        };
        let mut ambiguous: Vec<usize> = self.al.ambiguous.iter().copied().collect();
        ambiguous.sort();
        for i in ambiguous {
            let mine = sig(self, i);
            let twins: Vec<usize> = (0..self.old.len())
                .filter(|&k| k != i && self.old[k] == self.old[i])
                .collect();
            if twins.iter().all(|&k| sig(self, k) == mine) {
                continue;
            }
            let n = twins.len() + 1;
            for e in self.entries.iter().filter(|e| carried(e, i)) {
                self.handled.insert(e.id);
                let why = format!("its block is one of {n} identical blocks, and the text does not say which one went where; use an exact edit");
                self.out.insert(e.id, Status::Refused(why).into());
            }
        }
    }

    /// Entries of a head the alignment could not place: refused, not dropped.
    fn refuse_unsure(&mut self) {
        let mut unsure: Vec<usize> = self.al.unsure.iter().copied().collect();
        unsure.sort();
        for i in unsure {
            for e in self.entries_at(&vec![i]) {
                if matches!(e.kind, Kind::Keep | Kind::Bkeep) {
                    continue;
                }
                self.handled.insert(e.id);
                let why = "ambiguous alignment: none of this slide's text is left, and the text does not say whether it was deleted or became one of the new slides; use an exact edit".to_string();
                self.out.insert(e.id, Status::Refused(why).into());
            }
        }
    }

    fn deleted_block(&mut self, i: usize) {
        let mut paths = vec![vec![i]];
        if matches!(self.old[i], Block::Table(_)) {
            paths = self
                .by_path
                .keys()
                .filter(|p| p.len() >= 2 && p[0] == i)
                .cloned()
                .collect();
            paths.sort();
            paths.push(vec![i]);
        }
        for path in paths {
            for e in self.entries_at(&path) {
                if matches!(e.kind, Kind::Keep | Kind::Bkeep)
                    || (e.kind == Kind::Bmarker && path.len() == 1)
                    || e.spans_paragraphs()
                    || self.handled.contains(&e.id)
                {
                    continue;
                }
                if (e.kind == Kind::Marker && e.meta.durable) || e.kind == Kind::Bmarker {
                    self.relocate(e, i);
                } else {
                    self.set(e, Status::Removed("its block was deleted".into()));
                }
            }
        }
    }

    fn table(&mut self, ot: &crate::model::Table, i: usize, nt: &crate::model::Table, j: usize) {
        for e in self.entries_at(&vec![i]) {
            if e.kind == Kind::Tbl {
                self.put(e, vec![j], None, None);
            }
        }
        let cm = cell_map(&ot.rows, &nt.rows);
        for (r, row) in ot.rows.iter().enumerate() {
            let nr = cm(r, 0);
            for e in self.entries_at(&vec![i, r]) {
                match nr {
                    None => self.set(e, Status::Refused("table rows changed shape".into())),
                    Some((nr, _)) => self.put(e, vec![j, nr], None, None),
                }
            }
            // Markers after the row's last cell.
            for e in self.entries_at(&vec![i, r, row.len()]) {
                match nr {
                    None => self.set(e, Status::Refused("table rows changed shape".into())),
                    Some((nr, _)) => self.put(e, vec![j, nr, nt.rows[nr].len()], None, None),
                }
            }
            for (c, cell) in row.iter().enumerate() {
                if *cell == Cell::Left {
                    continue;
                }
                let path = vec![i, r, c];
                let tgt = cm(r, c);
                let ncell = tgt.and_then(|(nr, nc)| nt.rows.get(nr).and_then(|x| x.get(nc)));
                let Some(ncell) = ncell.filter(|c| **c != Cell::Left) else {
                    for e in self.entries_at(&path) {
                        if e.kind != Kind::Keep && !self.handled.contains(&e.id) {
                            self.set(e, Status::Refused("its table cell no longer exists".into()));
                        }
                    }
                    continue;
                };
                let (nr, nc) = tgt.unwrap();
                let npath = vec![j, nr, nc];
                for e in self.entries_at(&path) {
                    if matches!(e.kind, Kind::Tc | Kind::Bmarker) {
                        self.put(e, npath.clone(), None, None);
                    }
                }
                let olds = self.cell_paras(cell, &path);
                let news = self.cell_paras_new(ncell);
                self.cell(
                    &path,
                    &olds,
                    &npath,
                    &news,
                    matches!((cell, ncell), (Cell::Up, Cell::Up)),
                );
            }
        }
        // Markers after the last row.
        for e in self.entries_at(&vec![i, ot.rows.len()]) {
            self.put(e, vec![j, nt.rows.len()], None, None);
        }
    }

    /// An old cell's paragraphs; a `^^` cell has as many empty ones as the
    /// remainder holds.
    fn cell_paras(&self, cell: &Cell, path: &Path) -> Vec<Inline> {
        match cell {
            Cell::Text(ps) => ps.iter().map(|p| p.content.clone()).collect(),
            _ => {
                let n = self
                    .by_path
                    .keys()
                    .filter(|p| p.len() == 4 && p[..3] == path[..])
                    .map(|p| p[3] + 1)
                    .max()
                    .unwrap_or(1);
                vec![Inline::default(); n]
            }
        }
    }

    fn cell_paras_new(&self, cell: &Cell) -> Vec<Inline> {
        match cell {
            Cell::Text(ps) => ps.iter().map(|p| p.content.clone()).collect(),
            _ => vec![Inline::default()],
        }
    }

    /// Paragraphs of a cell: aligned like blocks; when the text changed, one
    /// character diff over the whole cell lets text carry its entries across
    /// a split or join inside it.
    fn cell(
        &mut self,
        path: &Path,
        olds: &[Inline],
        npath: &Path,
        news: &[Inline],
        both_covered: bool,
    ) {
        let pmap: Vec<Option<usize>> = if both_covered || olds.len() == news.len() {
            (0..olds.len())
                .map(|k| (k < news.len()).then_some(k))
                .collect()
        } else {
            let as_blocks = |xs: &[Inline]| -> Vec<Block> {
                xs.iter()
                    .map(|x| Block::Para(crate::model::Para::new(String::new(), x.clone(), None)))
                    .collect()
            };
            align(&as_blocks(olds), &as_blocks(news))
        };
        let sub = |base: &Path, k: usize| -> Path { base.iter().copied().chain([k]).collect() };
        let changed =
            olds.len() != news.len() || olds.iter().zip(news).any(|(a, b)| keys(a) != keys(b));
        if changed && olds.len() + news.len() > 2 && !both_covered {
            let o = Stream::new(olds.iter().enumerate().map(|(k, x)| (sub(path, k), x)));
            let n = Stream::new(news.iter().enumerate().map(|(k, x)| (sub(npath, k), x)));
            let ops = diff::opcodes(&o.text, &n.text);
            self.global_map(&Global {
                old: o,
                new: n,
                ops,
                min_equal: 3,
            });
        }
        // Markers before a cell paragraph (or after the last) go with it.
        for k in 0..=olds.len() {
            let to = if k == olds.len() {
                Some(news.len())
            } else {
                (k..olds.len()).find_map(|x| pmap[x])
            };
            for e in self.entries_at(&sub(path, k)) {
                if e.kind == Kind::Bmarker {
                    self.put(e, sub(npath, to.unwrap_or(news.len())), None, None);
                }
            }
        }
        for (k, op) in olds.iter().enumerate() {
            let p = sub(path, k);
            match pmap[k] {
                Some(k2) => self.para(op, p, &news[k2], sub(npath, k2), &[]),
                None => {
                    let target = (k + 1..olds.len())
                        .find_map(|x| pmap[x])
                        .map(|k2| (k2, 0))
                        .or_else(|| {
                            (0..k)
                                .rev()
                                .find_map(|x| pmap[x])
                                .map(|k2| (k2, news[k2].units.len()))
                        });
                    for e in self.entries_at(&p) {
                        if matches!(e.kind, Kind::Keep | Kind::Bkeep | Kind::Bmarker)
                            || e.spans_paragraphs()
                            || self.handled.contains(&e.id)
                        {
                            continue;
                        }
                        match target {
                            Some((k2, at)) if e.kind == Kind::Marker && e.meta.durable => {
                                self.put(e, sub(npath, k2), Some(at), Some(at))
                            }
                            _ => self.set(e, Status::Removed("its paragraph was deleted".into())),
                        }
                    }
                }
            }
        }
    }

    fn para(&mut self, op: &Inline, path: Path, np: &Inline, npath: Path, skip: &[Kind]) {
        self.para_map.insert(path.clone(), npath.clone());
        let ents: Vec<&Entry> = self
            .entries_at(&path)
            .into_iter()
            .filter(|e| {
                !matches!(e.kind, Kind::Keep | Kind::Bkeep | Kind::Bmarker)
                    && !skip.contains(&e.kind)
                    && !e.spans_paragraphs()
                    && !self.handled.contains(&e.id)
            })
            .collect();
        let (ok, nk) = (keys(op), keys(np));
        let ops = match self.al.para_ops.get(&path) {
            Some(o) => o.clone(),
            None if ok == nk => diff::equal_ops(ok.len()),
            None => diff::opcodes(&ok, &nk),
        };
        for e in ents {
            if e.kind == Kind::Ppr {
                self.put(e, npath.clone(), None, None);
            } else {
                self.by_ops(e, &ops, &path, np.units.len(), &npath);
            }
        }
    }

    fn old_owner(&self, path: &Path, len: usize) -> Vec<Option<u64>> {
        let mut owner = vec![None; len];
        for x in self.entries_at(path) {
            if x.kind == Kind::Run {
                let (s, e) = (x.start.unwrap(), x.end.unwrap());
                for slot in owner.iter_mut().take(e.min(len)).skip(s) {
                    *slot = Some(x.id);
                }
            }
        }
        owner
    }

    fn by_ops(&mut self, e: &Entry, ops: &[Op], path: &Path, new_len: usize, npath: &Path) {
        let (s, en) = (e.start.unwrap_or(0), e.end.unwrap_or(0));
        match e.kind {
            Kind::Marker | Kind::Rmarker => {
                let p = map_pos(ops, s, e.meta.opens);
                self.put(e, npath.clone(), Some(p), Some(p));
            }
            Kind::Wrap => {
                let (a, b) = self.wrap_ends(e, ops, path, None, npath, None);
                if en > s && b <= a {
                    self.set(e, Status::Removed("all of its text was deleted".into()));
                } else {
                    self.put(e, npath.clone(), Some(a), Some(b.max(a)));
                }
            }
            Kind::Run if s == en => {
                let p = map_pos(ops, s, false);
                self.put(e, npath.clone(), Some(p), Some(p));
            }
            Kind::Run => {
                let key = (path.clone(), npath.clone());
                if !self.owners.contains_key(&key) {
                    let old_len = ops.iter().map(|o| o.i2).max().unwrap_or(0);
                    let owner = self.old_owner(path, old_len);
                    let right: HashSet<usize> = self
                        .joined_starts(path, ops, None, npath, None)
                        .into_iter()
                        .collect();
                    let own = owners_after(ops, new_len, &right)
                        .into_iter()
                        .map(|src| match src {
                            None => (None, None),
                            Some((k, true)) => (owner.get(k).copied().flatten(), Some(k)),
                            Some((k, false)) => (resolve_owner(&owner, k), None),
                        })
                        .collect();
                    self.owners.insert(key.clone(), own);
                }
                let chars: Vec<(Path, usize, Option<usize>)> = self.owners[&key]
                    .iter()
                    .enumerate()
                    .filter(|(_, o)| o.0 == Some(e.id))
                    .map(|(c, o)| (npath.clone(), c, o.1.and_then(|k| k.checked_sub(s))))
                    .collect();
                self.place_run(e, chars);
            }
            _ => self.put(e, npath.clone(), e.start, e.end),
        }
    }

    /// Where wrap `e` of the paragraph at `path` begins and ends under
    /// `ops`. `old` is the stream `ops` maps from with the paragraph's base
    /// in it, and `new` the stream it maps to; neither for the paragraph's
    /// own diff against the one at `npath`.
    fn wrap_ends(
        &self,
        e: &Entry,
        ops: &[Op],
        path: &Path,
        old: Option<(usize, &[u32])>,
        npath: &Path,
        new: Option<&[u32]>,
    ) -> (usize, usize) {
        let base = old.map_or(0, |o| o.0);
        let (s, en) = (base + e.start.unwrap_or(0), base + e.end.unwrap_or(0));
        let (mut a, mut z) = (map_pos(ops, s, true), map_pos(ops, en, false));
        let Some(op) = inline_at(self.old, path) else {
            return (a, z);
        };
        if !self.al.words_join_wraps || en <= s {
            return (a, z);
        }
        let own_keys;
        let ok: &[u32] = match old {
            Some(o) => o.1,
            None => {
                own_keys = keys(op);
                &own_keys
            }
        };
        let new_keys;
        let nk: &[u32] = match new {
            Some(n) => n,
            None => match inline_at(self.new, npath) {
                Some(np) => {
                    new_keys = keys(np);
                    &new_keys
                }
                None => return (a, z),
            },
        };
        let word = |u: Option<&u32>| {
            u.and_then(|&u| char::from_u32(u))
                .is_some_and(|c| !c.is_whitespace())
        };
        let (ls, le) = (s - base, en - base);
        let opens = op.spans.iter().any(|x| x.start == ls);
        let closes = op.spans.iter().any(|x| x.end == le);
        for o in ops.iter().filter(|o| o.tag == Tag::Insert) {
            let added = &nk[o.j1..o.j2];
            if o.i1 == en && !closes && word(ok.get(en - 1)) && word(added.first()) {
                let k = added.iter().position(|&u| u == SEP).unwrap_or(added.len());
                z = z.max(o.j1 + k);
            }
            if o.i1 == s && !opens && word(ok.get(s)) && word(added.last()) {
                let k = added.iter().rposition(|&u| u == SEP).map_or(0, |k| k + 1);
                a = a.min(o.j1 + k);
            }
        }
        (a, z)
    }

    /// The starts of the wraps of the paragraph at `path` that text inserted
    /// before them joins ([`Alignment::words_join_wraps`]), in the positions
    /// of `ops`: that text takes the wrap's run, as an exact edit gives it.
    fn joined_starts(
        &self,
        path: &Path,
        ops: &[Op],
        old: Option<(usize, &[u32])>,
        npath: &Path,
        new: Option<&[u32]>,
    ) -> Vec<usize> {
        if !self.al.words_join_wraps {
            return vec![];
        }
        let base = old.map_or(0, |o| o.0);
        self.entries_at(path)
            .into_iter()
            .filter(|e| e.kind == Kind::Wrap && !e.spans_paragraphs())
            .filter_map(|e| {
                let s = base + e.start?;
                let a = self.wrap_ends(e, ops, path, old, npath, new).0;
                (a < map_pos(ops, s, true)).then_some(s)
            })
            .collect()
    }

    /// `chars`: new characters owned by run `e` → one entry, maybe in pieces.
    /// Each character also names its offset in `e` when it is one of `e`'s
    /// own kept characters, so `aux` tied to characters follows them.
    fn place_run(&mut self, e: &Entry, chars: Vec<(Path, usize, Option<usize>)>) {
        if chars.is_empty() {
            self.set(e, Status::Removed("all of its text was deleted".into()));
            return;
        }
        let mut x = e.clone();
        if !e.meta.aux_at.is_empty() {
            (x.meta.aux, x.meta.aux_at) = (vec![], vec![]);
            for (n, (_, _, old)) in chars.iter().enumerate() {
                let Some(old) = old else { continue };
                if let Some(i) = e.meta.aux_at.iter().position(|a| a == old) {
                    x.meta.aux.push(e.meta.aux[i].clone());
                    x.meta.aux_at.push(n);
                }
            }
        }
        let mut pieces: Vec<(Path, usize, usize)> = vec![];
        for (path, c, _) in chars {
            match pieces.last_mut() {
                Some(last) if last.0 == path && last.2 == c => last.2 = c + 1,
                _ => pieces.push((path, c, c + 1)),
            }
        }
        (x.path, x.start, x.end) = (pieces[0].0.clone(), Some(pieces[0].1), Some(pieces[0].2));
        if pieces.len() == 1 {
            pieces.clear();
        }
        self.set(e, Status::Placed { entry: x, pieces });
    }

    /// A tracked insertion or deletion wrap must still cover exactly one
    /// `<ins>` or `<del>` atom of that kind.
    fn revision_anchors(&mut self) {
        let ids: Vec<u64> = self
            .entries
            .iter()
            .filter(|e| e.kind == Kind::Wrap && matches!(e.meta.tag.as_str(), "w:ins" | "w:del"))
            .map(|e| e.id)
            .collect();
        for id in ids {
            let Some(o) = self.out.get(&id) else {
                continue;
            };
            let Status::Placed { entry, .. } = &o.status else {
                continue;
            };
            if covers_revision(self.new, entry) {
                continue;
            }
            let what = if entry.meta.tag == "w:ins" {
                "the tracked insertion was deleted"
            } else {
                "the tracked deletion was deleted"
            };
            self.out.insert(id, Status::Removed(what.into()).into());
        }
    }

    /// A footnote or endnote wrap must still cover exactly one `[^label]`;
    /// replacing it with ordinary text drops the note.
    fn note_anchors(&mut self) {
        let ids: Vec<u64> = self
            .entries
            .iter()
            .filter(|e| {
                e.kind == Kind::Wrap
                    && matches!(
                        e.meta.tag.as_str(),
                        "w:footnoteReference" | "w:endnoteReference" | "hp:footNote" | "hp:endNote"
                    )
            })
            .map(|e| e.id)
            .collect();
        for id in ids {
            let Some(o) = self.out.get(&id) else {
                continue;
            };
            let Status::Placed { entry, .. } = &o.status else {
                continue;
            };
            if covers_note(self.new, entry) {
                continue;
            }
            let what = if entry.meta.tag.ends_with("endnoteReference")
                || entry.meta.tag.ends_with("endNote")
            {
                "the endnote was deleted"
            } else {
                "the footnote was deleted"
            };
            self.out.insert(id, Status::Removed(what.into()).into());
        }
    }

    fn equation_anchors(&mut self) {
        let ids: Vec<u64> = self
            .entries
            .iter()
            .filter(|e| e.kind == Kind::Wrap && matches!(e.meta.tag.as_str(), "hp:equation" | MATH))
            .map(|e| e.id)
            .collect();
        for id in ids {
            let Some(o) = self.out.get(&id) else {
                continue;
            };
            let Status::Placed { entry, .. } = &o.status else {
                continue;
            };
            if covers_math(self.new, entry) {
                continue;
            }
            self.out.insert(
                id,
                Status::Removed("the equation was deleted".into()).into(),
            );
        }
    }

    /// A picture's wrap (`meta.tag` [`PICTURE`]) must still cover exactly one
    /// picture. One the text lost track of takes a picture no wrap covers:
    /// first one showing its image (the picture was moved), then one in the
    /// paragraph its own went to, in order (its image was changed). A wrap
    /// left over goes with its picture.
    fn picture_anchors(&mut self) {
        let mut covered: HashSet<(Path, usize)> = HashSet::new();
        let mut orphans: Vec<&'a Entry> = vec![];
        for e in self.entries {
            if e.kind != Kind::Wrap || e.meta.tag != PICTURE {
                continue;
            }
            match self.out.get(&e.id).map(|o| &o.status) {
                Some(Status::Placed { entry, .. }) if covers_picture(self.new, entry) => {
                    covered.insert((entry.path.clone(), entry.start.unwrap_or(0)));
                }
                Some(Status::Refused(_)) => {}
                _ => orphans.push(e),
            }
        }
        let mut free: Vec<(Path, usize, &str)> = vec![];
        for (path, inl) in paras(self.new) {
            for (c, u) in inl.into_iter().flat_map(|i| i.units.iter()).enumerate() {
                if let Atom::Picture(p) = &u.atom {
                    if !covered.contains(&(path.clone(), c)) {
                        free.push((path.clone(), c, p.src.as_str()));
                    }
                }
            }
        }
        let src_of = |e: &Entry| match inline_at(self.old, &e.path)
            .and_then(|i| i.units.get(e.start.unwrap_or(0)))
            .map(|u| &u.atom)
        {
            Some(Atom::Picture(p)) => Some(p.src.clone()),
            _ => None,
        };
        let mut left = vec![];
        for e in orphans {
            let src = src_of(e);
            match free.iter().position(|f| Some(f.2) == src.as_deref()) {
                Some(k) => {
                    let (path, c, _) = free.remove(k);
                    self.out.insert(e.id, placed(e, path, c, c + 1));
                }
                None => left.push(e),
            }
        }
        for e in left {
            let to = self.para_map.get(&e.path).cloned();
            match free.iter().position(|f| Some(&f.0) == to.as_ref()) {
                Some(k) => {
                    let (path, c, _) = free.remove(k);
                    self.out.insert(e.id, placed(e, path, c, c + 1));
                }
                None => {
                    self.out.insert(
                        e.id,
                        Status::Removed("the picture was deleted".into()).into(),
                    );
                }
            }
        }
    }

    fn textbox_anchors(&mut self) {
        let mut covered: HashSet<(Path, usize)> = HashSet::new();
        let mut orphans: Vec<(&'a Entry, &'a [String])> = vec![];
        for e in self.entries {
            if e.kind != Kind::Wrap {
                continue;
            }
            let Some(body) = textbox_at(self.old, e) else {
                continue;
            };
            match self.out.get(&e.id).map(|o| &o.status) {
                Some(Status::Placed { entry, .. }) if textbox_at(self.new, entry).is_some() => {
                    covered.insert((entry.path.clone(), entry.start.unwrap_or(0)));
                }
                Some(Status::Refused(_)) => {}
                _ => orphans.push((e, body)),
            }
        }
        let mut free: Vec<(Path, usize, &[String])> = vec![];
        for (path, inl) in paras(self.new) {
            for (c, u) in inl.into_iter().flat_map(|i| i.units.iter()).enumerate() {
                if let Atom::TextBox(ps) = &u.atom {
                    if !covered.contains(&(path.clone(), c)) {
                        free.push((path.clone(), c, ps.as_slice()));
                    }
                }
            }
        }
        let mut left = vec![];
        for (e, body) in orphans {
            match free.iter().position(|f| f.2 == body) {
                Some(k) => {
                    let (path, c, _) = free.remove(k);
                    self.out.insert(e.id, placed(e, path, c, c + 1));
                }
                None => left.push(e),
            }
        }
        for e in left {
            let to = self.para_map.get(&e.path).cloned();
            match free.iter().position(|f| Some(&f.0) == to.as_ref()) {
                Some(k) => {
                    let (path, c, _) = free.remove(k);
                    self.out.insert(e.id, placed(e, path, c, c + 1));
                }
                None => {
                    self.out.insert(
                        e.id,
                        Status::Removed("the text box was deleted".into()).into(),
                    );
                }
            }
        }
    }

    fn line_anchors(&mut self) {
        let mut covered: HashSet<(Path, usize)> = HashSet::new();
        let mut orphans: Vec<&'a Entry> = vec![];
        for e in self.entries {
            if e.kind != Kind::Wrap || e.meta.tag != LINE {
                continue;
            }
            match self.out.get(&e.id).map(|o| &o.status) {
                Some(Status::Placed { entry, .. })
                    if covers_line(self.new, entry)
                        && covered.insert((entry.path.clone(), entry.start.unwrap_or(0))) => {}
                Some(Status::Refused(_)) => {}
                _ => orphans.push(e),
            }
        }
        let mut free: Vec<(Path, usize)> = vec![];
        for (path, inl) in paras(self.new) {
            for (c, u) in inl.into_iter().flat_map(|i| i.units.iter()).enumerate() {
                if matches!(u.atom, Atom::Line) && !covered.contains(&(path.clone(), c)) {
                    free.push((path.clone(), c));
                }
            }
        }
        for e in orphans {
            let to = self.para_map.get(&e.path).cloned();
            let k = free
                .iter()
                .position(|f| Some(&f.0) == to.as_ref())
                .or_else(|| (!free.is_empty()).then_some(0));
            match k {
                Some(k) => {
                    let (path, c) = free.remove(k);
                    self.out.insert(e.id, placed(e, path, c, c + 1));
                }
                None => {
                    self.out
                        .insert(e.id, Status::Removed("the line was deleted".into()).into());
                }
            }
        }
        for e in self.entries {
            if e.kind != Kind::Wrap || e.meta.tag != LINE {
                continue;
            }
            let Some(Status::Placed { entry: at, .. }) = self.out.get(&e.id).map(|o| &o.status)
            else {
                continue;
            };
            let own = self.entries.iter().find(|r| {
                Some(r.id) == e.meta.run
                    && r.kind == Kind::Run
                    && r.path == e.path
                    && (r.start, r.end) == (e.start, e.end)
            });
            if let Some(r) = own {
                let (path, c) = (at.path.clone(), at.start.unwrap_or(0));
                self.out.insert(r.id, placed(r, path.clone(), c, c + 1));
                self.cut_runs(r.id, &path, c);
            }
        }
    }

    fn cut_runs(&mut self, keep: u64, path: &Path, c: usize) {
        for e in self.entries {
            if e.kind != Kind::Run || e.id == keep {
                continue;
            }
            let Some(Outcome {
                status: Status::Placed { entry, pieces },
                ..
            }) = self.out.get_mut(&e.id)
            else {
                continue;
            };
            if pieces.is_empty() {
                if let (Some(s), Some(en)) = (entry.start, entry.end) {
                    pieces.push((entry.path.clone(), s, en));
                }
            }
            let cut: Vec<(Path, usize, usize)> = pieces
                .iter()
                .flat_map(|(p, s, en)| {
                    if p != path || !(*s..*en).contains(&c) {
                        return vec![(p.clone(), *s, *en)];
                    }
                    [(p.clone(), *s, c), (p.clone(), c + 1, *en)]
                        .into_iter()
                        .filter(|x| x.1 < x.2)
                        .collect()
                })
                .collect();
            match &cut[..] {
                [] => {
                    let gone = Status::Removed("all of its text was deleted".into());
                    self.out.insert(e.id, gone.into());
                }
                [(p, s, en)] => {
                    (entry.path, entry.start, entry.end) = (p.clone(), Some(*s), Some(*en));
                    pieces.clear();
                }
                _ => *pieces = cut,
            }
        }
    }

    fn chart_anchors(&mut self) {
        let mut covered: HashSet<(Path, usize)> = HashSet::new();
        let mut orphans: Vec<&'a Entry> = vec![];
        for e in self.entries {
            if e.kind != Kind::Wrap || e.meta.tag != CHART {
                continue;
            }
            match self.out.get(&e.id).map(|o| &o.status) {
                Some(Status::Placed { entry, .. }) if covers_chart(self.new, entry) => {
                    covered.insert((entry.path.clone(), entry.start.unwrap_or(0)));
                }
                Some(Status::Refused(_)) => {}
                _ => orphans.push(e),
            }
        }
        let mut free: Vec<(Path, usize)> = vec![];
        for (path, inl) in paras(self.new) {
            for (c, u) in inl.into_iter().flat_map(|i| i.units.iter()).enumerate() {
                if matches!(u.atom, Atom::Chart(_)) && !covered.contains(&(path.clone(), c)) {
                    free.push((path.clone(), c));
                }
            }
        }
        for e in orphans {
            let to = self.para_map.get(&e.path).cloned();
            match free.iter().position(|f| Some(&f.0) == to.as_ref()) {
                Some(k) => {
                    let (path, c) = free.remove(k);
                    self.out.insert(e.id, placed(e, path, c, c + 1));
                }
                None => {
                    self.out
                        .insert(e.id, Status::Removed("the chart was deleted".into()).into());
                }
            }
        }
    }

    fn field_anchors(&mut self) {
        let name_at = |blocks: &[Block], e: &Entry| match inline_at(blocks, &e.path)
            .and_then(|i| i.units.get(e.start.unwrap_or(0)))
            .map(|u| &u.atom)
        {
            Some(Atom::Field(f)) => Some(f.name.clone()),
            _ => None,
        };
        let mut covered: HashSet<(Path, usize)> = HashSet::new();
        let mut orphans: Vec<&'a Entry> = vec![];
        for e in self.entries {
            if e.kind != Kind::Wrap || e.meta.tag != FORM_FIELD {
                continue;
            }
            match self.out.get(&e.id).map(|o| &o.status) {
                Some(Status::Placed { entry, .. })
                    if entry.end == entry.start.map(|s| s + 1)
                        && name_at(self.new, entry).is_some()
                        && name_at(self.new, entry) == name_at(self.old, e) =>
                {
                    covered.insert((entry.path.clone(), entry.start.unwrap_or(0)));
                }
                Some(Status::Refused(_)) => {}
                _ => orphans.push(e),
            }
        }
        let mut free: Vec<(Path, usize, String)> = vec![];
        for (path, inl) in paras(self.new) {
            for (c, u) in inl.into_iter().flat_map(|i| i.units.iter()).enumerate() {
                if let Atom::Field(f) = &u.atom {
                    if !covered.contains(&(path.clone(), c)) {
                        free.push((path.clone(), c, f.name.clone()));
                    }
                }
            }
        }
        for e in orphans {
            let name = name_at(self.old, e);
            match free.iter().position(|f| Some(&f.2) == name.as_ref()) {
                Some(k) => {
                    let (path, c, _) = free.remove(k);
                    self.out.insert(e.id, placed(e, path, c, c + 1));
                }
                None => {
                    self.out.insert(
                        e.id,
                        Status::Removed("the form field was deleted".into()).into(),
                    );
                }
            }
        }
    }

    /// A comment balloon wrap must still cover exactly one `<comment>` atom;
    /// range markers of a deleted comment go with it.
    fn comment_anchors(&mut self) {
        let ids: Vec<u64> = self
            .entries
            .iter()
            .filter(|e| e.kind == Kind::Wrap && e.meta.tag == "w:commentReference")
            .map(|e| e.id)
            .collect();
        for id in ids {
            let Some(o) = self.out.get(&id) else {
                continue;
            };
            let Status::Placed { entry, .. } = &o.status else {
                continue;
            };
            if covers_comment(self.new, entry) {
                continue;
            }
            self.out
                .insert(id, Status::Removed("the comment was deleted".into()).into());
        }
        let mut live = HashSet::new();
        for e in self.entries {
            if !matches!(
                self.out.get(&e.id).map(|o| &o.status),
                Some(Status::Placed { .. })
            ) {
                continue;
            }
            if let Some(cid) = comment_id(e) {
                live.insert(cid);
            }
        }
        let markers: Vec<u64> = self
            .entries
            .iter()
            .filter(|e| {
                e.kind == Kind::Marker
                    && matches!(
                        e.meta.tag.as_str(),
                        "w:commentRangeStart" | "w:commentRangeEnd"
                    )
            })
            .map(|e| e.id)
            .collect();
        for id in markers {
            let Some(e) = self.entries.iter().find(|x| x.id == id) else {
                continue;
            };
            let cid = e.xml.first().and_then(|x| w_id(x));
            if cid.is_some_and(|c| live.contains(&c)) {
                continue;
            }
            if !matches!(
                self.out.get(&id).map(|o| &o.status),
                Some(Status::Placed { .. })
            ) {
                continue;
            }
            self.out
                .insert(id, Status::Removed("the comment was deleted".into()).into());
        }
    }

    fn offset_entries(&self, path: &Path) -> Vec<&'a Entry> {
        self.entries_at(path)
            .into_iter()
            .filter(|e| e.kind.is_offset() && !e.spans_paragraphs())
            .collect()
    }

    /// A wrap whose begin and end sit in different paragraphs: map each
    /// end with its own paragraph. Deleting the first or last paragraph
    /// removes the field; a split of a boundary keeps begin/end with the
    /// pieces that still hold them; a reorder is refused.
    fn spanning_wraps(&mut self) {
        let ids: Vec<u64> = self
            .entries
            .iter()
            .filter(|e| e.spans_paragraphs() && !self.handled.contains(&e.id))
            .map(|e| e.id)
            .collect();
        for id in ids {
            let Some(e) = self.entries.iter().find(|x| x.id == id) else {
                continue;
            };
            let e = e.clone();
            self.place_spanning(&e);
        }
    }

    /// Where a spanning wrap's begin or end sits after the edit. A split of
    /// that paragraph follows the piece that still holds the offset; a
    /// deleted paragraph is `None`.
    fn map_span_end(&self, old_path: &Path, pos: usize, right: bool) -> Option<(Path, usize)> {
        if let Some(segs) = self.al.cross.get(old_path) {
            let hits: Vec<(Path, usize)> = segs
                .iter()
                .filter(|s| s.0 <= pos && pos <= s.1)
                .map(|s| (s.2.clone(), pos - s.0 + s.3))
                .collect();
            return if right {
                hits.last().cloned()
            } else {
                hits.first().cloned()
            };
        }
        // A join removes the second paragraph as a block; the global
        // stream still has it and maps it into the surviving paragraph.
        // Try that before `para_map`, which has no entry for a merged-away
        // path.
        if let Some(g) = &self.al.global {
            if let Some(&b) = g.old.base.get(old_path) {
                return g.new.locate(map_pos(&g.ops, b + pos, right));
            }
        }
        if let Some(np) = self.para_map.get(old_path) {
            let p = self.map_offset(old_path, np, pos, right);
            return Some((np.clone(), p));
        }
        // A block content control can open or close on a table: that path
        // is not a paragraph, so `para_map` and the global stream omit it.
        if old_path.len() == 1 {
            let i = old_path[0];
            if !matches!(self.old.get(i), Some(Block::Para(_))) {
                if let Some(j) = self.al.bmap.get(i).copied().flatten() {
                    return Some((vec![j], pos));
                }
            }
        }
        None
    }

    fn place_spanning(&mut self, e: &Entry) {
        let Some(end_old) = e.meta.end_path.clone() else {
            return;
        };
        let start = e.start.unwrap_or(0);
        let en = e.end.unwrap_or(0);
        match (
            self.map_span_end(&e.path, start, true),
            self.map_span_end(&end_old, en, false),
        ) {
            (None, None) => self.set(e, Status::Removed("all of its text was deleted".into())),
            (None, Some(_)) => {
                self.set(e, Status::Removed("its first paragraph was deleted".into()))
            }
            (Some(_), None) => {
                self.set(e, Status::Removed("its last paragraph was deleted".into()))
            }
            (Some((fp, a)), Some((lp, b))) => {
                let mut x = e.clone();
                x.path = fp.clone();
                x.start = Some(a);
                if fp == lp {
                    if en > start && b <= a {
                        self.set(e, Status::Removed("all of its text was deleted".into()));
                        return;
                    }
                    x.end = Some(b.max(a));
                    // A block content control stays a block wrap even when
                    // its first and last paragraphs are the same one.
                    if e.meta.tag == "w:sdt/block" {
                        x.meta.end_path = Some(lp);
                    } else {
                        x.meta.end_path = None;
                    }
                } else if lp < fp {
                    self.set(
                        e,
                        Status::Refused(
                            "the wrapper's begin and end are no longer in order".into(),
                        ),
                    );
                    return;
                } else {
                    x.meta.end_path = Some(lp);
                    x.end = Some(b);
                }
                if e.meta.tag == "w:sdt/block" {
                    self.snap_block_sdt(&mut x);
                }
                self.set(
                    e,
                    Status::Placed {
                        entry: x,
                        pieces: vec![],
                    },
                );
            }
        }
    }

    /// A block `w:sdt` wraps whole body blocks, not a character range.
    /// After a join (or a split) at a boundary, start/end become the first
    /// paragraph's start and the last paragraph's length so export — which
    /// emits the `sdt` around those blocks — and re-import agree.
    fn snap_block_sdt(&self, x: &mut Entry) {
        if content_at(self.new, &x.path).is_some() {
            x.start = Some(0);
        }
        let end_path = x.meta.end_path.clone().unwrap_or_else(|| x.path.clone());
        if let Some(inl) = content_at(self.new, &end_path) {
            x.end = Some(inl.units.len());
        }
    }

    fn map_offset(&self, old_path: &Path, new_path: &Path, p: usize, right: bool) -> usize {
        let ops = match self.al.para_ops.get(old_path) {
            Some(o) => o.clone(),
            None => match (inline_at(self.old, old_path), inline_at(self.new, new_path)) {
                (Some(old), Some(new)) => {
                    let (ok, nk) = (keys(old), keys(new));
                    if ok == nk {
                        diff::equal_ops(ok.len())
                    } else {
                        diff::opcodes(&ok, &nk)
                    }
                }
                _ => return p,
            },
        };
        map_pos(&ops, p, right)
    }

    /// Oracle: a true split/join map.
    fn cross_map(&mut self) {
        let cross = &self.al.cross;
        for (path, segs) in cross {
            let mp = |pos: usize, right: bool| {
                let hits: Vec<(Path, usize)> = segs
                    .iter()
                    .filter(|s| s.0 <= pos && pos <= s.1)
                    .map(|s| (s.2.clone(), pos - s.0 + s.3))
                    .collect();
                if right {
                    hits.last().cloned()
                } else {
                    hits.first().cloned()
                }
                .unwrap()
            };
            for e in self.offset_entries(path) {
                self.handled.insert(e.id);
                let (s, en) = (e.start.unwrap(), e.end.unwrap());
                match e.kind {
                    Kind::Marker | Kind::Rmarker => {
                        let (np, p) = mp(s, e.meta.opens);
                        self.out.insert(e.id, placed(e, np, p, p));
                    }
                    Kind::Run if s == en => {
                        let (np, p) = mp(s, false);
                        self.out.insert(e.id, placed(e, np, p, p));
                    }
                    Kind::Wrap => {
                        let ((a, s2), (b, e2)) = (mp(s, true), mp(en, false));
                        let o = if a != b {
                            Status::Refused("a wrapper cannot span two paragraphs".into()).into()
                        } else {
                            placed(e, a, s2, e2)
                        };
                        self.out.insert(e.id, o);
                    }
                    _ => {
                        let chars: Vec<(Path, usize, Option<usize>)> = (s..en)
                            .filter_map(|c| {
                                segs.iter()
                                    .find(|g| g.0 <= c && c < g.1)
                                    .map(|g| (g.2.clone(), c - g.0 + g.3, Some(c - s)))
                            })
                            .collect();
                        self.place_run(e, chars);
                    }
                }
            }
        }
    }

    /// The document-level map: text can carry its entries into another
    /// paragraph (split, join, move-and-edit).
    fn global_map(&mut self, g: &Global) {
        let (old, new, ops) = (&g.old, &g.new, &g.ops);
        let mut survived = vec![false; old.text.len()];
        for o in ops {
            if o.tag == Tag::Equal && (o.i2 - o.i1 >= g.min_equal || o.i2 - o.i1 == old.text.len())
            {
                survived[o.i1..o.i2].fill(true);
            }
        }
        let mut old_owner: Vec<Option<u64>> = vec![None; old.text.len()];
        for e in self.entries {
            if e.kind == Kind::Run {
                if let Some(&b) = old.base.get(&e.path) {
                    let n = old.lens[&e.path];
                    for c in e.start.unwrap()..e.end.unwrap().min(n) {
                        old_owner[b + c] = Some(e.id);
                    }
                }
            }
        }
        let mut right = HashSet::new();
        for path in &old.order {
            let b = old.base[path];
            right.extend(self.joined_starts(
                path,
                ops,
                Some((b, &old.text)),
                path,
                Some(&new.text),
            ));
        }
        let mut new_owner: Vec<Option<u64>> = vec![None; new.text.len()];
        let mut new_src: Vec<Option<usize>> = vec![None; new.text.len()];
        for o in ops {
            for j in o.j1..o.j2 {
                if o.tag == Tag::Equal {
                    new_owner[j] = old_owner[o.i1 + (j - o.j1)];
                    new_src[j] = Some(o.i1 + (j - o.j1));
                    continue;
                }
                let mut src = if o.tag == Tag::Replace {
                    o.i1 as isize
                } else {
                    o.i1 as isize - 1
                };
                if src < 0
                    || old.text[src as usize] == SEP
                    || (o.tag == Tag::Insert && right.contains(&o.i1))
                {
                    src = o.i1 as isize; // inserted at a paragraph start: join the run on the right
                }
                // Replaced text that starts with a paragraph mark takes the run of
                // the first character it replaces.
                if o.tag == Tag::Replace && old.text[src as usize] == SEP {
                    src = (o.i1..o.i2).find(|&k| old.text[k] != SEP).unwrap_or(o.i1) as isize;
                }
                let src = (src as usize).min(old.text.len().saturating_sub(1));
                let Some((p, _)) = old.char_at(src) else {
                    continue;
                };
                let lo = old.base[&p];
                new_owner[j] = resolve_in(&old_owner, src, lo, lo + old.lens[&p]);
            }
        }
        let starts: HashMap<u64, usize> = self
            .entries
            .iter()
            .filter(|e| e.kind == Kind::Run)
            .filter_map(|e| Some((e.id, old.base.get(&e.path)? + e.start?)))
            .collect();
        let mut owned: HashMap<u64, Vec<(Path, usize, Option<usize>)>> = HashMap::new();
        for (j, o) in new_owner.iter().enumerate() {
            if let (Some(o), true) = (o, new.text[j] != SEP) {
                if let Some((p, c)) = new.char_at(j) {
                    // Its offset in its run, when it is one of the run's own kept characters.
                    let at = new_src[j]
                        .filter(|&k| old_owner[k] == Some(*o))
                        .and_then(|k| starts.get(o).and_then(|&b| k.checked_sub(b)));
                    owned.entry(*o).or_default().push((p, c, at));
                }
            }
        }
        for path in &old.order {
            let (b, n) = (old.base[path], old.lens[path]);
            if !survived[b..b + n].iter().any(|&x| x) {
                continue; // wholly deleted (or moved unchanged): the per-block rules apply
            }
            for e in self.offset_entries(path) {
                if !self.handled.insert(e.id) {
                    continue; // already placed by a wider map
                }
                let (s, en) = (e.start.unwrap(), e.end.unwrap());
                let o = match e.kind {
                    Kind::Run if en > s => {
                        self.place_run(e, owned.remove(&e.id).unwrap_or_default());
                        continue;
                    }
                    Kind::Wrap => {
                        let (a, z) = self.wrap_ends(
                            e,
                            ops,
                            path,
                            Some((b, &old.text)),
                            path,
                            Some(&new.text),
                        );
                        let (a, z) = (new.locate(a), new.locate(z));
                        match (a, z) {
                            (Some(a), Some(z)) if a.0 == z.0 => {
                                if en > s && z.1 <= a.1 {
                                    Status::Removed("all of its text was deleted".into()).into()
                                } else {
                                    placed(e, a.0, a.1, z.1)
                                }
                            }
                            _ => Status::Refused(
                                "its two ends now fall in different paragraphs".into(),
                            )
                            .into(),
                        }
                    }
                    _ => match new.locate(map_pos(ops, b + s, e.meta.opens)) {
                        Some((p, loc)) => placed(e, p, loc, loc),
                        None => {
                            let x = Entry {
                                kind: Kind::Tail,
                                ..moved(e, vec![], None, None)
                            };
                            Status::Placed {
                                entry: x,
                                pieces: vec![],
                            }
                            .into()
                        }
                    },
                };
                self.out.insert(e.id, o);
            }
        }
    }
}

/// The `meta.tag` of a wrap holding a picture's XML (§5.2): it covers one
/// [`Atom::Picture`].
pub const PICTURE: &str = "picture";

/// The `meta.tag` of a wrap holding a Document line's drawing (§5.1): it
/// covers one [`Atom::Line`].
pub const LINE: &str = "line";

/// The `meta.tag` of a wrap holding a form field's XML (§5.2): it covers
/// one [`Atom::Field`].
pub const FORM_FIELD: &str = "formfield";

/// The `meta.tag` of a wrap holding a Document chart's drawing (§5.2): it
/// covers one [`Atom::Chart`].
pub const CHART: &str = "chart";

/// The `meta.tag` of a wrap holding a Word equation's OMML (`m:oMath` or
/// `m:oMathPara`, §5.2): it covers one [`Atom::Math`].
pub const MATH: &str = "m:oMath";

fn covers_chart(blocks: &[Block], e: &Entry) -> bool {
    covers_atom(blocks, e, |a| matches!(a, Atom::Chart(_)))
}

fn covers_line(blocks: &[Block], e: &Entry) -> bool {
    covers_atom(blocks, e, |a| matches!(a, Atom::Line))
}

fn covers_picture(blocks: &[Block], e: &Entry) -> bool {
    covers_atom(blocks, e, |a| matches!(a, Atom::Picture(_)))
}

fn covers_comment(blocks: &[Block], e: &Entry) -> bool {
    covers_atom(blocks, e, |a| matches!(a, Atom::Comment(_)))
}

fn covers_math(blocks: &[Block], e: &Entry) -> bool {
    covers_atom(blocks, e, |a| matches!(a, Atom::Math(_)))
}

fn covers_note(blocks: &[Block], e: &Entry) -> bool {
    covers_atom(blocks, e, |a| matches!(a, Atom::NoteRef(_)))
}

fn covers_atom(blocks: &[Block], e: &Entry, pred: impl Fn(&Atom) -> bool) -> bool {
    let Some(inl) = inline_at(blocks, &e.path) else {
        return false;
    };
    let (s, en) = (e.start.unwrap_or(0), e.end.unwrap_or(0));
    en == s + 1 && inl.units.get(s).is_some_and(|u| pred(&u.atom))
}

fn textbox_at<'b>(blocks: &'b [Block], e: &Entry) -> Option<&'b [String]> {
    let (s, en) = (e.start?, e.end?);
    if en != s + 1 {
        return None;
    }
    match &inline_at(blocks, &e.path)?.units.get(s)?.atom {
        Atom::TextBox(ps) => Some(ps),
        _ => None,
    }
}

fn covers_revision(blocks: &[Block], e: &Entry) -> bool {
    let Some(inl) = inline_at(blocks, &e.path) else {
        return false;
    };
    let (s, en) = (e.start.unwrap_or(0), e.end.unwrap_or(0));
    if en != s + 1 {
        return false;
    }
    matches!(
        (e.meta.tag.as_str(), inl.units.get(s).map(|u| &u.atom)),
        ("w:ins", Some(Atom::Ins(_))) | ("w:del", Some(Atom::Del(_)))
    )
}

fn w_id(xml: &str) -> Option<String> {
    let key = "w:id=\"";
    let i = xml.find(key)?;
    let rest = &xml[i + key.len()..];
    Some(rest[..rest.find('"')?].to_string())
}

fn comment_id(e: &Entry) -> Option<String> {
    if e.meta.tag == "w:commentReference"
        || e.meta.keep.as_ref().is_some_and(|k| k.kind == "comment")
        || e.xml.iter().any(|x| x.contains("commentReference"))
    {
        e.xml.iter().find_map(|x| {
            if x.contains("commentReference") {
                w_id(x)
            } else {
                None
            }
        })
    } else {
        None
    }
}

fn inline_at<'b>(blocks: &'b [Block], path: &Path) -> Option<&'b Inline> {
    paras(blocks)
        .into_iter()
        .find(|(p, _)| p == path)
        .and_then(|(_, i)| i)
}

/// `e` re-anchored at `path`.
fn moved(e: &Entry, path: Path, start: Option<usize>, end: Option<usize>) -> Entry {
    Entry {
        path,
        start,
        end,
        ..e.clone()
    }
}

fn placed(e: &Entry, path: Path, s: usize, en: usize) -> Outcome {
    Status::Placed {
        entry: moved(e, path, Some(s), Some(en)),
        pieces: vec![],
    }
    .into()
}

/// The new revision's entries: placed entries, runs split into pieces with
/// fresh ids.
pub fn placed_entries(
    entries: &[Entry],
    outcomes: &HashMap<u64, Outcome>,
    next_id: &mut u64,
) -> Vec<Entry> {
    let mut out = vec![];
    for e in entries {
        let Some(Outcome {
            status: Status::Placed { entry, pieces },
            ..
        }) = outcomes.get(&e.id)
        else {
            continue;
        };
        if pieces.is_empty() {
            out.push(entry.clone());
            continue;
        }
        let mut from = 0;
        for (k, (path, s, en)) in pieces.iter().enumerate() {
            let mut x = moved(entry, path.clone(), Some(*s), Some(*en));
            if !entry.meta.aux_at.is_empty() {
                // Each piece keeps the items of its own characters.
                let to = from + (en - s);
                let mine: Vec<usize> = (0..entry.meta.aux_at.len())
                    .filter(|&i| (from..to).contains(&entry.meta.aux_at[i]))
                    .collect();
                x.meta.aux = mine.iter().map(|&i| entry.meta.aux[i].clone()).collect();
                x.meta.aux_at = mine.iter().map(|&i| entry.meta.aux_at[i] - from).collect();
                from = to;
            }
            if k > 0 {
                x.id = *next_id;
                *next_id += 1;
                x.seq = entry.seq + k as u64;
            }
            out.push(x);
        }
    }
    out
}
