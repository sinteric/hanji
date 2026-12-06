use std::collections::{BTreeMap, BTreeSet};

use hanji_core::edit::edit_in;
use hanji_core::{Capabilities, Engine, EngineError, ImportOptions, Imported, Part, Remainder};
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

fn refused(text: &str, rem: &Remainder) -> String {
    match PptxEngine.export(text, rem) {
        Ok(_) => panic!("written:\n{text}"),
        Err(EngineError::Refused(m)) => m,
        Err(EngineError::Invalid(d)) => d
            .iter()
            .map(|x| x.message.clone())
            .collect::<Vec<_>>()
            .join("\n"),
        Err(e) => panic!("{e}"),
    }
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

/// Checks a data model is whole: every node under one parent, siblings
/// numbered from 0 without gaps, every connection between points that
/// exist, every transition named by its connection; and the cache gone.
fn whole(parts: &[Part], data: &str) -> xml::Element {
    let r = root(parts, data);
    let pts: Vec<&xml::Element> = r.child("dgm:ptLst").unwrap().elements().collect();
    let ids: BTreeSet<String> = pts.iter().filter_map(|p| p.get("modelId")).collect();
    assert_eq!(ids.len(), pts.len(), "point ids are unique");
    let nodes: BTreeSet<String> = pts
        .iter()
        .filter(|p| p.get("type").is_none_or(|t| t == "node"))
        .filter_map(|p| p.get("modelId"))
        .collect();
    let mut parents: BTreeMap<String, usize> = BTreeMap::new();
    let mut ords: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    let mut cxn_ids = BTreeSet::new();
    for c in r.child("dgm:cxnLst").unwrap().elements() {
        let (src, dest) = (c.get("srcId").unwrap(), c.get("destId").unwrap());
        assert!(ids.contains(&src) && ids.contains(&dest), "{}", c.to_xml());
        cxn_ids.insert(c.get("modelId").unwrap());
        if c.get("type").is_none_or(|t| t == "parOf") {
            *parents.entry(dest).or_default() += 1;
            ords.entry(src)
                .or_default()
                .push(c.get("srcOrd").unwrap().parse().unwrap());
            for k in ["parTransId", "sibTransId"] {
                if let Some(t) = c.get(k) {
                    assert!(ids.contains(&t), "{k} {t}");
                }
            }
        }
    }
    for n in &nodes {
        assert_eq!(parents.get(n), Some(&1), "node {n} has one parent");
    }
    for (src, mut o) in ords {
        o.sort();
        assert_eq!(
            o,
            (0..o.len() as i64).collect::<Vec<_>>(),
            "srcOrd under {src}"
        );
    }
    for p in &pts {
        if let Some(c) = p.get("cxnId") {
            assert!(
                cxn_ids.contains(&c),
                "transition of a missing connection {c}"
            );
        }
    }
    assert!(!r.to_xml().contains("dataModelExt"));
    r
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

fn cache_gone(parts: &[Part], slide: &str, drawing: &str) {
    assert!(package::get(parts, drawing).is_none(), "{drawing} goes");
    assert!(
        opc::rels_of(parts, slide)
            .iter()
            .all(|r| !r.ty.ends_with("/diagramDrawing")),
        "its relationship goes"
    );
    let ct = text_of(parts, "[Content_Types].xml");
    assert!(!ct.contains(&format!("/{drawing}")), "its override goes");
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
fn an_added_sibling_and_child_rewrite_the_data_and_drop_the_cache() {
    let imp = import(&deck("shp-shapes.pptx"));
    let text = replaced(
        &imp.text,
        "- shapes[5]\n-\n",
        "- shapes[5]\n  - 하위 항목\n- 새 단계\n-\n",
    );
    let (parts, back) = export(&text, &imp.remainder);
    assert_eq!(back, text);
    let r = whole(&parts, DATA);
    let texts = node_texts(&r);
    assert!(texts.contains(&"새 단계".to_string()) && texts.contains(&"하위 항목".to_string()));
    let xml = r.to_xml();
    assert_eq!(xml.matches("type=\"parTrans\"").count(), 5);
    assert_eq!(xml.matches("type=\"sibTrans\"").count(), 5);
    assert!(
        xml.contains("<a:rPr lang=\"en-US\" dirty=\"0\" smtClean=\"0\"/><a:t>새 단계</a:t>"),
        "the run takes its sibling's first run"
    );
    cache_gone(&parts, SLIDE, DRAWING);
}

#[test]
fn a_deleted_node_takes_its_children_and_their_points() {
    let bytes = deck("60810.pptx");
    let imp = import(&bytes);
    let gone = "- This approach allows us to:\n  - Work out whether we will have the talent we need for specific types of roles in the future\n  - Better plan all the career steps an employee needs to take to fulfill their potential\n  - Target our hiring to fill future gaps as well as current gaps\n";
    let (text, rem) = edit(&imp, gone, "");
    let (parts, back) = export(&text, &rem);
    assert_eq!(back, text);
    let data = "ppt/diagrams/data2.xml";
    let r = whole(&parts, data);
    let before = root(&package::read(&bytes).unwrap(), data);
    let count = |r: &xml::Element, ty: &str| {
        r.child("dgm:ptLst")
            .unwrap()
            .elements()
            .filter(|p| p.get("type").unwrap_or_else(|| "node".into()) == ty)
            .count()
    };
    assert_eq!(count(&before, "node") - count(&r, "node"), 4);
    assert_eq!(count(&before, "parTrans") - count(&r, "parTrans"), 4);
    assert!(count(&r, "pres") < count(&before, "pres"));
    assert!(!node_texts(&r).iter().any(|t| t.contains("This approach")));
    let slide = opc::rels_of(&parts, "ppt/slides/slide13.xml");
    assert!(slide.iter().all(|r| !r.ty.ends_with("/diagramDrawing")));
    assert!(package::get(&parts, "ppt/diagrams/drawing2.xml").is_none());
}

#[test]
fn a_reorder_across_children_renumbers_the_connections() {
    let imp = import(&deck("60810.pptx"));
    let first = "- We express potential by matching people into succession pools \n  - Putting an  individual into a succession pool means we can see them doing that kind of role at some point in the future\n  - We apply a readiness rating - RN– 1, R2, R3-4 or R5+ \n  - It includes people who need this kind of experience to grow and strengthen our talent pipeline\n";
    let last = "- Succession pools provide the start point for succession planning\n  - We start succession planning for a specific role by reviewing the full list of people that we believe have the potential to do that type of role in the future\n  - Starting with a pool means we avoid the usual suspects syndrome – it is more inclusive \n";
    let text = replaced(&imp.text, first, "");
    let text = replaced(&text, last, &format!("{last}{first}"));
    let (parts, back) = export(&text, &imp.remainder);
    assert_eq!(back, text);
    let points = |r: &xml::Element| -> BTreeSet<String> {
        r.child("dgm:ptLst")
            .unwrap()
            .elements()
            .filter_map(|p| p.get("modelId"))
            .collect()
    };
    let before = package::read(&deck("60810.pptx")).unwrap();
    assert_eq!(
        points(&whole(&parts, "ppt/diagrams/data2.xml")),
        points(&root(&before, "ppt/diagrams/data2.xml")),
        "moved nodes keep their points and presentation points"
    );
}

#[test]
fn a_group_member_diagram_is_edited_in_place() {
    let imp = import(&deck("60810.pptx"));
    let text = replaced(
        &imp.text,
        "- R2<p/>Ready in the short term\n",
        "- R2<p/>Ready soon\n",
    );
    let (parts, back) = export(&text, &imp.remainder);
    assert_eq!(back, text);
    assert!(text_of(&parts, "ppt/diagrams/data3.xml").contains("Ready soon"));
    assert!(text_of(&parts, "ppt/diagrams/drawing3.xml").contains("Ready soon"));
    assert!(!text_of(&parts, "ppt/diagrams/drawing3.xml").contains("Ready in the short term"));
    let text = replaced(
        &imp.text,
        "- R2<p/>Ready in the short term\n",
        "- R2<p/>Ready soon\n  - 새 항목\n",
    );
    let (parts, back) = export(&text, &imp.remainder);
    assert_eq!(back, text);
    whole(&parts, "ppt/diagrams/data3.xml");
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
fn what_a_diagram_cannot_write_is_refused() {
    let imp = import(&deck("shp-shapes.pptx"));
    for (old, new, says) in [
        ("layout=process1", "layout=vList5", "keep layout=process1"),
        (
            "- shapes[5]\n",
            "- shapes[5]\n  - a\n    - b\n",
            "third level",
        ),
        (
            "- shapes[5]\n",
            "- **shapes[5]**\n",
            "formatting inside a node",
        ),
        (
            "- shapes[5]\n",
            "- [shapes]{size=20pt}[5]\n",
            "formatting inside a node",
        ),
        (
            "<diagram id=\"s8\" name=\"Diagram 7\" box",
            "<diagram box",
            "cannot be created",
        ),
        ("\n- shapes[5]", "\n  - shapes[5]", "comes after its parent"),
        ("</diagram>", "", "not closed"),
    ] {
        let text = replaced(&imp.text, old, new);
        let m = refused(&text, &imp.remainder);
        assert!(m.contains(says), "{new:?}: {m}");
    }
    let text = format!(
        "{}\n---\n\nlayout: Blank\n<diagram id=\"s9\" name=\"Diagram 9\" box=\"1 1 100 100\" layout=process1>\n- a\n</diagram>\n",
        imp.text.trim_end()
    );
    assert!(refused(&text, &imp.remainder).contains("not a diagram of this file"));
}

#[test]
fn a_new_diagram_in_a_slot_is_refused() {
    let imp = import(&deck("ph-populated-placeholders.pptx"));
    let block = "::diagram box=\"216 162 288 216\"::\n<diagram layout=AlternatingHexagons>\n-\n  -\n-\n  -\n-\n  -\n</diagram>\n";
    let (text, rem) = edit(&imp, block, "");
    let out = PptxEngine
        .export(&text, &rem)
        .unwrap_or_else(|e| panic!("{e}"));
    let emptied = import(&out);
    assert!(!emptied.text.contains("<diagram"));
    let left = package::read(&out).unwrap();
    assert!(left.iter().all(|p| !p.name.starts_with("ppt/diagrams/")));
    assert!(!text_of(&left, "[Content_Types].xml").contains("/ppt/diagrams/"));
    let refill = replaced(
        &emptied.text,
        "layout: 4_Custom Layout\n",
        &format!("layout: 4_Custom Layout\n{block}"),
    );
    let m = refused(&refill, &emptied.remainder);
    assert!(m.contains("cannot be created"), "{m}");
    let text = replaced(
        &imp.text,
        block,
        "::diagram box=\"216 162 288 216\"::\n<diagram layout=AlternatingHexagons>\n- 하나\n  - 둘\n- 셋\n</diagram>\n",
    );
    let (parts, back) = export(&text, &imp.remainder);
    assert_eq!(back, text);
    whole(&parts, "ppt/diagrams/data1.xml");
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

#[test]
fn a_slot_diagram_is_edited_as_a_free_one() {
    let imp = import(&deck("60810.pptx"));
    let text = replaced(
        &imp.text,
        "- Check data and gather insights\n",
        "- Check the data\n",
    );
    let (parts, back) = export(&text, &imp.remainder);
    assert_eq!(back, text);
    assert!(text_of(&parts, "ppt/diagrams/data1.xml").contains("<a:t>Check the data</a:t>"));
    assert!(text_of(&parts, "ppt/diagrams/drawing1.xml").contains("<a:t>Check the data</a:t>"));
    let text = replaced(&imp.text, "- Check data and gather insights\n", "");
    let (parts, back) = export(&text, &imp.remainder);
    assert_eq!(back, text);
    whole(&parts, "ppt/diagrams/data1.xml");
    cache_gone(&parts, "ppt/slides/slide8.xml", "ppt/diagrams/drawing1.xml");
}

/// The `presName` of each child of the presentation point named `parent`
/// (the one whose node reads as `of`, or the only one), in `srcOrd` order,
/// with the text of the node it shows.
fn pres_children(r: &xml::Element, parent: &str, of: Option<&str>) -> Vec<(String, String)> {
    let pts: Vec<&xml::Element> = r.child("dgm:ptLst").unwrap().elements().collect();
    let by_id = |id: &str| {
        *pts.iter()
            .find(|p| p.get("modelId").as_deref() == Some(id))
            .unwrap()
    };
    let pr = |p: &xml::Element, k: &str| {
        p.child("dgm:prSet")
            .and_then(|s| s.get(k))
            .unwrap_or_default()
    };
    let shows = |p: &xml::Element| by_id(&pr(p, "presAssocID")).text_of(&["a:t"]);
    let src = pts
        .iter()
        .find(|p| pr(p, "presName") == parent && of.is_none_or(|t| shows(p).starts_with(t)))
        .and_then(|p| p.get("modelId"))
        .unwrap();
    let mut kids: Vec<(i64, String)> = r
        .child("dgm:cxnLst")
        .unwrap()
        .elements()
        .filter(|c| c.get("type").as_deref() == Some("presParOf"))
        .filter(|c| c.get("srcId").as_deref() == Some(&src))
        .map(|c| {
            (
                c.get("srcOrd").unwrap().parse().unwrap(),
                c.get("destId").unwrap(),
            )
        })
        .collect();
    kids.sort();
    assert_eq!(
        kids.iter().map(|k| k.0).collect::<Vec<_>>(),
        (0..kids.len() as i64).collect::<Vec<_>>()
    );
    kids.iter()
        .map(|(_, d)| (pr(by_id(d), "presName"), shows(by_id(d))))
        .collect()
}

#[test]
fn a_reorder_moves_the_presentation_points_with_their_nodes() {
    let imp = import(&deck("60810.pptx"));
    let second = "- This approach allows us to:\n  - Work out whether we will have the talent we need for specific types of roles in the future\n  - Better plan all the career steps an employee needs to take to fulfill their potential\n  - Target our hiring to fill future gaps as well as current gaps\n";
    let third = "- Succession pools provide the start point for succession planning\n  - We start succession planning for a specific role by reviewing the full list of people that we believe have the potential to do that type of role in the future\n  - Starting with a pool means we avoid the usual suspects syndrome – it is more inclusive \n";
    let swapped = "- Succession pools provide the start point for succession planning\n  - Starting with a pool means we avoid the usual suspects syndrome – it is more inclusive \n  - We start succession planning for a specific role by reviewing the full list of people that we believe have the potential to do that type of role in the future\n";
    let text = replaced(
        &imp.text,
        &format!("{second}{third}"),
        &format!("{swapped}{second}"),
    );
    let (parts, back) = export(&text, &imp.remainder);
    assert_eq!(back, text);
    let r = whole(&parts, "ppt/diagrams/data2.xml");
    let list = pres_children(&r, "theList", None);
    let shown: Vec<(&str, &str)> = list
        .iter()
        .map(|(n, t)| (n.as_str(), t.split_whitespace().next().unwrap_or("")))
        .collect();
    assert_eq!(
        shown,
        vec![
            ("compNode", "We"),
            ("aSpace", "We"),
            ("compNode", "Succession"),
            ("aSpace", "Succession"),
            ("compNode", "This"),
        ]
    );
    let inner = pres_children(&r, "theInnerList", Some("Succession"));
    let shown: Vec<(&str, &str)> = inner
        .iter()
        .map(|(n, t)| (n.as_str(), t.split_whitespace().next().unwrap_or("")))
        .collect();
    assert_eq!(
        shown,
        vec![
            ("childNode", "Starting"),
            ("aSpace2", "Starting"),
            ("childNode", "We"),
        ]
    );
}

#[test]
fn an_added_node_takes_its_siblings_fill_and_text_style() {
    let imp = import(&deck("60810.pptx"));
    let parent = "- This approach allows us to:\n";
    let last = "  - Starting with a pool means we avoid the usual suspects syndrome – it is more inclusive \n";
    let text = replaced(
        &imp.text,
        parent,
        &format!("{parent}  - A new first child\n"),
    );
    let text = replaced(&text, last, &format!("{last}- A new top-level step\n"));
    let (parts, back) = export(&text, &imp.remainder);
    assert_eq!(back, text);
    let r = whole(&parts, "ppt/diagrams/data2.xml");
    let point = |t: &str| {
        r.child("dgm:ptLst")
            .unwrap()
            .elements()
            .find(|p| p.text_of(&["a:t"]) == t)
            .unwrap_or_else(|| panic!("{t}"))
            .clone()
    };
    let first_rpr = |p: &xml::Element| p.descendants("a:rPr")[0].to_xml();
    for (new, like, fill) in [
        (
            "A new top-level step",
            "We express potential by matching people into succession pools ",
            "accent5",
        ),
        (
            "A new first child",
            "Work out whether we will have the talent we need for specific types of roles in the future",
            "accent6",
        ),
    ] {
        let (n, s) = (point(new), point(like));
        assert_eq!(
            n.child("dgm:prSet").unwrap().get("custT").as_deref(),
            Some("1"),
            "{new}"
        );
        let sp = n.child("dgm:spPr").unwrap();
        assert_eq!(sp.to_xml(), s.child("dgm:spPr").unwrap().to_xml(), "{new}");
        assert!(sp.to_xml().contains(&format!("val=\"{fill}\"")), "{new}");
        let p = n.descendants("a:p");
        assert_eq!(p.len(), 1, "{new}");
        assert_eq!(p[0].descendants("a:r").len(), 1, "{new}");
        assert_eq!(first_rpr(&n), first_rpr(&s), "{new}");
    }
    let top = first_rpr(&point("A new top-level step"));
    for want in ["sz=\"1800\"", "b=\"1\"", "i=\"1\"", "val=\"bg1\""] {
        assert!(top.contains(want), "{want} in {top}");
    }
}
