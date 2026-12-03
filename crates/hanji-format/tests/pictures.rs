use hanji_format::*;

const FM: &str = "---\ntype: document\nformat: docx\nschema: 1\n---\n";

fn doc(body: &str) -> String {
    format!("{FM}{body}")
}

fn roundtrip(text: &str) -> String {
    let d = parse(text).unwrap_or_else(|e| panic!("{}\n---\n{text}", diag::render(&e)));
    let s = serialize(&d);
    let d2 = parse(&s).unwrap_or_else(|e| panic!("reparse: {}\n---\n{s}", diag::render(&e)));
    assert_eq!(d, d2, "parse → serialize → parse changed the AST\n{s}");
    assert_eq!(serialize(&d2), s, "not idempotent");
    s
}

fn error(body: &str) -> String {
    match parse(&doc(body)) {
        Ok(_) => panic!("accepted: {body}"),
        Err(e) => diag::render(&e),
    }
}

fn pictures(text: &str) -> Vec<Picture> {
    let d = parse(text).unwrap();
    let mut out = vec![];
    let mut take = |i: &Inline| {
        for u in &i.units {
            if let Atom::Picture(p) = &u.atom {
                out.push((**p).clone());
            }
        }
    };
    for b in &d.blocks {
        match b {
            Block::Para(p) => take(&p.content),
            Block::Table(t) => {
                for row in &t.rows {
                    for c in row {
                        if let Cell::Text(ps) = c {
                            for p in ps {
                                take(&p.content);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

#[test]
fn pictures_alone_inline_and_in_cells_are_canonical() {
    let text = doc("아래 표는 지점별 매출을 정리한 것이다.\n\n![조직도, 상자 5개](media/image1.png){width=113.4pt height=56.7pt} {align=center}\n\n수도권 매출은 ![](media/image2.png){width=9pt height=9pt} 전년 대비 12% 늘었다.\n\n| 기관 | 로고 |\n|---|---|\n| 해양수산부 | ![그림입니다.&#10;원본 그림의 이름: 로고.jpg](BinData/image1.jpg){width=112.5pt height=29.7pt} |\n");
    assert_eq!(roundtrip(&text), text);
    let ps = pictures(&text);
    assert_eq!(ps.len(), 3);
    assert_eq!(ps[0].alt, "조직도, 상자 5개");
    assert_eq!(ps[0].src, "media/image1.png");
    assert_eq!(ps[0].size, Some((1134, 567)));
    assert_eq!(ps[1].size, Some((90, 90)));
    assert_eq!(ps[2].alt, "그림입니다.\n원본 그림의 이름: 로고.jpg");
}

#[test]
fn a_new_picture_may_leave_out_its_size() {
    let text = doc("![](지도.png)\n");
    assert_eq!(roundtrip(&text), text);
    assert_eq!(pictures(&text)[0].size, None);
}

#[test]
fn alt_text_escapes_brackets_and_line_breaks() {
    let p = Picture {
        alt: "a [b] \\ c\r\nd &#10; e".into(),
        src: "media/x (1).png".into(),
        size: Some((105, 2000)),
    };
    let text = doc(&format!("{}\n", serialize::picture_text(&p)));
    assert_eq!(
        text,
        doc("![a \\[b\\] \\\\ c&#13;&#10;d &amp;#10; e](media/x (1\\).png){width=10.5pt height=200pt}\n")
    );
    roundtrip(&text);
    assert_eq!(pictures(&text), vec![p]);
}

#[test]
fn a_literal_bang_before_a_link_is_not_a_picture() {
    let text = doc("보세요\\![여기](https://example.com)\n");
    assert_eq!(roundtrip(&text), text);
    assert!(pictures(&text).is_empty());
    let text = doc("놀라워! [링크](https://example.com)\n");
    assert_eq!(roundtrip(&text), text);
    let text = doc("![a\\](b)\n");
    assert!(pictures(&text).is_empty());
    assert_eq!(roundtrip(&text), doc("\\![a\\](b)\n"));
}

#[test]
fn malformed_sizes_are_refused_with_the_form() {
    assert!(error("![](a.png){width=10pt}\n").contains("both width and height, or neither"));
    assert!(
        error("![](a.png){width=10pt height=1in}\n").contains("height=1in is not a picture's size")
    );
    assert!(error("![](a.png){width=10.25pt height=1pt}\n").contains("at most one decimal"));
    assert!(error("![](a.png){size=10pt}\n").contains("two values, width and height"));
    assert!(
        error("![](a.png){width=1pt height=1pt crop=10%}\n").contains("crop is not a picture's")
    );
    assert!(error("![](a.png){}\n").contains("braces are empty"));
    assert!(error("![](a.png){width=0pt height=1pt}\n").contains("more than 0"));
    assert!(error("![]()\n").contains("names its image"));
    assert!(error("![](a.png\n").contains("not closed by )"));
    assert!(error("[![](a.png)](https://example.com)\n").contains("cannot be inside a link"));
}

#[test]
fn braces_after_a_space_are_the_paragraphs() {
    let e = error("![](a.png) {width=10pt height=10pt}\n");
    assert!(e.contains("width"), "{e}");
}
