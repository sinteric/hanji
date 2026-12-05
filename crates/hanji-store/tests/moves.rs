//! An object one edit of a list cuts and another pastes is moved, in every
//! format and whichever edit comes first: the list is one change, from the
//! revision's text to the text after its last edit (DESIGN.md §5.1).

use hanji_package::package;
use hanji_store::*;

fn corpus(path: &str) -> (String, Vec<u8>) {
    let full = format!("{}/../../{path}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&full).unwrap_or_else(|e| panic!("{full}: {e}"));
    (path.rsplit('/').next().unwrap().to_string(), bytes)
}

fn part(bytes: &[u8], name: &str) -> String {
    let parts = package::read(bytes).unwrap();
    String::from_utf8(package::get(&parts, name).unwrap().to_vec()).unwrap()
}

fn edits(list: &[(&str, &str)]) -> Vec<TextEdit> {
    list.iter().map(|(o, n)| TextEdit::new(*o, *n)).collect()
}

struct Moved {
    changed: Changed,
    text: String,
    bytes: Vec<u8>,
}

/// Open `path` in a new store, apply the list to revision 1 and export it;
/// the export opens again to the same text (PutGet).
fn apply(path: &str, list: &[(&str, &str)]) -> Result<Moved> {
    let mut ws = Workspace::new(MemStorage::new());
    let (name, source) = corpus(path);
    let o = ws.open_bytes(&name, &source, None).unwrap();
    let changed = ws.edit(&o.doc_id, 1, &edits(list))?;
    let text = ws.read(&o.doc_id, None, &Window::default()).unwrap().text;
    let (_, bytes) = ws
        .export_bytes(&o.doc_id, None, &ExportOptions::ACKNOWLEDGE_SURFACED)
        .unwrap_or_else(|e| panic!("{e}"));
    let back = ws.open_bytes(&name, &bytes, None).unwrap();
    let reread = ws
        .read(&back.doc_id, None, &Window::default())
        .unwrap()
        .text;
    assert_eq!(reread, text, "PutGet");
    Ok(Moved {
        changed,
        text,
        bytes,
    })
}

/// The list cut first and pasted second, and the reverse: both move the
/// object, export the same `part`, and report nothing of it deleted.
fn both_orders(
    path: &str,
    part_name: &str,
    cut: [(&str, &str); 2],
    paste: [(&str, &str); 2],
) -> Moved {
    let a = apply(path, &[cut[0], paste[0]]).unwrap_or_else(|e| panic!("cut, paste: {e}"));
    let b = apply(path, &[paste[1], cut[1]]).unwrap_or_else(|e| panic!("paste, cut: {e}"));
    assert_eq!(a.text, b.text);
    assert_eq!(part(&a.bytes, part_name), part(&b.bytes, part_name));
    for m in [&a, &b] {
        assert!(
            !m.changed
                .removed
                .iter()
                .any(|l| l.kind == "wrap" || l.kind == "keep"),
            "{:?}",
            m.changed.removed
        );
    }
    a
}

const PICTURE: &str = "![조직도, 상자 5개](media/image1.png){width=113.4pt height=56.7pt}\n\n";
const SALES: &str = "아래 표는 지점별 매출을 정리한 것이다.";

#[test]
fn a_docx_picture_cut_by_one_edit_and_pasted_by_another_is_moved() {
    let pasted = format!("{PICTURE}{SALES}");
    let cut = format!("{PICTURE}{{table-align");
    let m = both_orders(
        "prototype/remainder/corpus/korean-report.docx",
        "word/document.xml",
        [(&cut, "{table-align"), (&cut, "{table-align")],
        [(SALES, &pasted), (SALES, &pasted)],
    );
    assert!(m.text.contains(&pasted), "{}", m.text);
    let (_, source) = corpus("prototype/remainder/corpus/korean-report.docx");
    let before = part(&source, "word/document.xml");
    let xml = part(&m.bytes, "word/document.xml");
    let frame = "<wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\">";
    assert!(before.contains(frame) && xml.contains(frame), "{xml}");
    assert!(xml.contains("<wp:docPr id=\"1\" name=\"조직도\" descr=\"조직도, 상자 5개\""));
    assert_eq!(xml.matches("<w:drawing>").count(), 1);
    assert!(xml.find("<w:drawing>").unwrap() < xml.find("아래 표는").unwrap());
}

#[test]
fn a_docx_text_box_cut_by_one_edit_and_pasted_by_another_is_moved() {
    let tb = "<textbox>Словарь<p/>dictionary<p/>Луғат<p/></textbox>";
    let at = "В темноту одного за";
    let pasted = format!("{tb}{at}");
    let m = both_orders(
        "prototype/remainder/corpus/WordWithAttachments.docx",
        "word/document.xml",
        [(tb, ""), (&format!("{tb}Hyperlink"), "Hyperlink")],
        [(at, &pasted), (at, &pasted)],
    );
    assert!(m.text.contains(&pasted), "{}", m.text);
    let xml = part(&m.bytes, "word/document.xml");
    for id in ["_x0000_s1026", "_x0000_s1027", "_x0000_s1028"] {
        assert_eq!(xml.matches(&format!("id=\"{id}\"")).count(), 1, "{id}");
    }
    let shape = xml.find("id=\"_x0000_s1028\"").unwrap();
    assert!(xml.find("Hyperlink").unwrap() < shape && shape < xml.find("В темноту").unwrap());
}

#[test]
fn a_docx_line_cut_by_one_edit_and_pasted_by_another_is_moved() {
    let lines = "<line/><line/><line/><line/>11 – Highest";
    let three = "<line/><line/><line/>11 – Highest";
    let mail = "16 – E-mail: ";
    let pasted = format!("{mail}<line/>");
    let m = both_orders(
        "prototype/remainder/corpus/form_footnotes.docx",
        "word/document.xml",
        [(lines, three), (lines, three)],
        [(mail, &pasted), (mail, &pasted)],
    );
    assert!(
        m.text.contains(three) && m.text.contains(&pasted),
        "{}",
        m.text
    );
    let xml = part(&m.bytes, "word/document.xml");
    for id in [
        "_x0000_s1032",
        "_x0000_s1035",
        "_x0000_s1036",
        "_x0000_s1037",
    ] {
        assert_eq!(
            xml.matches(&format!("<v:line id=\"{id}\"")).count(),
            1,
            "{id}"
        );
    }
    let mail_at = xml.find("E-mail").unwrap();
    assert_eq!(xml[mail_at..].matches("<v:line ").count(), 1);
}

#[test]
fn a_pptx_picture_cut_by_one_edit_and_pasted_by_another_is_moved() {
    let pic =
        "<picture id=\"s2\" name=\"Picture 1\" box=\"402 78 144 132\" src=\"media/image1.jpg\"/>\n";
    let at = "</table>\n<line id=\"s8\"";
    let pasted = format!("</table>\n{pic}<line id=\"s8\"");
    let cut = format!("\n{pic}<table");
    let m = both_orders(
        "crates/hanji-pptx/corpus/shapes.pptx",
        "ppt/slides/slide1.xml",
        [(pic, ""), (&cut, "\n<table")],
        [(at, &pasted), (at, &pasted)],
    );
    assert!(m.text.contains(&pasted), "{}", m.text);
    let (_, source) = corpus("crates/hanji-pptx/corpus/shapes.pptx");
    let before = part(&source, "ppt/slides/slide1.xml");
    let own = &before[before.find("<p:pic>").unwrap()..before.find("</p:pic>").unwrap()];
    let xml = part(&m.bytes, "ppt/slides/slide1.xml");
    assert!(xml.contains(own), "{xml}");
    assert!(xml.find("<a:tbl>").unwrap() < xml.find("<p:pic>").unwrap());
}

#[test]
fn an_hwpx_picture_cut_by_one_edit_and_pasted_by_another_is_moved() {
    let img = "![그림입니다.&#13;&#10;원본 그림의 이름: 스크린샷 2026-03-20 155850.png&#13;&#10;원본 그림의 크기: 가로 579pixel, 세로 338pixel](BinData/image1.png){width=203.1pt height=166.5pt}";
    let first = format!("| {img} |  |");
    let empty = "|---|---|\n|  |  |";
    let second = format!("|---|---|\n|  | {img} |");
    let m = both_orders(
        "crates/hanji-hwpx/corpus/tb-img-03.hwpx",
        "Contents/section0.xml",
        [(&first, "|  |  |"), (&first, "|  |  |")],
        [(empty, &second), (empty, &second)],
    );
    assert!(
        m.text.contains(&second) && !m.text.contains(&first),
        "{}",
        m.text
    );
    let (_, source) = corpus("crates/hanji-hwpx/corpus/tb-img-03.hwpx");
    let before = part(&source, "Contents/section0.xml");
    let own = &before[before.find("<hp:pic ").unwrap()..before.find("</hp:pic>").unwrap()];
    let xml = part(&m.bytes, "Contents/section0.xml");
    assert!(xml.contains(own), "{xml}");
    let cells: Vec<&str> = xml.split("<hp:tc ").skip(1).collect();
    assert_eq!(
        cells
            .iter()
            .map(|c| c.contains("<hp:pic "))
            .collect::<Vec<_>>(),
        [false, false, false, true]
    );
}

#[test]
fn a_tag_copied_by_another_edit_of_the_list_is_still_refused() {
    let tb = "<textbox>Словарь<p/>dictionary<p/>Луғат<p/></textbox>";
    let at = "В темноту одного за";
    let pasted = format!("{tb}{at}");
    let e = apply(
        "prototype/remainder/corpus/WordWithAttachments.docx",
        &[
            ("Жизнь дана не навек", "Жизнь дана не навсегда"),
            (at, &pasted),
        ],
    )
    .err()
    .expect("a second text box is refused");
    assert_eq!(e.code, Code::Refused, "{e:?}");
    assert!(e.message.contains("cannot be created"), "{}", e.message);
    let e = apply(
        "prototype/remainder/corpus/form_footnotes.docx",
        &[
            ("16 – E-mail: ", "16 – E-mail: <line/>"),
            ("Major/primary field", "Major field"),
        ],
    )
    .err()
    .expect("a fifth line is refused");
    assert!(
        e.message.contains("a line cannot be added"),
        "{}",
        e.message
    );
}

#[test]
fn a_tag_cut_and_not_pasted_is_still_reported_deleted() {
    let tb = "<textbox>Словарь<p/>dictionary<p/>Луғат<p/></textbox>";
    let at = "В темноту одного за";
    let m = apply(
        "prototype/remainder/corpus/WordWithAttachments.docx",
        &[(tb, ""), (at, "В темноту, одного за")],
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        m.changed
            .removed
            .iter()
            .any(|l| l.kind == "wrap" && l.reason.contains("text box was deleted")),
        "{:?}",
        m.changed.removed
    );
    assert!(!part(&m.bytes, "word/document.xml").contains("_x0000_s1028"));
}

#[test]
fn edits_of_what_earlier_edits_wrote_or_beside_it_give_the_text_applied_in_order() {
    let path = "prototype/remainder/corpus/korean-report.docx";
    let list = [
        ("4분기에는", "4분기부터는"),
        ("| ^^ | 종로 | 95 |", "| ^^ | 종로 | 97 |"),
        ("부터는", "부터"),
        ("4분기부터", "올해 4분기부터"),
        ("올해 4", "내년 4"),
        ("| 97 |", "| 99 |"),
    ];
    let mut ws = Workspace::new(MemStorage::new());
    let (name, source) = corpus(path);
    let o = ws.open_bytes(&name, &source, None).unwrap();
    let mut want = ws.read(&o.doc_id, None, &Window::default()).unwrap().text;
    for (old, new) in list {
        assert_eq!(want.matches(old).count(), 1, "{old}");
        want = want.replacen(old, new, 1);
    }
    let m = apply(path, &list).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(m.text, want);
    assert!(m.changed.removed.is_empty(), "{:?}", m.changed.removed);
}
