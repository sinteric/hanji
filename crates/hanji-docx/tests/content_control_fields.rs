use hanji_core::edit::rewrite_in;
use hanji_core::{edit, Capabilities, DocumentModel, Engine, ImportOptions, Part, Remainder};
use hanji_docx::{package, DocxEngine, ExportOptions, History, Reviewer};

const CAPS: Capabilities = Capabilities::DOCUMENT;
const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const CORE_STORE: &str = "{6C3C8BC8-F283-45AE-878A-BAB7291924A1}";

fn corpus(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/../../prototype/remainder/corpus/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn part(name: &str, data: &str) -> Part {
    Part {
        name: name.into(),
        data: data.as_bytes().to_vec(),
        dos_time: 0x5b21_0000,
        external_attr: 0,
        deflate: true,
    }
}

fn docx(body: &str, creator: &str, header: &str) -> Vec<u8> {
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
            "docProps/core.xml",
            &format!(
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/"><dc:title>Report</dc:title><dc:creator>{creator}</dc:creator></cp:coreProperties>"#
            ),
        ),
        part(
            "word/header1.xml",
            &format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:hdr xmlns:w="{W}"><w:p>{header}</w:p></w:hdr>"#),
        ),
        part(
            "word/document.xml",
            &format!(
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="{W}" xmlns:w15="http://schemas.microsoft.com/office/word/2012/wordml"><w:body>{body}<w:sectPr/></w:body></w:document>"#
            ),
        ),
    ])
    .unwrap()
}

fn bound(alias: &str, prop: &str, store: &str, text: &str) -> String {
    format!(
        r#"<w:sdt><w:sdtPr><w:alias w:val="{alias}"/><w:id w:val="1"/><w:dataBinding w:prefixMappings="xmlns:ns0='http://schemas.openxmlformats.org/package/2006/metadata/core-properties' xmlns:ns1='http://purl.org/dc/elements/1.1/'" w:xpath="/ns0:coreProperties[1]/ns1:{prop}[1]" w:storeItemID="{store}"/><w:text/></w:sdtPr><w:sdtContent><w:r><w:rPr><w:b/></w:rPr><w:t>{text}</w:t></w:r></w:sdtContent></w:sdt>"#
    )
}

fn list(kind: &str, alias: &str) -> String {
    format!(
        r#"<w:sdt><w:sdtPr><w:alias w:val="{alias}"/><w:id w:val="2"/><w:placeholder><w:docPart w:val="P1"/></w:placeholder><w:showingPlcHdr/><w:{kind}><w:listItem w:value="Choose an item."/><w:listItem w:displayText="Small" w:value="S"/><w:listItem w:displayText="Large" w:value="L"/></w:{kind}></w:sdtPr><w:sdtContent><w:r><w:rPr><w:rStyle w:val="PlaceholderText"/></w:rPr><w:t>Choose an item.</w:t></w:r></w:sdtContent></w:sdt>"#
    )
}

const DATE: &str = r#"<w:sdt><w:sdtPr><w:alias w:val="Due"/><w:id w:val="3"/><w:date w:fullDate="2026-12-05T00:00:00Z"><w:dateFormat w:val="d MMMM yyyy"/><w:lid w:val="en-GB"/><w:storeMappedDataAs w:val="dateTime"/><w:calendar w:val="gregorian"/></w:date></w:sdtPr><w:sdtContent><w:r><w:t>5 December 2026</w:t></w:r></w:sdtContent></w:sdt>"#;

fn form() -> Vec<u8> {
    let body = [
        format!(
            "<w:p><w:r><w:t xml:space=\"preserve\">By </w:t></w:r>{}</w:p>",
            bound("Author", "creator", CORE_STORE, "Ada")
        ),
        format!(
            "<w:p><w:r><w:t xml:space=\"preserve\">Signed </w:t></w:r>{}</w:p>",
            bound("Author", "creator", CORE_STORE, "Ada")
        ),
        format!(
            "<w:p><w:r><w:t xml:space=\"preserve\">Size: </w:t></w:r>{}</w:p>",
            list("dropDownList", "Size")
        ),
        format!(
            "<w:p><w:r><w:t xml:space=\"preserve\">Fruit: </w:t></w:r>{}</w:p>",
            list("comboBox", "Fruit")
        ),
        format!("<w:p><w:r><w:t xml:space=\"preserve\">Due: </w:t></w:r>{DATE}</w:p>"),
        format!(
            "<w:sdt><w:sdtPr><w:id w:val=\"4\"/><w15:repeatingSection/></w:sdtPr><w:sdtContent><w:p>{}</w:p></w:sdtContent></w:sdt>",
            bound("Author", "creator", CORE_STORE, "Ada")
        ),
        format!(
            "<w:p>{}</w:p>",
            bound(
                "Abstract",
                "description",
                "{55AF091B-3C7A-41E3-B477-F2FDAA23CFDA}",
                "Kept"
            )
        ),
    ]
    .concat();
    docx(&body, "Ada", &bound("Author", "creator", CORE_STORE, "Ada"))
}

fn open(pkg: &[u8]) -> (String, Remainder) {
    let i = DocxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"));
    (i.text, i.remainder)
}

fn write(text: &str, rem: &Remainder, new_text: &str) -> Result<(String, Vec<Part>), String> {
    let mut r = rewrite_in(&DocumentModel, rem, text, new_text, CAPS).map_err(|e| e.to_string())?;
    DocxEngine::complete(&mut r.new, &mut r.remainder);
    let canon = DocxEngine::text_of(r.new.clone(), &r.remainder, None);
    let out = DocxEngine
        .export(&canon, &r.remainder)
        .map_err(|e| e.to_string())?;
    let (back, _) = open(&out);
    Ok((back, package::read(&out).unwrap()))
}

fn part_text(parts: &[Part], name: &str) -> String {
    String::from_utf8(package::get(parts, name).unwrap().to_vec()).unwrap()
}

fn doc_xml(pkg: &[u8]) -> String {
    part_text(&package::read(pkg).unwrap(), "word/document.xml")
}

fn replace(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old:?} in\n{text}");
    text.replace(old, new)
}

fn line(text: &str, l: &str) -> bool {
    text.lines().any(|x| x == l)
}

#[test]
fn corpus_controls_read_as_fields() {
    let (bug, _) = open(&corpus("Bug54849.docx"));
    assert!(
        line(
            &bug,
            "<field type=date format=\"M/d/yyyy\">4/16/2013</field>"
        ),
        "{bug}"
    );
    assert!(!bug.contains("content-control"), "{bug}");
    let (tw, _) = open(&corpus("testWORD_2006ml.docx"));
    for l in [
        "<field name=\"DropDownTitle\" options=\"DropdownOption1|DropDownOption2\"></field>",
        "<field type=date format=\"M/d/yyyy\">11/16/2016</field>",
    ] {
        assert!(line(&tw, l), "{l}\n{tw}");
    }
    assert_eq!(tw.matches("kind=\"content-control\"").count(), 2, "{tw}");
    assert!(
        tw.contains("kind=\"content-control\" summary=\"Cover Pages: This is the Author This"),
        "{tw}"
    );
    assert!(
        tw.contains("kind=\"content-control\" summary=\"repeating section: Repeating content"),
        "{tw}"
    );
}

#[test]
fn an_unchanged_corpus_file_exports_as_it_was() {
    for name in ["Bug54849.docx", "testWORD_2006ml.docx"] {
        let pkg = corpus(name);
        let i = DocxEngine.import(&pkg, &ImportOptions::RAW).unwrap();
        let (text, rem) = (i.text, i.remainder);
        let out = DocxEngine.export(&text, &rem).unwrap();
        assert_eq!(doc_xml(&out), doc_xml(&pkg), "{name}");
        let parts = package::read(&out).unwrap();
        assert_eq!(
            part_text(&parts, "docProps/core.xml"),
            part_text(&package::read(&pkg).unwrap(), "docProps/core.xml"),
            "{name}"
        );
    }
}

#[test]
fn corpus_notes_with_a_content_control_read_as_notes() {
    let pkg = corpus("Bug54849.docx");
    let (text, rem) = open(&pkg);
    assert!(line(&text, "[^1]:  Footnote_sdt"), "{text}");
    assert!(line(&text, "[^e1]:  Endnote Endnote_sdt"), "{text}");
    assert!(!text.contains("<keep"), "{text}");
    let out = DocxEngine.export(&text, &rem).unwrap();
    let (before, after) = (package::read(&pkg).unwrap(), package::read(&out).unwrap());
    for name in ["word/footnotes.xml", "word/endnotes.xml"] {
        assert_eq!(
            package::get(&before, name),
            package::get(&after, name),
            "{name}"
        );
    }
}

#[test]
fn a_corpus_note_edit_lands_in_its_content_control() {
    let (text, rem) = open(&corpus("Bug54849.docx"));
    let t = replace(&text, "Endnote_sdt", "Endnote text");
    let t = replace(&t, "[^1]:  Footnote_sdt", "[^1]: Footnote text");
    let (back, parts) = write(&text, &rem, &t).unwrap();
    assert!(line(&back, "[^1]: Footnote text"), "{back}");
    assert!(line(&back, "[^e1]:  Endnote Endnote text"), "{back}");
    let foot = part_text(&parts, "word/footnotes.xml");
    assert!(foot.contains("<w:t>Footnote text</w:t>"), "{foot}");
    let sdt = &foot[foot.find("<w:sdt>").unwrap()..foot.find("</w:sdt>").unwrap()];
    assert!(sdt.contains("Footnote text"), "{foot}");
    let end = part_text(&parts, "word/endnotes.xml");
    let sdt = &end[end.find("<w:sdt>").unwrap()..end.find("</w:sdt>").unwrap()];
    assert!(sdt.contains("<w:t>Endnote text</w:t>"), "{end}");
    assert!(end.contains(" Endnote </w:t>"), "{end}");
    let e = write(&text, &rem, &replace(&text, "Footnote_sdt", "")).unwrap_err();
    assert!(
        e.contains("deletes all of the text of a content control"),
        "{e}"
    );
}

#[test]
fn a_date_writes_its_text_and_full_date() {
    let (text, rem) = open(&corpus("Bug54849.docx"));
    let t = replace(&text, ">4/16/2013<", ">12/5/2026<");
    let (back, parts) = write(&text, &rem, &t).unwrap();
    assert!(
        line(
            &back,
            "<field type=date format=\"M/d/yyyy\">12/5/2026</field>"
        ),
        "{back}"
    );
    let xml = part_text(&parts, "word/document.xml");
    assert!(
        xml.contains(
            "<w:date w:fullDate=\"2026-12-05T00:00:00Z\"><w:dateFormat w:val=\"M/d/yyyy\"/>"
        ),
        "{xml}"
    );
    assert!(xml.contains("<w:sdtContent><w:p w:rsidR=\"00873279\" w:rsidRDefault=\"00873279\"><w:r><w:t>12/5/2026</w:t></w:r></w:p></w:sdtContent>"), "{xml}");
    assert!(!xml.contains("4/16/2013"), "{xml}");
}

#[test]
fn an_inline_date_with_a_month_name_is_written_in_its_format() {
    let (text, rem) = open(&form());
    assert!(
        line(
            &text,
            "Due: <field name=\"Due\" type=date format=\"d MMMM yyyy\">5 December 2026</field>"
        ),
        "{text}"
    );
    let t = replace(&text, ">5 December 2026<", ">29 February 2028<");
    let (back, parts) = write(&text, &rem, &t).unwrap();
    assert!(back.contains(">29 February 2028</field>"), "{back}");
    let xml = part_text(&parts, "word/document.xml");
    assert!(xml.contains("w:fullDate=\"2028-02-29T00:00:00Z\""), "{xml}");
    assert!(
        xml.contains(
            "<w:sdtContent><w:r><w:t>29 February 2028</w:t></w:r></w:sdtContent></w:sdt></w:p>"
        ),
        "{xml}"
    );
}

#[test]
fn choosing_an_option_ends_the_placeholder() {
    let (text, rem) = open(&corpus("testWORD_2006ml.docx"));
    let t = replace(
        &text,
        "options=\"DropdownOption1|DropDownOption2\"></field>",
        "options=\"DropdownOption1|DropDownOption2\">DropDownOption2</field>",
    );
    let (back, parts) = write(&text, &rem, &t).unwrap();
    assert!(line(&back, "DropDownOption2"), "{back}");
    let xml = part_text(&parts, "word/document.xml");
    assert!(xml.contains("<w:placeholder><w:docPart w:val=\"C5ED39B2DD8646A782AFAF595D16F926\"/></w:placeholder><w:comboBox>"), "{xml}");
    assert!(
        xml.contains("<w:sdtContent><w:p w14:paraId=\"6139D3B9\" w14:textId=\"7ACA0131\" w:rsidR=\"00670AA1\" w:rsidRDefault=\"00670AA1\" w:rsidP=\"00670AA1\"><w:r><w:t>DropDownOption2</w:t></w:r></w:p>"),
        "{xml}"
    );
    assert!(!xml.contains("Drop down1"), "{xml}");
}

#[test]
fn a_combo_box_takes_free_text_and_a_drop_down_only_its_options() {
    let (text, rem) = open(&form());
    assert!(
        line(
            &text,
            "Size: <field name=\"Size\" options=\"Small|Large\"></field>"
        ),
        "{text}"
    );
    let t = replace(
        &text,
        "\"Fruit\" options=\"Small|Large\"></field>",
        "\"Fruit\" options=\"Small|Large\">Medium</field>",
    );
    let (back, parts) = write(&text, &rem, &t).unwrap();
    assert!(line(&back, "Fruit: Medium"), "{back}");
    let xml = part_text(&parts, "word/document.xml");
    assert!(
        xml.contains("<w:comboBox><w:listItem w:value=\"Choose an item.\"/>"),
        "{xml}"
    );
    assert!(
        xml.contains("<w:sdtContent><w:r><w:t>Medium</w:t></w:r></w:sdtContent>"),
        "{xml}"
    );
    let t = replace(
        &text,
        "\"Size\" options=\"Small|Large\"></field>",
        "\"Size\" options=\"Small|Large\">Large</field>",
    );
    let (back, _) = write(&text, &rem, &t).unwrap();
    assert!(line(&back, "Size: Large"), "{back}");
    let t = replace(
        &text,
        "\"Size\" options=\"Small|Large\"></field>",
        "\"Size\" options=\"Small|Large\">Medium</field>",
    );
    let e = write(&text, &rem, &t).unwrap_err();
    assert!(
        e.contains("the drop-down \"Size\" takes one of its options (Small, Large)"),
        "{e}"
    );
}

#[test]
fn a_bound_control_writes_the_document_property_and_its_other_controls() {
    let (text, rem) = open(&form());
    assert!(
        line(&text, "By <field name=\"Author\">Ada</field>"),
        "{text}"
    );
    assert!(
        line(&text, "Signed <field name=\"Author\">Ada</field>"),
        "{text}"
    );
    assert!(
        text.contains("kind=\"content-control\" summary=\"repeating section: Ada\""),
        "{text}"
    );
    assert!(
        text.contains("kind=\"content-control\" summary=\"Abstract: Kept\""),
        "{text}"
    );
    let t = text.replace(
        "<field name=\"Author\">Ada</field>",
        "<field name=\"Author\">Grace Hopper</field>",
    );
    let (back, parts) = write(&text, &rem, &t).unwrap();
    assert!(
        line(&back, "By <field name=\"Author\">Grace Hopper</field>"),
        "{back}"
    );
    let core = part_text(&parts, "docProps/core.xml");
    assert!(
        core.contains("<dc:title>Report</dc:title><dc:creator>Grace Hopper</dc:creator>"),
        "{core}"
    );
    let xml = part_text(&parts, "word/document.xml");
    assert_eq!(
        xml.matches("<w:rPr><w:b/></w:rPr><w:t>Grace Hopper</w:t>")
            .count(),
        3,
        "{xml}"
    );
    assert!(!xml.contains(">Ada<"), "{xml}");
    assert!(xml.contains(">Kept<"), "{xml}");
    let header = part_text(&parts, "word/header1.xml");
    assert!(header.contains("<w:t>Grace Hopper</w:t>"), "{header}");
}

#[test]
fn bound_controls_that_disagree_are_refused() {
    let (text, rem) = open(&form());
    let t = replace(
        &text,
        "By <field name=\"Author\">Ada</field>",
        "By <field name=\"Author\">Grace</field>",
    );
    let e = write(&text, &rem, &t).unwrap_err();
    assert!(
        e.contains("show the same document property (dc:creator)"),
        "{e}"
    );
}

#[test]
fn a_control_that_disagrees_with_its_property_stays_a_keep() {
    let pkg = docx(
        &format!(
            "<w:p>{}</w:p>",
            bound("Author", "creator", CORE_STORE, "Ada")
        ),
        "Grace",
        "",
    );
    let (text, _) = open(&pkg);
    assert!(text.contains("kind=\"content-control\""), "{text}");
    assert!(!text.contains("<field"), "{text}");
}

#[test]
fn a_value_the_control_does_not_take_is_refused() {
    let (text, rem) = open(&corpus("Bug54849.docx"));
    for (old, new, why) in [
        (
            ">4/16/2013<",
            ">tomorrow<",
            "takes a date written M/d/yyyy; \"tomorrow\" is not one",
        ),
        (">4/16/2013<", ">2/30/2013<", "is not one"),
        (
            ">4/16/2013<",
            ">04/16/2013<",
            "shows that date as \"4/16/2013\"",
        ),
        (">4/16/2013<", "><", "would show Word's placeholder again"),
        (
            "<field type=date format=\"M/d/yyyy\">",
            "<field type=date format=\"yyyy-MM-dd\">",
            "keeps its name, type, format and options",
        ),
        (
            "<field type=date format=\"M/d/yyyy\">",
            "<field name=\"When\" type=date format=\"M/d/yyyy\">",
            "keeps its name, type, format and options",
        ),
    ] {
        let e = write(&text, &rem, &replace(&text, old, new)).unwrap_err();
        assert!(e.contains(why), "{new}: {e}");
    }
    let (text, rem) = open(&form());
    let e = write(&text, &rem, &text.replace(">Ada</field>", "></field>")).unwrap_err();
    assert!(
        e.contains("emptying it would show Word's placeholder"),
        "{e}"
    );
    let e = write(
        &text,
        &rem,
        &replace(
            &text,
            "\"Size\" options=\"Small|Large\">",
            "\"Size\" options=\"Small|Huge\">",
        ),
    )
    .unwrap_err();
    assert!(
        e.contains("keeps its name, type, format and options"),
        "{e}"
    );
}

#[test]
fn a_block_control_keeps_its_paragraph() {
    let (text, rem) = open(&corpus("Bug54849.docx"));
    let field = "<field type=date format=\"M/d/yyyy\">4/16/2013</field>";
    let t = replace(&text, field, &format!("Due {field}"));
    let e = write(&text, &rem, &t).unwrap_err();
    assert!(e.contains("is its paragraph's only content"), "{e}");
    let t = replace(&text, &format!("\n\n{field}"), "");
    let t = replace(&t, "Blahdeblah5", &format!("Blahdeblah5 {field}"));
    let e = write(&text, &rem, &t).unwrap_err();
    assert!(
        e.contains("cannot move out of it") || e.contains("is its paragraph's only content"),
        "{e}"
    );
    let t = replace(&text, &format!("{field}\n\n"), "");
    let (back, parts) = write(&text, &rem, &t).unwrap();
    assert!(!back.contains("type=date"), "{back}");
    assert!(!part_text(&parts, "word/document.xml").contains("w:date"));
}

#[test]
fn a_value_is_not_a_tracked_change() {
    let (text, rem) = open(&corpus("Bug54849.docx"));
    let mut h = History::new(&text, &rem).unwrap();
    let r = edit(&rem, &text, ">4/16/2013<", ">4/17/2013<", CAPS).unwrap();
    h.push(&r).unwrap();
    let t = DocxEngine::text_of(r.new.clone(), &r.remainder, None);
    let e = DocxEngine
        .export_with(
            &t,
            &r.remainder,
            &ExportOptions::tracked(Reviewer::new("hanji", "2026-12-05T00:00:00Z")),
            Some(&h),
        )
        .unwrap_err()
        .to_string();
    assert!(e.contains("cannot be a tracked change"), "{e}");
    let (text, rem) = open(&form());
    let mut h = History::new(&text, &rem).unwrap();
    let r = edit(&rem, &text, "Due: ", "Due by: ", CAPS).unwrap();
    h.push(&r).unwrap();
    let t = DocxEngine::text_of(r.new.clone(), &r.remainder, None);
    DocxEngine
        .export_with(
            &t,
            &r.remainder,
            &ExportOptions::tracked(Reviewer::new("hanji", "2026-12-05T00:00:00Z")),
            Some(&h),
        )
        .unwrap();
}
