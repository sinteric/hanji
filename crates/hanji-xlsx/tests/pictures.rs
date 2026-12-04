use hanji_core::{Engine, ImportOptions, Imported, Part};
use hanji_package::{image, opc, package};
use hanji_xlsx::XlsxEngine;

mod common;
use common::getput;

const RED: &str =
    "<picture name=\"Picture 1\" anchor=\"E9:E10\" src=\"media/image1.png\" alt=\"red.png\"/>";
const CLOCK: &str =
    "<picture name=\"Picture 1\" anchor=\"A1:D9\" src=\"media/image1.jpeg\" alt=\"clock.jpg\"/>";
const COW: &str =
    "<picture name=\"Picture 2\" anchor=\"E2:I11\" src=\"media/image2.emf\" alt=\"cow.pict\"/>";
const TOMCAT: &str =
    "<picture name=\"Picture 4\" anchor=\"I2:K7\" src=\"media/image3.png\" alt=\"tomcat.png\"/>";
const WRENCH: &str =
    "<picture name=\"Picture 6\" anchor=\"A11:D17\" src=\"media/image4.emf\" alt=\"wrench.emf\"/>";
const SANTA: &str =
    "<picture name=\"Picture 7\" anchor=\"I10:L20\" src=\"media/image5.wmf\" alt=\"santa.wmf\"/>";
const DRAWING: &str = "xl/drawings/drawing1.xml";

fn corpus(name: &str) -> Vec<u8> {
    let path = format!("{}/corpus/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn import(bytes: &[u8]) -> Imported {
    XlsxEngine
        .import(bytes, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"))
}

fn picture_lines(text: &str) -> Vec<&str> {
    text.lines().filter(|l| l.starts_with("<picture")).collect()
}

fn picture_keeps(text: &str) -> usize {
    text.lines()
        .filter(|l| l.starts_with("<keep") && l.contains("kind=\"picture\""))
        .count()
}

fn replaced(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "{old}");
    text.replace(old, new)
}

fn export(imp: &Imported, text: &str) -> Vec<u8> {
    XlsxEngine
        .export(text, &imp.remainder)
        .unwrap_or_else(|e| panic!("{e}"))
}

fn refusal(imp: &Imported, text: &str) -> String {
    match XlsxEngine.export(text, &imp.remainder) {
        Ok(_) => panic!("the edit was not refused"),
        Err(e) => e.to_string(),
    }
}

fn parts(bytes: &[u8]) -> Vec<Part> {
    package::read(bytes).unwrap()
}

fn part(parts: &[Part], name: &str) -> String {
    String::from_utf8(
        package::get(parts, name)
            .unwrap_or_else(|| panic!("no {name}"))
            .to_vec(),
    )
    .unwrap()
}

fn with_part(bytes: &[u8], name: &str, edit: impl Fn(String) -> String) -> Vec<u8> {
    let mut ps = parts(bytes);
    let p = ps.iter_mut().find(|p| p.name == name).unwrap();
    p.data = edit(String::from_utf8(p.data.clone()).unwrap()).into_bytes();
    package::write(&ps).unwrap()
}

fn anchors(drawing: &str) -> Vec<String> {
    let mut out = vec![];
    let mut rest = drawing;
    while let Some(at) = rest.find("Anchor") {
        let start = rest[..at].rfind('<').unwrap();
        let tag = &rest[start + 1..at + 6];
        let close = format!("</{tag}>");
        let end = rest[start..].find(&close).unwrap() + start + close.len();
        out.push(rest[start..end].to_string());
        rest = &rest[end..];
    }
    out
}

fn sheet_end(text: &str, sheet: &str) -> usize {
    let at = text.find(&format!("<sheet name=\"{sheet}\"")).unwrap();
    at + text[at..].find("</sheet>").unwrap()
}

fn with_line(text: &str, sheet: &str, line: &str) -> String {
    let end = sheet_end(text, sheet);
    format!("{}{line}\n{}", &text[..end], &text[end..])
}

#[test]
fn every_corpus_picture_reads_to_its_line_and_exports_unchanged() {
    for (name, lines) in [
        ("rx_image01.xlsx", &[RED][..]),
        (
            "rx_table05.xlsx",
            &["<picture name=\"Picture 1\" anchor=\"A4:A5\" src=\"media/image1.png\" alt=\"blue.png\"/>"][..],
        ),
        ("WithDrawing.xlsx", &[CLOCK, COW, TOMCAT, WRENCH, SANTA][..]),
    ] {
        let bytes = corpus(name);
        let imp = import(&bytes);
        assert_eq!(picture_lines(&imp.text), lines, "{name}");
        assert_eq!(picture_keeps(&imp.text), 0, "{name}");
        assert!(!imp.text.contains("<keep"), "{name}: {}", imp.text);
        let out = export(&imp, &imp.text);
        getput(&bytes, &out).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(import(&out).text, imp.text, "{name}");
    }
    let imp = import(&corpus("WithDrawing.xlsx"));
    let shape = "<shape name=\"TextBox 8\" anchor=\"D16\">";
    let order: Vec<usize> = [CLOCK, COW, TOMCAT, WRENCH, shape, SANTA]
        .iter()
        .map(|l| imp.text.find(l).unwrap())
        .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "drawing order");
}

#[test]
fn a_moved_picture_rewrites_its_anchor_and_xfrm_and_keeps_edit_as() {
    let bytes = corpus("WithDrawing.xlsx");
    let imp = import(&bytes);
    let moved = COW.replace("E2:I11", "E3:I12");
    let out = export(&imp, &replaced(&imp.text, COW, &moved));
    let before = anchors(&part(&parts(&bytes), DRAWING));
    let after = anchors(&part(&parts(&out), DRAWING));
    assert_eq!(before.len(), after.len());
    for k in [0, 2, 3, 4, 5] {
        assert_eq!(before[k], after[k], "anchor {k}");
    }
    let cow = &after[1];
    assert!(
        cow.starts_with("<xdr:twoCellAnchor editAs=\"oneCell\">"),
        "{cow}"
    );
    assert!(cow.contains("<xdr:from><xdr:col>4</xdr:col><xdr:colOff>85725</xdr:colOff><xdr:row>2</xdr:row><xdr:rowOff>38100</xdr:rowOff></xdr:from>"), "{cow}");
    assert!(cow.contains("<xdr:to><xdr:col>8</xdr:col><xdr:colOff>88294</xdr:colOff><xdr:row>11</xdr:row><xdr:rowOff>29280</xdr:rowOff></xdr:to>"), "{cow}");
    assert!(
        cow.contains("<a:off x=\"2524125\" y=\"419100\"/><a:ext cx=\"2440969\" cy=\"1705680\"/>"),
        "{cow}"
    );
    for media in ["xl/media/image2.emf", "xl/drawings/_rels/drawing1.xml.rels"] {
        assert_eq!(
            package::get(&parts(&bytes), media),
            package::get(&parts(&out), media)
        );
    }
    assert_eq!(picture_lines(&import(&out).text)[1], moved);
}

#[test]
fn a_resized_picture_moves_its_far_corner() {
    let imp = import(&corpus("WithDrawing.xlsx"));
    let wide = TOMCAT.replace("I2:K7", "I2:M9");
    let out = export(&imp, &replaced(&imp.text, TOMCAT, &wide));
    let tomcat = &anchors(&part(&parts(&out), DRAWING))[2];
    assert!(
        tomcat.contains(
            "<xdr:to><xdr:col>12</xdr:col><xdr:colOff>314325</xdr:colOff><xdr:row>8</xdr:row>"
        ),
        "{tomcat}"
    );
    assert!(
        tomcat
            .contains("<a:off x=\"5172075\" y=\"304800\"/><a:ext cx=\"2457450\" cy=\"1257300\"/>"),
        "{tomcat}"
    );
    assert_eq!(picture_lines(&import(&out).text)[2], wide);

    let one = TOMCAT.replace("I2:K7", "B3");
    let out = export(&imp, &replaced(&imp.text, TOMCAT, &one));
    assert_eq!(
        picture_lines(&import(&out).text)[2],
        TOMCAT.replace("I2:K7", "B3:D8")
    );
}

#[test]
fn a_renamed_picture_changes_its_name_only() {
    let bytes = corpus("WithDrawing.xlsx");
    let imp = import(&bytes);
    let renamed = CLOCK.replace("Picture 1", "벽시계");
    let out = export(&imp, &replaced(&imp.text, CLOCK, &renamed));
    let before = part(&parts(&bytes), DRAWING);
    let after = part(&parts(&out), DRAWING);
    assert_eq!(
        before.replace("name=\"Picture 1\"", "name=\"벽시계\""),
        after
    );
    assert_eq!(picture_lines(&import(&out).text)[0], renamed);
}

#[test]
fn alt_text_is_changed_removed_and_added() {
    let bytes = corpus("rx_image01.xlsx");
    let imp = import(&bytes);
    let original = part(&parts(&bytes), DRAWING);

    let line = "<picture name=\"Picture 1\" anchor=\"E9:E10\" src=\"media/image1.png\" alt=\"빨간 &quot;사각형&quot; &amp; 선\"/>";
    let out = export(&imp, &replaced(&imp.text, RED, line));
    let d = part(&parts(&out), DRAWING);
    assert_eq!(
        original.replace(
            "descr=\"red.png\"",
            "descr=\"빨간 &quot;사각형&quot; &amp; 선\""
        ),
        d
    );
    assert_eq!(picture_lines(&import(&out).text), [line]);

    let bare = RED.replace(" alt=\"red.png\"", "");
    let out = export(&imp, &replaced(&imp.text, RED, &bare));
    let d = part(&parts(&out), DRAWING);
    assert_eq!(original.replace(" descr=\"red.png\"", ""), d);
    let imp2 = import(&out);
    assert_eq!(picture_lines(&imp2.text), [bare.as_str()]);

    let added = bare.replace("/>", " alt=\"로고\"/>");
    let out = export(&imp2, &replaced(&imp2.text, &bare, &added));
    assert_eq!(picture_lines(&import(&out).text), [added.as_str()]);
    assert!(part(&parts(&out), DRAWING).contains("descr=\"로고\""));
}

#[test]
fn a_swapped_src_points_at_another_image_and_drops_the_unused_one() {
    let bytes = corpus("WithDrawing.xlsx");
    let imp = import(&bytes);
    let swapped = CLOCK.replace("media/image1.jpeg", "media/image3.png");
    let out = export(&imp, &replaced(&imp.text, CLOCK, &swapped));
    let new = parts(&out);
    assert!(package::get(&new, "xl/media/image1.jpeg").is_none());
    let rels = opc::rels_of(&new, DRAWING);
    assert!(!rels.iter().any(|r| r.id == "rId1"), "{rels:?}");
    assert_eq!(rels.len(), 4);
    let clock = &anchors(&part(&new, DRAWING))[0];
    assert!(clock.contains("r:embed=\"rId3\""), "{clock}");
    assert_eq!(
        package::get(&parts(&bytes), "xl/media/image3.png"),
        package::get(&new, "xl/media/image3.png")
    );
    let again = import(&out);
    assert_eq!(picture_lines(&again.text)[0], swapped);
    assert_eq!(picture_lines(&again.text)[2], TOMCAT);
    assert_eq!(export(&again, &again.text), out);

    let extra = "<picture name=\"시계 2\" anchor=\"N2:P8\" src=\"media/image1.jpeg\"/>";
    let text = replaced(&imp.text, CLOCK, &format!("{swapped}\n\n{extra}"));
    let out = export(&imp, &text);
    let new = parts(&out);
    assert!(package::get(&new, "xl/media/image1.jpeg").is_some());
    assert!(opc::rels_of(&new, DRAWING).iter().any(|r| r.id == "rId1"));
    let lines = picture_lines(&import(&out).text)
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    assert_eq!(lines[0], swapped);
    assert_eq!(lines.last().unwrap(), extra);
}

#[test]
fn a_crop_is_added_and_removed() {
    let bytes = corpus("rx_image01.xlsx");
    let imp = import(&bytes);
    let cropped = RED.replace(" alt=", " crop=\"10 0 5.5 0\" alt=");
    let out = export(&imp, &replaced(&imp.text, RED, &cropped));
    let d = part(&parts(&out), DRAWING);
    assert!(
        d.contains("r:embed=\"rId1\"/><a:srcRect l=\"10000\" r=\"5500\"/><a:stretch>"),
        "{d}"
    );
    let imp2 = import(&out);
    assert_eq!(picture_lines(&imp2.text), [cropped.as_str()]);
    let out = export(&imp2, &replaced(&imp2.text, &cropped, RED));
    assert_eq!(part(&parts(&out), DRAWING), part(&parts(&bytes), DRAWING));
}

#[test]
fn a_crop_left_as_shown_keeps_its_stored_value() {
    let bytes = with_part(&corpus("rx_image01.xlsx"), DRAWING, |d| {
        d.replace("<a:stretch>", "<a:srcRect l=\"12345\" b=\"7\"/><a:stretch>")
    });
    let imp = import(&bytes);
    let line = RED.replace(" alt=", " crop=\"12.3 0 0 0\" alt=");
    assert_eq!(picture_lines(&imp.text), [line.as_str()]);
    let renamed = line.replace("alt=\"red.png\"", "alt=\"빨강\"");
    let out = export(&imp, &replaced(&imp.text, &line, &renamed));
    assert!(part(&parts(&out), DRAWING).contains("<a:srcRect l=\"12345\" b=\"7\"/>"));
    let taller = line.replace("12.3 0 0 0", "12.3 5 0 0");
    let out = export(&imp, &replaced(&imp.text, &line, &taller));
    assert!(
        part(&parts(&out), DRAWING).contains("<a:srcRect l=\"12345\" b=\"7\" t=\"5000\"/>"),
        "{}",
        part(&parts(&out), DRAWING)
    );
}

#[test]
fn a_mask_writes_the_preset_shape() {
    let bytes = corpus("rx_image01.xlsx");
    let imp = import(&bytes);
    let round = RED.replace(" alt=", " mask=\"ellipse\" alt=");
    let out = export(&imp, &replaced(&imp.text, RED, &round));
    let d = part(&parts(&out), DRAWING);
    assert_eq!(
        part(&parts(&bytes), DRAWING).replace("prst=\"rect\"", "prst=\"ellipse\""),
        d
    );
    let imp2 = import(&out);
    assert_eq!(picture_lines(&imp2.text), [round.as_str()]);
    let out = export(&imp2, &replaced(&imp2.text, &round, RED));
    assert_eq!(part(&parts(&out), DRAWING), part(&parts(&bytes), DRAWING));
}

#[test]
fn a_new_picture_on_a_sheet_with_a_drawing() {
    let bytes = corpus("WithDrawing.xlsx");
    let imp = import(&bytes);
    let line = "<picture name=\"그림 9\" anchor=\"N2:P8\" src=\"media/image3.png\" crop=\"0 10 0 0\" mask=\"roundRect\" alt=\"고양이\"/>";
    let out = export(&imp, &with_line(&imp.text, "Sheet1", line));
    let new = parts(&out);
    assert_eq!(
        opc::rels_of(&new, DRAWING),
        opc::rels_of(&parts(&bytes), DRAWING)
    );
    assert_eq!(
        part(&new, "[Content_Types].xml"),
        part(&parts(&bytes), "[Content_Types].xml")
    );
    let all = anchors(&part(&new, DRAWING));
    assert_eq!(all.len(), 7);
    assert_eq!(
        all[6],
        concat!(
            "<xdr:twoCellAnchor editAs=\"oneCell\">",
            "<xdr:from><xdr:col>13</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>1</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from>",
            "<xdr:to><xdr:col>15</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>7</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to>",
            "<xdr:pic><xdr:nvPicPr><xdr:cNvPr id=\"10\" name=\"그림 9\" descr=\"고양이\"/><xdr:cNvPicPr><a:picLocks/></xdr:cNvPicPr></xdr:nvPicPr>",
            "<xdr:blipFill><a:blip xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" r:embed=\"rId3\">",
            "<a:extLst><a:ext uri=\"{28A0092B-C50C-407E-A947-70E740481C1C}\"><a14:useLocalDpi xmlns:a14=\"http://schemas.microsoft.com/office/drawing/2010/main\" val=\"0\"/></a:ext></a:extLst></a:blip>",
            "<a:srcRect t=\"10000\"/><a:stretch><a:fillRect/></a:stretch></xdr:blipFill>",
            "<xdr:spPr><a:xfrm><a:off x=\"7924800\" y=\"190500\"/><a:ext cx=\"1219200\" cy=\"1143000\"/></a:xfrm>",
            "<a:prstGeom prst=\"roundRect\"><a:avLst/></a:prstGeom></xdr:spPr></xdr:pic><xdr:clientData/></xdr:twoCellAnchor>"
        )
    );
    let again = import(&out);
    assert_eq!(picture_lines(&again.text).last(), Some(&line));
    assert_eq!(export(&again, &again.text), out);
}

#[test]
fn a_new_picture_on_a_sheet_without_a_drawing() {
    let bytes = corpus("WithDrawing.xlsx");
    let imp = import(&bytes);
    let line = "<picture name=\"그림 1\" anchor=\"C3\" src=\"media/image3.png\"/>";
    let out = export(&imp, &with_line(&imp.text, "Sheet2", line));
    let new = parts(&out);
    let sheet = "xl/worksheets/sheet2.xml";
    let drawing = opc::rels_of(&new, sheet)
        .into_iter()
        .find(|r| r.short_type() == "drawing")
        .map(|r| opc::resolve_target(sheet, &r.target))
        .expect("the sheet has a drawing");
    assert_eq!(drawing, "xl/drawings/drawing2.xml");
    assert!(part(&new, sheet).contains("<drawing r:id="));
    let rels = opc::rels_of(&new, &drawing);
    assert_eq!(rels.len(), 1);
    assert_eq!(rels[0].short_type(), "image");
    assert_eq!(rels[0].target, "../media/image3.png");
    let info = image::info(package::get(&new, "xl/media/image3.png").unwrap()).unwrap();
    let (cx, cy) = (i64::from(info.width) * 9525, i64::from(info.height) * 9525);
    let d = part(&new, &drawing);
    assert!(d.contains("<xdr:oneCellAnchor><xdr:from><xdr:col>2</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>2</xdr:row>"), "{d}");
    assert!(
        d.contains(&format!("<xdr:ext cx=\"{cx}\" cy=\"{cy}\"/>")),
        "{d}"
    );
    assert!(
        d.contains(&format!(
            "<a:off x=\"1219200\" y=\"381000\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/>"
        )),
        "{d}"
    );
    assert!(part(&new, "[Content_Types].xml").contains("/xl/drawings/drawing2.xml"));
    assert_eq!(picture_lines(&import(&out).text).last(), Some(&line));
    assert_eq!(
        package::get(&parts(&bytes), DRAWING),
        package::get(&new, DRAWING)
    );
}

#[test]
fn a_deleted_picture_takes_its_image_with_it() {
    let bytes = corpus("rx_image01.xlsx");
    let imp = import(&bytes);
    let out = export(&imp, &replaced(&imp.text, &format!("{RED}\n"), ""));
    let new = parts(&out);
    for gone in [
        "xl/media/image1.png",
        DRAWING,
        "xl/drawings/_rels/drawing1.xml.rels",
    ] {
        assert!(package::get(&new, gone).is_none(), "{gone}");
    }
    assert!(!part(&new, "[Content_Types].xml").contains("drawing1.xml"));
    assert!(!part(&new, "xl/worksheets/sheet1.xml").contains("<drawing"));
    assert!(picture_lines(&import(&out).text).is_empty());

    let bytes = corpus("WithDrawing.xlsx");
    let imp = import(&bytes);
    let out = export(&imp, &replaced(&imp.text, &format!("{TOMCAT}\n"), ""));
    let new = parts(&out);
    assert!(package::get(&new, "xl/media/image3.png").is_none());
    let rels = opc::rels_of(&new, DRAWING);
    assert_eq!(rels.len(), 4);
    assert!(!rels.iter().any(|r| r.id == "rId3"));
    let before = anchors(&part(&parts(&bytes), DRAWING));
    let after = anchors(&part(&new, DRAWING));
    assert_eq!(after, [0, 1, 3, 4, 5].map(|k| before[k].clone()));
    assert_eq!(
        picture_lines(&import(&out).text),
        [CLOCK, COW, WRENCH, SANTA]
    );
}

#[test]
fn what_the_text_cannot_write_is_refused() {
    let imp = import(&corpus("WithDrawing.xlsx"));
    for (src, says) in [
        ("https://example.com/a.png", "web address"),
        ("/Users/me/a.png", "not an image of this file"),
        ("media/image9.png", "not an image of this file"),
        ("styles.xml", "not an image"),
    ] {
        let m = refusal(&imp, &replaced(&imp.text, "media/image1.jpeg", src));
        assert!(m.contains(says), "{src}: {m}");
        assert!(
            m.contains("media/image1.jpeg, media/image2.emf, media/image3.png"),
            "{m}"
        );
    }
    let m = refusal(
        &imp,
        &replaced(&imp.text, " alt=\"clock.jpg\"", " crop=\"60 0 40 0\""),
    );
    assert!(m.contains("cuts off the whole image"), "{m}");
    let m = refusal(
        &imp,
        &replaced(&imp.text, " alt=\"clock.jpg\"", " mask=\"circle\""),
    );
    assert!(m.contains("is not a preset shape"), "{m}");

    let bytes = with_part(
        &corpus("WithDrawing.xlsx"),
        "xl/_rels/workbook.xml.rels",
        |r| {
            r.replace(
                "relationships/worksheet\" Target=\"worksheets/sheet2.xml",
                "relationships/chartsheet\" Target=\"worksheets/sheet2.xml",
            )
        },
    );
    let imp = import(&bytes);
    let m = refusal(
        &imp,
        &with_line(
            &imp.text,
            "Sheet2",
            "<picture name=\"그림 1\" anchor=\"C3\" src=\"media/image3.png\"/>",
        ),
    );
    assert!(m.contains("chart sheet"), "{m}");
}

#[test]
fn linked_camera_and_custom_shape_pictures_stay_placeholders() {
    for (edit, what) in [
        ("r:embed=\"rId1\"", "r:link=\"rId1\""),
        (
            "<a:stretch>",
            "<a:extLst><a:ext uri=\"{84589F7E-364E-4C9E-8A38-B11213B215E9}\"><a14:cameraTool xmlns:a14=\"http://schemas.microsoft.com/office/drawing/2010/main\" cellRange=\"Sheet1!$A$1:$B$2\" spid=\"_x0000_s1025\"/></a:ext></a:extLst><a:stretch>",
        ),
        (
            "<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>",
            "<a:custGeom><a:pathLst/></a:custGeom>",
        ),
    ] {
        let bytes = with_part(&corpus("rx_image01.xlsx"), DRAWING, |d| {
            d.replace(edit, what)
        });
        let imp = import(&bytes);
        assert!(picture_lines(&imp.text).is_empty(), "{what}");
        assert_eq!(picture_keeps(&imp.text), 1, "{what}");
        getput(&bytes, &export(&imp, &imp.text)).unwrap();
    }
}

#[test]
fn inserted_rows_above_a_picture_move_it_down() {
    let imp = import(&corpus("rx_table05.xlsx"));
    let line = "<picture name=\"그림 2\" anchor=\"D16:E18\" src=\"media/image1.png\"/>";
    let a = XlsxEngine::apply(
        &with_line(&imp.text, "Sheet1", line),
        &imp.remainder,
        r#"[{"op": "insert_rows", "table": "Table1", "before": 5, "rows": [{"Column1": "a"}, {"Column1": "b"}]}]"#,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        picture_lines(&a.text),
        [
            "<picture name=\"Picture 1\" anchor=\"A4:A5\" src=\"media/image1.png\" alt=\"blue.png\"/>",
            "<picture name=\"그림 2\" anchor=\"D18:E20\" src=\"media/image1.png\"/>",
        ]
    );
    let out = XlsxEngine.export(&a.text, &a.remainder).unwrap();
    let d = part(&parts(&out), DRAWING);
    assert!(d.contains("<a:off x=\"1952625\" y=\"2857500\"/>"), "{d}");
    assert_eq!(picture_lines(&import(&out).text), picture_lines(&a.text));
}
