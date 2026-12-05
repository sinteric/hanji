use hanji_core::edit::rewrite_in;
use hanji_core::{Capabilities, DocumentModel, Engine, ImportOptions, Part, Remainder};
use hanji_hwpx::HwpxEngine;
use hanji_package::package;

const CAPS: Capabilities = Capabilities::FORMATTING;
const SECTION: &str = "Contents/section0.xml";
const CHECK: &str = "<field name=\"CheckBox\" type=checkbox checked/>";
const COMBO: &str = "<field name=\"ComboBox\" options=\"계절 선택\"></field>";
const EDIT: &str = "<field name=\"Edit\"></field>";

fn corpus() -> Vec<u8> {
    let path = format!("{}/corpus/form-01.hwpx", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn section(pkg: &[u8]) -> String {
    String::from_utf8(
        package::get(&package::read(pkg).unwrap(), SECTION)
            .unwrap()
            .to_vec(),
    )
    .unwrap()
}

fn with_section(pkg: &[u8], edits: &[(&str, &str)]) -> Vec<u8> {
    let mut parts: Vec<Part> = package::read(pkg).unwrap();
    let p = parts.iter_mut().find(|p| p.name == SECTION).unwrap();
    let mut x = String::from_utf8(p.data.clone()).unwrap();
    for (old, new) in edits {
        assert_eq!(x.matches(old).count(), 1, "{old:?} in the section");
        x = x.replacen(old, new, 1);
    }
    p.data = x.into_bytes();
    package::write(&parts).unwrap()
}

fn open(pkg: &[u8]) -> (String, Remainder) {
    let i = HwpxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"));
    (i.text, i.remainder)
}

fn write(text: &str, rem: &Remainder, new_text: &str) -> Result<(String, String), String> {
    let mut r = rewrite_in(&DocumentModel, rem, text, new_text, CAPS).map_err(|e| e.to_string())?;
    HwpxEngine::complete(&mut r.new, &mut r.remainder);
    let canon = HwpxEngine::text_of(r.new.clone(), &r.remainder, None);
    let out = HwpxEngine
        .export(&canon, &r.remainder)
        .map_err(|e| e.to_string())?;
    assert_eq!(
        hanji_hwpx::layout_problems(&out).unwrap(),
        Vec::<String>::new()
    );
    let (back, _) = open(&out);
    assert_eq!(back, canon, "PutGet");
    Ok((back, section(&out)))
}

fn replace(text: &str, rem: &Remainder, old: &str, new: &str) -> Result<(String, String), String> {
    assert_eq!(text.matches(old).count(), 1, "{old:?} in\n{text}");
    write(text, rem, &text.replacen(old, new, 1))
}

fn element<'a>(xml: &'a str, name: &str) -> &'a str {
    let at = xml
        .find(&format!("<hp:{name} "))
        .unwrap_or_else(|| panic!("no hp:{name}"));
    let end = xml[at..].find(&format!("</hp:{name}>")).unwrap();
    &xml[at..at + end]
}

#[test]
fn the_corpus_form_reads_its_values_and_keeps_the_rest() {
    let (text, _) = open(&corpus());
    for line in [CHECK, COMBO, EDIT] {
        assert!(text.lines().any(|l| l == line), "{line}\n{text}");
    }
    assert_eq!(
        text.matches("kind=\"form-control\"").count(),
        2,
        "the push button and the radio button stay placeholders\n{text}"
    );
    assert!(text.contains("summary=\"btn: 명령 단추\""), "{text}");
    assert!(text.contains("summary=\"radioBtn: 라디오 단추\""), "{text}");
}

#[test]
fn an_unchanged_form_exports_as_it_was() {
    let (text, rem) = open(&corpus());
    let out = HwpxEngine.export(&text, &rem).unwrap();
    assert_eq!(section(&out), section(&corpus()));
}

#[test]
fn each_value_is_written_into_its_own_object() {
    let (text, rem) = open(&corpus());
    let t = text
        .replacen(CHECK, "<field name=\"CheckBox\" type=checkbox/>", 1)
        .replacen(
            COMBO,
            "<field name=\"ComboBox\" options=\"계절 선택\">계절 선택</field>",
            1,
        )
        .replacen(EDIT, "<field name=\"Edit\">홍길동 & \\<b></field>", 1);
    let (back, xml) = write(&text, &rem, &t).unwrap();
    assert!(
        back.contains("<field name=\"CheckBox\" type=checkbox/>"),
        "{back}"
    );
    assert!(back.contains(">계절 선택</field>"), "{back}");
    assert!(back.contains(">홍길동 & \\<b></field>"), "{back}");
    let old = section(&corpus());
    let check = element(&xml, "checkBtn");
    assert_eq!(
        check,
        element(&old, "checkBtn").replacen("value=\"CHECKED\"", "value=\"UNCHECKED\"", 1)
    );
    let combo = element(&xml, "comboBox");
    assert_eq!(
        combo,
        element(&old, "comboBox").replacen("selectedValue=\"\"", "selectedValue=\"계절 선택\"", 1)
    );
    let edit = element(&xml, "edit");
    assert_eq!(
        edit,
        element(&old, "edit").replacen(
            "<hp:text/>",
            "<hp:text>홍길동 &amp; &lt;b&gt;</hp:text>",
            1
        )
    );
    assert_eq!(element(&xml, "btn"), element(&old, "btn"));
    assert_eq!(element(&xml, "radioBtn"), element(&old, "radioBtn"));
}

#[test]
fn a_value_put_back_restores_the_object() {
    let (text, rem) = open(&corpus());
    let filled = text.replacen(EDIT, "<field name=\"Edit\">abc</field>", 1);
    let (back, _) = write(&text, &rem, &filled).unwrap();
    let mut r = rewrite_in(&DocumentModel, &rem, &text, &back, CAPS).unwrap();
    HwpxEngine::complete(&mut r.new, &mut r.remainder);
    let t = HwpxEngine::text_of(r.new.clone(), &r.remainder, None);
    let (_, xml) = write(&t, &r.remainder, &text).unwrap();
    assert_eq!(xml, section(&corpus()));
}

#[test]
fn a_combo_box_shows_its_items_and_stores_the_chosen_item_s_value() {
    let pkg = with_section(
        &corpus(),
        &[
            ("selectedValue=\"\"", "selectedValue=\"summer\""),
            (
                "<hp:listItem displayText=\"\" value=\"계절 선택\"/>",
                "<hp:listItem displayText=\"봄\" value=\"spring\"/><hp:listItem displayText=\"여름\" value=\"summer\"/><hp:listItem displayText=\"\" value=\"가을\"/>",
            ),
        ],
    );
    let (text, rem) = open(&pkg);
    let shown = "<field name=\"ComboBox\" options=\"봄|여름|가을\">여름</field>";
    assert!(text.lines().any(|l| l == shown), "{text}");
    let (_, xml) = replace(&text, &rem, ">여름</field>", ">봄</field>").unwrap();
    assert!(
        element(&xml, "comboBox").contains("selectedValue=\"spring\""),
        "{xml}"
    );
    let (_, xml) = replace(&text, &rem, ">여름</field>", ">가을</field>").unwrap();
    assert!(
        element(&xml, "comboBox").contains("selectedValue=\"가을\""),
        "{xml}"
    );
}

#[test]
fn what_an_edit_box_limits_is_shown_and_held() {
    let pkg = with_section(
        &corpus(),
        &[(
            "maxLength=\"2147483647\" scrollBars=\"NONE\" tabKeyBehavior=\"NEXT_OBJECT\" numOnly=\"0\"",
            "maxLength=\"4\" scrollBars=\"NONE\" tabKeyBehavior=\"NEXT_OBJECT\" numOnly=\"1\"",
        )],
    );
    let (text, rem) = open(&pkg);
    let shown = "<field name=\"Edit\" type=number max=4></field>";
    assert!(text.lines().any(|l| l == shown), "{text}");
    let (_, xml) = replace(
        &text,
        &rem,
        shown,
        "<field name=\"Edit\" type=number max=4>2026</field>",
    )
    .unwrap();
    assert!(
        element(&xml, "edit").contains("<hp:text>2026</hp:text>"),
        "{xml}"
    );
    for (value, why) in [
        ("20261", "at most 4 characters"),
        ("-1", "digits only"),
        ("1.5", "digits only"),
    ] {
        let e = replace(
            &text,
            &rem,
            shown,
            &format!("<field name=\"Edit\" type=number max=4>{value}</field>"),
        )
        .unwrap_err();
        assert!(e.contains(why), "{value}: {e}");
    }
}

#[test]
fn a_disabled_object_keeps_its_value() {
    for (old, new) in [
        ("readOnly=\"0\"", "readOnly=\"1\""),
        (
            "tabOrder=\"5\" enabled=\"1\"",
            "tabOrder=\"5\" enabled=\"0\"",
        ),
    ] {
        let pkg = with_section(&corpus(), &[(old, new)]);
        let (text, rem) = open(&pkg);
        let shown = "<field name=\"Edit\" disabled></field>";
        assert!(text.lines().any(|l| l == shown), "{text}");
        let e = replace(
            &text,
            &rem,
            shown,
            "<field name=\"Edit\" disabled>x</field>",
        )
        .unwrap_err();
        assert!(e.contains("is disabled"), "{e}");
        let e = replace(&text, &rem, shown, "<field name=\"Edit\">x</field>").unwrap_err();
        assert!(e.contains("only its value is written"), "{e}");
    }
}

#[test]
fn a_value_or_attribute_the_object_does_not_take_is_refused() {
    let (text, rem) = open(&corpus());
    for (old, new, why) in [
        (
            COMBO,
            "<field name=\"ComboBox\" options=\"계절 선택\">가을</field>",
            "one of its options (계절 선택)",
        ),
        (
            COMBO,
            "<field name=\"ComboBox\" options=\"계절 선택|가을\">가을</field>",
            "only its value is written",
        ),
        (
            EDIT,
            "<field name=\"Edit2\">x</field>",
            "not a form field of this file",
        ),
        (
            CHECK,
            "<field name=\"Check\" type=checkbox checked/>",
            "not a form field of this file",
        ),
        (
            EDIT,
            "<field name=\"Edit\" checked></field>",
            "checked belongs to a check box",
        ),
        (
            EDIT,
            "<field name=\"Edit\" type=checkbox checked/>",
            "only its value is written",
        ),
        (
            CHECK,
            "<field name=\"CheckBox\">checked</field>",
            "only its value is written",
        ),
        (
            "<keep id=\"kk846\" kind=\"form-control\" summary=\"radioBtn: 라디오 단추\"/>",
            "<field name=\"RadioButton\" type=checkbox checked/>",
            "not a form field of this file",
        ),
    ] {
        let e = replace(&text, &rem, old, new).unwrap_err();
        assert!(e.contains(why), "{new}: {e}");
    }
}

#[test]
fn a_moved_object_goes_along_and_a_deleted_one_is_removed() {
    let (text, rem) = open(&corpus());
    let t = text.replacen(&format!("{EDIT}\n\n"), "", 1).replacen(
        CHECK,
        &format!("{CHECK} <field name=\"Edit\">옮김</field>"),
        1,
    );
    let (back, xml) = write(&text, &rem, &t).unwrap();
    assert!(
        back.contains(&format!("{CHECK} <field name=\"Edit\">옮김</field>")),
        "{back}"
    );
    assert_eq!(xml.matches("<hp:edit ").count(), 1, "{xml}");
    let at = |n: &str| xml.find(n).unwrap();
    assert!(at("<hp:checkBtn ") < at("<hp:edit ") && at("<hp:edit ") < at("<hp:comboBox "));
    assert!(
        element(&xml, "edit").contains("<hp:text>옮김</hp:text>"),
        "{xml}"
    );
    let (back, xml) = replace(&text, &rem, &format!("{CHECK}\n\n"), "").unwrap();
    assert!(!back.contains("CheckBox"), "{back}");
    assert!(!xml.contains("<hp:checkBtn "), "{xml}");
}

#[test]
fn objects_the_text_cannot_show_stay_placeholders() {
    for (old, new) in [
        ("value=\"CHECKED\"", "value=\"INDETERMINATE\""),
        ("selectedValue=\"\"", "selectedValue=\"여름\""),
        ("<hp:text/>", "<hp:text>한 줄\n두 줄</hp:text>"),
    ] {
        let pkg = with_section(&corpus(), &[(old, new)]);
        let (text, rem) = open(&pkg);
        assert_eq!(
            text.matches("kind=\"form-control\"").count(),
            3,
            "{new}\n{text}"
        );
        let out = HwpxEngine.export(&text, &rem).unwrap();
        assert_eq!(section(&out), section(&pkg));
    }
}
