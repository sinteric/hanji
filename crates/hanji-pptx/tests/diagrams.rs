use hanji_core::edit::edit_in;
use hanji_core::{Capabilities, Engine, ImportOptions, Imported, Part, Remainder};
use hanji_package::{opc, package, xml};
use hanji_pptx::{PptxEngine, PptxModel};

const SHAPES: &str = "<diagram id=\"s8\" name=\"Diagram 7\" box=\"377 276 301 181\" layout=process1>\n- shapes[5]\n-\n-  Smart Art\n</diagram>";

const DATA: &str = "ppt/diagrams/data1.xml";
const DRAWING: &str = "ppt/diagrams/drawing1.xml";
const SLIDE: &str = "ppt/slides/slide1.xml";

fn deck(name: &str) -> Vec<u8> {
    let path = format!("{}/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn import(pkg: &[u8]) -> Imported {
    PptxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"))
}

fn replaced(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old:?} in\n{text}");
    text.replacen(old, new, 1)
}

/// `old` replaced by `new` in the imported text, the remainder placed
/// against the new text.
fn edit(imp: &Imported, old: &str, new: &str) -> (String, Remainder) {
    let r = edit_in(
        &PptxModel,
        &imp.remainder,
        &imp.text,
        old,
        new,
        Capabilities::NONE,
    )
    .unwrap_or_else(|e| panic!("{old:?}: {e}"));
    assert!(r.report.refused.is_empty(), "{:?}", r.report);
    (r.text, r.remainder)
}

/// The parts of `text` written against `rem`, and the text they read back as.
fn export(text: &str, rem: &Remainder) -> (Vec<Part>, String) {
    let out = PptxEngine
        .export(text, rem)
        .unwrap_or_else(|e| panic!("{e}"));
    let back = import(&out).text;
    (package::read(&out).unwrap(), back)
}

fn text_of(parts: &[Part], name: &str) -> String {
    String::from_utf8(
        package::get(parts, name)
            .unwrap_or_else(|| panic!("no {name}"))
            .to_vec(),
    )
    .unwrap()
}

fn root(parts: &[Part], name: &str) -> xml::Element {
    xml::parse(package::get(parts, name).unwrap()).unwrap().root
}

/// The node texts of a data model, by point.
fn node_texts(r: &xml::Element) -> Vec<String> {
    r.child("dgm:ptLst")
        .unwrap()
        .elements()
        .filter(|p| p.get("type").is_none_or(|t| t == "node"))
        .map(|p| p.text_of(&["a:t"]))
        .collect()
}

#[test]
fn every_corpus_diagram_shows_its_nodes_and_exports_unchanged() {
    for (name, block) in [
        ("shp-shapes.pptx", SHAPES),
        (
            "ph-populated-placeholders.pptx",
            "::diagram box=\"216 162 288 216\"::\n<diagram layout=AlternatingHexagons>\n-\n  -\n-\n  -\n-\n  -\n</diagram>",
        ),
        (
            "60810.pptx",
            "<diagram layout=hProcess9>\n- Communication and planning\n- Line Manager Training  and Prework\n",
        ),
        (
            "60810.pptx",
            "<diagram id=\"s2\" name=\"Diagram 1\" box=\"40 109 645 290\" layout=lProcess2>\n- We express potential by matching people into succession pools \n  - Putting an  individual",
        ),
        (
            "60810.pptx",
            "<group id=\"g6\" name=\"Group 5\" box=\"18 52 675 329\">\n<diagram id=\"s3\" name=\"Diagram 2\" box=\"18 52 675 240\" layout=vList5>\n- RN/1<p/>Ready in the immediate/very short term\n  - Likely",
        ),
        (
            "60810.pptx",
            "<diagram id=\"s8\" name=\"Diagram 7\" box=\"39 290 632 91\" layout=vList5>\n- R5+<p/>Ready in the longer term\n  - Individual",
        ),
    ] {
        let bytes = deck(name);
        let imp = import(&bytes);
        assert!(imp.text.contains(block), "{name}: {block}");
        assert!(!imp.text.contains("kind=\"diagram\""), "{name}");
        let (parts, back) = export(&imp.text, &imp.remainder);
        assert_eq!(back, imp.text, "{name}");
        let before = package::read(&bytes).unwrap();
        assert_eq!(parts.len(), before.len(), "{name}");
        for p in &parts {
            assert_eq!(
                Some(p.data.as_slice()),
                package::get(&before, &p.name),
                "{name}: {}",
                p.name
            );
        }
    }
}

#[test]
fn a_node_text_edit_writes_the_data_and_the_drawing() {
    let imp = import(&deck("shp-shapes.pptx"));
    let text = replaced(&imp.text, "- shapes[5]\n", "- 1단계 & A < B<p/>서류 심사\n");
    let (parts, back) = export(&text, &imp.remainder);
    assert_eq!(back, text);
    let data = text_of(&parts, DATA);
    assert!(data.contains("<a:t>1단계 &amp; A &lt; B</a:t>"), "{data}");
    assert!(data.contains("<a:t>서류 심사</a:t>"), "{data}");
    assert!(data.contains("dataModelExt"), "the cache stays");
    let drawing = text_of(&parts, DRAWING);
    assert!(
        drawing.contains("<a:t>1단계 &amp; A &lt; B</a:t>"),
        "{drawing}"
    );
    assert!(drawing.contains("<a:t>서류 심사</a:t>"), "{drawing}");
    assert!(!drawing.contains("shapes[5]"));
    let before = package::read(&deck("shp-shapes.pptx")).unwrap();
    for name in [
        SLIDE,
        "ppt/slides/_rels/slide1.xml.rels",
        "ppt/diagrams/layout1.xml",
    ] {
        assert_eq!(
            package::get(&parts, name),
            package::get(&before, name),
            "{name}"
        );
    }
}

#[test]
fn an_empty_node_given_text_and_a_kept_space() {
    let imp = import(&deck("shp-shapes.pptx"));
    let text = replaced(&imp.text, "- shapes[5]\n-\n", "- shapes[5]\n- 가운데\n");
    let (parts, back) = export(&text, &imp.remainder);
    assert_eq!(back, text);
    assert!(text_of(&parts, DATA).contains("<a:t>가운데</a:t>"));
    assert!(text_of(&parts, DRAWING).contains("<a:t>가운데</a:t>"));
    assert!(back.contains("-  Smart Art\n"), "a leading space is kept");
}

#[test]
fn a_reorder_of_the_same_shape_moves_the_text_and_keeps_the_cache() {
    let imp = import(&deck("shp-shapes.pptx"));
    let text = replaced(
        &imp.text,
        "- shapes[5]\n-\n-  Smart Art\n",
        "-  Smart Art\n-\n- shapes[5]\n",
    );
    let (parts, back) = export(&text, &imp.remainder);
    assert_eq!(back, text);
    assert!(package::get(&parts, DRAWING).is_some());
    let texts = node_texts(&root(&parts, DATA));
    assert_eq!(texts, vec![" Smart Art", " ", "shapes[5]"]);
}

#[test]
fn a_moved_diagram_writes_its_frame_only() {
    let imp = import(&deck("shp-shapes.pptx"));
    let text = replaced(
        &imp.text,
        "box=\"377 276 301 181\" layout",
        "box=\"300 250 360 200\" layout",
    );
    let (parts, back) = export(&text, &imp.remainder);
    assert_eq!(back, text);
    let before = package::read(&deck("shp-shapes.pptx")).unwrap();
    assert_eq!(package::get(&parts, DATA), package::get(&before, DATA));
    assert!(text_of(&parts, SLIDE)
        .contains("<a:off x=\"3810000\" y=\"3175000\"/><a:ext cx=\"4572000\" cy=\"2540000\"/>"));
}

#[test]
fn a_deleted_diagram_takes_its_parts() {
    let imp = import(&deck("shp-shapes.pptx"));
    let (text, rem) = edit(&imp, &format!("{SHAPES}\n"), "");
    let (parts, back) = export(&text, &rem);
    assert_eq!(back, text);
    for p in &parts {
        assert!(!p.name.starts_with("ppt/diagrams/"), "{}", p.name);
    }
    let ct = text_of(&parts, "[Content_Types].xml");
    assert!(!ct.contains("/ppt/diagrams/"), "{ct}");
    assert!(opc::rels_of(&parts, SLIDE)
        .iter()
        .all(|r| !r.ty.contains("diagram")));
}

#[test]
fn a_graphic_beyond_two_levels_of_plain_text_stays_kept() {
    let bytes = deck("shp-shapes.pptx");
    let mut parts = package::read(&bytes).unwrap();
    for p in &mut parts {
        if p.name == DATA {
            let s = String::from_utf8(p.data.clone()).unwrap().replacen(
                "<dgm:pt modelId=\"{6672BA30-8935-A046-8594-76596A1105FD}\">",
                "<dgm:pt modelId=\"{6672BA30-8935-A046-8594-76596A1105FD}\" type=\"asst\">",
                1,
            );
            p.data = s.into_bytes();
        }
    }
    let imp = import(&package::write(&parts).unwrap());
    assert!(
        imp.text.contains(
            "<keep id=\"kprsd\" kind=\"diagram\" summary=\"Diagram 7\" box=\"377 276 301 181\"/>"
        ),
        "{}",
        imp.text
    );
    let (_, back) = export(&imp.text, &imp.remainder);
    assert_eq!(back, imp.text);
}
