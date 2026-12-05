//! Engine behaviour on corpus decks: exact edits, slides added, deleted and
//! moved, notes, layout changes, refusals, and §8 neutralisation.

use hanji_core::edit::{edit_in, reanchor_span_in, rewrite_in};
use hanji_core::{
    Capabilities, Engine, EngineError, ImportOptions, Imported, Kind, Part, Refusal, Remainder,
};
use hanji_package::{opc, package};
use hanji_pptx::{PptxEngine, PptxModel};

const CAPS: Capabilities = Capabilities::NONE;

fn deck(name: &str) -> Vec<u8> {
    let path = format!("{}/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn import(pkg: &[u8]) -> Imported {
    PptxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"))
}

/// The canonical text of `text` (§5.1): what a write returns, bare slot markers with their layout's box.
fn canonical(text: &str, rem: &Remainder) -> String {
    use hanji_core::TextModel;
    let blocks = PptxModel
        .resolve(text, rem, CAPS)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .blocks;
    PptxEngine::text_of(blocks, rem, None)
}

/// Exports `text`, checks that the export reads back as its canonical form, and returns its parts.
fn export(text: &str, rem: &Remainder) -> Vec<Part> {
    let out = PptxEngine
        .export(text, rem)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(import(&out).text, canonical(text, rem), "PutGet");
    let parts = package::read(&out).unwrap();
    for p in &parts {
        if p.name.ends_with(".xml") || p.name.ends_with(".rels") {
            hanji_package::xml::parse(&p.data).unwrap_or_else(|e| panic!("{}: {e}", p.name));
        }
    }
    parts
}

fn xml(parts: &[Part], name: &str) -> String {
    String::from_utf8(
        package::get(parts, name)
            .unwrap_or_else(|| panic!("no {name}"))
            .to_vec(),
    )
    .unwrap()
}

/// The slide parts in `p:sldIdLst` order.
fn slides(parts: &[Part]) -> Vec<String> {
    let pres = xml(parts, "ppt/presentation.xml");
    let list = &pres[pres.find("<p:sldIdLst>").unwrap()..pres.find("</p:sldIdLst>").unwrap()];
    list.split("r:id=\"")
        .skip(1)
        .map(|s| opc::target_of(parts, "ppt/presentation.xml", &s[..s.find('"').unwrap()]).unwrap())
        .collect()
}

fn rel_targets(parts: &[Part], part: &str, short: &str) -> Vec<String> {
    opc::rels_of(parts, part)
        .iter()
        .filter(|r| r.short_type() == short && !r.external)
        .map(|r| opc::resolve_target(part, &r.target))
        .collect()
}

fn span_edit(imp: &Imported, start: usize, end: usize, new: &str) -> (String, Remainder) {
    let r = reanchor_span_in(&PptxModel, &imp.remainder, &imp.text, start, end, new, CAPS)
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(r.report.refused.is_empty(), "{:?}", r.report);
    (r.text, r.remainder)
}

/// The byte range of slide `k` (0-based) in a text, from its `layout:` line
/// to the next separator (`b + 5` is past the separator and its blank line).
fn slide_span(text: &str, k: usize) -> (usize, usize) {
    let starts: Vec<usize> = text.match_indices("layout: ").map(|(i, _)| i).collect();
    let end = starts
        .get(k + 1)
        .map_or(text.len(), |&n| text[..n].rfind("---\n").unwrap());
    (starts[k], end)
}

#[test]
fn cdata_text_survives_import_noop_export_and_edits() {
    use hanji_package::xml::{self, Node};
    let mut parts = package::read(&deck("korean-deck.pptx")).unwrap();
    let first = slides(&parts)[0].clone();
    let slide = parts.iter_mut().find(|p| p.name == first).unwrap();
    let mut doc = xml::parse(&slide.data).unwrap();
    let mut replaced = false;
    doc.root.walk_mut(&mut |e| {
        if !replaced && e.name == "a:t" {
            e.children = vec![
                Node::Text("앞&amp;".into()),
                Node::CData("한글 😀 &amp;".into()),
                Node::Text("&#x41;".into()),
            ];
            replaced = true;
        }
    });
    assert!(replaced);
    slide.data = xml::write_doc(&doc);
    let source = package::write(&parts).unwrap();
    let imp = import(&source);
    assert!(imp.text.contains("앞&한글 😀 &amp;A"), "{}", imp.text);

    let unchanged = export(&imp.text, &imp.remainder);
    assert_eq!(
        xml::canon_part(package::get(&parts, &first).unwrap()).unwrap(),
        xml::canon_part(package::get(&unchanged, &first).unwrap()).unwrap()
    );
    let r = edit_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        "한글 😀",
        "바뀐 😀",
        CAPS,
    )
    .unwrap();
    assert!(r.report.refused.is_empty(), "{:?}", r.report);
    let out = export(&r.text, &r.remainder);
    let doc = xml::parse(package::get(&out, &first).unwrap()).unwrap();
    let text = doc.root.text_of(&["a:t"]);
    assert!(text.contains("앞&바뀐 😀 &amp;A"), "{text}");
    assert!(!text.contains("한글 😀"), "{text}");
}

#[test]
fn a_title_edit_keeps_the_run_formatting_and_everything_else() {
    let pkg = deck("korean-deck.pptx");
    let imp = import(&pkg);
    let r = edit_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        "핵심 지표",
        "핵심 성과 지표",
        CAPS,
    )
    .unwrap();
    assert!(
        r.report.refused.is_empty() && r.report.removed.is_empty(),
        "{:?}",
        r.report
    );
    let parts = export(&r.text, &r.remainder);
    let before = package::read(&pkg).unwrap();
    let s2 = &slides(&parts)[1];
    assert!(xml(&parts, s2).contains(">핵심 성과 지표</a:t>"));
    // Every other part is byte-equal.
    for p in &before {
        if &p.name != s2 {
            assert_eq!(
                package::get(&parts, &p.name),
                Some(&p.data[..]),
                "{} changed",
                p.name
            );
        }
    }
    let r = edit_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        "12% 증가",
        "15% 증가",
        CAPS,
    )
    .unwrap();
    let parts = export(&r.text, &r.remainder);
    let s = xml(&parts, &slides(&parts)[1]);
    assert!(
        s.contains(" b=\"1\"") && s.contains(">15% 증가</a:t>"),
        "the bold run keeps its bold"
    );
}

#[test]
fn a_new_slide_comes_from_its_layout() {
    let imp = import(&deck("korean-deck.pptx"));
    let n = imp.text.len();
    let (text, rem) = span_edit(
        &imp,
        n,
        n,
        "\n---\n\nlayout: Title and Content\n::title::\n새 슬라이드\n::body::\n- 하나\n  - 둘\n",
    );
    // The new slide's text shows what it inherits from the layout.
    let shown = canonical(&text, &rem);
    for want in [
        "::title box=\"36 22 648 90\" font=\"맑은 고딕\" size=44pt color=tx1::\n새 슬라이드\n",
        "::body box=\"36 126 648 356\" font=\"맑은 고딕\" color=tx1::\n- 하나 {size=32pt}\n  - 둘 {size=28pt}\n",
    ] {
        assert!(shown.contains(want), "{shown}");
    }
    let parts = export(&text, &rem);
    let list = slides(&parts);
    assert_eq!(list.len(), 8);
    let new = list.last().unwrap();
    assert!(!slides(&package::read(&deck("korean-deck.pptx")).unwrap()).contains(new));
    let layout = rel_targets(&parts, new, "slideLayout");
    assert_eq!(layout.len(), 1);
    assert!(xml(&parts, &layout[0]).contains("name=\"Title and Content\""));
    let s = xml(&parts, new);
    assert!(
        s.contains("<p:ph type=\"title\"/>") && s.contains(">새 슬라이드</a:t>"),
        "{s}"
    );
    assert!(
        s.contains("<a:pPr lvl=\"1\"/>") && s.matches("<p:spPr/>").count() == 2,
        "levels, and geometry from the layout: {s}"
    );
    let ct = xml(&parts, "[Content_Types].xml");
    assert!(ct.contains(&format!("PartName=\"/{new}\"")), "{ct}");
    // Slide ids stay unique.
    let pres = xml(&parts, "ppt/presentation.xml");
    let mut ids: Vec<&str> = pres
        .split("<p:sldId id=\"")
        .skip(1)
        .map(|s| &s[..s.find('"').unwrap()])
        .collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 8);
}

#[test]
fn deleting_a_slide_removes_its_parts_and_moving_one_reorders_the_list() {
    let pkg = deck("korean-deck.pptx");
    let before = package::read(&pkg).unwrap();
    let old = slides(&before);
    let imp = import(&pkg);
    // Delete the second slide, which has notes.
    let (a, b) = slide_span(&imp.text, 1);
    let (text, rem) = span_edit(&imp, a, b + 5, "");
    let parts = export(&text, &rem);
    let now = slides(&parts);
    assert_eq!(now.len(), 6);
    assert!(!now.contains(&old[1]) && package::get(&parts, &old[1]).is_none());
    let notes = rel_targets(&before, &old[1], "notesSlide");
    assert_eq!(notes.len(), 1);
    assert!(
        package::get(&parts, &notes[0]).is_none(),
        "its notes page goes too"
    );
    let ct = xml(&parts, "[Content_Types].xml");
    assert!(!ct.contains(&format!("/{}\"", old[1])) && !ct.contains(&format!("/{}\"", notes[0])));
    // Move the last slide first: the same parts, in a new order.
    let body = slide_span(&imp.text, 0).0;
    let mut chunks: Vec<&str> = imp.text[body..].trim_end().split("\n\n---\n\n").collect();
    chunks.rotate_right(1);
    let text = format!("{}{}\n", &imp.text[..body], chunks.join("\n\n---\n\n"));
    let r = rewrite_in(&PptxModel, &imp.remainder, &imp.text, &text, CAPS)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let parts = export(&r.text, &r.remainder);
    let now = slides(&parts);
    assert_eq!(now[0], old[6]);
    assert_eq!(&now[1..], &old[..6]);
    for s in &old {
        assert_eq!(
            package::get(&parts, s),
            package::get(&before, s),
            "{s} is unchanged"
        );
    }
}

#[test]
fn notes_are_edited_and_added() {
    let pkg = deck("sld-notes.pptx");
    let imp = import(&pkg);
    assert!(imp.text.contains("::notes::\nNotes\n"));
    let r = edit_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        "Notes",
        "발표 메모",
        CAPS,
    )
    .unwrap();
    let parts = export(&r.text, &r.remainder);
    let n = rel_targets(&parts, &slides(&parts)[0], "notesSlide");
    assert!(xml(&parts, &n[0]).contains(">발표 메모</a:t>"));
    // The second slide has no notes page: one is made from the notes master.
    let n = imp.text.len();
    let (text, rem) = span_edit(&imp, n, n, "::notes::\n새 메모\n");
    let parts = export(&text, &rem);
    let second = &slides(&parts)[1];
    let notes = rel_targets(&parts, second, "notesSlide");
    assert_eq!(notes.len(), 1, "the slide links its new notes page");
    let x = xml(&parts, &notes[0]);
    assert!(
        x.contains(">새 메모</a:t>") && x.contains("type=\"body\""),
        "{x}"
    );
    assert_eq!(
        rel_targets(&parts, &notes[0], "slide"),
        vec![second.clone()]
    );
    assert_eq!(rel_targets(&parts, &notes[0], "notesMaster").len(), 1);
    assert!(xml(&parts, "[Content_Types].xml").contains(&format!("/{}\"", notes[0])));
}

#[test]
fn shape_text_and_a_layout_change() {
    let imp = import(&deck("korean-deck.pptx"));
    let r = edit_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        "출처: 내부 집계",
        "출처: 영업본부",
        CAPS,
    )
    .unwrap();
    let parts = export(&r.text, &r.remainder);
    let s = xml(&parts, &slides(&parts)[2]);
    assert!(s.contains(">출처: 영업본부</a:t>") && s.contains("name=\"출처\""));
    // The section header becomes a title-and-content slide: its placeholders
    // take the new layout's type and index, and the slide its relationship.
    let r = edit_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        "layout: Section Header",
        "layout: Title and Content",
        CAPS,
    )
    .unwrap();
    let parts = export(&r.text, &r.remainder);
    let s6 = &slides(&parts)[5];
    let layout = rel_targets(&parts, s6, "slideLayout");
    assert!(xml(&parts, &layout[0]).contains("name=\"Title and Content\""));
    assert!(
        xml(&parts, s6).contains("<p:ph idx=\"1\"/>"),
        "{}",
        xml(&parts, s6)
    );
}

#[test]
fn a_layout_is_given_by_its_type_and_reads_back_by_its_name() {
    let imp = import(&deck("korean-deck.pptx"));
    let n = imp.text.len();
    let (text, rem) = span_edit(
        &imp,
        n,
        n,
        "\n---\n\nlayout: objTx\n::title::\n캡션 슬라이드\n",
    );
    let parts = export(&text, &rem);
    let new = slides(&parts).last().unwrap().clone();
    assert_eq!(
        rel_targets(&parts, &new, "slideLayout"),
        ["ppt/slideLayouts/slideLayout8.xml"]
    );
    let back = import(&PptxEngine.export(&text, &rem).unwrap()).text;
    assert!(
        back.contains("layout: Content with Caption\n::title") && !back.contains("layout: objTx"),
        "{back}"
    );
    // A layout change by type, as by name.
    let r = edit_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        "layout: Section Header",
        "layout: obj",
        CAPS,
    )
    .unwrap();
    let parts = export(&r.text, &r.remainder);
    assert_eq!(
        rel_targets(&parts, &slides(&parts)[5], "slideLayout"),
        ["ppt/slideLayouts/slideLayout2.xml"]
    );
    // Several untyped layouts are all `cust`: the type does not say which.
    let imp = import(&deck("ph-populated-placeholders.pptx"));
    let at = imp.text.find("layout: ").unwrap();
    let end = at + imp.text[at..].find('\n').unwrap();
    let bad = format!("{}layout: cust{}", &imp.text[..at], &imp.text[end..]);
    match PptxEngine.export(&bad, &imp.remainder) {
        Err(EngineError::Invalid(d)) => {
            let m = hanji_format::diag::render(&d);
            assert!(
                m.contains("layout: cust is the type of 9 layouts")
                    && m.contains("\"Custom Layout\""),
                "{m}"
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn invalid_texts_are_refused_with_what_is_allowed() {
    let imp = import(&deck("korean-deck.pptx"));
    let bad = imp.text.replace("layout: Title Only", "layout: Nope");
    match PptxEngine.export(&bad, &imp.remainder) {
        Err(EngineError::Invalid(d)) => {
            let m = hanji_format::diag::render(&d);
            assert!(m.contains("Nope") && m.contains("Title and Content"), "{m}");
        }
        other => panic!("{other:?}"),
    }
    let bad = imp.text.replace(
        "::title box=\"36 22 648 90\" font=\"맑은 고딕\" size=44pt color=tx1::\n분기별 매출",
        "::title box=\"36 22 648 90\" font=\"맑은 고딕\" size=44pt color=tx1::\n분기별 매출\n::body::\n표",
    );
    match PptxEngine.export(&bad, &imp.remainder) {
        Err(EngineError::Invalid(d)) => {
            assert!(hanji_format::diag::render(&d).contains("body"), "{d:?}")
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_slide_another_slide_links_to_is_not_deleted() {
    let imp = import(&deck("shapes.pptx"));
    let at = imp.text.find("layout: Title Slide").unwrap();
    let k = imp.text[..at].matches("layout: ").count();
    let (a, b) = slide_span(&imp.text, k);
    let r = reanchor_span_in(&PptxModel, &imp.remainder, &imp.text, a, b + 5, "", CAPS).unwrap();
    match PptxEngine.export(&r.text, &r.remainder) {
        Err(EngineError::Refused(m)) => assert!(m.contains("slide"), "{m}"),
        other => panic!("expected a refusal, got {:?}", other.map(|_| ())),
    }
}

#[test]
fn macros_ole_objects_and_program_actions_are_neutralised() {
    let pkg = deck("act-props.pptm");
    let imp = import(&pkg);
    let kinds: Vec<&str> = imp
        .report
        .neutralised
        .iter()
        .map(|n| n.kind.as_str())
        .collect();
    for k in ["macros", "ole-object", "click-action"] {
        assert!(kinds.contains(&k), "{k}: {:?}", imp.report.neutralised);
    }
    let parts = export(&imp.text, &imp.remainder);
    assert!(parts
        .iter()
        .all(|p| !p.name.ends_with("vbaProject.bin") && !p.name.contains("embeddings/")));
    let ct = xml(&parts, "[Content_Types].xml");
    assert!(
        !ct.contains("macroEnabled") && ct.contains("presentationml.presentation.main+xml"),
        "{ct}"
    );
    let all: String = parts
        .iter()
        .filter(|p| p.name.ends_with(".xml"))
        .map(|p| xml(&parts, &p.name))
        .collect();
    assert!(
        !all.contains("ppaction://macro")
            && !all.contains("ppaction://program")
            && !all.contains("oleObj")
    );
    assert!(
        all.contains("ppaction://hlinkshowjump?jump=firstslide"),
        "slide jumps stay"
    );
    assert!(PptxEngine
        .import(&package::write(&parts).unwrap(), &ImportOptions::default())
        .unwrap()
        .report
        .neutralised
        .is_empty());
}

#[test]
fn linked_media_and_external_objects_are_cut() {
    let pkg = deck("ext-rels.pptx");
    let mut parts = package::read(&pkg).unwrap();
    let s1 = slides(&parts)[0].clone();
    let rels = opc::rels_part(&s1);
    let r = parts.iter_mut().find(|p| p.name == rels).unwrap();
    let x = String::from_utf8(r.data.clone()).unwrap().replace(
        "</Relationships>",
        "<Relationship Id=\"rId90\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/video\" Target=\"file:///C:/talk.mp4\" TargetMode=\"External\"/><Relationship Id=\"rId91\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"http://example.com/x.png\" TargetMode=\"External\"/></Relationships>",
    );
    r.data = x.into_bytes();
    let s = parts.iter_mut().find(|p| p.name == s1).unwrap();
    let x = String::from_utf8(s.data.clone()).unwrap().replace(
        "</p:spTree>",
        "<p:pic><p:nvPicPr><p:cNvPr id=\"90\" name=\"Linked\"/><p:cNvPicPr/><p:nvPr><a:videoFile r:link=\"rId90\"/></p:nvPr></p:nvPicPr><p:blipFill><a:blip r:link=\"rId91\"/></p:blipFill><p:spPr/></p:pic></p:spTree>",
    );
    s.data = x.into_bytes();
    let imp = import(&package::write(&parts).unwrap());
    let kinds: Vec<&str> = imp
        .report
        .neutralised
        .iter()
        .map(|n| n.kind.as_str())
        .collect();
    assert!(
        kinds.iter().any(|k| k.contains("linked")),
        "{:?}",
        imp.report.neutralised
    );
    let out = export(&imp.text, &imp.remainder);
    let x = xml(&out, &rels);
    assert!(
        !x.contains("talk.mp4") && !x.contains("example.com/x.png"),
        "{x}"
    );
    assert!(x.contains("github.com"), "hyperlinks stay: {x}");
    assert!(!xml(&out, &s1).contains("r:link"));
}

#[test]
fn a_deleted_slide_leaves_the_outline_view_settings() {
    let mut parts = package::read(&deck("korean-deck.pptx")).unwrap();
    let second = slides(&parts)[1].clone();
    let v = parts
        .iter_mut()
        .find(|p| p.name == "ppt/viewProps.xml")
        .unwrap();
    let x = String::from_utf8(v.data.clone()).unwrap().replace(
        "<p:notesTextViewPr>",
        "<p:outlineViewPr><p:cViewPr><p:scale><a:sx n=\"33\" d=\"100\"/><a:sy n=\"33\" d=\"100\"/></p:scale><p:origin x=\"0\" y=\"0\"/></p:cViewPr><p:sldLst><p:sld r:id=\"rId1\" collapse=\"1\"/><p:sld r:id=\"rId2\" collapse=\"1\"/></p:sldLst></p:outlineViewPr><p:notesTextViewPr>",
    );
    v.data = x.into_bytes();
    let rel = |id: &str, t: &str| {
        format!("<Relationship Id=\"{id}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide\" Target=\"{t}\"/>")
    };
    let first = slides(&parts)[0].clone();
    let rels = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{}{}</Relationships>",
        rel("rId1", &opc::relative_target("ppt/viewProps.xml", &second)),
        rel("rId2", &opc::relative_target("ppt/viewProps.xml", &first)),
    );
    let template = parts[0].clone();
    parts.push(Part {
        name: "ppt/_rels/viewProps.xml.rels".into(),
        data: rels.into_bytes(),
        ..template
    });
    let imp = import(&package::write(&parts).unwrap());
    let (a, b) = slide_span(&imp.text, 1);
    let (text, rem) = span_edit(&imp, a, b + 5, "");
    let out = export(&text, &rem);
    let v = xml(&out, "ppt/viewProps.xml");
    assert!(
        !v.contains("r:id=\"rId1\"") && v.contains("<p:sld r:id=\"rId2\" collapse=\"1\"/>"),
        "{v}"
    );
    let r = xml(&out, "ppt/_rels/viewProps.xml.rels");
    assert!(!r.contains("rId1") && r.contains("rId2"), "{r}");
    assert!(package::get(&out, &second).is_none());
}

/// The `<keep/>` line of the slide object whose kind is `kind`, the first
/// `<picture/>` line, or the first table from `<table …>` to `</table>`.
fn object_line(text: &str, kind: &str) -> String {
    if kind == "table" {
        let a = text.find("\n<table ").unwrap() + 1;
        let b = text[a..].find("</table>\n").unwrap() + a + "</table>\n".len();
        return text[a..b].to_string();
    }
    let line = |l: &&str| match kind {
        "picture" if l.starts_with("<picture ") => true,
        _ => l.starts_with("<keep ") && l.contains(&format!("kind=\"{kind}\"")),
    };
    text.lines().find(line).unwrap().to_string() + "\n"
}

#[test]
fn objects_are_shown_moved_and_deleted_never_changed() {
    let pkg = deck("korean-deck.pptx");
    let before = package::read(&pkg).unwrap();
    let imp = import(&pkg);
    let (pic, table) = (
        object_line(&imp.text, "picture"),
        object_line(&imp.text, "table"),
    );
    assert!(
        imp.text.contains(&format!(
            "::title box=\"36 22 648 90\" font=\"맑은 고딕\" size=44pt color=tx1::\n분기별 매출\n{table}{pic}::notes::"
        )),
        "{}",
        imp.text
    );
    let s4 = slides(&before)[3].clone();
    // Moving one changes the z-order and nothing else.
    let moved = imp
        .text
        .replace(&format!("{table}{pic}"), &format!("{pic}{table}"));
    let r = rewrite_in(&PptxModel, &imp.remainder, &imp.text, &moved, CAPS)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let parts = export(&r.text, &r.remainder);
    let x = xml(&parts, &s4);
    assert!(
        x.find("<p:pic>").unwrap() < x.find("<p:graphicFrame>").unwrap(),
        "{x}"
    );
    assert_eq!(
        xml(&parts, &opc::rels_part(&s4)),
        xml(&before, &opc::rels_part(&s4))
    );
    // Deleting one is explicit: its relationship and its picture go.
    let at = imp.text.find(&pic).unwrap();
    let (text, rem) = span_edit(&imp, at, at + pic.len(), "");
    let parts = export(&text, &rem);
    assert!(!xml(&parts, &s4).contains("<p:pic>"));
    assert!(rel_targets(&parts, &s4, "image").is_empty());
    assert!(
        package::get(&parts, "ppt/media/image1.png").is_none(),
        "the picture only it used goes"
    );
    assert!(
        xml(&parts, &s4).contains("<p:graphicFrame>"),
        "the table stays"
    );
    let altered = imp
        .text
        .replace(&table, &table.replacen("id=\"s", "id=\"s9", 1));
    assert!(matches!(
        PptxEngine.export(&altered, &imp.remainder),
        Err(EngineError::Invalid(_))
    ));
    let renamed = imp.text.replace(&pic, &pic.replace("name=\"", "name=\"x"));
    assert!(matches!(
        PptxEngine.export(&renamed, &imp.remainder),
        Err(EngineError::Invalid(_))
    ));
    let onto_first = imp.text.replacen(&pic, "", 1).replacen(
        "::notes::\n인사말",
        &format!("{pic}::notes::\n인사말"),
        1,
    );
    let r = rewrite_in(&PptxModel, &imp.remainder, &imp.text, &onto_first, CAPS)
        .unwrap_or_else(|e| panic!("{e:?}"));
    match PptxEngine.export(&r.text, &r.remainder) {
        Err(EngineError::Refused(m)) => assert!(m.contains("cannot move"), "{m}"),
        other => panic!("expected a refusal, got {:?}", other.map(|_| ())),
    }
}

#[test]
fn an_empty_slide_design_c_cannot_place_is_refused_not_dropped() {
    // Moving the empty second slide first: from the text alone it may as
    // well be deleted and a new empty slide added.
    let imp = import(&deck("sld-notes.pptx"));
    let body = slide_span(&imp.text, 0).0;
    let mut chunks: Vec<&str> = imp.text[body..].trim_end().split("\n\n---\n\n").collect();
    chunks.rotate_right(1);
    let text = format!("{}{}\n", &imp.text[..body], chunks.join("\n\n---\n\n"));
    match rewrite_in(&PptxModel, &imp.remainder, &imp.text, &text, CAPS) {
        Err(hanji_core::Refusal::Unplaceable(r)) => {
            assert!(
                r.refused
                    .iter()
                    .any(|x| x.2.contains("ambiguous alignment")),
                "{r:?}"
            )
        }
        other => panic!("{:?}", other.map(|r| r.text)),
    }
}

#[test]
fn an_object_an_animation_plays_on_is_not_deleted() {
    let imp = import(&deck("EmbeddedVideo.pptx"));
    let line = object_line(&imp.text, "picture");
    let at = imp.text.find(&line).unwrap();
    let r = reanchor_span_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        at,
        at + line.len(),
        "",
        CAPS,
    )
    .unwrap();
    match PptxEngine.export(&r.text, &r.remainder) {
        Err(EngineError::Refused(m)) => assert!(m.contains("animation"), "{m}"),
        other => panic!("expected a refusal, got {:?}", other.map(|_| ())),
    }
}

#[test]
fn a_rewrite_that_deletes_a_slide_and_adds_one_is_refused_not_guessed() {
    // Slide 2's text all goes and a new slide appears: from the text alone
    // it may have been rewritten into the new one.
    let imp = import(&deck("korean-deck.pptx"));
    let (a, b) = slide_span(&imp.text, 1);
    let text = format!(
        "{}{}\n---\n\nlayout: Title and Content\n::title::\n완전히 새로운 제목\n",
        &imp.text[..a],
        &imp.text[b + 5..]
    );
    match rewrite_in(&PptxModel, &imp.remainder, &imp.text, &text, CAPS) {
        Err(hanji_core::Refusal::Unplaceable(r)) => {
            assert!(
                r.refused
                    .iter()
                    .all(|x| x.2.contains("ambiguous alignment")),
                "{r:?}"
            )
        }
        other => panic!("{:?}", other.map(|r| r.text)),
    }
    // The same change as exact edits goes through.
    let (text, rem) = span_edit(&imp, a, b + 5, "");
    let n = text.len();
    let imp2 = Imported::new(text, rem, imp.report.clone());
    let (text, rem) = span_edit(
        &imp2,
        n,
        n,
        "\n---\n\nlayout: Title and Content\n::title::\n완전히 새로운 제목\n",
    );
    assert_eq!(slides(&export(&text, &rem)).len(), 7);
}

/// shapes.pptx's fifth slide (Hyperlinks: a table and a title) as the text
/// shows it, with the separator before it; the sixth slide after it holds
/// six squares and no text.
fn hyperlinks_slide(text: &str) -> (usize, usize) {
    let (a, b) = slide_span(text, 4);
    assert!(
        text[a..b].contains("Hyperlinks") && text[b..].starts_with("---\n\nlayout: Blank"),
        "{}",
        &text[a..]
    );
    (
        text[..a].rfind("\n\n---\n\n").unwrap(),
        text[..b].trim_end().len(),
    )
}

#[test]
fn deleting_the_slide_before_a_slide_without_text_keeps_that_slide() {
    let imp = import(&deck("shapes.pptx"));
    let (a, b) = hyperlinks_slide(&imp.text);
    let r = edit_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        &imp.text[a..b],
        "",
        CAPS,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let parts = export(&r.text, &r.remainder);
    assert_eq!(slides(&parts).last().unwrap(), "ppt/slides/slide6.xml");
    assert_eq!(
        xml(&parts, "ppt/slides/slide6.xml")
            .matches("<p:sp>")
            .count(),
        6
    );
}

#[test]
fn an_exact_edit_that_cuts_a_slide_line_is_read_by_whole_lines_or_refused() {
    let imp = import(&deck("shapes.pptx"));
    let (a, b) = hyperlinks_slide(&imp.text);
    let sep = "\n\n---\n\nlayout: ";
    let (s, e) = (a + sep.len(), b + sep.len());
    assert_eq!(&imp.text[e..e + 5], "Blank");
    let kept = |text: &str, rem: &Remainder| {
        assert_eq!(text, format!("{}{}", &imp.text[..a], &imp.text[b..]));
        let parts = export(text, rem);
        assert_eq!(slides(&parts).last().unwrap(), "ppt/slides/slide6.xml");
        assert_eq!(
            xml(&parts, "ppt/slides/slide6.xml")
                .matches("<p:sp>")
                .count(),
            6
        );
    };
    // The smallest span that deletes the Hyperlinks slide starts after its
    // `layout: ` and ends before the next slide's layout name, cutting both
    // slide lines: read by whole lines, it deletes that slide, and the next
    // one stays, six squares and all.
    let (text, rem) = span_edit(&imp, s, e, "");
    kept(&text, &rem);
    // The same with the separator before it, as an edit of old → new text.
    let r = edit_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        &imp.text[a..e + 5],
        &sep.replace(": ", ": Blank"),
        CAPS,
    );
    let r = r.unwrap_or_else(|e| panic!("{e}"));
    kept(&r.text, &r.remainder);
    // A layout name changed and the slide's table deleted in one span that
    // cuts the slide line: the slide would be made anew, so it is refused.
    let k = imp.text[s..].find('\n').unwrap() + s + 1;
    let obj = imp.text[k..].find("</table>\n").unwrap() + k + "</table>\n".len();
    let r = reanchor_span_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        s,
        obj,
        "Title and Content\n",
        CAPS,
    )
    .unwrap();
    assert!(
        r.report
            .refused
            .iter()
            .any(|x| x.2.contains("cuts through the line \"layout: Title Only\""))
            && r.report
                .refused
                .iter()
                .all(|x| x.2.contains("cuts through the line")),
        "{:?}",
        r.report
    );
}

/// A shape whose paragraph is `before {fld} after`, `fld` an `a:fld` with
/// inner XML `inner` (`a:rPr`, optional `a:pPr`, `a:t`).
fn field_pkg(inner: &str) -> Vec<u8> {
    let mut parts = package::read(&deck("korean-deck.pptx")).unwrap();
    let first = slides(&parts)[0].clone();
    let s = parts.iter_mut().find(|p| p.name == first).unwrap();
    let x = String::from_utf8(s.data.clone()).unwrap().replace(
        "</p:spTree>",
        &format!(
            "<p:sp><p:nvSpPr><p:cNvPr id=\"99\" name=\"FieldBox\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>before </a:t></a:r><a:fld id=\"{{11111111-1111-1111-1111-111111111111}}\" type=\"slidenum\">{inner}</a:fld><a:r><a:t> after</a:t></a:r></a:p></p:txBody></p:sp></p:spTree>"
        ),
    );
    assert!(x.contains("FieldBox"), "the field shape was not inserted");
    s.data = x.into_bytes();
    package::write(&parts).unwrap()
}

fn field_inner(result: &str) -> String {
    format!("<a:rPr lang=\"en-US\" smtClean=\"0\"/><a:t>{result}</a:t>")
}

#[test]
fn a_field_result_is_text_and_exports_unchanged() {
    let source = field_pkg(&field_inner("SLIDEFIELD"));
    let imp = import(&source);
    assert!(imp.text.contains("before SLIDEFIELD after"), "{}", imp.text);
    assert!(!imp.text.contains("kind=\"field\""), "{}", imp.text);
    let unchanged = export(&imp.text, &imp.remainder);
    let first = slides(&package::read(&source).unwrap())[0].clone();
    assert_eq!(
        hanji_package::xml::canon_part(
            package::get(&package::read(&source).unwrap(), &first).unwrap()
        )
        .unwrap(),
        hanji_package::xml::canon_part(package::get(&unchanged, &first).unwrap()).unwrap()
    );
}

#[test]
fn typing_over_a_field_result_makes_it_plain_text_and_says_so() {
    let source = field_pkg(&field_inner("SLIDEFIELD"));
    let imp = import(&source);
    let r = edit_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        "SLIDEFIELD",
        "SLIDENEW",
        CAPS,
    )
    .unwrap();
    assert!(r.report.refused.is_empty(), "{:?}", r.report);
    assert!(
        r.report
            .replaced
            .iter()
            .any(|x| x.1.starts_with("field type=") && x.2.contains("no longer updates")),
        "{:?}",
        r.report
    );
    let parts = export(&r.text, &r.remainder);
    let first = &slides(&parts)[0];
    let x = xml(&parts, first);
    assert!(
        x.contains("<a:r><a:rPr lang=\"en-US\" smtClean=\"0\"/><a:t>SLIDENEW</a:t></a:r>"),
        "{x}"
    );
    assert!(!x.contains("a:fld") && !x.contains("SLIDEFIELD"), "{x}");
}

#[test]
fn deleting_a_field_result_removes_the_field_and_says_so() {
    let source = field_pkg(&field_inner("SLIDEFIELD"));
    let imp = import(&source);
    let r = edit_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        "before SLIDEFIELD after",
        "before  after",
        CAPS,
    )
    .unwrap();
    assert!(
        r.report
            .removed
            .iter()
            .any(|x| x.1 == Kind::Wrap && x.2.contains("the field was deleted")),
        "{:?}",
        r.report
    );
    let parts = export(&r.text, &r.remainder);
    let x = xml(&parts, &slides(&parts)[0]);
    assert!(!x.contains("a:fld") && !x.contains("SLIDEFIELD"), "{x}");
}

#[test]
fn a_field_result_split_across_paragraphs_is_refused() {
    let source = field_pkg(&field_inner("SLIDEFIELD"));
    let imp = import(&source);
    let new = imp.text.replace("SLIDEFIELD", "SLIDE<p/>FIELD");
    match rewrite_in(&PptxModel, &imp.remainder, &imp.text, &new, CAPS) {
        Err(Refusal::Unplaceable(r)) => assert!(
            r.refused
                .iter()
                .any(|x| x.1 == Kind::Wrap && x.2.contains("different paragraphs")),
            "{r:?}"
        ),
        other => panic!("{other:?}"),
    }
}

#[test]
fn fields_without_a_text_result_are_field_tags() {
    let empty = field_pkg("<a:rPr lang=\"en-US\"></a:rPr><a:t></a:t>");
    let spaces = field_pkg("<a:rPr lang=\"en-US\"/><a:t>     </a:t>");
    let none = field_pkg("<a:rPr lang=\"en-US\"/>");
    for (pkg, why) in [(empty, "empty"), (spaces, "blank"), (none, "missing")] {
        let imp = import(&pkg);
        assert!(
            imp.text.contains("before <field type=slidenum/> after"),
            "{why}: {}",
            imp.text
        );
        let parts = export(&imp.text, &imp.remainder);
        let first = slides(&package::read(&pkg).unwrap())[0].clone();
        assert_eq!(
            hanji_package::xml::canon_part(
                package::get(&package::read(&pkg).unwrap(), &first).unwrap()
            )
            .unwrap(),
            hanji_package::xml::canon_part(package::get(&parts, &first).unwrap()).unwrap(),
            "{why}"
        );
    }
}

#[test]
fn a_field_with_paragraph_properties_exports_unchanged() {
    let inner =
        "<a:rPr lang=\"en-GB\" smtClean=\"0\"/><a:pPr><a:defRPr/></a:pPr><a:t>SLIDEFIELD</a:t>";
    let source = field_pkg(inner);
    let imp = import(&source);
    assert!(imp.text.contains("SLIDEFIELD"), "{}", imp.text);
    let unchanged = export(&imp.text, &imp.remainder);
    let first = slides(&package::read(&source).unwrap())[0].clone();
    assert_eq!(
        hanji_package::xml::canon_part(
            package::get(&package::read(&source).unwrap(), &first).unwrap()
        )
        .unwrap(),
        hanji_package::xml::canon_part(package::get(&unchanged, &first).unwrap()).unwrap()
    );
}

#[test]
fn corpus_field_results_are_text() {
    for name in ["txt-text.pptx", "layouts.pptx", "60810.pptx"] {
        let pkg = deck(name);
        let imp = import(&pkg);
        assert!(
            imp.remainder
                .entries
                .iter()
                .any(|e| e.kind == Kind::Wrap && e.meta.tag == "a:fld"),
            "{name} should show at least one field as text"
        );
        assert_eq!(
            imp.text.matches("kind=\"field\"").count(),
            0,
            "{name} field keeps: {}",
            imp.text
        );
        let _ = export(&imp.text, &imp.remainder);
    }
    let empty = import(&deck("audit/onlyoffice-sample.pptx"));
    assert_eq!(
        empty.text.matches("kind=\"field\"").count(),
        0,
        "{}",
        empty.text
    );
    assert_eq!(
        empty.text.matches("<field type=slidenum/>").count(),
        7,
        "{}",
        empty.text
    );
}
