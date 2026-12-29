//! The links a text writes, `[text](address)` (DESIGN.md §5.2). A home
//! file keeps a link as a wrapper of its own, which the text does not
//! show, so an engine turns each new one into remainder entries here.

use hanji_format::{Atom, Cell, Inline, SpanKind};

use crate::model::Block;

const SCHEMES: [&str; 3] = ["http://", "https://", "mailto:"];

/// One link the text writes: the units `start..end` of the paragraph at
/// `path`, and where it goes.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct NewLink<'a> {
    pub path: &'a [usize],
    pub start: usize,
    pub end: usize,
    pub address: &'a str,
}

/// Gives every link of `blocks` to `write`, and takes it out of the blocks
/// once it is written. A link `write` refuses stays; the reasons come back.
pub fn place(
    blocks: &mut [Block],
    write: &mut dyn FnMut(&NewLink<'_>) -> Result<(), String>,
) -> Vec<String> {
    let mut refused = vec![];
    let mut take = |path: &[usize], content: &mut Inline| {
        content.spans.retain(|s| {
            let SpanKind::Link(address) = &s.kind else {
                return true;
            };
            if s.start == s.end {
                return false;
            }
            let link = NewLink {
                path,
                start: s.start,
                end: s.end,
                address,
            };
            write(&link).map_err(|why| refused.push(why)).is_err()
        });
    };
    for (bi, b) in blocks.iter_mut().enumerate() {
        match b {
            Block::Para(p) => take(&[bi], &mut p.content),
            Block::Table(t) => {
                for (ri, row) in t.rows.iter_mut().enumerate() {
                    for (ci, c) in row.iter_mut().enumerate() {
                        let Cell::Text(paras) = c else { continue };
                        for (k, p) in paras.iter_mut().enumerate() {
                            take(&[bi, ri, ci, k], &mut p.content);
                        }
                    }
                }
            }
            Block::Keep(_) | Block::Head(_) => {}
        }
    }
    refused
}

/// The words and the address of each link `blocks` write, in order.
pub fn written(blocks: &[Block]) -> Vec<(String, String)> {
    fn add(out: &mut Vec<(String, String)>, i: &Inline) {
        for s in &i.spans {
            let SpanKind::Link(address) = &s.kind else {
                continue;
            };
            let words = i.units[s.start..s.end]
                .iter()
                .filter_map(|u| match u.atom {
                    Atom::Char(c) => Some(c),
                    _ => None,
                })
                .collect();
            out.push((words, address.clone()));
        }
    }
    let mut out = vec![];
    for b in blocks {
        match b {
            Block::Para(p) => add(&mut out, &p.content),
            Block::Table(t) => {
                for c in t.rows.iter().flatten() {
                    if let Cell::Text(paras) = c {
                        for p in paras {
                            add(&mut out, &p.content);
                        }
                    }
                }
            }
            Block::Keep(_) | Block::Head(_) => {}
        }
    }
    out
}

/// Why `address` cannot be a new link's, if it cannot: a file never gets a
/// link that opens a file or runs a script on the reader's computer.
pub(crate) fn address_problem(address: &str) -> Option<String> {
    let lower = address.to_ascii_lowercase();
    let known = SCHEMES
        .iter()
        .any(|s| lower.strip_prefix(s).is_some_and(|rest| !rest.is_empty()));
    (!known || address.chars().any(|c| c.is_whitespace() || c.is_control())).then(|| {
        format!(
            "the link address {address:?} cannot be written: an address starts with http://, https:// or mailto: and has no spaces."
        )
    })
}

/// What an engine says of a link over text that is a link already.
pub fn already_a_link(address: &str) -> String {
    format!(
        "the link to {address} covers part of a link the file already has: write the new link over exactly that link's text, or beside it."
    )
}

/// What an engine says of a link that would cut `what` in two.
pub fn cuts(address: &str, what: &str) -> String {
    format!(
        "the link to {address} starts or ends inside {what}: write it over the whole of it, or inside the text around it."
    )
}

/// What an engine says of a link over words a text box holds.
pub fn in_a_box(address: &str) -> String {
    format!(
        "the link to {address} is inside a text box, whose words cannot be a link: write it in a paragraph of the body."
    )
}
