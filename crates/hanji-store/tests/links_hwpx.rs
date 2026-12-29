use std::collections::BTreeMap;

use hanji_core::edit::edit_in;
use hanji_core::{Capabilities, DocumentModel, Engine, ImportOptions, Remainder};
use hanji_hwpx::HwpxEngine;
use hanji_package::{package, xml};
use hanji_store::{blank, Format};

fn open(pkg: &[u8]) -> (String, Remainder) {
    let i = HwpxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"));
    (i.text, i.remainder)
}

/// A file whose text is `text`.
fn file(text: &str) -> Vec<u8> {
    let (old, rem) = open(&blank::package(Format::Hwpx));
    let new = format!("{}\n{text}\n", old.trim_end());
    let r =
        hanji_core::edit::rewrite_in(&DocumentModel, &rem, &old, &new, Capabilities::FORMATTING)
            .unwrap_or_else(|e| panic!("{e}"));
    HwpxEngine.export(&r.text, &r.remainder).unwrap()
}

fn write(pkg: &[u8], old: &str, new: &str) -> Result<(String, Vec<u8>), String> {
    let (text, rem) = open(pkg);
    let mut r = edit_in(
        &DocumentModel,
        &rem,
        &text,
        old,
        new,
        Capabilities::FORMATTING,
    )
    .map_err(|e| e.to_string())?;
    let direct = HwpxEngine
        .export(&r.text, &r.remainder)
        .map_err(|e| e.to_string())?;
    HwpxEngine::complete(&mut r.new, &mut r.remainder);
    let canon = HwpxEngine::text_of(r.new.clone(), &r.remainder, None);
    let files = BTreeMap::new();
    let out = HwpxEngine
        .export_with_files(&canon, &r.remainder, &files)
        .map_err(|e| e.to_string())?;
    let again = HwpxEngine
        .export_with_files(&r.text, &r.remainder, &files)
        .map_err(|e| e.to_string())?;
    assert_eq!(found(&out), found(&again), "the link is written once");
    assert_eq!(open(&out).0, canon, "PutGet");
    assert_eq!(found(&direct), found(&out));
    Ok((canon, out))
}

/// Each link's words and its command, in the order of the text, with every
/// field closed inside the one it began in.
fn found(pkg: &[u8]) -> Vec<(String, String)> {
    let parts = package::read(pkg).unwrap();
    let doc = xml::parse(package::get(&parts, "Contents/section0.xml").unwrap()).unwrap();
    let mut open: Vec<(String, String, String)> = vec![];
    let mut out = vec![];
    doc.root.walk(&mut |e| {
        if e.is("hp:fieldBegin") {
            let command = e
                .descendants("hp:stringParam")
                .into_iter()
                .find(|p| p.attr("name") == Some("Command"))
                .map(|p| p.text_of(&["hp:stringParam"]))
                .unwrap_or_default();
            open.push((e.get("id").unwrap(), String::new(), command));
        } else if e.is("hp:fieldEnd") {
            let (id, words, command) = open.pop().expect("an end has a begin");
            assert_eq!(e.get("beginIDRef"), Some(id));
            out.push((words, command));
        } else if e.is("hp:t") {
            for f in &mut open {
                f.1.push_str(&e.text_of(&["hp:t"]));
            }
        }
    });
    assert!(open.is_empty());
    out
}

fn pair(words: &str, command: &str) -> (String, String) {
    (words.into(), command.into())
}

#[test]
fn a_new_link_is_a_field_around_its_words() {
    let (text, out) = write(
        &file("오늘 계획을 보세요"),
        "계획을",
        "[**계획**을](https://example.com/a?b=1#c)",
    )
    .unwrap();
    assert!(text.contains("오늘 **계획**을 보세요"), "{text}");
    assert_eq!(
        found(&out),
        [pair("계획을", r"https\://example.com/a\?b=1\#c;1;0;0;")]
    );
}

#[test]
fn links_side_by_side_in_a_new_paragraph_and_in_a_cell() {
    let new = "계획을\n\n[가](https://a.example)[나](mailto:kim@example.com) [다](https://b.example)\n\n| 이름 | 주소 |\n| --- | --- |\n| 라 | [마](https://c.example) |\n\n끝";
    let (_, out) = write(&file("오늘 계획을 보세요"), "계획을", new).unwrap();
    assert_eq!(
        found(&out),
        [
            pair("가", r"https\://a.example;1;0;0;"),
            pair("나", r"mailto\:kim@example.com;2;0;0;"),
            pair("다", r"https\://b.example;1;0;0;"),
            pair("마", r"https\://c.example;1;0;0;"),
        ]
    );
}

#[test]
fn a_link_the_file_has_takes_a_new_address_and_no_second_link() {
    let (_, linked) = write(
        &file("오늘 계획을 보세요"),
        "계획을",
        "[계획을](https://old.example)",
    )
    .unwrap();
    let (_, out) = write(&linked, "계획을", "[계획을](https://new.example)").unwrap();
    assert_eq!(
        found(&out),
        [pair("계획을", r"https\://new.example;1;0;0;")]
    );
    for new in [
        "[계획](https://new.example)을",
        "[계획을 보세요](https://new.example)",
    ] {
        let old = if new.contains("보세요") {
            "계획을 보세요"
        } else {
            "계획을"
        };
        let refused = write(&linked, old, new).unwrap_err();
        assert!(refused.contains("a link the file already has"), "{refused}");
    }
    let (_, two) = write(&linked, "보세요", "[보세요](https://b.example)").unwrap();
    assert_eq!(found(&two).len(), 2);
}
