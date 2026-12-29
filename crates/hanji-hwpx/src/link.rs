//! New links (DESIGN.md §5.2): `[text](address)` becomes a `HYPERLINK`
//! field, its begin and end controls around the text. The text shows only
//! the words, as a read of the written file does.

use hanji_core::links::{already_a_link, cuts, in_a_box, place, NewLink};
use hanji_core::{Block, Entry, Kind, Meta, Remainder};

use crate::owpml::keep_kind;
use crate::xml::{self, Element, Node, Scope};

const BEGIN: &str = "hp:fieldBegin";
const END: &str = "hp:fieldEnd";
const PARAMETERS: &str = "hp:parameters";
/// The control id `%hlk`, which Hancom writes as a link's `fieldid`.
const LINK_CONTROL: u32 = u32::from_be_bytes(*b"%hlk");
const FIRST_FIELD_ID: u64 = 2_000_000_000;

/// Writes the links of `blocks` into `rem` and takes them out of the
/// blocks. The ones that cannot be written stay, and their reasons come back.
pub(crate) fn apply(blocks: &mut [Block], rem: &mut Remainder) -> Vec<String> {
    place(blocks, &mut |link| write(rem, link))
}

/// A field with its begin, its end or both in one paragraph.
struct Field {
    begin: Option<(usize, usize)>,
    end: Option<usize>,
    is_link: bool,
}

fn write(rem: &mut Remainder, link: &NewLink<'_>) -> Result<(), String> {
    check_objects(rem, link)?;
    let covered = covered_by(rem, link)?;
    let scope: Scope = rem.namespaces.iter().cloned().collect();
    if let Some(i) = covered {
        let e = &mut rem.entries[i];
        let mut ctrl = xml::fragment(&e.xml[0]);
        if let Some(field) = ctrl.child_mut(BEGIN) {
            if command_of(field).as_deref() == Some(command(link.address).as_str()) {
                return Ok(());
            }
            field.children.retain(|n| !is_parameters(n));
            field.children.insert(0, parameters(link.address));
        }
        e.fp = xml::fp(&scope, &[Some(&ctrl)]);
        e.xml[0] = ctrl.to_xml();
        return Ok(());
    }
    let id = free_field_id(rem).to_string();
    let field_id = LINK_CONTROL.to_string();
    let mut begin = Element::new(BEGIN)
        .with_attr("id", &id)
        .with_attr("type", "HYPERLINK")
        .with_attr("name", "")
        .with_attr("editable", "0")
        .with_attr("dirty", "0")
        .with_attr("zorder", "-1")
        .with_attr("fieldid", &field_id);
    begin.children.push(parameters(link.address));
    let end = Element::new(END)
        .with_attr("beginIDRef", &id)
        .with_attr("fieldid", &field_id);
    let last = rem.entries.iter().map(|e| e.seq).max().unwrap_or(0);
    for (field, at, unit, seq) in [
        (begin, link.start, link.start, last + 1),
        (end, link.end, link.end - 1, 0),
    ] {
        let opens = field.is(BEGIN);
        let tag = field.name.clone();
        let mut ctrl = Element::new("hp:ctrl");
        ctrl.children.push(Node::El(field));
        let run = run_over(rem, link.path, unit);
        let mut x = vec![ctrl.to_xml()];
        x.extend(run.map(|r| r.xml[0].clone()));
        let run = run.map(|r| r.id);
        rem.entries.push(Entry {
            id: rem.next_id,
            kind: Kind::Marker,
            fp: xml::fp(&scope, &[Some(&ctrl)]),
            xml: x,
            path: link.path.to_vec(),
            start: Some(at),
            end: Some(at),
            seq,
            meta: Meta {
                run,
                tag,
                durable: true,
                opens,
                ..Default::default()
            },
        });
        rem.next_id += 1;
    }
    Ok(())
}

/// The run the unit `unit` of the paragraph at `path` is in.
fn run_over<'a>(rem: &'a Remainder, path: &[usize], unit: usize) -> Option<&'a Entry> {
    rem.entries.iter().find(|e| {
        e.kind == Kind::Run
            && e.path == path
            && e.start.is_some_and(|s| s <= unit)
            && e.end.is_some_and(|end| unit < end)
    })
}

fn check_objects(rem: &Remainder, link: &NewLink<'_>) -> Result<(), String> {
    for e in &rem.entries {
        let (Kind::Wrap, Some(start), Some(end)) = (e.kind, e.start, e.end) else {
            continue;
        };
        if e.path != link.path || end <= link.start || link.end <= start {
            continue;
        }
        let is_box = keep_kind(&e.meta.tag) == "drawing";
        if is_box && start <= link.start && link.end <= end {
            return Err(in_a_box(link.address));
        }
        if start < link.start || link.end < end {
            return Err(cuts(
                link.address,
                if is_box { "a text box" } else { "a number" },
            ));
        }
    }
    Ok(())
}

/// The begin of a link the file already has over exactly these words.
fn covered_by(rem: &Remainder, link: &NewLink<'_>) -> Result<Option<usize>, String> {
    let is_inside = |at: usize| link.start < at && at < link.end;
    let mut exact = None;
    for f in fields_at(rem, link.path) {
        let from = f.begin.map(|(_, at)| at);
        let is_over =
            from.is_none_or(|at| at <= link.start) && f.end.is_none_or(|at| link.end <= at);
        if f.is_link {
            match (f.begin, f.end) {
                (Some((i, start)), Some(end)) if (start, end) == (link.start, link.end) => {
                    exact = Some(i);
                    continue;
                }
                _ if is_over || from.is_some_and(is_inside) || f.end.is_some_and(is_inside) => {
                    return Err(already_a_link(link.address));
                }
                _ => {}
            }
        }
        if from.is_some_and(is_inside) != f.end.is_some_and(is_inside) {
            return Err(cuts(link.address, "a field"));
        }
    }
    Ok(exact)
}

fn fields_at(rem: &Remainder, path: &[usize]) -> Vec<Field> {
    let mut out: Vec<Field> = vec![];
    let mut open: Vec<(String, usize)> = vec![];
    let mut markers: Vec<(usize, &Entry)> = rem
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind == Kind::Marker && e.path == path)
        .collect();
    markers.sort_by_key(|(_, e)| (e.start, e.seq));
    for (i, e) in markers {
        let (Some(at), Some(x)) = (e.start, e.xml.first()) else {
            continue;
        };
        let ctrl = xml::fragment(x);
        if let Some(b) = ctrl.child(BEGIN) {
            open.push((b.get("id").unwrap_or_default(), out.len()));
            out.push(Field {
                begin: Some((i, at)),
                end: None,
                is_link: b.attr("type") == Some("HYPERLINK"),
            });
        } else if let Some(end) = ctrl.child(END) {
            let id = end.get("beginIDRef").unwrap_or_default();
            match open.iter().rposition(|(b, _)| *b == id) {
                Some(k) => out[open.remove(k).1].end = Some(at),
                None => out.push(Field {
                    begin: None,
                    end: Some(at),
                    is_link: false,
                }),
            }
        }
    }
    out
}

/// A field id no stored control has.
fn free_field_id(rem: &Remainder) -> u64 {
    (FIRST_FIELD_ID + rem.next_id..)
        .find(|id| {
            let quoted = format!("\"{id}\"");
            !rem.entries
                .iter()
                .flat_map(|e| &e.xml)
                .any(|x| x.contains(&quoted))
        })
        .expect("a file has fewer fields than numbers")
}

/// The field's parameters, as Hancom writes them for a web or mail address.
fn parameters(address: &str) -> Node {
    let category = if is_mail(address) {
        "HWPHYPERLINK_TYPE_EMAIL"
    } else {
        "HWPHYPERLINK_TYPE_URL"
    };
    let command = command(address);
    let values = [
        ("hp:integerParam", "Prop", "0"),
        ("hp:stringParam", "Command", command.as_str()),
        ("hp:stringParam", "Path", address),
        ("hp:stringParam", "Category", category),
        (
            "hp:stringParam",
            "TargetType",
            "HWPHYPERLINK_TARGET_BOOKMARK",
        ),
        (
            "hp:stringParam",
            "DocOpenType",
            "HWPHYPERLINK_JUMP_CURRENTTAB",
        ),
    ];
    let mut out = Element::new(PARAMETERS)
        .with_attr("cnt", &values.len().to_string())
        .with_attr("name", "");
    for (tag, name, value) in values {
        let mut e = Element::new(tag).with_attr("name", name);
        e.children.push(Node::Text(xml::escape_text(value)));
        out.children.push(Node::El(e));
    }
    Node::El(out)
}

/// The address, its kind (1 the web, 2 mail), the kind of object it names
/// and the window it opens in, with the address's own signs escaped.
fn command(address: &str) -> String {
    let mut out = String::with_capacity(address.len() + 16);
    for c in address.chars() {
        if matches!(c, '\\' | ':' | ';' | '#' | '?') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push_str(if is_mail(address) {
        ";2;0;0;"
    } else {
        ";1;0;0;"
    });
    out
}

fn is_mail(address: &str) -> bool {
    address.to_ascii_lowercase().starts_with("mailto:")
}

fn is_parameters(n: &Node) -> bool {
    matches!(n, Node::El(e) if e.is(PARAMETERS))
}

fn command_of(field: &Element) -> Option<String> {
    let p = field.child(PARAMETERS)?;
    let c = p.elements().find(|e| e.attr("name") == Some("Command"))?;
    Some(c.text_of(&["hp:stringParam"]))
}
