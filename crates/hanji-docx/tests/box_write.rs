//! A whole-text write (design C) over a docx text box and the other wraps
//! the text shows as plain text (a field's result, a content control):
//! the same outcome as the exact edit that states the same change.

use hanji_core::{edit, rewrite, Capabilities, Engine, ImportOptions, Kind, Part, Reanchored};
use hanji_docx::{package, DocxEngine};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const CAPS: Capabilities = Capabilities::DOCUMENT;

fn part(name: &str, data: &str) -> Part {
    Part {
        name: name.into(),
        data: data.as_bytes().to_vec(),
        dos_time: 0x5b21_0000,
        external_attr: 0,
        deflate: true,
    }
}

const STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8"?><w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/></w:style></w:styles>"#;

fn docx(body: &str) -> Vec<u8> {
    let doc = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="{W}" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:v="urn:schemas-microsoft-com:vml"><w:body>{body}<w:sectPr/></w:body></w:document>"#
    );
    package::write(&[
        part(
            "[Content_Types].xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#,
        ),
        part(
            "_rels/.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#,
        ),
        part("word/document.xml", &doc),
        part(
            "word/_rels/document.xml.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId9" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://example.com/" TargetMode="External"/></Relationships>"#,
        ),
        part("word/styles.xml", STYLES),
    ])
    .unwrap()
}

fn doc_xml(pkg: &[u8]) -> String {
    String::from_utf8(
        package::get(&package::read(pkg).unwrap(), "word/document.xml")
            .unwrap()
            .to_vec(),
    )
    .unwrap()
}

fn inner(text: &str) -> String {
    format!("<w:p><w:r><w:t xml:space=\"preserve\">{text}</w:t></w:r></w:p>")
}

/// A DrawingML text box with its VML fallback.
fn drawingml(text: &str) -> String {
    let i = inner(text);
    format!(
        r#"<mc:AlternateContent><mc:Choice Requires="wps"><w:drawing><wp:inline><wp:docPr id="1" name="Text Box 1"/><a:graphic><a:graphicData><wps:wsp><wps:txbx><w:txbxContent>{i}</w:txbxContent></wps:txbx></wps:wsp></a:graphicData></a:graphic></wp:inline></w:drawing></mc:Choice><mc:Fallback><w:pict><v:shape id="tb1"><v:textbox><w:txbxContent>{i}</w:txbxContent></v:textbox></v:shape></w:pict></mc:Fallback></mc:AlternateContent>"#
    )
}

fn vml(text: &str) -> String {
    format!(
        r#"<w:pict><v:shape id="v1"><v:textbox><w:txbxContent>{}</w:txbxContent></v:textbox></v:shape></w:pict>"#,
        inner(text)
    )
}

/// A centred paragraph with rsids whose content is `object`, then `after`.
fn boxed(object: &str, after: &str) -> Vec<u8> {
    let tail = if after.is_empty() {
        String::new()
    } else {
        format!("<w:r><w:t xml:space=\"preserve\">{after}</w:t></w:r>")
    };
    docx(&format!(
        r#"<w:p w:rsidR="00AB12CD" w:rsidRDefault="00AB12CD"><w:pPr><w:jc w:val="center"/></w:pPr><w:r>{object}</w:r>{tail}</w:p><w:p><w:r><w:t>Next paragraph.</w:t></w:r></w:p>"#
    ))
}

fn clean(r: &Reanchored) {
    assert!(
        r.report.refused.is_empty() && r.report.removed.is_empty(),
        "{:?}",
        r.report
    );
}

/// The whole-text write of `from → to` (one change in the text), checked
/// against the exact edit of the same span: both export the same XML and
/// read back as the text written.
fn write_like_edit(source: &[u8], from: &str, to: &str) -> String {
    let imp = DocxEngine
        .import(source, &ImportOptions::default())
        .unwrap();
    assert_eq!(imp.text.matches(from).count(), 1, "{}", imp.text);
    let w = rewrite(&imp.remainder, &imp.text, &imp.text.replace(from, to), CAPS).unwrap();
    let e = edit(&imp.remainder, &imp.text, from, to, CAPS).unwrap();
    clean(&w);
    clean(&e);
    let out = DocxEngine.export(&w.text, &w.remainder).unwrap();
    let xml = doc_xml(&out);
    assert_eq!(
        xml,
        doc_xml(&DocxEngine.export(&e.text, &e.remainder).unwrap()),
        "write and edit differ"
    );
    assert_eq!(
        DocxEngine
            .import(&out, &ImportOptions::default())
            .unwrap()
            .text,
        w.text
    );
    xml
}

fn kept_paragraph(xml: &str) {
    assert!(
        xml.contains(r#"<w:p w:rsidR="00AB12CD" w:rsidRDefault="00AB12CD"><w:pPr><w:jc w:val="center"/></w:pPr>"#),
        "{xml}"
    );
}

#[test]
fn replacing_all_of_a_drawingml_box_text_keeps_the_box() {
    let xml = write_like_edit(
        &boxed(&drawingml("My Text Here"), ""),
        "My Text Here",
        "Totally new",
    );
    kept_paragraph(&xml);
    assert_eq!(xml.matches(">Totally new</w:t>").count(), 2, "{xml}");
    assert!(!xml.contains("My Text Here"), "{xml}");
    assert!(
        xml.contains("name=\"Text Box 1\"")
            && xml.contains("mc:Fallback")
            && xml.contains("id=\"tb1\""),
        "{xml}"
    );
}

#[test]
fn replacing_all_of_a_vml_box_text_keeps_the_box() {
    let xml = write_like_edit(
        &boxed(&vml("My Text Here"), ""),
        "My Text Here",
        "Totally new",
    );
    kept_paragraph(&xml);
    assert!(xml.contains("<v:shape id=\"v1\">"), "{xml}");
    assert!(
        xml.contains("<w:txbxContent><w:p><w:r><w:t xml:space=\"preserve\">Totally new</w:t>"),
        "{xml}"
    );
}

#[test]
fn text_appended_to_a_box_goes_inside_it() {
    let xml = write_like_edit(
        &boxed(&drawingml("шу ерўда"), ""),
        "шу ерўда",
        "шу ерўда???",
    );
    assert_eq!(xml.matches(">шу ерўда???</w:t>").count(), 2, "{xml}");
    assert!(!xml.contains(">???</w:t>"), "{xml}");
    let xml = write_like_edit(
        &boxed(&vml("Hello world"), ""),
        "Hello world",
        "Hello world!!!",
    );
    assert!(xml.contains(">Hello world!!!</w:t>"), "{xml}");
    assert!(!xml.contains(">!!!</w:t>"), "{xml}");
}

#[test]
fn text_prepended_to_a_box_goes_inside_it() {
    let xml = write_like_edit(
        &boxed(&drawingml("Hello world"), ""),
        "Hello world",
        "¡Hello world",
    );
    assert_eq!(xml.matches(">¡Hello world</w:t>").count(), 2, "{xml}");
    let xml = write_like_edit(
        &boxed(&vml("Hello world"), ""),
        "Hello world",
        "OhHello world",
    );
    assert!(xml.contains(">OhHello world</w:t>"), "{xml}");
}

#[test]
fn text_appended_after_a_box_and_its_trailing_text_stays_outside() {
    for object in [drawingml("Boxed"), vml("Boxed")] {
        let xml = write_like_edit(
            &boxed(&object, " and more"),
            "Boxed and more",
            "Boxed and more!!!",
        );
        assert!(xml.contains(">Boxed</w:t>"), "{xml}");
        assert!(!xml.contains("Boxed!"), "{xml}");
        assert!(xml.contains("> and more!!!</w:t>"), "{xml}");
    }
}

#[test]
fn a_new_word_after_a_box_stays_outside_as_an_edit_puts_it() {
    let xml = write_like_edit(&boxed(&vml("Boxed"), ""), "Boxed", "Boxed again");
    assert!(xml.contains(">Boxed</w:t>"), "{xml}");
    assert!(xml.contains("again</w:t>"), "{xml}");
    assert!(!xml.contains(">Boxed again</w:t>"), "{xml}");
}

#[test]
fn deleting_all_of_a_box_text_in_a_write_removes_the_object_and_says_so() {
    for object in [drawingml("Hello world"), vml("Hello world")] {
        let source = docx(&format!(
            "<w:p><w:r><w:t xml:space=\"preserve\">before </w:t></w:r><w:r>{object}</w:r><w:r><w:t xml:space=\"preserve\"> after</w:t></w:r></w:p>"
        ));
        let imp = DocxEngine
            .import(&source, &ImportOptions::default())
            .unwrap();
        let new = imp
            .text
            .replace("before Hello world after", "before  after");
        let r = rewrite(&imp.remainder, &imp.text, &new, CAPS).unwrap();
        assert!(
            r.report
                .removed
                .iter()
                .any(|x| x.1 == Kind::Wrap && x.2.contains("all of its text")),
            "{:?}",
            r.report
        );
        let xml = doc_xml(&DocxEngine.export(&r.text, &r.remainder).unwrap());
        assert!(
            !xml.contains("w:pict") && !xml.contains("w:txbxContent"),
            "{xml}"
        );
        assert!(xml.contains("before") && xml.contains("after"), "{xml}");
    }
}

#[test]
fn a_plain_paragraph_whose_text_is_all_replaced_keeps_its_properties() {
    let source = docx(concat!(
        r#"<w:p><w:r><w:t>First.</w:t></w:r></w:p>"#,
        r#"<w:p w:rsidR="00AB12CD" w:rsidRDefault="00AB12CD"><w:pPr><w:jc w:val="center"/><w:keepNext/></w:pPr><w:r><w:t>My Text Here</w:t></w:r></w:p>"#,
        r#"<w:p><w:r><w:t>Last.</w:t></w:r></w:p>"#,
    ));
    let xml = write_like_edit(&source, "My Text Here", "Totally new");
    assert!(
        xml.contains(r#"<w:p w:rsidR="00AB12CD" w:rsidRDefault="00AB12CD"><w:pPr><w:jc w:val="center"/><w:keepNext/></w:pPr><w:r><w:t>Totally new</w:t>"#),
        "{xml}"
    );
}

fn field(instr: &str, result: &str) -> String {
    format!(
        "<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> {instr} </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r><w:r><w:t>{result}</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/></w:r>"
    )
}

#[test]
fn a_field_result_takes_text_written_at_its_ends_as_an_edit_does() {
    let source = docx(&format!(
        "<w:p><w:r><w:t xml:space=\"preserve\">Table </w:t></w:r>{}<w:r><w:t xml:space=\"preserve\"> totals</w:t></w:r></w:p><w:p><w:r><w:t xml:space=\"preserve\">page </w:t></w:r><w:fldSimple w:instr=\" PAGE \"><w:r><w:t>7</w:t></w:r></w:fldSimple></w:p>",
        field("SEQ Table", "12")
    ));
    let xml = write_like_edit(&source, "Table 12 totals", "Table 123 totals");
    assert!(
        xml.contains("<w:t>123</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/>"),
        "{xml}"
    );
    let xml = write_like_edit(&source, "Table 12 totals", "Table 012 totals");
    assert!(
        xml.contains("<w:t>012</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/>"),
        "{xml}"
    );
    let xml = write_like_edit(&source, "page 7", "page 7b");
    assert!(xml.contains("<w:t>7b</w:t></w:r></w:fldSimple>"), "{xml}");
    let xml = write_like_edit(&source, "Table 12 totals", "Table 12 grand totals");
    assert!(
        xml.contains("<w:t>12</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/>"),
        "{xml}"
    );
}

#[test]
fn a_content_control_takes_text_written_at_its_ends_as_an_edit_does() {
    let source = docx(
        "<w:p><w:r><w:t xml:space=\"preserve\">Name: </w:t></w:r><w:sdt><w:sdtPr><w:id w:val=\"1\"/><w:alias w:val=\"Author\"/></w:sdtPr><w:sdtContent><w:r><w:t>Ada</w:t></w:r></w:sdtContent></w:sdt></w:p>",
    );
    let xml = write_like_edit(&source, "Name: Ada", "Name: Adam");
    assert!(
        xml.contains("<w:sdtContent><w:r><w:t>Adam</w:t></w:r></w:sdtContent>"),
        "{xml}"
    );
    let xml = write_like_edit(&source, "Name: Ada", "Name: AAda");
    assert!(
        xml.contains("<w:sdtContent><w:r><w:t>AAda</w:t></w:r></w:sdtContent>"),
        "{xml}"
    );
}

#[test]
fn a_hyperlink_shown_as_its_text_takes_text_at_its_ends_as_an_edit_does() {
    let source = docx(
        "<w:p><w:r><w:t xml:space=\"preserve\">See </w:t></w:r><w:hyperlink r:id=\"rId9\"><w:r><w:t>here</w:t></w:r></w:hyperlink><w:r><w:t xml:space=\"preserve\"> now</w:t></w:r></w:p>",
    );
    let xml = write_like_edit(&source, "See here now", "See heres now");
    assert!(
        xml.contains("<w:t>heres</w:t></w:r></w:hyperlink>"),
        "{xml}"
    );
    let xml = write_like_edit(&source, "See here now", "See here and now");
    assert!(xml.contains("<w:t>here</w:t></w:r></w:hyperlink>"), "{xml}");
}
