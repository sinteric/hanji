use std::collections::BTreeMap;

use hanji_core::{Block, Entry, Part};
use hanji_format::{Atom, FieldKind, FormField, TextType};
use hanji_package::package;
use hanji_package::xml::{self, Element, Node};

use crate::ooxml::{is_form_field, MARKERS};

const CORE_PART: &str = "docProps/core.xml";
const CORE_STORE: &str = "{6C3C8BC8-F283-45AE-878A-BAB7291924A1}";
const CORE_NS: &str = "http://schemas.openxmlformats.org/package/2006/metadata/core-properties";
const DC_NS: &str = "http://purl.org/dc/elements/1.1/";
const CORE_TEXT: &[(&str, &str)] = &[
    (DC_NS, "title"),
    (DC_NS, "subject"),
    (DC_NS, "creator"),
    (DC_NS, "description"),
    (CORE_NS, "keywords"),
    (CORE_NS, "category"),
    (CORE_NS, "contentStatus"),
];
const PR_PARTS: &[&str] = &[
    "rPr",
    "alias",
    "tag",
    "id",
    "lock",
    "placeholder",
    "showingPlcHdr",
    "dataBinding",
    "date",
    "comboBox",
    "dropDownList",
    "text",
    "color",
    "appearance",
];
const PLACEHOLDER_STYLE: &str = "PlaceholderText";
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Prop {
    ns: &'static str,
    local: String,
}

impl Prop {
    fn label(&self) -> String {
        let prefix = if self.ns == DC_NS { "dc" } else { "cp" };
        format!("{prefix}:{}", self.local)
    }
}

pub(crate) type Core = BTreeMap<Prop, String>;

enum Kind {
    Date(Picture),
    List { combo: bool, items: Vec<Item> },
    Bound(Prop),
}

struct Item {
    display: String,
    value: String,
}

struct Control {
    kind: Kind,
    name: String,
    disabled: bool,
    placeholder: bool,
}

fn on(e: &Element) -> bool {
    !matches!(e.get("w:val").as_deref(), Some("0" | "false" | "off"))
}

fn val(e: &Element, child: &str) -> Option<String> {
    e.child(child).and_then(|c| c.get("w:val"))
}

fn of(pr: &Element) -> Option<Control> {
    if pr.elements().any(|c| !PR_PARTS.contains(&c.local())) {
        return None;
    }
    let binding = pr.child("w:dataBinding");
    let placeholder = pr.child("w:showingPlcHdr").is_some_and(on);
    let kind = if let Some(date) = pr.child("w:date") {
        if binding.is_some() {
            return None;
        }
        if val(date, "w:calendar").is_some_and(|c| c != "gregorian") {
            return None;
        }
        let english = val(date, "w:lid").is_none_or(|l| l.starts_with("en"));
        Kind::Date(Picture::parse(&val(date, "w:dateFormat")?, english)?)
    } else if let Some(list) = pr
        .child("w:comboBox")
        .or_else(|| pr.child("w:dropDownList"))
    {
        if binding.is_some() || !placeholder {
            return None;
        }
        let entries: Vec<&Element> = list.elements().filter(|e| e.is("w:listItem")).collect();
        let named = entries.iter().any(|e| e.attr("w:displayText").is_some());
        let items: Vec<Item> = entries
            .iter()
            .enumerate()
            .filter(|(k, e)| !(*k == 0 && named && e.attr("w:displayText").is_none()))
            .map(|(_, e)| {
                let value = e.get("w:value").unwrap_or_default();
                Item {
                    display: e.get("w:displayText").unwrap_or_else(|| value.clone()),
                    value,
                }
            })
            .collect();
        if items.is_empty() || items.iter().any(|i| i.display.is_empty()) {
            return None;
        }
        Kind::List {
            combo: list.is("w:comboBox"),
            items,
        }
    } else if pr.child("w:text").is_some() {
        Kind::Bound(core_prop(binding?)?)
    } else {
        return None;
    };
    Some(Control {
        kind,
        name: val(pr, "w:alias").unwrap_or_default(),
        disabled: pr
            .child("w:lock")
            .and_then(|l| l.get("w:val"))
            .is_some_and(|l| l == "contentLocked" || l == "sdtContentLocked"),
        placeholder,
    })
}

fn core_prop(binding: &Element) -> Option<Prop> {
    if !binding
        .get("w:storeItemID")
        .is_some_and(|s| s.eq_ignore_ascii_case(CORE_STORE))
    {
        return None;
    }
    let mappings = binding.get("w:prefixMappings").unwrap_or_default();
    let ns_of = |prefix: &str| -> Option<String> {
        let key = format!("xmlns:{prefix}=");
        let rest = &mappings[mappings.find(&key)? + key.len()..];
        let quote = rest.chars().next()?;
        let rest = &rest[1..];
        Some(rest[..rest.find(quote)?].to_string())
    };
    let xpath = binding.get("w:xpath")?;
    let steps: Vec<&str> = xpath.strip_prefix('/')?.split('/').collect();
    let [root, leaf] = steps[..] else {
        return None;
    };
    let step = |s: &str| -> Option<(String, String)> {
        let s = s.strip_suffix("[1]").unwrap_or(s);
        let (p, l) = s.split_once(':')?;
        Some((ns_of(p)?, l.to_string()))
    };
    let (root_ns, root_local) = step(root)?;
    if root_ns != CORE_NS || root_local != "coreProperties" {
        return None;
    }
    let (ns, local) = step(leaf)?;
    CORE_TEXT
        .iter()
        .find(|(n, l)| *n == ns && *l == local)
        .map(|(n, l)| Prop {
            ns: n,
            local: (*l).to_string(),
        })
}

fn run_text(parts: &[&Element]) -> Option<String> {
    let mut text = String::new();
    for p in parts {
        if MARKERS.contains(&p.name.as_str()) {
            continue;
        }
        if !p.is("w:r") || p.elements().any(|c| !c.is("w:rPr") && !c.is("w:t")) {
            return None;
        }
        text.push_str(&p.text_of(&["w:t"]));
    }
    (!text.contains(['\n', '\r'])).then_some(text)
}

fn read(pr: &Element, parts: &[&Element]) -> Option<(Control, FormField)> {
    let c = of(pr)?;
    let text = run_text(parts)?;
    let value = if c.placeholder { String::new() } else { text };
    let kind = match &c.kind {
        Kind::Date(p) => FieldKind::Text {
            value,
            max: None,
            ty: TextType::Date,
            format: Some(p.source.clone()),
        },
        Kind::List { items, .. } => FieldKind::Drop {
            options: items.iter().map(|i| i.display.clone()).collect(),
            value,
        },
        Kind::Bound(_) => FieldKind::Text {
            value,
            max: None,
            ty: TextType::Regular,
            format: None,
        },
    };
    let f = FormField {
        name: c.name.clone(),
        kind,
        hint: None,
        disabled: c.disabled,
    };
    Some((c, f))
}

fn value(f: &FormField) -> &str {
    match &f.kind {
        FieldKind::Text { value, .. } | FieldKind::Drop { value, .. } => value,
        FieldKind::Check { .. } => "",
    }
}

fn content(sdt: &Element) -> Vec<&Element> {
    sdt.child("w:sdtContent")
        .map(|c| c.elements().collect())
        .unwrap_or_default()
}

pub(crate) fn inline(sdt: &Element) -> Option<(FormField, Option<Prop>)> {
    let pr = sdt.child("w:sdtPr")?;
    let (c, f) = read(pr, &content(sdt))?;
    Some((f, bound(&c)))
}

pub(crate) fn block(sdt: &Element) -> Option<(FormField, Option<Prop>)> {
    let pr = sdt.child("w:sdtPr")?;
    let inner: Vec<&Element> = content(sdt)
        .into_iter()
        .filter(|e| !MARKERS.contains(&e.name.as_str()))
        .collect();
    let [p] = inner[..] else {
        return None;
    };
    if !p.is("w:p") {
        return None;
    }
    let (c, f) = read(pr, &para_parts(p))?;
    Some((f, bound(&c)))
}

pub(crate) fn is_field_pr(pr: &Element) -> bool {
    of(pr).is_some()
}

pub(crate) fn para_parts(p: &Element) -> Vec<&Element> {
    p.elements().filter(|e| !e.is("w:pPr")).collect()
}

fn bound(c: &Control) -> Option<Prop> {
    match &c.kind {
        Kind::Bound(p) => Some(p.clone()),
        _ => None,
    }
}

pub(crate) fn agrees(f: &FormField, prop: Option<&Prop>, core: &Core) -> bool {
    prop.is_none_or(|p| core.get(p).map_or("", String::as_str) == value(f))
}

pub(crate) fn core(parts: &[Part]) -> Core {
    let mut out = Core::new();
    let Some(d) = package::get(parts, CORE_PART).and_then(|d| xml::parse(d).ok()) else {
        return out;
    };
    for e in d.root.elements() {
        let Some(ns) = ns_of(&d.root, e) else {
            continue;
        };
        if let Some((n, l)) = CORE_TEXT.iter().find(|(n, l)| *n == ns && *l == e.local()) {
            out.insert(
                Prop {
                    ns: n,
                    local: (*l).to_string(),
                },
                e.text_of(&[e.name.as_str()]),
            );
        }
    }
    out
}

fn ns_of(root: &Element, e: &Element) -> Option<String> {
    let key = match e.name.split_once(':') {
        Some((p, _)) => format!("xmlns:{p}"),
        None => "xmlns".to_string(),
    };
    e.get(&key).or_else(|| root.get(&key))
}

pub(crate) fn fingerprint(pr: &Element) -> Element {
    let mut x = pr.clone();
    xml::remove_child(&mut x, "w:showingPlcHdr");
    x.walk_mut(&mut |e| {
        if e.is("w:date") {
            e.remove_attr("w:fullDate");
        }
        if e.is("w:comboBox") || e.is("w:dropDownList") {
            e.remove_attr("w:lastValue");
        }
    });
    x
}

pub(crate) enum Stored {
    Inline(Element),
    Block { pr: Element, parts: Vec<Element> },
}

impl Stored {
    pub(crate) fn of(e: &Entry) -> Option<Stored> {
        if !is_form_field(e) {
            return None;
        }
        let first = xml::fragment(e.xml.first()?);
        if first.is("w:sdt") {
            Some(Stored::Inline(first))
        } else if first.is("w:sdtPr") {
            Some(Stored::Block {
                pr: first,
                parts: e.xml[1..].iter().map(|x| xml::fragment(x)).collect(),
            })
        } else {
            None
        }
    }

    fn pr_parts(&self) -> Option<(&Element, Vec<&Element>)> {
        match self {
            Stored::Inline(sdt) => Some((sdt.child("w:sdtPr")?, content(sdt))),
            Stored::Block { pr, parts } => Some((pr, parts.iter().collect())),
        }
    }

    pub(crate) fn field(&self) -> Option<FormField> {
        let (pr, parts) = self.pr_parts()?;
        read(pr, &parts).map(|r| r.1)
    }

    fn bound(&self) -> Option<(Prop, FormField)> {
        let (pr, parts) = self.pr_parts()?;
        let (c, f) = read(pr, &parts)?;
        Some((bound(&c)?, f))
    }

    pub(crate) fn block_pr(&self) -> Option<&Element> {
        match self {
            Stored::Block { pr, .. } => Some(pr),
            Stored::Inline(_) => None,
        }
    }

    pub(crate) fn write(&self, new: &FormField) -> Result<Option<Written>, String> {
        let (pr, parts) = self
            .pr_parts()
            .ok_or("a stored content control has no properties")?;
        let (c, old) = read(pr, &parts).ok_or("a stored content control no longer reads as one")?;
        if let Some(p) = problem(&c, &old, new) {
            return Err(p);
        }
        if old.kind == new.kind {
            return Ok(None);
        }
        let v = value(new);
        let mut pr = pr.clone();
        xml::remove_child(&mut pr, "w:showingPlcHdr");
        match &c.kind {
            Kind::Date(p) => {
                let d = p.read(v).ok_or("the date does not read in its format")?;
                if let Some(date) = pr.child_mut("w:date") {
                    date.set("w:fullDate", &d.full());
                }
            }
            Kind::List { items, .. } => {
                let stored = items
                    .iter()
                    .find(|i| i.display == v)
                    .map_or(v, |i| i.value.as_str())
                    .to_string();
                for list in pr
                    .elements_mut()
                    .filter(|e| e.is("w:comboBox") || e.is("w:dropDownList"))
                {
                    if list.attr("w:lastValue").is_some() {
                        list.set("w:lastValue", &stored);
                    }
                }
            }
            Kind::Bound(_) => {}
        }
        Ok(Some(Written {
            pr,
            parts: with_value(&parts, v),
        }))
    }
}

pub(crate) struct Written {
    pub(crate) pr: Element,
    pub(crate) parts: Vec<Element>,
}

impl Written {
    pub(crate) fn sdt(self, stored: &Element) -> Element {
        let mut sdt = stored.clone();
        for n in &mut sdt.children {
            let Node::El(e) = n else { continue };
            if e.is("w:sdtPr") {
                *e = self.pr.clone();
            } else if e.is("w:sdtContent") {
                e.children = self.parts.iter().cloned().map(Node::El).collect();
            }
        }
        sdt
    }
}

fn with_value(parts: &[&Element], v: &str) -> Vec<Element> {
    let first = parts.iter().position(|p| p.is("w:r"));
    let rpr = first
        .and_then(|k| parts[k].child("w:rPr"))
        .cloned()
        .map(|mut r| {
            r.children.retain(|n| {
                !matches!(n, Node::El(e) if e.is("w:rStyle") && e.get("w:val").as_deref() == Some(PLACEHOLDER_STYLE))
            });
            r
        })
        .filter(|r| r.has_elements() || !r.attrs.is_empty());
    let mut run = Element::new("w:r");
    if let Some(r) = rpr {
        run.children.push(Node::El(r));
    }
    let mut t = Element::new("w:t");
    if v.starts_with(char::is_whitespace) || v.ends_with(char::is_whitespace) {
        t.set("xml:space", "preserve");
    }
    t.children.push(Node::Text(xml::escape_text(v)));
    run.children.push(Node::El(t));
    let lead = first.unwrap_or(parts.len());
    let mut out: Vec<Element> = parts[..lead].iter().map(|p| (*p).clone()).collect();
    out.push(run);
    out.extend(
        parts[lead..]
            .iter()
            .filter(|p| !p.is("w:r"))
            .map(|p| (*p).clone()),
    );
    out
}

fn shape(f: &FormField) -> FormField {
    let mut s = f.clone();
    if let FieldKind::Text { value, .. } | FieldKind::Drop { value, .. } = &mut s.kind {
        value.clear();
    }
    s
}

fn problem(c: &Control, old: &FormField, new: &FormField) -> Option<String> {
    if shape(old) != shape(new) {
        let mut shown = shape(old);
        if let FieldKind::Text { value, .. } | FieldKind::Drop { value, .. } = &mut shown.kind {
            *value = "…".into();
        }
        return Some(format!(
            "the content control {:?} keeps its name, type, format and options as the file gives them ({}); only its value is written",
            old.name,
            hanji_format::serialize::field_text(&shown)
        ));
    }
    if old.kind == new.kind {
        return None;
    }
    if old.disabled {
        return Some(format!(
            "the content control {:?} is locked: its value does not change",
            old.name
        ));
    }
    let v = value(new);
    match &c.kind {
        Kind::Date(p) if v.is_empty() => Some(format!(
            "clearing the date control {:?} would show Word's placeholder again, which hanji does not write; give it a date written {}",
            old.name, p.source
        )),
        Kind::Date(p) => match p.read(v) {
            None => Some(format!(
                "the date control {:?} takes a date written {}; {v:?} is not one",
                old.name, p.source
            )),
            Some(d) if p.print(d) != v => Some(format!(
                "the date control {:?} shows that date as {:?} (written {}); write it so",
                old.name,
                p.print(d),
                p.source
            )),
            Some(_) => None,
        },
        Kind::List { combo, items } if !combo && !items.iter().any(|i| i.display == v) => {
            Some(format!(
                "the drop-down {:?} takes one of its options ({}); {v:?} is not one",
                old.name,
                items
                    .iter()
                    .map(|i| i.display.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        }
        Kind::List { .. } if v.is_empty() => Some(format!(
            "the content control {:?} shows its placeholder when empty, which hanji does not write; choose a value",
            old.name
        )),
        Kind::List { .. } => None,
        Kind::Bound(p) if v.is_empty() => Some(format!(
            "the content control {:?} shows the document property {}; emptying it would show Word's placeholder, which hanji does not write",
            old.name,
            p.label()
        )),
        Kind::Bound(_) => None,
    }
}

pub(crate) fn changes(blocks: &[Block], entries: &[Entry]) -> Result<Core, String> {
    let mut seen: BTreeMap<Prop, Vec<(String, String, String)>> = BTreeMap::new();
    for e in entries {
        let Some((prop, old)) = Stored::of(e).and_then(|s| s.bound()) else {
            continue;
        };
        let new = hanji_core::model::content_at(blocks, &e.path)
            .and_then(|i| i.units.get(e.start?))
            .and_then(|u| match &u.atom {
                Atom::Field(f) => Some(value(f).to_string()),
                _ => None,
            });
        let Some(new) = new else { continue };
        seen.entry(prop)
            .or_default()
            .push((old.name.clone(), value(&old).to_string(), new));
    }
    let mut out = Core::new();
    for (prop, fields) in seen {
        if fields.iter().all(|f| f.1 == f.2) {
            continue;
        }
        if let Some(other) = fields.iter().find(|f| f.2 != fields[0].2) {
            return Err(format!(
                "the content controls {:?} and {:?} show the same document property ({}): give them the same value",
                fields[0].0,
                other.0,
                prop.label()
            ));
        }
        out.insert(prop, fields[0].2.clone());
    }
    Ok(out)
}

pub(crate) fn apply(parts: &mut [Part], changes: &Core) -> Result<(), String> {
    if changes.is_empty() {
        return Ok(());
    }
    let raw = package::get(parts, CORE_PART).ok_or_else(|| {
        format!(
            "the file has no {CORE_PART}, where Word keeps the document properties its controls show"
        )
    })?;
    let mut doc = xml::parse(raw).map_err(|e| format!("{CORE_PART}: {e}"))?;
    for (prop, v) in changes {
        let root = doc.root.clone();
        let at = doc.root.children.iter().position(|n| {
            matches!(n, Node::El(e) if e.local() == prop.local && ns_of(&root, e).as_deref() == Some(prop.ns))
        });
        let text = if v.is_empty() {
            vec![]
        } else {
            vec![Node::Text(xml::escape_text(v))]
        };
        match at {
            Some(k) => {
                if let Node::El(e) = &mut doc.root.children[k] {
                    e.children = text;
                }
            }
            None => {
                let prefix = root
                    .attrs
                    .iter()
                    .find(|(k, val)| k.starts_with("xmlns:") && xml::unescape(val) == prop.ns)
                    .map(|(k, _)| k["xmlns:".len()..].to_string())
                    .ok_or_else(|| {
                        format!("{CORE_PART} declares no namespace for {}", prop.label())
                    })?;
                let mut e = Element::new(&format!("{prefix}:{}", prop.local));
                e.children = text;
                doc.root.children.push(Node::El(e));
            }
        }
    }
    put(parts, CORE_PART, xml::write_doc(&doc));
    let names: Vec<String> = parts
        .iter()
        .map(|p| p.name.clone())
        .filter(|n| {
            let n = n.strip_prefix("word/").unwrap_or("");
            n.ends_with(".xml")
                && !n.contains('/')
                && (n.starts_with("header")
                    || n.starts_with("footer")
                    || n == "footnotes.xml"
                    || n == "endnotes.xml")
        })
        .collect();
    for name in names {
        let Some(mut d) = package::get(parts, &name).and_then(|d| xml::parse(d).ok()) else {
            continue;
        };
        if sync(&mut d.root, changes) {
            put(parts, &name, xml::write_doc(&d));
        }
    }
    Ok(())
}

pub(crate) fn sync_nodes(nodes: &mut [Node], changes: &Core) {
    if changes.is_empty() {
        return;
    }
    for n in nodes {
        if let Node::El(e) = n {
            sync(e, changes);
        }
    }
}

fn sync(root: &mut Element, changes: &Core) -> bool {
    let mut changed = false;
    root.walk_mut(&mut |e| {
        if !e.is("w:sdt") {
            return;
        }
        let Some(pr) = e.child("w:sdtPr") else {
            return;
        };
        if pr.child("w:text").is_none() {
            return;
        }
        let Some(v) = pr
            .child("w:dataBinding")
            .and_then(core_prop)
            .and_then(|p| changes.get(&p))
            .cloned()
        else {
            return;
        };
        let Some(c) = e.child("w:sdtContent") else {
            return;
        };
        if c.text_of(&["w:t"]) == v && pr.child("w:showingPlcHdr").is_none() {
            return;
        }
        let mut first = true;
        let mut found = false;
        if let Some(c) = e.child_mut("w:sdtContent") {
            c.walk_mut(&mut |x| {
                if x.is("w:t") {
                    found = true;
                    x.children = if first && !v.is_empty() {
                        vec![Node::Text(xml::escape_text(&v))]
                    } else {
                        vec![]
                    };
                    first = false;
                }
                if x.is("w:rPr") {
                    x.children.retain(|n| {
                        !matches!(n, Node::El(s) if s.is("w:rStyle") && s.get("w:val").as_deref() == Some(PLACEHOLDER_STYLE))
                    });
                }
            });
        }
        if found {
            if let Some(pr) = e.child_mut("w:sdtPr") {
                xml::remove_child(pr, "w:showingPlcHdr");
            }
            changed = true;
        }
    });
    changed
}

fn put(parts: &mut [Part], name: &str, data: Vec<u8>) {
    if let Some(p) = parts.iter_mut().find(|p| p.name == name) {
        p.data = data;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Date {
    y: u32,
    m: u32,
    d: u32,
}

impl Date {
    fn try_new(y: u32, m: u32, d: u32) -> Option<Date> {
        let leap = (y.is_multiple_of(4) && !y.is_multiple_of(100)) || y.is_multiple_of(400);
        let days = match m {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return None,
        };
        ((1..=9999).contains(&y) && (1..=days).contains(&d)).then_some(Date { y, m, d })
    }

    fn weekday(self) -> usize {
        const T: [u32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let y = if self.m < 3 { self.y - 1 } else { self.y };
        ((y + y / 4 - y / 100 + y / 400 + T[self.m as usize - 1] + self.d) % 7) as usize
    }

    fn full(self) -> String {
        format!("{:04}-{:02}-{:02}T00:00:00Z", self.y, self.m, self.d)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Tok {
    Lit(String),
    Day(usize),
    Weekday(usize),
    Month(usize),
    MonthName(usize),
    Year(usize),
}

struct Picture {
    source: String,
    toks: Vec<Tok>,
}

impl Picture {
    fn parse(source: &str, english: bool) -> Option<Picture> {
        let chars: Vec<char> = source.chars().collect();
        let mut toks: Vec<Tok> = vec![];
        let lit = |toks: &mut Vec<Tok>, c: &str| match toks.last_mut() {
            Some(Tok::Lit(s)) => s.push_str(c),
            _ => toks.push(Tok::Lit(c.to_string())),
        };
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c == '\'' {
                let end = chars[i + 1..].iter().position(|x| *x == '\'')? + i + 1;
                let s: String = chars[i + 1..end].iter().collect();
                lit(&mut toks, if s.is_empty() { "'" } else { &s });
                i = end + 1;
                continue;
            }
            if !c.is_ascii_alphabetic() {
                lit(&mut toks, &c.to_string());
                i += 1;
                continue;
            }
            let n = chars[i..].iter().take_while(|x| **x == c).count();
            toks.push(match (c, n) {
                ('d', 1 | 2) => Tok::Day(n),
                ('d', 3 | 4) if english => Tok::Weekday(n),
                ('M', 1 | 2) => Tok::Month(n),
                ('M', 3 | 4) if english => Tok::MonthName(n),
                ('y', 2 | 4) => Tok::Year(n),
                _ => return None,
            });
            i += n;
        }
        let has = |f: fn(&Tok) -> bool| toks.iter().filter(|t| f(t)).count() == 1;
        (has(|t| matches!(t, Tok::Day(_)))
            && has(|t| matches!(t, Tok::Month(_) | Tok::MonthName(_)))
            && has(|t| matches!(t, Tok::Year(_))))
        .then(|| Picture {
            source: source.to_string(),
            toks,
        })
    }

    fn print(&self, d: Date) -> String {
        let name = |s: &str, n: usize| -> String {
            if n == 4 {
                s.to_string()
            } else {
                s.chars().take(3).collect()
            }
        };
        self.toks
            .iter()
            .map(|t| match t {
                Tok::Lit(s) => s.clone(),
                Tok::Day(1) => d.d.to_string(),
                Tok::Day(_) => format!("{:02}", d.d),
                Tok::Weekday(n) => name(WEEKDAYS[d.weekday()], *n),
                Tok::Month(1) => d.m.to_string(),
                Tok::Month(_) => format!("{:02}", d.m),
                Tok::MonthName(n) => name(MONTHS[d.m as usize - 1], *n),
                Tok::Year(2) => format!("{:02}", d.y % 100),
                Tok::Year(_) => format!("{:04}", d.y),
            })
            .collect()
    }

    fn read(&self, s: &str) -> Option<Date> {
        let mut rest = s;
        let (mut y, mut m, mut d) = (None, None, None);
        let mut wd = None;
        let digits = |rest: &mut &str, min: usize, max: usize| -> Option<u32> {
            let n = rest
                .chars()
                .take(max)
                .take_while(char::is_ascii_digit)
                .count();
            if n < min {
                return None;
            }
            let v = rest[..n].parse().ok();
            *rest = &rest[n..];
            v
        };
        let named = |rest: &mut &str, names: &[&str], n: usize| -> Option<usize> {
            let lower = rest.to_lowercase();
            let k = names.iter().position(|x| {
                let x = if n == 4 {
                    x.to_lowercase()
                } else {
                    x.chars().take(3).collect::<String>().to_lowercase()
                };
                lower.starts_with(&x)
            })?;
            let len = if n == 4 { names[k].len() } else { 3 };
            *rest = &rest[len..];
            Some(k)
        };
        for t in &self.toks {
            match t {
                Tok::Lit(l) => rest = rest.strip_prefix(l.as_str())?,
                Tok::Day(n) => d = Some(digits(&mut rest, *n, 2)?),
                Tok::Month(n) => m = Some(digits(&mut rest, *n, 2)?),
                Tok::MonthName(n) => m = Some(named(&mut rest, &MONTHS, *n)? as u32 + 1),
                Tok::Weekday(n) => wd = Some(named(&mut rest, &WEEKDAYS, *n)?),
                Tok::Year(2) => {
                    let v = digits(&mut rest, 2, 2)?;
                    y = Some(if v < 30 { 2000 + v } else { 1900 + v });
                }
                Tok::Year(_) => y = Some(digits(&mut rest, 4, 4)?),
            }
        }
        if !rest.is_empty() {
            return None;
        }
        let date = Date::try_new(y?, m?, d?)?;
        wd.is_none_or(|w| w == date.weekday()).then_some(date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(f: &str, v: &str) -> Option<String> {
        let p = Picture::parse(f, true)?;
        p.read(v).map(|d| format!("{} {}", d.full(), p.print(d)))
    }

    #[test]
    fn word_date_formats_read_and_print() {
        assert_eq!(
            date("M/d/yyyy", "4/16/2013").as_deref(),
            Some("2013-04-16T00:00:00Z 4/16/2013")
        );
        assert_eq!(
            date("yyyy-MM-dd", "2026-12-05").as_deref(),
            Some("2026-12-05T00:00:00Z 2026-12-05")
        );
        assert_eq!(
            date("yyyy. M. d.", "2026. 12. 5.").as_deref(),
            Some("2026-12-05T00:00:00Z 2026. 12. 5.")
        );
        assert_eq!(
            date("d MMMM yyyy", "5 December 2026").as_deref(),
            Some("2026-12-05T00:00:00Z 5 December 2026")
        );
        assert_eq!(
            date("dddd, MMMM d, yyyy", "Saturday, December 5, 2026").as_deref(),
            Some("2026-12-05T00:00:00Z Saturday, December 5, 2026")
        );
        assert_eq!(
            date("yyyy'년' M'월' d'일'", "2026년 12월 5일").as_deref(),
            Some("2026-12-05T00:00:00Z 2026년 12월 5일")
        );
        assert_eq!(date("M/d/yyyy", "2/30/2013"), None);
        assert_eq!(date("M/d/yyyy", "tomorrow"), None);
        assert_eq!(date("dddd, MMMM d, yyyy", "Friday, December 5, 2026"), None);
        assert!(Picture::parse("h:mm tt", true).is_none());
        assert!(Picture::parse("MMMM d", true).is_none());
        assert!(Picture::parse("d MMMM yyyy", false).is_none());
    }
}
