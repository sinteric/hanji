use hanji_format::sheet::{PictureDecl, SheetItem};
use hanji_format::*;

const SHEET: &str = "---\ntype: spreadsheet\nformat: xlsx\nschema: 1\n---\n\n<sheet name=\"요약\" range=\"A1:E18\">\n\n<picture name=\"그림 1\" anchor=\"E9:G14\" src=\"media/image1.png\" crop=\"10 0 5.5 0\" mask=\"ellipse\" alt=\"회사 로고 &quot;한빛&quot; [컬러]&#10;둘째 줄\"/>\n\n<picture name=\"그림 2\" anchor=\"H2\" src=\"media/image2.jpeg\"/>\n\n<shape name=\"안내\" anchor=\"H22:K24\">사진은 바꾸지 않습니다.</shape>\n</sheet>\n";

fn pictures(text: &str) -> Vec<PictureDecl> {
    let s = parse_spreadsheet(text, &Names::default())
        .unwrap_or_else(|e| panic!("{}", diag::render(&e)));
    s.sheets[0]
        .items
        .iter()
        .filter_map(|i| match i {
            SheetItem::Picture(p) => Some(p.clone()),
            _ => None,
        })
        .collect()
}

fn error(from: &str, to: &str) -> String {
    match parse_spreadsheet(&SHEET.replace(from, to), &Names::default()) {
        Ok(_) => panic!("accepted: {from} → {to}"),
        Err(e) => diag::render(&e),
    }
}

#[test]
fn a_sheet_picture_reads_and_writes_back_as_written() {
    let p = pictures(SHEET);
    assert_eq!(p.len(), 2);
    assert_eq!(
        (p[0].name.as_str(), p[0].anchor.as_str(), p[0].src.as_str()),
        ("그림 1", "E9:G14", "media/image1.png")
    );
    assert_eq!(
        p[0].crop,
        Some(Crop {
            l: 10_000,
            t: 0,
            r: 5_500,
            b: 0
        })
    );
    assert_eq!(p[0].mask.as_deref(), Some("ellipse"));
    assert_eq!(
        p[0].alt.as_deref(),
        Some("회사 로고 \"한빛\" [컬러]\n둘째 줄")
    );
    assert_eq!(
        (p[1].anchor.as_str(), p[1].crop, &p[1].alt),
        ("H2", None, &None)
    );
    let s = parse_spreadsheet(SHEET, &Names::default()).unwrap();
    assert_eq!(serialize_spreadsheet(&s), SHEET);
}

#[test]
fn attributes_in_another_order_print_in_the_canonical_one() {
    let text = SHEET.replace(
        "<picture name=\"그림 2\" anchor=\"H2\" src=\"media/image2.jpeg\"/>",
        "<picture alt=\"x\" src=\"media/image2.jpeg\" anchor=\"I3:H2\" mask=\"rect\" crop=\"0 0 0 0\" name=\"그림 2\"/>",
    );
    let s = parse_spreadsheet(&text, &Names::default()).unwrap();
    assert!(serialize_spreadsheet(&s).contains(
        "<picture name=\"그림 2\" anchor=\"H2:I3\" src=\"media/image2.jpeg\" alt=\"x\"/>"
    ));
}

#[test]
fn sheet_picture_errors_say_what_is_wrong() {
    for (from, to, want) in [
        (
            "crop=\"10 0 5.5 0\"",
            "crop=\"60 0 40 0\"",
            "cuts off the whole image",
        ),
        ("crop=\"10 0 5.5 0\"", "crop=\"10 0\"", "is not a crop"),
        (
            "mask=\"ellipse\"",
            "mask=\"circle\"",
            "is not a preset shape",
        ),
        (
            " src=\"media/image2.jpeg\"",
            "",
            "a name, an anchor and its image",
        ),
        (
            "anchor=\"H2\"",
            "anchor=\"매출!H2\"",
            "is not an A1 cell or range",
        ),
        (
            "anchor=\"H2\" src",
            "anchor=\"H2\" box=\"1 2 3 4\" src",
            "<picture> has no attribute \"box\"",
        ),
        ("src=\"media/image2.jpeg\"", "src=\"\"", "src is empty"),
    ] {
        let e = error(from, to);
        assert!(e.contains(want), "{from} → {to}: {e}");
    }
}
