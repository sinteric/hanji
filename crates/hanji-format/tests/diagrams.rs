//! SmartArt diagrams (DESIGN.md §6 round 16 A): a `<diagram …>` line, one
//! `- text` line per node (a child indented by two spaces), `</diagram>`.

use hanji_format::*;

const FM: &str = "---\ntype: presentation\nformat: pptx\nschema: 1\n---\n\n";

fn names() -> Names {
    Names {
        layouts: Some(vec![
            Layout {
                name: "Title Only".into(),
                slots: vec!["title".into()],
                ty: None,
            },
            Layout {
                name: "SmartArt".into(),
                slots: vec!["title".into(), "diagram".into()],
                ty: None,
            },
        ]),
        shapes: Some(vec![
            ("s3".into(), "Diagram 2".into()),
            ("s4".into(), "TextBox 3".into()),
        ]),
        ..Default::default()
    }
}

const SLIDE: &str = "layout: Title Only\n::title::\n채용 절차\n<diagram id=\"s3\" name=\"Diagram 2\" box=\"48 110 600 360\" layout=vList5>\n- 1단계<p/>서류 심사\n  - 지원서: 경력|자격 확인; \\*별표\\* & <꺾쇠\n  - 결과는 2주 안에 알린다\n- 2단계<p/>면접\n  -  앞 공백과 뒤 공백 \n  -\n</diagram>\n<shape id=\"s4\" name=\"TextBox 3\" box=\"680 140 240 40\">채용팀 · 2026년</shape>\n";

fn parse(body: &str) -> Result<ParsedPresentation, Vec<Diagnostic>> {
    parse_presentation(&format!("{FM}{body}"), &names())
}

fn errors(body: &str) -> String {
    match parse(body) {
        Ok(_) => String::new(),
        Err(e) => e
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn diagram(p: &ParsedPresentation) -> DiagramItem {
    p.pres.slides[0]
        .items
        .iter()
        .find_map(|it| match it {
            SlideItem::Diagram(d) => Some(d.clone()),
            SlideItem::Slot(Slot {
                object: Some(SlotObject::Diagram(d)),
                ..
            }) => Some((**d).clone()),
            _ => None,
        })
        .expect("a diagram")
}

#[test]
fn a_diagram_reads_its_nodes_and_writes_back_as_written() {
    let p = parse(SLIDE).unwrap_or_else(|e| panic!("{}", diag::render(&e)));
    let d = diagram(&p);
    assert_eq!((d.id.as_str(), d.name.as_str()), ("s3", "Diagram 2"));
    assert_eq!(d.layout, "vList5");
    assert_eq!(d.nodes.len(), 2);
    assert_eq!(d.nodes[0].paras, vec!["1단계", "서류 심사"]);
    assert_eq!(
        d.nodes[0].children[0].paras,
        vec!["지원서: 경력|자격 확인; *별표* & <꺾쇠"]
    );
    assert_eq!(d.nodes[1].children[0].paras, vec![" 앞 공백과 뒤 공백 "]);
    assert!(d.nodes[1].children[1].paras.is_empty());
    let back = serialize_presentation(&p.pres);
    let again = parse_presentation(&back, &names()).unwrap();
    assert_eq!(again.pres, p.pres);
    assert!(
        back.contains("  - 지원서: 경력|자격 확인; \\*별표\\* & <꺾쇠\n"),
        "{back}"
    );
    assert!(back.contains("\n  -\n</diagram>\n<shape"), "{back}");
}

#[test]
fn a_diagram_in_a_slot_has_no_id_name_or_box() {
    let body = "layout: SmartArt\n::diagram box=\"216 162 288 216\"::\n<diagram layout=AlternatingHexagons>\n-\n  -\n- 둘\n</diagram>\n";
    let p = parse(body).unwrap_or_else(|e| panic!("{}", diag::render(&e)));
    let d = diagram(&p);
    assert_eq!(d.layout, "AlternatingHexagons");
    assert!(d.id.is_empty() && d.geom.is_none());
    assert_eq!(serialize_presentation(&p.pres), format!("{FM}{body}"));
    let e = errors("layout: SmartArt\n::diagram box=\"216 162 288 216\"::\n<diagram id=\"s3\" name=\"Diagram 2\" layout=vList5>\n- a\n</diagram>\n");
    assert!(e.contains("has no id or name"), "{e}");
}

#[test]
fn what_a_diagram_cannot_hold_is_refused_with_the_reason() {
    for (from, to, says) in [
        (
            "  - 결과는 2주 안에 알린다\n",
            "  - 결과는 2주 안에 알린다\n    - 셋째 단계\n",
            "third level",
        ),
        (
            "- 2단계<p/>면접\n",
            "- **2단계**<p/>면접\n",
            "formatting inside a node",
        ),
        (
            "- 2단계<p/>면접\n",
            "- [2단계]{color=#FF0000}<p/>면접\n",
            "formatting inside a node",
        ),
        (
            "- 1단계<p/>서류 심사\n",
            "  - 1단계<p/>서류 심사\n",
            "comes after its parent",
        ),
        ("  - 결과는", "   - 결과는", "indented by none"),
        ("  - 결과는", "  결과는", "its nodes, each - and its text"),
        (
            "<diagram id=\"s3\" name=\"Diagram 2\" box",
            "<diagram box",
            "cannot be created",
        ),
        (
            "name=\"Diagram 2\"",
            "name=\"Diagram 9\"",
            "not a diagram of this file",
        ),
        (" layout=vList5", "", "shows its layout"),
        ("</diagram>\n", "", "not closed"),
        ("layout=vList5>", "layout=vList5/>", "not closed by />"),
    ] {
        let body = SLIDE.replacen(from, to, 1);
        assert_ne!(body, SLIDE, "{from:?}");
        let e = errors(&body);
        assert!(e.contains(says), "{to:?}: {e}");
    }
    assert!(errors("layout: Title Only\n</diagram>\n").contains("without its diagram"));
}

#[test]
fn a_group_holds_a_diagram_as_one_of_its_objects() {
    let body = "layout: Title Only\n<group id=\"g6\" name=\"Group 5\" box=\"18 52 675 329\">\n<diagram id=\"s9\" name=\"Diagram 7\" box=\"39 290 632 91\" layout=vList5>\n- RN/1<p/>Ready\n  - soon\n</diagram>\n<shape id=\"s10\" name=\"TextBox 9\" box=\"18 52 100 20\">x</shape>\n</group>\n";
    let mut n = names();
    n.shapes
        .as_mut()
        .unwrap()
        .push(("g6".into(), "Group 5".into()));
    let p = parse_presentation(&format!("{FM}{body}"), &n)
        .unwrap_or_else(|e| panic!("{}", diag::render(&e)));
    let SlideItem::Group(g) = &p.pres.slides[0].items[0] else {
        panic!("a group")
    };
    assert!(matches!(&g.items[0], SlideItem::Diagram(d) if d.nodes[0].children.len() == 1));
    assert_eq!(serialize_presentation(&p.pres), format!("{FM}{body}"));
}
