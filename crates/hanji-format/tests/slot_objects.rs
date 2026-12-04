use hanji_format::*;

const FM: &str = "---\ntype: presentation\nformat: pptx\nschema: 1\n---\n\n";

fn names() -> Names {
    Names {
        layouts: Some(vec![Layout {
            name: "Picture with Caption".into(),
            slots: vec!["title".into(), "picture".into(), "body".into()],
            ty: None,
        }]),
        shapes: Some(vec![]),
        ..Default::default()
    }
}

fn parse(body: &str) -> Result<ParsedPresentation, Vec<Diagnostic>> {
    parse_presentation(&format!("{FM}{body}"), &names())
}

fn errors(body: &str) -> String {
    match parse(body) {
        Ok(_) => panic!("accepted:\n{body}"),
        Err(e) => diag::render(&e),
    }
}

fn slot<'a>(p: &'a ParsedPresentation, name: &str) -> &'a Slot {
    p.pres.slides[0]
        .items
        .iter()
        .find_map(|it| match it {
            SlideItem::Slot(s) if s.name == name => Some(s),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no ::{name}::"))
}

const SLIDE: &str = "layout: Picture with Caption\n::title box=\"36 36 648 60\"::\n지도\n::picture box=\"36 126 648 360\"::\n<picture src=\"media/image2.png\" crop=\"10 0 10 0\" alt=\"지도\"/>\n::body box=\"36 490 648 40\"::\n출처: 국토지리정보원\n";

#[test]
fn a_slot_holds_its_object_on_the_line_after_its_marker() {
    let p = parse(SLIDE).unwrap_or_else(|e| panic!("{}", diag::render(&e)));
    let s = slot(&p, "picture");
    assert!(s.blocks.is_empty());
    match &s.object {
        Some(SlotObject::Picture(pic)) => {
            assert_eq!(pic.src, "media/image2.png");
            assert_eq!(pic.alt.as_deref(), Some("지도"));
            assert!(pic.id.is_empty() && pic.name.is_empty());
        }
        o => panic!("{o:?}"),
    }
    assert_eq!(serialize_presentation(&p.pres), format!("{FM}{SLIDE}"));
}

#[test]
fn a_slot_holds_a_table_or_a_chart_the_same_way() {
    for (line, kind) in [
        (
            "<table cols=\"324 324\">\n| 지역 | 매출 |\n|---|---|\n| 서울 | 120 |\n</table>\n",
            "table",
        ),
        (
            "<chart type=pie categories=\"서울|부산\" series=\"매출: 120|95\"/>\n",
            "chart",
        ),
    ] {
        let body = SLIDE.replace(
            "<picture src=\"media/image2.png\" crop=\"10 0 10 0\" alt=\"지도\"/>\n",
            line,
        );
        let p = parse(&body).unwrap_or_else(|e| panic!("{}", diag::render(&e)));
        let got = match &slot(&p, "picture").object {
            Some(SlotObject::Table(_)) => "table",
            Some(SlotObject::Chart(_)) => "chart",
            o => panic!("{o:?}"),
        };
        assert_eq!(got, kind);
        assert_eq!(serialize_presentation(&p.pres), format!("{FM}{body}"));
    }
}

#[test]
fn a_bare_marker_takes_its_object_and_the_export_gives_the_box() {
    let body = "layout: Picture with Caption\n::picture::\n<picture src=\"media/image2.png\"/>\n";
    let p = parse(body).unwrap_or_else(|e| panic!("{}", diag::render(&e)));
    let s = slot(&p, "picture");
    assert!(s.geom.is_none());
    assert!(matches!(s.object, Some(SlotObject::Picture(_))));
}

#[test]
fn a_slot_object_errors_say_what_is_wrong() {
    let line = "<picture src=\"media/image2.png\" crop=\"10 0 10 0\" alt=\"지도\"/>\n";
    for (to, want) in [
        (
            format!("{line}사진 설명\n"),
            "::picture:: holds a picture, so it has no text",
        ),
        (
            format!("{line}<picture src=\"media/image1.png\"/>\n"),
            "::picture:: already holds a picture, and a slot holds one object",
        ),
        (
            line.replace("<picture ", "<picture id=\"s3\" "),
            "the picture in ::picture:: has no id or name",
        ),
        (
            line.replace("<picture ", "<picture box=\"36 126 648 360\" "),
            "the picture in ::picture:: takes its slot's box",
        ),
    ] {
        let e = errors(&SLIDE.replace(line, &to));
        assert!(e.contains(want), "{want}\n{e}");
    }
    let e = errors(&SLIDE.replace(
        "지도\n::picture",
        "지도\n<chart type=pie categories=\"a\" series=\"s: 1\"/>\n::picture",
    ));
    assert!(
        e.contains("::title:: holds text, and a slot holds its text or one object, not both")
            && e.contains("a new chart needs its box"),
        "{e}"
    );
    let e = errors(
        &SLIDE
            .replace("<table", "x")
            .replace(line, "<table cols=\"648\">\n| a |\n|---|\n"),
    );
    assert!(e.contains("</table>"), "{e}");
}
