//! HWP form objects (양식 개체) shown as `<field …>` (§5.2): an edit box, a
//! check box and a combo box. The object stays in a length-1 wrap; only its
//! value is written back, in its own attribute or text.

use hanji_format::{FieldKind, FormField, TextType};
use hanji_package::xml::{self, Element, Node};

const NO_LIMIT: u32 = i32::MAX as u32;

fn on(e: &Element, k: &str) -> bool {
    e.get(k).as_deref() == Some("1")
}

fn off(e: &Element, k: &str) -> bool {
    e.get(k).as_deref() == Some("0")
}

fn items(e: &Element) -> Vec<(String, String)> {
    e.elements()
        .filter(|i| i.is("hp:listItem"))
        .map(|i| {
            let value = i.get("value").unwrap_or_default();
            let shown = i.get("displayText").filter(|d| !d.is_empty());
            (shown.unwrap_or_else(|| value.clone()), value)
        })
        .collect()
}

fn digits_only(e: &Element) -> bool {
    e.is("hp:edit") && on(e, "numOnly")
}

/// The form field an `hp:edit`, `hp:checkBtn` or `hp:comboBox` makes, when
/// the text can show it: an edit box of one line of plain text, a check box
/// checked or not, a combo box whose value is empty or one of its items.
/// Other form objects (a push button, a radio button, a list box, a scroll
/// bar) are `None`.
#[must_use]
pub fn read(e: &Element) -> Option<FormField> {
    let kind = match e.name.as_str() {
        "hp:edit" => {
            let text = e.child("hp:text")?;
            if text.has_elements() {
                return None;
            }
            let value = text.text_of(&["hp:text"]);
            if value.contains(['\n', '\r']) {
                return None;
            }
            FieldKind::Text {
                value,
                max: e
                    .get("maxLength")
                    .and_then(|m| m.parse::<u32>().ok())
                    .filter(|m| (1..NO_LIMIT).contains(m)),
                ty: if digits_only(e) {
                    TextType::Number
                } else {
                    TextType::Regular
                },
                format: None,
            }
        }
        "hp:checkBtn" => FieldKind::Check {
            checked: match e.get("value").as_deref() {
                Some("CHECKED") => true,
                Some("UNCHECKED") => false,
                _ => return None,
            },
        },
        "hp:comboBox" => {
            let items = items(e);
            if items.is_empty() {
                return None;
            }
            let selected = e.get("selectedValue").unwrap_or_default();
            let value = if selected.is_empty() {
                String::new()
            } else {
                items
                    .iter()
                    .find(|(_, v)| *v == selected)
                    .or_else(|| items.iter().find(|(s, _)| *s == selected))?
                    .0
                    .clone()
            };
            FieldKind::Drop {
                options: items.into_iter().map(|(s, _)| s).collect(),
                value,
            }
        }
        _ => return None,
    };
    Some(FormField {
        name: e.get("name").unwrap_or_default(),
        kind,
        hint: None,
        disabled: off(e, "enabled") || off(e, "editable") || on(e, "readOnly"),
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

fn shape_for_message(f: &FormField) -> FormField {
    let mut s = f.clone();
    if let FieldKind::Text { value, .. } | FieldKind::Drop { value, .. } = &mut s.kind {
        *value = "…".into();
    }
    s
}

/// Why `new` cannot replace the form object whose field is `old`, if it
/// cannot: a changed name, kind, limit or option, a value the object does
/// not take, or a disabled object's value.
#[must_use]
pub fn problem(old: &FormField, new: &FormField) -> Option<String> {
    if shape(old) != shape(new) {
        return Some(format!(
            "the form field {:?} keeps its name, type, max, options and disabled as the file gives them ({}); only its value is written",
            old.name,
            hanji_format::serialize::field_text(&shape_for_message(old))
        ));
    }
    if old.kind == new.kind {
        return None;
    }
    if old.disabled {
        return Some(format!(
            "the form field {:?} is disabled: a reader cannot fill it, so its value does not change",
            old.name
        ));
    }
    if let FieldKind::Text {
        value,
        ty: TextType::Number,
        ..
    } = &new.kind
    {
        if !value.chars().all(|c| c.is_ascii_digit()) {
            return Some(format!(
                "the form field {:?} takes digits only; {value:?} is not",
                new.name
            ));
        }
    }
    new.value_problem()
}

/// The form object `stored` with the value of `new` written into it. An
/// unchanged value keeps the object as it is.
pub fn write(stored: &str, old: &FormField, new: &FormField) -> Result<String, String> {
    if let Some(p) = problem(old, new) {
        return Err(p);
    }
    if old.kind == new.kind {
        return Ok(stored.to_string());
    }
    let mut e = xml::fragment(stored);
    match &new.kind {
        FieldKind::Check { checked } => {
            e.set("value", if *checked { "CHECKED" } else { "UNCHECKED" });
        }
        FieldKind::Drop { value, .. } => {
            let (_, v) = items(&e)
                .into_iter()
                .find(|(s, _)| s == value)
                .ok_or("the value is not one of the options")?;
            e.set("selectedValue", &v);
        }
        FieldKind::Text { value, .. } => {
            let t = e
                .child_mut("hp:text")
                .ok_or("an edit box without its hp:text")?;
            t.children = if value.is_empty() {
                vec![]
            } else {
                vec![Node::Text(xml::escape_text(value))]
            };
        }
    }
    Ok(e.to_xml())
}

/// The fingerprint element: the object without its value, so a value
/// changed in Hancom still names the same object.
#[must_use]
pub fn fingerprint(e: &Element) -> Element {
    let mut f = e.clone();
    f.remove_attr("value");
    f.remove_attr("selectedValue");
    if let Some(t) = f.child_mut("hp:text") {
        t.children.clear();
    }
    f
}
