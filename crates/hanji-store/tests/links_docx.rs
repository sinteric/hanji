use std::collections::BTreeMap;

use hanji_core::edit::{edit_in, Reanchored};
use hanji_core::{Capabilities, DocumentModel, Engine, ImportOptions, Part, Remainder};
use hanji_docx::{links, DocxEngine, ExportOptions, History, Reviewer};
use hanji_package::package;
use hanji_store::{blank, Code, Format, MemStorage, TextEdit, Workspace};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

fn open(pkg: &[u8]) -> (String, Remainder) {
    let i = DocxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"));
    (i.text, i.remainder)
}

fn file(body: &str, rels: &[(&str, &str)]) -> Vec<u8> {
    let mut parts = package::read(&blank::package(Format::Docx)).unwrap();
    for p in &mut parts {
        if p.name == "word/document.xml" {
            p.data = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="{W}" xmlns:r="{R}"><w:body>{body}</w:body></w:document>"#
            )
            .into_bytes();
        } else if p.name == "word/_rels/document.xml.rels" {
            let more: String = rels
                .iter()
                .map(|(id, to)| {
                    format!(
                        r#"<Relationship Id="{id}" Type="{R}/hyperlink" Target="{to}" TargetMode="External"/>"#
                    )
                })
                .collect();
            let s = String::from_utf8(p.data.clone()).unwrap();
            p.data = s
                .replace("</Relationships>", &format!("{more}</Relationships>"))
                .into_bytes();
        }
    }
    package::write(&parts).unwrap()
}

fn edited(text: &str, rem: &Remainder, old: &str, new: &str) -> Reanchored {
    edit_in(&DocumentModel, rem, text, old, new, Capabilities::DOCUMENT)
        .unwrap_or_else(|e| panic!("{e}"))
}

/// The edit written, read back as the text it stores, and written once more
/// from the text that still has the link.
fn write(pkg: &[u8], old: &str, new: &str) -> Result<(String, Remainder, String), String> {
    let (text, rem) = open(pkg);
    let mut r = edited(&text, &rem, old, new);
    let direct = DocxEngine
        .export(&r.text, &r.remainder)
        .map_err(|e| e.to_string())?;
    DocxEngine::complete(&mut r.new, &mut r.remainder);
    let canon = DocxEngine::text_of(r.new.clone(), &r.remainder, None);
    let files = BTreeMap::new();
    let out = DocxEngine
        .export_with_files(&canon, &r.remainder, &files)
        .map_err(|e| e.to_string())?;
    let again = DocxEngine
        .export_with_files(&r.text, &r.remainder, &files)
        .map_err(|e| e.to_string())?;
    assert!(out == again, "the link is written once");
    let (back, read) = open(&out);
    assert_eq!(back, canon, "PutGet");
    assert_eq!(open(&direct).0, canon);
    assert_eq!(links(&read), links(&r.remainder));
    Ok((canon, read, document(&package::read(&out).unwrap())))
}

fn document(parts: &[Part]) -> String {
    String::from_utf8(package::get(parts, "word/document.xml").unwrap().to_vec()).unwrap()
}

fn found(rem: &Remainder) -> Vec<(usize, usize, Option<String>)> {
    links(rem)
        .into_iter()
        .map(|l| (l.start, l.end, l.address))
        .collect()
}

fn to(s: &str) -> Option<String> {
    Some(s.into())
}

const PLAIN: &str = "<w:p><w:r><w:t>see the plan today</w:t></w:r></w:p>";

#[test]
fn a_new_link_is_a_hyperlink_around_its_words() {
    let (text, rem, doc) = write(
        &file(PLAIN, &[]),
        "the plan",
        "[the **plan**](https://example.com/a?b=1&c=2#d)",
    )
    .unwrap();
    assert!(text.contains("see the **plan** today"), "{text}");
    assert_eq!(
        found(&rem),
        [(4, 12, to("https://example.com/a?b=1&c=2#d"))]
    );
    assert_eq!(doc.matches("<w:hyperlink ").count(), 1);
}

#[test]
fn links_side_by_side_and_in_a_cell_and_to_one_address() {
    let (_, rem, _) = write(
        &file(PLAIN, &[]),
        "the plan today",
        "[the](https://a.example)[ plan](mailto:kim@example.com) [today](https://a.example)",
    )
    .unwrap();
    assert_eq!(
        found(&rem),
        [
            (4, 7, to("https://a.example")),
            (7, 12, to("mailto:kim@example.com")),
            (13, 18, to("https://a.example")),
        ]
    );
    let rels = hanji_package::opc::rels_of(&rem.parts, "word/document.xml");
    assert_eq!(rels.iter().filter(|r| r.external).count(), 2);

    let table =
        "see the plan today\n\n| 이름 | 주소 |\n| --- | --- |\n| 가 | [나](https://b.example) |";
    let (_, rem, _) = write(&file(PLAIN, &[]), "see the plan today", table).unwrap();
    assert_eq!(found(&rem), [(0, 1, to("https://b.example"))]);
    assert_eq!(links(&rem)[0].path.len(), 4);
}

const LINKED: &str = r#"<w:p><w:r><w:t xml:space="preserve">see </w:t></w:r><w:hyperlink r:id="rId90"><w:r><w:t>the plan</w:t></w:r></w:hyperlink><w:r><w:t xml:space="preserve"> today</w:t></w:r></w:p>"#;

#[test]
fn a_link_the_file_has_takes_a_new_address_and_no_second_link() {
    let pkg = file(LINKED, &[("rId90", "https://old.example")]);
    let (_, rem, doc) = write(&pkg, "the plan", "[the plan](https://new.example)").unwrap();
    assert_eq!(found(&rem), [(4, 12, to("https://new.example"))]);
    assert_eq!(doc.matches("<w:hyperlink ").count(), 1);
    let refused = write(&pkg, "the plan", "[the](https://new.example) plan").unwrap_err();
    assert!(refused.contains("a link the file already has"), "{refused}");
}

#[test]
fn a_link_goes_inside_a_control_and_never_cuts_one() {
    let body = r#"<w:p><w:r><w:t xml:space="preserve">see </w:t></w:r><w:smartTag w:uri="u" w:element="e"><w:r><w:t>the plan</w:t></w:r></w:smartTag><w:r><w:t xml:space="preserve"> today</w:t></w:r></w:p>"#;
    let pkg = file(body, &[]);
    for (old, new) in [
        ("the plan", "[the plan](https://a.example)"),
        ("the plan", "the [plan](https://a.example)"),
    ] {
        let (_, rem, doc) = write(&pkg, old, new).unwrap();
        assert_eq!(found(&rem).len(), 1);
        assert!(doc.find("<w:smartTag").unwrap() < doc.find("<w:hyperlink").unwrap());
        assert!(doc.find("</w:hyperlink>").unwrap() < doc.find("</w:smartTag>").unwrap());
    }
    let refused = write(&pkg, "see the plan", "[see the](https://a.example) plan").unwrap_err();
    assert!(refused.contains("starts or ends inside"), "{refused}");
}

#[test]
fn only_web_and_mail_addresses_are_written() {
    let (text, rem) = open(&file(PLAIN, &[]));
    for bad in [
        "file:///C:/run.exe",
        "javascript:alert(1)",
        "plan.docx",
        "https://",
    ] {
        let new = format!("[the plan]({bad})");
        let r = edit_in(
            &DocumentModel,
            &rem,
            &text,
            "the plan",
            &new,
            Capabilities::DOCUMENT,
        );
        assert!(r.is_err(), "{bad}");
    }
}

#[test]
fn a_new_link_is_not_a_tracked_change() {
    let (text, rem) = open(&file(PLAIN, &[]));
    let mut h = History::new(&text, &rem).unwrap();
    let r = edited(&text, &rem, "the plan", "[the plan](https://a.example)");
    let e = h.push(&r).unwrap_err().to_string();
    assert!(e.contains("no tracked form"), "{e}");
    let opts = ExportOptions::tracked(Reviewer::new("a", "2026-01-01T00:00:00Z"));
    DocxEngine
        .export_with(&text, &rem, &opts, Some(&h))
        .unwrap();
}

#[test]
fn a_store_exports_a_new_link_and_refuses_to_track_it() {
    let mut ws = Workspace::new(MemStorage::new());
    let o = ws.open_bytes("a.docx", &file(PLAIN, &[]), None).unwrap();
    let edits = [TextEdit::new("the plan", "[the plan](https://a.example)")];
    let c = ws.edit(&o.doc_id, o.revision, &edits).unwrap();
    assert!(!c.unchanged);
    assert_eq!(c.notices[0].location, "the plan");
    assert!(c.notices[0].detail.contains("https://a.example"));
    let plain = hanji_store::ExportOptions::new(true, false);
    let (_, bytes) = ws.export_bytes(&o.doc_id, None, &plain).unwrap();
    assert_eq!(found(&open(&bytes).1), [(4, 12, to("https://a.example"))]);
    let e = ws
        .export_bytes(&o.doc_id, None, &plain.with_tracked_changes())
        .unwrap_err();
    assert_eq!(e.code, Code::Unsupported);
    assert!(e.message.contains("no tracked form"), "{}", e.message);
}
