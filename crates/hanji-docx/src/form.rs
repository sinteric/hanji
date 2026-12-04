//! Word's legacy form fields (`FORMTEXT`, `FORMCHECKBOX`, `FORMDROPDOWN`)
//! shown as `<field …>` (§5.2). The field's parts stay in a length-1 wrap;
//! only its value is written back, as Word writes it.

use hanji_format::{FieldKind, FormField, TextType};
use hanji_package::xml::{self, insert_ordered, Element, Node};

use crate::ooxml::MARKERS;

const EMPTY: char = '\u{2002}';
const EMPTY_RUNS: usize = 5;
const CHECK_ORDER: &[&str] = &["size", "sizeAuto", "default", "checked"];
const DD_ORDER: &[&str] = &["result", "default", "listEntry"];
const RUN_PARTS: &[&str] = &["w:fldChar", "w:instrText", "w:t", "w:lastRenderedPageBreak"];

fn fld(e: &Element, t: &str) -> bool {
    e.is("w:fldChar") && e.get("w:fldCharType").as_deref() == Some(t)
}

fn content(r: &Element) -> Vec<&Element> {
    r.elements().filter(|c| !c.is("w:rPr")).collect()
}

fn on(e: Option<&Element>) -> Option<bool> {
    e.map(|e| !matches!(e.get("w:val").as_deref(), Some("0" | "false" | "off")))
}

fn val(e: &Element, child: &str) -> Option<String> {
    e.child(child).and_then(|c| c.get("w:val"))
}

/// The form field the parts `parts` (a field's `begin` run through its
/// `end` run, and Word's bookmark around it) make, when the text can show
/// it: every part a run or a marker, one field, a result of plain text.
pub fn read(parts: &[&Element]) -> Option<FormField> {
    let mut depth = 0;
    let mut instr = String::new();
    let mut ff = None;
    let mut sep = false;
    let mut result = String::new();
    for k in parts {
        if MARKERS.contains(&k.name.as_str()) {
            continue;
        }
        if !k.is("w:r") {
            return None;
        }
        for c in content(k) {
            if !RUN_PARTS.contains(&c.name.as_str()) {
                return None;
            }
            if c.is("w:fldChar") {
                match c.get("w:fldCharType").as_deref() {
                    Some("begin") => {
                        depth += 1;
                        if depth > 1 {
                            return None;
                        }
                        ff = c.child("w:ffData");
                    }
                    Some("separate") => sep = true,
                    Some("end") => depth -= 1,
                    _ => return None,
                }
            } else if c.is("w:instrText") {
                if sep {
                    return None;
                }
                instr.push_str(&c.text_of(&["w:instrText"]));
            } else if c.is("w:t") {
                if !sep {
                    return None;
                }
                result.push_str(&c.text_of(&["w:t"]));
            }
        }
    }
    let ff = ff?;
    let name = val(ff, "w:name").unwrap_or_default();
    let hint = ff
        .child("w:statusText")
        .filter(|s| matches!(s.get("w:type").as_deref(), None | Some("text")))
        .and_then(|s| s.get("w:val"))
        .filter(|s| !s.is_empty());
    let disabled = on(ff.child("w:enabled")) == Some(false);
    let kind = match instr.trim() {
        "FORMTEXT" => {
            let ti = ff.child("w:textInput")?;
            let value = if result.chars().all(char::is_whitespace) {
                String::new()
            } else {
                result
            };
            if value.contains(['\n', '\r']) {
                return None;
            }
            FieldKind::Text {
                value,
                max: val(ti, "w:maxLength")
                    .and_then(|m| m.parse::<u32>().ok())
                    .filter(|m| *m > 0),
                ty: match val(ti, "w:type") {
                    Some(t) => TextType::from_name(&t)?,
                    None => TextType::Regular,
                },
                format: val(ti, "w:format").filter(|f| !f.is_empty()),
            }
        }
        "FORMCHECKBOX" => {
            let cb = ff.child("w:checkBox")?;
            let checked = on(cb.child("w:checked"))
                .or_else(|| val(cb, "w:default").map(|d| d != "0" && d != "false"))
                .unwrap_or(false);
            FieldKind::Check { checked }
        }
        "FORMDROPDOWN" => {
            let dd = ff.child("w:ddList")?;
            let options: Vec<String> = dd
                .elements()
                .filter(|e| e.is("w:listEntry"))
                .filter_map(|e| e.get("w:val"))
                .collect();
            if options.is_empty() {
                return None;
            }
            let at = val(dd, "w:result")
                .or_else(|| val(dd, "w:default"))
                .and_then(|r| r.parse::<usize>().ok())
                .unwrap_or(0);
            FieldKind::Drop {
                value: options.get(at)?.clone(),
                options,
            }
        }
        _ => return None,
    };
    Some(FormField {
        name,
        kind,
        hint,
        disabled,
    })
}

fn shape(f: &FormField) -> FormField {
    let mut s = f.clone();
    match &mut s.kind {
        FieldKind::Text { value, .. } | FieldKind::Drop { value, .. } => value.clear(),
        FieldKind::Check { checked } => *checked = false,
    }
    s
}

fn same_value(a: &FormField, b: &FormField) -> bool {
    a.kind == b.kind
}

/// Why `new` cannot replace the field the stored parts hold (`old`), if it
/// cannot: a changed name, kind, limit or option, a value the field does
/// not take, or a disabled field's value.
pub fn problem(old: &FormField, new: &FormField) -> Option<String> {
    if shape(old) != shape(new) {
        return Some(format!(
            "the form field {:?} keeps its name, type, max, format, options, hint and disabled as the file gives them ({}); only its value is written",
            old.name,
            hanji_format::serialize::field_text(&shape_for_message(old))
        ));
    }
    if same_value(old, new) {
        return None;
    }
    if old.disabled {
        return Some(format!(
            "the form field {:?} is disabled: a reader cannot fill it, so its value does not change",
            old.name
        ));
    }
    new.value_problem()
}

fn shape_for_message(f: &FormField) -> FormField {
    let mut s = f.clone();
    if let FieldKind::Text { value, .. } | FieldKind::Drop { value, .. } = &mut s.kind {
        *value = "…".into();
    }
    s
}

/// The parts `xml` with the value of `new` written as Word writes it. An
/// unchanged value keeps the parts as they are.
pub fn write(xml: &[String], old: &FormField, new: &FormField) -> Result<Vec<String>, String> {
    if let Some(p) = problem(old, new) {
        return Err(p);
    }
    if same_value(old, new) {
        return Ok(xml.to_vec());
    }
    let mut parts: Vec<Element> = xml.iter().map(|x| xml::fragment(x)).collect();
    match &new.kind {
        FieldKind::Check { checked } => {
            let cb = ff_mut(&mut parts)?
                .child_mut("w:checkBox")
                .ok_or("a check box without its w:checkBox")?;
            xml::remove_child(cb, "w:checked");
            let mut c = Element::new("w:checked");
            if !checked {
                c.set("w:val", "0");
            }
            insert_ordered(cb, c, CHECK_ORDER);
        }
        FieldKind::Drop { options, value } => {
            let at = options
                .iter()
                .position(|o| o == value)
                .ok_or("the value is not one of the options")?;
            let dd = ff_mut(&mut parts)?
                .child_mut("w:ddList")
                .ok_or("a drop-down without its w:ddList")?;
            xml::remove_child(dd, "w:result");
            insert_ordered(
                dd,
                Element::new("w:result").with_attr("w:val", &at.to_string()),
                DD_ORDER,
            );
            set_result(&mut parts, &[value.as_str()]);
        }
        FieldKind::Text { value, .. } => {
            let shown = new.formatted().unwrap_or_else(|| value.clone());
            if shown.is_empty() {
                let e = EMPTY.to_string();
                set_result(&mut parts, &[e.as_str(); EMPTY_RUNS]);
            } else {
                set_result(&mut parts, &[shown.as_str()]);
            }
        }
    }
    Ok(parts.iter().map(Element::to_xml).collect())
}

fn ff_mut(parts: &mut [Element]) -> Result<&mut Element, String> {
    parts
        .iter_mut()
        .find_map(|p| {
            p.elements_mut()
                .find(|c| fld(c, "begin"))
                .and_then(|b| b.child_mut("w:ffData"))
        })
        .ok_or_else(|| "a form field without its w:ffData".to_string())
}

fn set_result(parts: &mut Vec<Element>, texts: &[&str]) {
    let has = |p: &Element, t: &str| p.is("w:r") && content(p).iter().any(|c| fld(c, t));
    let end = parts
        .iter()
        .position(|p| has(p, "end"))
        .unwrap_or(parts.len());
    let sep = match parts[..end].iter().position(|p| has(p, "separate")) {
        Some(s) => s,
        None => {
            let mut r = Element::new("w:r");
            if let Some(rpr) = parts[end.min(parts.len() - 1)].child("w:rPr") {
                r.children.push(Node::El(rpr.clone()));
            }
            r.children.push(Node::El(
                Element::new("w:fldChar").with_attr("w:fldCharType", "separate"),
            ));
            parts.insert(end, r);
            end
        }
    };
    let end = parts
        .iter()
        .position(|p| has(p, "end"))
        .unwrap_or(parts.len());
    let rpr = parts[sep + 1..end]
        .iter()
        .find(|p| p.is("w:r"))
        .and_then(|r| r.child("w:rPr"))
        .or_else(|| parts[sep].child("w:rPr"))
        .cloned();
    let keep: Vec<Element> = parts[sep + 1..end]
        .iter()
        .filter(|p| !p.is("w:r"))
        .cloned()
        .collect();
    let runs = texts.iter().map(|t| {
        let mut r = Element::new("w:r");
        if let Some(x) = &rpr {
            r.children.push(Node::El(x.clone()));
        }
        let mut te = Element::new("w:t");
        let xml_space = |c: char| matches!(c, ' ' | '\t' | '\n' | '\r');
        if t.starts_with(xml_space) || t.ends_with(xml_space) {
            te.set("xml:space", "preserve");
        }
        te.children.push(Node::Text(xml::escape_text(t)));
        r.children.push(Node::El(te));
        r
    });
    let new: Vec<Element> = keep.into_iter().chain(runs).collect();
    parts.splice(sep + 1..end, new);
}

/// The fingerprint parts: the field without its value, so a value changed
/// in Word still names the same field.
pub fn fingerprint(parts: &[&Element]) -> Vec<Element> {
    let mut out = vec![];
    let mut sep = false;
    for p in parts {
        let mut e = (*p).clone();
        let c = content(p);
        if c.iter().any(|x| fld(x, "end")) {
            sep = false;
        }
        if sep && p.is("w:r") {
            continue;
        }
        if c.iter().any(|x| fld(x, "separate")) {
            sep = true;
        }
        e.walk_mut(&mut |x| {
            if x.is("w:checkBox") {
                xml::remove_child(x, "w:checked");
            }
            if x.is("w:ddList") {
                xml::remove_child(x, "w:result");
            }
        });
        out.push(e);
    }
    out
}
