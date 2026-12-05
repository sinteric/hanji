use std::collections::BTreeMap;

use hanji_core::edit::{edit_in, rewrite_in, Reanchored};
use hanji_core::{Capabilities, DocumentModel, Engine, ImportOptions, Kind, Part, Remainder};
use hanji_docx::DocxEngine;
use hanji_package::package;

const CAPS: Capabilities = Capabilities::DOCUMENT;
const STRINGS: [&str; 3] = ["My Text Here", "Мой текст здесь", " шу ерўда"];

fn corpus(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/../../prototype/remainder/corpus/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn open(pkg: &[u8]) -> (String, Remainder) {
    let i = DocxEngine
        .import(pkg, &ImportOptions::default())
        .unwrap_or_else(|e| panic!("{e}"));
    (i.text, i.remainder)
}

fn write(text: &str, rem: &Remainder, old: &str, new: &str) -> (String, Vec<Part>, Vec<String>) {
    finish(edit_in(&DocumentModel, rem, text, old, new, CAPS).unwrap())
}

fn finish(mut r: Reanchored) -> (String, Vec<Part>, Vec<String>) {
    assert!(r.report.refused.is_empty(), "{:?}", r.report);
    let removed = r
        .report
        .removed
        .iter()
        .filter(|x| x.1 == Kind::Wrap)
        .map(|x| x.2.clone())
        .collect();
    DocxEngine::complete(&mut r.new, &mut r.remainder);
    let canon = DocxEngine::text_of(r.new.clone(), &r.remainder, None);
    let out = DocxEngine
        .export_with_files(&canon, &r.remainder, &BTreeMap::new())
        .unwrap();
    let (back, _) = open(&out);
    assert_eq!(back, canon, "PutGet");
    (canon, package::read(&out).unwrap(), removed)
}

fn document(parts: &[Part]) -> String {
    String::from_utf8(package::get(parts, "word/document.xml").unwrap().to_vec()).unwrap()
}

fn wordarts(doc: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut rest = doc;
    while let Some(a) = rest.find("<w:pict>") {
        let b = a + rest[a..].find("</w:pict>").unwrap() + 9;
        if rest[a..b].contains("string=") {
            out.push(&rest[a..b]);
        }
        rest = &rest[b..];
    }
    out
}

#[test]
fn the_corpus_wordart_shows_as_text() {
    let (text, _) = open(&corpus("WordWithAttachments.docx"));
    for s in STRINGS {
        assert!(text.contains(s), "{s:?} in {text}");
    }
    assert_eq!(text.matches("summary=\"vml shape\"").count(), 1, "{text}");
    let canvas = text.lines().find(|l| l.contains("vml shape")).unwrap();
    assert!(canvas.contains("Hyperlink"), "{canvas}");
}

#[test]
fn an_unchanged_wordart_is_kept_byte_for_byte() {
    let pkg = corpus("WordWithAttachments.docx");
    let source = document(&package::read(&pkg).unwrap());
    let (text, rem) = open(&pkg);
    let r = rewrite_in(&DocumentModel, &rem, &text, &text, CAPS).unwrap();
    let (_, parts, _) = finish(r);
    let doc = document(&parts);
    assert_eq!(wordarts(&doc), wordarts(&source));
    assert_eq!(wordarts(&doc).len(), 3);
}

#[test]
fn editing_wordart_writes_the_escaped_string_only() {
    let pkg = corpus("WordWithAttachments.docx");
    let source = document(&package::read(&pkg).unwrap());
    let (text, rem) = open(&pkg);
    let (back, parts, removed) = write(&text, &rem, "My Text Here", "새 문구 & \\<test>");
    assert!(
        back.contains("\n새 문구 & \\<test> {align=center"),
        "{back}"
    );
    let doc = document(&parts);
    assert!(removed.is_empty(), "{removed:?}");
    let (before, after) = (wordarts(&source), wordarts(&doc));
    assert_eq!(after.len(), 3);
    assert_eq!(
        after[0],
        before[0].replace(
            "string=\"My Text Here\"",
            "string=\"새 문구 &amp; &lt;test>\""
        )
    );
    assert_eq!(after[1..], before[1..]);
    let (reopened, _) = open(&package::write(&parts).unwrap());
    assert!(!reopened.contains("My Text Here"), "{reopened}");
    assert_eq!(reopened, back);
}

#[test]
fn the_leading_space_of_a_wordart_round_trips() {
    let pkg = corpus("WordWithAttachments.docx");
    let (text, rem) = open(&pkg);
    assert!(text.contains("\n шу ерўда {align=center"), "{text}");
    let (back, parts, _) = write(&text, &rem, "шу ерўда", "шу ЕРўда");
    assert!(back.contains("\n шу ЕРўда {align=center"), "{back}");
    let doc = document(&parts);
    assert!(wordarts(&doc)[2].contains("string=\" шу ЕРўда\""));
}

#[test]
fn deleting_all_of_a_wordart_removes_it_and_reports_it() {
    let pkg = corpus("WordWithAttachments.docx");
    let (text, rem) = open(&pkg);
    let (_, parts, removed) = write(
        &text,
        &rem,
        "Мой текст здесь {align=center size=10pt}",
        "<p/>",
    );
    assert!(
        removed.iter().any(|x| x.contains("all of its text")),
        "{removed:?}"
    );
    let doc = document(&parts);
    assert_eq!(wordarts(&doc).len(), 2);
    assert!(!doc.contains("Мой текст здесь"));
}
