use hanji_core::edit::rewrite_in;
use hanji_core::{edit, Capabilities, DocumentModel, Engine, ImportOptions, Part, Remainder};
use hanji_docx::{DocxEngine, ExportOptions, History, Reviewer};
use hanji_package::package;

const CAPS: Capabilities = Capabilities::DOCUMENT;
const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

fn part(name: &str, data: &str) -> Part {
    Part {
        name: name.into(),
        data: data.as_bytes().to_vec(),
        dos_time: 0x5b21_0000,
        external_attr: 0,
        deflate: true,
    }
}

fn docx(body: &str) -> Vec<u8> {
    package::write(&[
        part(
            "[Content_Types].xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#,
        ),
        part(
            "_rels/.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#,
        ),
        part(
            "word/document.xml",
            &format!(
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="{W}"><w:body>{body}<w:sectPr/></w:body></w:document>"#
            ),
        ),
    ])
    .unwrap()
}

fn field(id: u32, ff: &str, instr: &str, result: Option<&str>) -> String {
    let name = ff
        .split("<w:name w:val=\"")
        .nth(1)
        .and_then(|r| r.split('"').next())
        .unwrap_or("");
    let result = result.map_or(String::new(), |r| {
        format!(
            "<w:r><w:fldChar w:fldCharType=\"separate\"/></w:r><w:r><w:rPr><w:noProof/></w:rPr><w:t xml:space=\"preserve\">{r}</w:t></w:r>"
        )
    });
    format!(
        "<w:r><w:fldChar w:fldCharType=\"begin\"><w:ffData>{ff}</w:ffData></w:fldChar></w:r><w:bookmarkStart w:id=\"{id}\" w:name=\"{name}\"/><w:r><w:instrText xml:space=\"preserve\"> {instr} </w:instrText></w:r>{result}<w:r><w:fldChar w:fldCharType=\"end\"/></w:r><w:bookmarkEnd w:id=\"{id}\"/>"
    )
}

fn para(label: &str, f: &str) -> String {
    format!("<w:p><w:r><w:t xml:space=\"preserve\">{label}: </w:t></w:r>{f}</w:p>")
}

const EMPTY: &str = "\u{2002}\u{2002}\u{2002}\u{2002}\u{2002}";

fn form() -> Vec<u8> {
    let common = "<w:enabled/><w:calcOnExit w:val=\"0\"/>";
    let body = [
        para(
            "Name",
            &field(
                0,
                &format!("<w:name w:val=\"Text1\"/>{common}<w:textInput/>"),
                "FORMTEXT",
                Some(EMPTY),
            ),
        ),
        para(
            "Code",
            &field(
                1,
                &format!("<w:name w:val=\"Text2\"/>{common}<w:statusText w:type=\"text\" w:val=\"Five letters\"/><w:textInput><w:maxLength w:val=\"5\"/></w:textInput>"),
                "FORMTEXT",
                Some(EMPTY),
            ),
        ),
        para(
            "Age",
            &field(
                2,
                &format!("<w:name w:val=\"Text3\"/>{common}<w:textInput><w:type w:val=\"number\"/><w:format w:val=\"0\"/></w:textInput>"),
                "FORMTEXT",
                Some(EMPTY),
            ),
        ),
        para(
            "City",
            &field(
                3,
                &format!("<w:name w:val=\"Text4\"/>{common}<w:textInput><w:default w:val=\"Seoul\"/><w:format w:val=\"UPPERCASE\"/></w:textInput>"),
                "FORMTEXT",
                Some("Seoul"),
            ),
        ),
        para(
            "Agree",
            &field(
                4,
                &format!("<w:name w:val=\"Check1\"/>{common}<w:checkBox><w:sizeAuto/><w:default w:val=\"0\"/></w:checkBox>"),
                "FORMCHECKBOX",
                None,
            ),
        ),
        para(
            "Done",
            &field(
                5,
                &format!("<w:name w:val=\"Check2\"/>{common}<w:checkBox><w:sizeAuto/><w:default w:val=\"0\"/><w:checked/></w:checkBox>"),
                "FORMCHECKBOX",
                None,
            ),
        ),
        para(
            "Size",
            &field(
                6,
                &format!("<w:name w:val=\"Dropdown1\"/>{common}<w:ddList><w:result w:val=\"1\"/><w:listEntry w:val=\"Small\"/><w:listEntry w:val=\"Medium\"/><w:listEntry w:val=\"Large\"/></w:ddList>"),
                "FORMDROPDOWN",
                Some("Medium"),
            ),
        ),
        para(
            "Total",
            &field(
                7,
                "<w:name w:val=\"Total\"/><w:enabled w:val=\"0\"/><w:calcOnExit w:val=\"0\"/><w:textInput><w:type w:val=\"number\"/></w:textInput>",
                "FORMTEXT",
                Some("120"),
            ),
        ),
    ]
    .concat();
    docx(&body)
}

fn open(pkg: &[u8]) -> (String, Remainder) {
    let i = DocxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"));
    (i.text, i.remainder)
}

fn write(text: &str, rem: &Remainder, new_text: &str) -> Result<(String, String), String> {
    let mut r = rewrite_in(&DocumentModel, rem, text, new_text, CAPS).map_err(|e| e.to_string())?;
    DocxEngine::complete(&mut r.new, &mut r.remainder);
    let canon = DocxEngine::text_of(r.new.clone(), &r.remainder, None);
    let out = DocxEngine
        .export(&canon, &r.remainder)
        .map_err(|e| e.to_string())?;
    let (back, _) = open(&out);
    Ok((back, doc_xml(&out)))
}

fn doc_xml(pkg: &[u8]) -> String {
    String::from_utf8(
        package::get(&package::read(pkg).unwrap(), "word/document.xml")
            .unwrap()
            .to_vec(),
    )
    .unwrap()
}

fn replace(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old:?} in\n{text}");
    text.replace(old, new)
}

#[test]
fn every_kind_reads_as_word_stores_it() {
    let (text, _) = open(&form());
    for line in [
        "Name: <field name=\"Text1\"></field>",
        "Code: <field name=\"Text2\" max=5 hint=\"Five letters\"></field>",
        "Age: <field name=\"Text3\" type=number format=\"0\"></field>",
        "City: <field name=\"Text4\" format=\"UPPERCASE\">Seoul</field>",
        "Agree: <field name=\"Check1\" type=checkbox/>",
        "Done: <field name=\"Check2\" type=checkbox checked/>",
        "Size: <field name=\"Dropdown1\" options=\"Small|Medium|Large\">Medium</field>",
        "Total: <field name=\"Total\" type=number disabled>120</field>",
    ] {
        assert!(text.lines().any(|l| l == line), "{line}\n{text}");
    }
    assert!(!text.contains("<keep"), "{text}");
}

#[test]
fn an_unchanged_form_exports_as_it_was() {
    let (text, rem) = open(&form());
    let out = DocxEngine.export(&text, &rem).unwrap();
    assert_eq!(doc_xml(&out), doc_xml(&form()));
}

#[test]
fn values_are_written_as_word_writes_them() {
    let (text, rem) = open(&form());
    let mut t = replace(&text, "\"Text1\"></field>", "\"Text1\">홍길동</field>");
    t = replace(&t, ">Seoul<", ">busan<");
    t = replace(
        &t,
        "\"Check1\" type=checkbox/>",
        "\"Check1\" type=checkbox checked/>",
    );
    t = replace(
        &t,
        "\"Check2\" type=checkbox checked/>",
        "\"Check2\" type=checkbox/>",
    );
    t = replace(&t, ">Medium<", ">Large<");
    let (back, xml) = write(&text, &rem, &t).unwrap();
    assert!(
        back.contains("<field name=\"Text1\">홍길동</field>"),
        "{back}"
    );
    assert!(
        back.contains("format=\"UPPERCASE\">BUSAN</field>"),
        "{back}"
    );
    assert!(
        back.contains("<field name=\"Check1\" type=checkbox checked/>"),
        "{back}"
    );
    assert!(
        back.contains("<field name=\"Check2\" type=checkbox/>"),
        "{back}"
    );
    assert!(back.contains(">Large</field>"), "{back}");
    assert!(xml.contains("<w:fldChar w:fldCharType=\"separate\"/></w:r><w:r><w:rPr><w:noProof/></w:rPr><w:t>홍길동</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/></w:r><w:bookmarkEnd w:id=\"0\"/>"), "{xml}");
    assert!(
        xml.contains("<w:checkBox><w:sizeAuto/><w:default w:val=\"0\"/><w:checked/></w:checkBox>"),
        "{xml}"
    );
    assert!(xml.contains("<w:checkBox><w:sizeAuto/><w:default w:val=\"0\"/><w:checked w:val=\"0\"/></w:checkBox>"), "{xml}");
    assert!(
        xml.contains("<w:ddList><w:result w:val=\"2\"/><w:listEntry w:val=\"Small\"/>"),
        "{xml}"
    );
    assert!(xml.contains("<w:default w:val=\"Seoul\"/>"), "{xml}");
}

#[test]
fn clearing_a_value_writes_word_s_five_en_spaces() {
    let (text, rem) = open(&form());
    let t = replace(&text, ">Seoul<", "><");
    let (back, xml) = write(&text, &rem, &t).unwrap();
    assert!(back.contains("format=\"UPPERCASE\"></field>"), "{back}");
    assert_eq!(xml.matches("<w:t>\u{2002}</w:t>").count(), 5, "{xml}");
}

#[test]
fn a_value_the_field_does_not_take_is_refused() {
    let (text, rem) = open(&form());
    for (old, new, why) in [
        (
            "\"Five letters\"></field>",
            "\"Five letters\">ABCDEFGH</field>",
            "at most 5 characters",
        ),
        ("\"0\"></field>", "\"0\">abc</field>", "takes a number"),
        (
            ">Medium<",
            ">Huge<",
            "one of its options (Small, Medium, Large)",
        ),
        (">120<", ">130<", "is disabled"),
        (
            "<field name=\"Text2\" max=5",
            "<field name=\"Text2\" max=9",
            "only its value is written",
        ),
        (
            "<field name=\"Text1\">",
            "<field name=\"Text9\">",
            "not a form field of this file",
        ),
    ] {
        let e = write(&text, &rem, &replace(&text, old, new)).unwrap_err();
        assert!(e.contains(why), "{new}: {e}");
    }
}

#[test]
fn a_moved_field_keeps_its_parts_and_a_deleted_one_goes_with_them() {
    let (text, rem) = open(&form());
    let t = replace(&text, "Name: <field name=\"Text1\"></field>", "Name:");
    let t = replace(&t, "Size: ", "Size: <field name=\"Text1\">Ada</field> ");
    let (back, xml) = write(&text, &rem, &t).unwrap();
    assert!(
        back.contains("Size: <field name=\"Text1\">Ada</field> <field name=\"Dropdown1\""),
        "{back}"
    );
    let size = xml.split("Size: ").nth(1).unwrap();
    assert!(size.contains("<w:name w:val=\"Text1\"/>"), "{xml}");
    assert!(
        size.contains("<w:bookmarkStart w:id=\"0\" w:name=\"Text1\"/>"),
        "{xml}"
    );
    assert_eq!(xml.matches("<w:name w:val=\"Text1\"/>").count(), 1, "{xml}");
    let t = replace(
        &text,
        "Agree: <field name=\"Check1\" type=checkbox/>",
        "Agree:",
    );
    let (back, xml) = write(&text, &rem, &t).unwrap();
    assert!(back.lines().any(|l| l == "Agree:"), "{back}");
    assert!(!xml.contains("Check1"), "{xml}");
}

#[test]
fn a_value_is_not_a_tracked_change() {
    let (text, rem) = open(&form());
    let mut h = History::new(&text, &rem).unwrap();
    let r = edit(&rem, &text, ">Medium<", ">Small<", CAPS).unwrap();
    h.push(&r).unwrap();
    let t = DocxEngine::text_of(r.new.clone(), &r.remainder, None);
    let e = DocxEngine
        .export_with(
            &t,
            &r.remainder,
            &ExportOptions::tracked(Reviewer::new("hanji", "2026-12-04T00:00:00Z")),
            Some(&h),
        )
        .unwrap_err()
        .to_string();
    assert!(e.contains("cannot be a tracked change"), "{e}");
}
