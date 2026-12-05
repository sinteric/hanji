mod review;

use std::collections::BTreeMap;

use hanji_core::edit::{edit_in, rewrite_in, Reanchored};
use hanji_core::{Capabilities, DocumentModel, Engine, ImportOptions, Kind, Part, Remainder};
use hanji_docx::{DocxEngine, ExportOptions, History, Reviewer};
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

const AUTHOR: &str = "hanji";

/// Exact edits as a tracked export, with Accept All reading back as the
/// untracked export and Reject All as the imported file; the exported and
/// imported documents.
fn tracked(edits: &[(&str, &str)]) -> (String, String) {
    let pkg = corpus("WordWithAttachments.docx");
    let source = document(&package::read(&pkg).unwrap());
    let (text, rem) = open(&pkg);
    let mut h = History::new(&text, &rem).unwrap();
    for (old, new) in edits {
        let e = hanji_core::edit(h.remainder(), h.text(), old, new, CAPS)
            .unwrap_or_else(|e| panic!("{e}"));
        h.push(&e).unwrap();
    }
    let t = h.text().to_string();
    let opts = ExportOptions::tracked(Reviewer::new(AUTHOR, "2026-12-05T00:00:00Z"));
    let out = DocxEngine
        .export_with(&t, h.remainder(), &opts, Some(&h))
        .unwrap();
    assert!(review::count(&out, AUTHOR) > 0);
    let untracked = DocxEngine.export(&t, h.remainder()).unwrap();
    let accepted = review::resolve(&out, AUTHOR, true).unwrap();
    assert_eq!(open(&accepted).0, open(&untracked).0, "accept all");
    let rejected = review::resolve(&out, AUTHOR, false).unwrap();
    assert_eq!(open(&rejected).0, text, "reject all");
    (document(&package::read(&out).unwrap()), source)
}

fn run_of<'a>(doc: &'a str, pict: &str) -> &'a str {
    let at = doc.find(pict).unwrap_or_else(|| panic!("{pict} in {doc}"));
    let a = doc[..at].rfind("<w:r ").unwrap();
    let b = at + doc[at..].find("</w:r>").unwrap() + 6;
    &doc[a..b]
}

fn revision<'a>(doc: &'a str, name: &str) -> Vec<&'a str> {
    let open = format!("<w:{name} ");
    let close = format!("</w:{name}>");
    doc.match_indices(&open)
        .map(|(a, _)| &doc[a..a + doc[a..].find(&close).unwrap() + close.len()])
        .collect()
}

#[test]
fn a_tracked_wordart_edit_deletes_the_object_and_inserts_the_edited_one() {
    let (doc, source) = tracked(&[("My Text Here", "My Text There")]);
    assert!(!doc.contains("HereThere"), "{doc}");
    let original = run_of(&source, wordarts(&source)[0]);
    let dels = revision(&doc, "del");
    let inss = revision(&doc, "ins");
    assert_eq!((dels.len(), inss.len()), (1, 1), "{dels:?} {inss:?}");
    assert!(
        dels[0].ends_with(&format!("{original}</w:del>")),
        "{}",
        dels[0]
    );
    let ins = inss[0];
    assert!(
        doc.contains(&format!("{}{ins}", dels[0])),
        "the insertion follows the deletion"
    );
    let edited = original.replace("string=\"My Text Here\"", "string=\"My Text There\"");
    assert_eq!(
        ins[ins.find("<w:r ").unwrap()..ins.len() - "</w:ins>".len()],
        edited.replace("id=\"_x0000_i1027\"", "id=\"_x0000_i1034\""),
    );
    assert_eq!(doc.matches("id=\"_x0000_i1027\"").count(), 1, "{doc}");
    assert_eq!(wordarts(&doc)[2..], wordarts(&source)[1..]);
}

#[test]
fn an_unchanged_wordart_stays_byte_for_byte_in_a_tracked_export() {
    let (doc, source) = tracked(&[("take in the darkness", "take into the darkness")]);
    let before = wordarts(&source);
    assert_eq!(wordarts(&doc), before);
    for w in before {
        assert_eq!(run_of(&doc, w), run_of(&source, w));
    }
    assert_eq!(revision(&doc, "ins").len(), 1, "{doc}");
}

#[test]
fn a_deleted_wordart_is_a_tracked_deletion_of_its_run() {
    let (doc, source) = tracked(&[("Мой текст здесь {align=center size=10pt}", "<p/>")]);
    let original = run_of(&source, wordarts(&source)[1]);
    let dels = revision(&doc, "del");
    assert!(
        dels.iter()
            .any(|d| d.ends_with(&format!("{original}</w:del>"))),
        "{dels:?}"
    );
    assert!(revision(&doc, "ins").is_empty(), "{doc}");
    assert_eq!(wordarts(&doc), wordarts(&source));
}
