use hanji_core::edit::{edit_in, rewrite_in};
use hanji_core::{
    Capabilities, Engine, EngineError, ImportOptions, Imported, Kind, Part, Remainder, Report,
    TextModel,
};
use hanji_package::package;
use hanji_package::xml::{canon_part, fragment};
use hanji_pptx::{PptxEngine, PptxModel};

const CAPS: Capabilities = Capabilities::NONE;
const ONLYOFFICE: &str = "audit/onlyoffice-sample.pptx";
const SLIDE_NUMBER_ID: &str = "{08395586-F03A-48D1-94DF-16B239DF4FB5}";

fn deck(name: &str) -> Vec<u8> {
    let path = format!("{}/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn import(pkg: &[u8]) -> Imported {
    PptxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"))
}

fn canonical(text: &str, rem: &Remainder) -> String {
    let blocks = PptxModel
        .resolve(text, rem, CAPS)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .blocks;
    PptxEngine::text_of(blocks, rem, None)
}

fn rewrite(imp: &Imported, text: &str) -> (String, Remainder, Report) {
    let r = rewrite_in(&PptxModel, &imp.remainder, &imp.text, text, CAPS)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(r.report.refused.is_empty(), "{:?}", r.report);
    (r.text, r.remainder, r.report)
}

fn edit(imp: &Imported, old: &str, new: &str) -> (String, Remainder, Report) {
    let r = edit_in(&PptxModel, &imp.remainder, &imp.text, old, new, CAPS)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(r.report.refused.is_empty(), "{:?}", r.report);
    (r.text, r.remainder, r.report)
}

fn putget_new(text: &str, rem: &Remainder) -> (Vec<Part>, String) {
    let out = PptxEngine
        .export(text, rem)
        .unwrap_or_else(|e| panic!("{e}"));
    let back = import(&out);
    let again = PptxEngine
        .export(&back.text, &back.remainder)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(import(&again).text, back.text, "PutGet");
    (package::read(&out).unwrap(), back.text)
}

fn putget(text: &str, rem: &Remainder) -> Vec<Part> {
    let out = PptxEngine
        .export(text, rem)
        .unwrap_or_else(|e| panic!("{e}"));
    let back = import(&out).text;
    let want = canonical(text, rem);
    if back != want {
        let d = back.lines().zip(want.lines()).find(|(a, b)| a != b);
        panic!("PutGet: first difference (read back, canonical): {d:?}\n{back}");
    }
    package::read(&out).unwrap()
}

fn refused(imp: &Imported, text: &str) -> String {
    match PptxEngine.export(text, &imp.remainder) {
        Err(EngineError::Invalid(d)) => d
            .iter()
            .map(|x| x.message.clone())
            .collect::<Vec<_>>()
            .join("\n"),
        Err(e) => e.to_string(),
        Ok(_) => panic!("accepted:\n{text}"),
    }
}

fn xml(parts: &[Part], name: &str) -> String {
    String::from_utf8(
        package::get(parts, name)
            .unwrap_or_else(|| panic!("no {name}"))
            .to_vec(),
    )
    .unwrap()
}

fn fields(x: &str) -> Vec<String> {
    x.match_indices("<a:fld ")
        .map(|(i, _)| {
            let end = x[i..].find("</a:fld>").map_or(x.len(), |k| i + k + 8);
            x[i..end].to_string()
        })
        .collect()
}

fn boxed(ty: &str, inner: &str) -> Vec<u8> {
    let mut parts = package::read(&deck("korean-deck.pptx")).unwrap();
    let s = parts
        .iter_mut()
        .find(|p| p.name == "ppt/slides/slide1.xml")
        .unwrap();
    let x = String::from_utf8(s.data.clone()).unwrap().replace(
        "</p:spTree>",
        &format!(
            "<p:sp><p:nvSpPr><p:cNvPr id=\"99\" name=\"FieldBox\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"9906000\" y=\"6350000\"/><a:ext cx=\"1905000\" cy=\"368300\"/></a:xfrm></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang=\"ko-KR\" altLang=\"en-US\"/><a:t>페이지 </a:t></a:r><a:fld id=\"{{11111111-1111-1111-1111-111111111111}}\" type=\"{ty}\">{inner}</a:fld><a:r><a:rPr lang=\"ko-KR\" altLang=\"en-US\"/><a:t> / 12</a:t></a:r></a:p></p:txBody></p:sp></p:spTree>"
        ),
    );
    assert!(x.contains("FieldBox"), "the field box was not inserted");
    s.data = x.into_bytes();
    package::write(&parts).unwrap()
}

const BLANK: &str = "<a:rPr lang=\"en-US\" b=\"1\" dirty=\"0\"/><a:t/>";

#[test]
fn a_blank_field_is_a_tag_and_getput_holds() {
    let pkg = deck(ONLYOFFICE);
    let imp = import(&pkg);
    assert_eq!(imp.text.matches("<field type=slidenum/>").count(), 7);
    assert!(!imp.text.contains("kind=\"field\""), "{}", imp.text);
    assert!(
        imp.text
            .contains("::number box=\"678 501 216 29\"::\n<field type=slidenum/>\n"),
        "{}",
        imp.text
    );
    assert_eq!(canonical(&imp.text, &imp.remainder), imp.text);
    let out = putget(&imp.text, &imp.remainder);
    for p in package::read(&pkg).unwrap() {
        if p.name.starts_with("ppt/slides/slide") && p.name.ends_with(".xml") {
            assert_eq!(
                canon_part(package::get(&out, &p.name).unwrap()).unwrap(),
                canon_part(&p.data).unwrap(),
                "{} changed",
                p.name
            );
        }
    }
}

#[test]
fn a_blank_field_mid_sentence_reads_and_exports_byte_for_byte() {
    let pkg = boxed("slidenum", BLANK);
    let imp = import(&pkg);
    assert!(
        imp.text.contains("페이지 **<field type=slidenum/>** / 12"),
        "{}",
        imp.text
    );
    let out = putget(&imp.text, &imp.remainder);
    for p in package::read(&pkg).unwrap() {
        assert_eq!(
            package::get(&out, &p.name),
            Some(&p.data[..]),
            "{} changed",
            p.name
        );
    }
}

#[test]
fn a_blank_field_of_a_type_powerpoint_does_not_compute_stays_a_keep() {
    for ty in ["foo", "datetime14", "slidecount"] {
        let imp = import(&boxed(ty, BLANK));
        assert!(imp.text.contains("kind=\"field\""), "{ty}: {}", imp.text);
        assert!(!imp.text.contains("<field type="), "{ty}: {}", imp.text);
        let _ = putget(&imp.text, &imp.remainder);
    }
    let imp = import(&boxed(
        "slidenum",
        "<a:rPr lang=\"en-US\"/><a:t></a:t><a:extLst/>",
    ));
    assert!(imp.text.contains("kind=\"field\""), "{}", imp.text);
}

#[test]
fn a_new_field_in_a_shape_mid_sentence_is_an_a_fld() {
    let imp = import(&deck("korean-deck.pptx"));
    let text = imp.text.replacen(
        "::notes::\n인사말",
        "<shape box=\"580 500 130 29\">페이지 <field type=slidenum/> / 12</shape>\n::notes::\n인사말",
        1,
    );
    let (text, rem, _) = rewrite(&imp, &text);
    let (parts, back) = putget_new(&text, &rem);
    assert!(
        back.contains(">페이지 <field type=slidenum/> / 12</shape>"),
        "{back}"
    );
    let x = xml(&parts, "ppt/slides/slide1.xml");
    let f = fields(&x);
    assert_eq!(f.len(), 1, "{x}");
    assert!(
        f[0].starts_with("<a:fld id=\"{")
            && f[0].contains("type=\"slidenum\"")
            && f[0].contains("<a:rPr lang=")
            && f[0].ends_with("<a:t/></a:fld>"),
        "{}",
        f[0]
    );
    let at = x.find(&f[0]).unwrap();
    assert!(x[..at].ends_with("<a:t>페이지 </a:t></a:r>"), "{x}");
    assert!(x[at + f[0].len()..].starts_with("<a:r>"), "{x}");
    assert!(x[at..].contains("<a:t> / 12</a:t>"), "{x}");
}

#[test]
fn a_new_slide_number_in_its_slot_takes_the_layouts_field_id() {
    let imp = import(&deck(ONLYOFFICE));
    let text = format!(
        "{}\n---\n\nlayout: Title and Content\n::title::\n새 슬라이드\n::number::\n<field type=slidenum/>\n",
        imp.text.trim_end()
    );
    let (text, rem, _) = rewrite(&imp, &text);
    let parts = putget(&text, &rem);
    let x = xml(&parts, "ppt/slides/slide8.xml");
    assert!(x.contains("<p:ph type=\"sldNum\""), "{x}");
    assert!(x.contains("name=\"Slide Number Placeholder"), "{x}");
    let f = fields(&x);
    assert_eq!(f.len(), 1, "{x}");
    assert!(
        f[0].starts_with(&format!(
            "<a:fld id=\"{SLIDE_NUMBER_ID}\" type=\"slidenum\">"
        )),
        "{}",
        f[0]
    );
}

#[test]
fn a_new_date_takes_a_new_id_and_its_type() {
    let imp = import(&deck(ONLYOFFICE));
    let text = imp.text.replacen(
        "***Presentation Editor***\n::number",
        "***Presentation Editor***\n<shape box=\"36 500 160 30\">작성일 <field type=datetime4/></shape>\n::number",
        1,
    );
    let (text, rem, _) = rewrite(&imp, &text);
    let (parts, back) = putget_new(&text, &rem);
    assert!(
        back.contains(">작성일 <field type=datetime4/></shape>"),
        "{back}"
    );
    let x = xml(&parts, "ppt/slides/slide1.xml");
    let f = fields(&x);
    let date: Vec<&String> = f.iter().filter(|f| f.contains("datetime4")).collect();
    assert_eq!(date.len(), 1, "{x}");
    assert!(!date[0].contains(SLIDE_NUMBER_ID), "{}", date[0]);
    assert!(date[0].ends_with("<a:t/></a:fld>"), "{}", date[0]);
}

#[test]
fn a_new_field_in_the_notes_and_in_a_table_cell() {
    let imp = import(&deck("korean-deck.pptx"));
    let notes = imp.text.find("::notes::\n").expect("a slide with notes");
    let mut text = imp.text.clone();
    let line_end = notes + "::notes::\n".len() + text[notes + 10..].find('\n').unwrap();
    text.insert_str(line_end, " (<field type=datetime1/>)");
    let (text, rem, _) = rewrite(&imp, &text);
    let parts = putget(&text, &rem);
    assert!(
        parts
            .iter()
            .filter(|p| p.name.starts_with("ppt/notesSlides/notesSlide"))
            .any(|p| String::from_utf8_lossy(&p.data).contains("type=\"datetime1\"")),
        "no field in the notes"
    );

    let imp = import(&deck("tbl-cell.pptx"));
    let text = imp.text.replacen(
        "| unladen swallows |",
        "| 페이지 <field type=slidenum/> |",
        1,
    );
    let (text, rem, _) = rewrite(&imp, &text);
    assert!(text.contains("| 페이지 <field type=slidenum/> |"), "{text}");
    let parts = putget(&text, &rem);
    let x = xml(&parts, "ppt/slides/slide1.xml");
    let f = fields(&x);
    assert_eq!(f.len(), 1, "{x}");
    assert!(
        f[0].contains("type=\"slidenum\"") && f[0].ends_with("<a:t/></a:fld>"),
        "{}",
        f[0]
    );
}

#[test]
fn deleting_the_tag_removes_the_field_and_says_so() {
    let pkg = boxed("slidenum", BLANK);
    let imp = import(&pkg);
    let (text, rem, report) = edit(
        &imp,
        "페이지 **<field type=slidenum/>** / 12",
        "페이지 / 12",
    );
    assert!(
        report
            .removed
            .iter()
            .any(|x| x.1 == Kind::Wrap && x.2.contains("the field was deleted")),
        "{report:?}"
    );
    let parts = putget(&text, &rem);
    let x = xml(&parts, "ppt/slides/slide1.xml");
    assert!(fields(&x).is_empty(), "{x}");
    assert!(x.contains("페이지 "), "{x}");

    let imp = import(&deck(ONLYOFFICE));
    let slot = "::number box=\"678 501 216 29\"::\n<field type=slidenum/>\n";
    let text = imp.text.replacen(slot, "", 1);
    let (text, rem, report) = rewrite(&imp, &text);
    assert!(!report.removed.is_empty(), "{report:?}");
    let parts = putget(&text, &rem);
    let x = xml(&parts, "ppt/slides/slide1.xml");
    assert!(fields(&x).is_empty(), "{x}");
}

#[test]
fn changing_the_type_rewrites_it_and_keeps_its_id_and_run_properties() {
    let pkg = deck(ONLYOFFICE);
    let before = xml(&package::read(&pkg).unwrap(), "ppt/slides/slide1.xml");
    let was = fields(&before);
    assert_eq!(was.len(), 1, "{before}");
    let imp = import(&pkg);
    let (text, rem, report) = edit(
        &imp,
        "***Presentation Editor***\n::number box=\"678 501 216 29\"::\n<field type=slidenum/>",
        "***Presentation Editor***\n::number box=\"678 501 216 29\"::\n<field type=datetime1/>",
    );
    assert!(report.removed.is_empty(), "{report:?}");
    let parts = putget(&text, &rem);
    let x = xml(&parts, "ppt/slides/slide1.xml");
    let now: Vec<String> = fields(&x).iter().map(|f| fragment(f).to_xml()).collect();
    let want = fragment(&was[0].replace("type=\"slidenum\"", "type=\"datetime1\"")).to_xml();
    assert_eq!(now, [want]);
}

#[test]
fn a_field_tag_powerpoint_does_not_have_is_refused_with_the_allowed_types() {
    let imp = import(&deck(ONLYOFFICE));
    let text = imp
        .text
        .replacen("<field type=slidenum/>", "<field type=slidecount/>", 1);
    let m = refused(&imp, &text);
    assert!(
        m.contains("type=slidecount is not a field PowerPoint computes")
            && m.contains("slidenum, datetime, datetime1, datetime2")
            && m.contains("datetimeFigureOut"),
        "{m}"
    );
    let text = imp.text.replacen(
        "<field type=slidenum/>",
        "<field name=\"Text1\">3</field>",
        1,
    );
    let m = refused(&imp, &text);
    assert!(m.contains("is a Document's form field"), "{m}");
}

fn shown() -> Vec<u8> {
    boxed(
        "slidenum",
        "<a:rPr lang=\"en-US\" smtClean=\"0\"/><a:t>3</a:t>",
    )
}

#[test]
fn unchanged_cached_text_keeps_the_field_byte_for_byte() {
    let pkg = shown();
    let imp = import(&pkg);
    assert!(imp.text.contains("페이지 3 / 12"), "{}", imp.text);
    let (text, rem, report) = edit(&imp, "페이지 3 / 12", "쪽 3 / 12");
    assert!(report.removed.is_empty(), "{report:?}");
    let parts = putget(&text, &rem);
    let x = xml(&parts, "ppt/slides/slide1.xml");
    assert_eq!(
        fields(&x),
        ["<a:fld id=\"{11111111-1111-1111-1111-111111111111}\" type=\"slidenum\"><a:rPr lang=\"en-US\" smtClean=\"0\"/><a:t>3</a:t></a:fld>"],
        "{x}"
    );
}

#[test]
fn typing_over_a_fields_text_makes_it_plain_text_and_says_so() {
    let imp = import(&shown());
    let (text, rem, report) = edit(&imp, "페이지 3 / 12", "페이지 9 / 12");
    assert!(
        report
            .replaced
            .iter()
            .any(|x| x.1 == "field type=slidenum" && x.2.contains("no longer updates")),
        "{report:?}"
    );
    assert!(report.removed.is_empty(), "{report:?}");
    assert!(text.contains("페이지 9 / 12"), "{text}");
    let parts = putget(&text, &rem);
    let x = xml(&parts, "ppt/slides/slide1.xml");
    assert!(fields(&x).is_empty(), "{x}");
    assert!(
        x.contains("<a:r><a:rPr lang=\"en-US\" smtClean=\"0\"/><a:t>9</a:t></a:r>"),
        "{x}"
    );
    assert!(x.contains("<a:t>페이지 </a:t>"), "{x}");
    assert!(x.contains("<a:t> / 12</a:t>"), "{x}");

    let imp = import(&boxed("slidenum", BLANK));
    let (text, rem, report) = edit(&imp, "**<field type=slidenum/>**", "7");
    assert_eq!(
        report
            .replaced
            .iter()
            .map(|x| x.1.as_str())
            .collect::<Vec<_>>(),
        ["field type=slidenum"],
        "a field with no text, replaced by text: {report:?}"
    );
    assert!(report.removed.is_empty(), "{report:?}");
    let parts = putget(&text, &rem);
    let x = xml(&parts, "ppt/slides/slide1.xml");
    assert!(fields(&x).is_empty(), "{x}");
    assert!(
        x.contains("<a:r><a:rPr lang=\"en-US\" dirty=\"0\"/><a:t>7</a:t></a:r>"),
        "{x}"
    );
}

#[test]
fn a_shown_fields_text_replaced_by_the_tag_stays_the_field() {
    let imp = import(&shown());
    let (text, rem, report) = edit(&imp, "페이지 3 / 12", "페이지 <field type=slidenum/> / 12");
    assert!(report.removed.is_empty(), "{report:?}");
    let parts = putget(&text, &rem);
    let x = xml(&parts, "ppt/slides/slide1.xml");
    assert_eq!(
        fields(&x),
        ["<a:fld id=\"{11111111-1111-1111-1111-111111111111}\" type=\"slidenum\"><a:rPr lang=\"en-US\" smtClean=\"0\"/><a:t/></a:fld>"],
        "{x}"
    );
}

fn in_a_cell(inner: &str) -> Vec<u8> {
    let mut parts = package::read(&deck("tbl-cell.pptx")).unwrap();
    let s = parts
        .iter_mut()
        .find(|p| p.name == "ppt/slides/slide1.xml")
        .unwrap();
    let run =
        "<a:r><a:rPr lang=\"en-US\" dirty=\"0\" err=\"1\" smtClean=\"0\"/><a:t>unladen</a:t></a:r>";
    let x = String::from_utf8(s.data.clone()).unwrap();
    assert!(x.contains(run), "the cell's run moved");
    s.data = x
        .replacen(
            run,
            &format!("<a:fld id=\"{{22222222-2222-2222-2222-222222222222}}\" type=\"slidenum\">{inner}</a:fld>"),
            1,
        )
        .into_bytes();
    package::write(&parts).unwrap()
}

fn in_a_group() -> Vec<u8> {
    let mut parts = package::read(&deck("korean-deck.pptx")).unwrap();
    let s = parts
        .iter_mut()
        .find(|p| p.name == "ppt/slides/slide1.xml")
        .unwrap();
    let member = |id: u32, y: u32, body: &str| {
        format!("<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"Member {id}\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"0\" y=\"{y}\"/><a:ext cx=\"1905000\" cy=\"368300\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p>{body}</a:p></p:txBody></p:sp>")
    };
    let group = format!(
        "<p:grpSp><p:nvGrpSpPr><p:cNvPr id=\"90\" name=\"FieldGroup\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"1905000\" cy=\"736600\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"1905000\" cy=\"736600\"/></a:xfrm></p:grpSpPr>{}{}</p:grpSp></p:spTree>",
        member(
            91,
            0,
            "<a:r><a:rPr lang=\"ko-KR\" altLang=\"en-US\"/><a:t>페이지 </a:t></a:r><a:fld id=\"{33333333-3333-3333-3333-333333333333}\" type=\"slidenum\"><a:rPr lang=\"en-US\"/><a:t/></a:fld><a:r><a:rPr lang=\"ko-KR\" altLang=\"en-US\"/><a:t> / 12</a:t></a:r>"
        ),
        member(
            92,
            368300,
            "<a:r><a:rPr lang=\"ko-KR\" altLang=\"en-US\"/><a:t>둘째</a:t></a:r>"
        ),
    );
    let x = String::from_utf8(s.data.clone())
        .unwrap()
        .replace("</p:spTree>", &group);
    s.data = x.into_bytes();
    package::write(&parts).unwrap()
}

#[test]
fn a_blank_field_in_a_table_cell_is_a_tag_and_takes_a_new_type() {
    let pkg = in_a_cell("<a:rPr lang=\"en-US\"/><a:t/>");
    let imp = import(&pkg);
    assert!(
        imp.text.contains("| <field type=slidenum/> swallows |"),
        "{}",
        imp.text
    );
    let out = putget(&imp.text, &imp.remainder);
    assert_eq!(
        package::get(&out, "ppt/slides/slide1.xml"),
        package::get(&package::read(&pkg).unwrap(), "ppt/slides/slide1.xml")
    );
    let (text, rem, _) = edit(
        &imp,
        "| <field type=slidenum/> swallows |",
        "| <field type=datetime5/> swallows |",
    );
    let parts = putget(&text, &rem);
    let x = xml(&parts, "ppt/slides/slide1.xml");
    assert_eq!(
        fields(&x),
        ["<a:fld id=\"{22222222-2222-2222-2222-222222222222}\" type=\"datetime5\"><a:rPr lang=\"en-US\"/><a:t/></a:fld>"],
        "{x}"
    );
    let (text, rem, _) = edit(&imp, "| <field type=slidenum/> swallows |", "| swallows |");
    let parts = putget(&text, &rem);
    assert!(fields(&xml(&parts, "ppt/slides/slide1.xml")).is_empty());
}

#[test]
fn typing_over_a_fields_text_in_a_table_cell_makes_it_plain_text() {
    let imp = import(&in_a_cell("<a:rPr lang=\"en-US\"/><a:t>3</a:t>"));
    assert!(imp.text.contains("| 3 swallows |"), "{}", imp.text);
    let (text, rem, _) = edit(&imp, "| 3 swallows |", "| 3 swallow |");
    let parts = putget(&text, &rem);
    let x = xml(&parts, "ppt/slides/slide1.xml");
    assert_eq!(fields(&x).len(), 1, "{x}");
    let (text, rem, _) = edit(&imp, "| 3 swallows |", "| 9 swallows |");
    let parts = putget(&text, &rem);
    let x = xml(&parts, "ppt/slides/slide1.xml");
    assert!(fields(&x).is_empty(), "{x}");
    assert!(
        x.contains("<a:r><a:rPr lang=\"en-US\"/><a:t>9</a:t></a:r>"),
        "{x}"
    );
}

#[test]
fn a_blank_field_in_a_groups_shape_is_a_tag_and_takes_a_new_type() {
    let pkg = in_a_group();
    let imp = import(&pkg);
    assert!(
        imp.text
            .contains(">페이지 <field type=slidenum/> / 12</shape>"),
        "{}",
        imp.text
    );
    let out = putget(&imp.text, &imp.remainder);
    assert_eq!(
        canon_part(package::get(&out, "ppt/slides/slide1.xml").unwrap()).unwrap(),
        canon_part(package::get(&package::read(&pkg).unwrap(), "ppt/slides/slide1.xml").unwrap())
            .unwrap()
    );
    let (text, rem, _) = edit(
        &imp,
        "페이지 <field type=slidenum/> / 12",
        "페이지 <field type=datetime1/> / 12",
    );
    let parts = putget(&text, &rem);
    let x = xml(&parts, "ppt/slides/slide1.xml");
    assert_eq!(
        fields(&x),
        ["<a:fld id=\"{33333333-3333-3333-3333-333333333333}\" type=\"datetime1\"><a:rPr lang=\"en-US\"/><a:t/></a:fld>"],
        "{x}"
    );
}
