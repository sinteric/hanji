use std::path::PathBuf;

use hanji_core::{edit, Capabilities, Engine, EngineError, ImportOptions, Part, Reanchored};
use hanji_docx::{package, DocxEngine, ExportOptions, History, Reviewer};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const M: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";
const CAPS: Capabilities = Capabilities::DOCUMENT;

const STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8"?><w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/></w:style><w:style w:type="table" w:default="1" w:styleId="TableNormal"><w:name w:val="Normal Table"/></w:style></w:styles>"#;

const FONT: &str = r#"<w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/></w:rPr>"#;
const CTRL: &str = r#"<m:ctrlPr><w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/><w:i/></w:rPr></m:ctrlPr>"#;

fn part(name: &str, data: &str) -> Part {
    Part {
        name: name.into(),
        data: data.as_bytes().to_vec(),
        dos_time: 0x5b21_0000,
        external_attr: 0,
        deflate: true,
    }
}

fn package_of(root: &str, body: &str) -> Vec<u8> {
    let doc = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>{root}<w:body>{body}<w:sectPr/></w:body></w:document>"#
    );
    package::write(&[
        part(
            "[Content_Types].xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#,
        ),
        part("word/document.xml", &doc),
        part("word/styles.xml", STYLES),
    ])
    .unwrap()
}

fn docx(body: &str) -> Vec<u8> {
    package_of(
        &format!(r#"<w:document xmlns:w="{W}" xmlns:m="{M}">"#),
        body,
    )
}

fn plain_docx(body: &str) -> Vec<u8> {
    package_of(&format!(r#"<w:document xmlns:w="{W}">"#), body)
}

fn p(text: &str) -> String {
    format!("<w:p><w:r><w:t xml:space=\"preserve\">{text}</w:t></w:r></w:p>")
}

fn run(text: &str) -> String {
    format!("<w:r><w:t xml:space=\"preserve\">{text}</w:t></w:r>")
}

fn mr(t: &str) -> String {
    format!("<m:r>{FONT}<m:t>{t}</m:t></m:r>")
}

fn frac(num: &str, den: &str) -> String {
    format!(
        "<m:f><m:fPr>{CTRL}</m:fPr><m:num>{}</m:num><m:den>{}</m:den></m:f>",
        mr(num),
        mr(den)
    )
}

fn sup(base: &str, s: &str) -> String {
    format!(
        "<m:sSup><m:sSupPr>{CTRL}</m:sSupPr><m:e>{}</m:e><m:sup>{}</m:sup></m:sSup>",
        mr(base),
        mr(s)
    )
}

fn display(inner: &str) -> String {
    format!("<w:p><m:oMathPara><m:oMath>{inner}</m:oMath></m:oMathPara></w:p>")
}

fn inline(before: &str, inner: &str, after: &str) -> String {
    format!(
        "<w:p>{}<m:oMath>{inner}</m:oMath>{}</w:p>",
        run(before),
        run(after)
    )
}

fn doc_xml(pkg: &[u8]) -> String {
    String::from_utf8(
        package::get(&package::read(pkg).unwrap(), "word/document.xml")
            .unwrap()
            .to_vec(),
    )
    .unwrap()
}

fn import(pkg: &[u8]) -> (String, hanji_core::Remainder) {
    let imp = DocxEngine.import(pkg, &ImportOptions::default()).unwrap();
    (imp.text, imp.remainder)
}

fn stored(r: Reanchored) -> (String, hanji_core::Remainder, bool) {
    let mut blocks = r.new.clone();
    let mut rem = r.remainder.clone();
    DocxEngine::complete(&mut blocks, &mut rem);
    let canon = DocxEngine::text_of(blocks, &rem, None);
    let changed = canon != r.text;
    (canon, rem, changed)
}

fn edited(pkg: &[u8], old: &str, new: &str) -> (String, hanji_core::Remainder) {
    let (text, rem) = import(pkg);
    let r = edit(&rem, &text, old, new, CAPS).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        r.report.refused.is_empty(),
        "{old} → {new}: {:?}",
        r.report.refused
    );
    let (t, rem, _) = stored(r);
    (t, rem)
}

fn exported(pkg: &[u8], old: &str, new: &str) -> (String, Vec<u8>) {
    let (t, rem) = edited(pkg, old, new);
    let out = DocxEngine
        .export(&t, &rem)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(import(&out).0, t, "{old} → {new}: PutGet");
    (t, out)
}

fn refused(pkg: &[u8], old: &str, new: &str) -> String {
    let (text, rem) = import(pkg);
    let r = edit(&rem, &text, old, new, CAPS).unwrap_or_else(|e| panic!("{e}"));
    match DocxEngine.export(&r.text, &r.remainder) {
        Err(EngineError::Refused(m)) => m,
        other => panic!("{new}: not refused: {:?}", other.map(|_| ())),
    }
}

fn both() -> Vec<u8> {
    docx(&format!(
        "{}{}{}",
        p("근의 공식"),
        display(&frac("3", "4")),
        inline("넓이는 ", &sup("r", "2"), " 이다.")
    ))
}

#[test]
fn a_word_equation_reads_as_latex_display_alone_and_inline_in_text() {
    let (text, _) = import(&both());
    assert!(
        text.ends_with("\n\n근의 공식\n\n$\\frac{3}{4}$\n\n넓이는 $r^2$ 이다.\n"),
        "{text}"
    );
}

#[test]
fn an_unchanged_equation_exports_byte_identical() {
    let pkg = both();
    let (text, rem) = import(&pkg);
    let out = DocxEngine.export(&text, &rem).unwrap();
    assert_eq!(doc_xml(&out), doc_xml(&pkg));
    assert_eq!(import(&out).0, text);
}

#[test]
fn an_equation_whose_spacing_alone_changed_keeps_its_bytes() {
    let pkg = both();
    let (_, out) = exported(&pkg, "$r^2$", "$r ^ 2$");
    assert_eq!(doc_xml(&out), doc_xml(&pkg));
}

#[test]
fn editing_a_term_rewrites_the_omml_with_the_equations_own_properties() {
    let pkg = both();
    let (t, out) = exported(&pkg, "\\frac{3}{4}", "\\frac{3}{5}");
    assert!(t.contains("$\\frac{3}{5}$"), "{t}");
    let x = doc_xml(&out);
    let want = format!(
        "<w:p><m:oMathPara><m:oMath><m:f><m:fPr>{CTRL}</m:fPr><m:num>{}</m:num><m:den>{}</m:den></m:f></m:oMath></m:oMathPara></w:p>",
        mr("3"),
        mr("5")
    );
    assert!(x.contains(&want), "{x}");
}

#[test]
fn a_new_inline_equation_splits_the_run_and_declares_the_namespace() {
    let pkg = plain_docx(&p("넓이는 r 이다."));
    let (_, out) = exported(&pkg, "넓이는 r 이다.", "넓이는 $\\pi r^2$ 이다.");
    let x = doc_xml(&out);
    assert!(x.contains(&format!("xmlns:m=\"{M}\"")), "{x}");
    let want = format!(
        "<w:r><w:t xml:space=\"preserve\">넓이는 </w:t></w:r><m:oMath>{}{}</m:oMath><w:r><w:t xml:space=\"preserve\"> 이다.</w:t></w:r>",
        mr("π"),
        sup("r", "2")
    );
    assert!(x.contains(&want), "{x}");
}

#[test]
fn a_new_display_equation_is_an_omathpara_without_properties() {
    let pkg = docx(&p("합은 다음과 같다."));
    let (t, out) = exported(
        &pkg,
        "합은 다음과 같다.",
        "합은 다음과 같다.\n\n$\\sum_{i=1}^{n} x_i^2$",
    );
    assert!(t.contains("\n$\\sum_{i=1}^{n}x_i^2$"), "{t}");
    let x = doc_xml(&out);
    assert!(
        x.contains("<w:p><m:oMathPara><m:oMath><m:nary><m:naryPr><m:chr m:val=\"∑\"/>"),
        "{x}"
    );
    assert!(!x.contains("oMathParaPr"), "{x}");
}

#[test]
fn moving_an_equation_into_its_own_paragraph_makes_it_display() {
    let pkg = both();
    let (_, out) = exported(&pkg, "넓이는 $r^2$ 이다.", "넓이는 다음과 같다.\n\n$r^2$");
    let x = doc_xml(&out);
    assert!(
        x.contains(&format!(
            "<w:p><m:oMathPara><m:oMath>{}</m:oMath></m:oMathPara></w:p>",
            sup("r", "2")
        )),
        "{x}"
    );
}

#[test]
fn moving_a_display_equation_into_a_sentence_makes_it_inline() {
    let pkg = both();
    let (_, out) = exported(
        &pkg,
        "근의 공식\n\n$\\frac{3}{4}$",
        "근의 공식은 $\\frac{3}{4}$ 이다.",
    );
    let x = doc_xml(&out);
    assert!(
        !x.contains(&format!("<m:oMathPara><m:oMath>{}", frac("3", "4"))),
        "{x}"
    );
    assert!(
        x.contains(&format!("<m:oMath>{}</m:oMath>", frac("3", "4"))),
        "{x}"
    );
}

#[test]
fn an_inline_equation_left_alone_becomes_display() {
    let pkg = both();
    let (_, out) = exported(&pkg, "넓이는 $r^2$ 이다.", "$r^2$");
    let x = doc_xml(&out);
    assert!(
        x.contains(&format!(
            "<w:p><m:oMathPara><m:oMath>{}</m:oMath></m:oMathPara></w:p>",
            sup("r", "2")
        )),
        "{x}"
    );
}

#[test]
fn deleting_an_equation_removes_its_omml() {
    let pkg = both();
    let (t, out) = exported(&pkg, "넓이는 $r^2$ 이다.", "넓이는 크다.");
    assert!(!t.contains("r^2"), "{t}");
    let x = doc_xml(&out);
    assert!(!x.contains("<m:sSup>"), "{x}");
    let (t, out) = exported(&pkg, "근의 공식\n\n$\\frac{3}{4}$\n\n", "근의 공식\n\n");
    assert!(!t.contains("frac"), "{t}");
    let x = doc_xml(&out);
    assert!(!x.contains("oMathPara") && !x.contains("<m:f>"), "{x}");
}

#[test]
fn a_write_in_another_spelling_is_canonicalized_and_converges() {
    let pkg = both();
    let (text, rem) = import(&pkg);
    let r = edit(&rem, &text, "$r^2$", "$\\pi r^{2}$", CAPS).unwrap();
    let (t, rem, changed) = stored(r);
    assert!(changed);
    assert!(t.contains("$\\pi r^2$"), "{t}");
    let out = DocxEngine.export(&t, &rem).unwrap();
    assert_eq!(import(&out).0, t);
    let r = edit(&rem, &t, "근의 공식", "근의 공식들", CAPS).unwrap();
    let (again, _, changed) = stored(r);
    assert!(!changed, "{again}");
    assert!(again.contains("$\\pi r^2$"), "{again}");
}

#[test]
fn equations_outside_the_subset_stay_placeholders_and_export_unchanged() {
    let cases = docx(&format!(
        "{}<w:p>{}<m:oMathPara><m:oMath>{}</m:oMath></m:oMathPara></w:p>",
        display("<m:eqArr><m:e><m:r><m:t>a=1</m:t></m:r></m:e><m:e><m:r><m:t>b=2</m:t></m:r></m:e></m:eqArr>"),
        run("앞"),
        mr("x")
    ));
    let (text, rem) = import(&cases);
    assert_eq!(text.matches("kind=\"math\"").count(), 2, "{text}");
    assert!(!text.contains('$'), "{text}");
    let out = DocxEngine.export(&text, &rem).unwrap();
    assert_eq!(doc_xml(&out), doc_xml(&cases));
}

#[test]
fn latex_outside_the_subset_is_refused_with_the_command_named() {
    let pkg = both();
    for (new, needle) in [
        ("$\\color{red}{r}$", "\\color"),
        ("$\\begin{cases}a\\end{cases}$", "cases"),
        ("$\\tag{1}$", "\\tag"),
        ("<math>r$2</math>", "\"$\""),
        ("$\\frac{a}{b$", "not closed"),
        ("$(a$", "not closed"),
        ("<math>\\,</math>", "empty"),
        ("$√x$", "not LaTeX"),
    ] {
        let m = refused(&pkg, "$r^2$", new);
        assert!(m.contains(needle), "{new}: {m}");
        assert!(m.contains("cannot be written to Word"), "{new}: {m}");
    }
}

#[test]
fn display_math_with_two_dollars_is_refused_by_the_text() {
    let (text, rem) = import(&both());
    let e = edit(&rem, &text, "$r^2$", "$$r^2$$", CAPS);
    assert!(e.is_err());
}

#[test]
fn a_document_binding_m_elsewhere_refuses_a_new_equation() {
    let pkg = package_of(
        &format!(r#"<w:document xmlns:w="{W}" xmlns:m="urn:other">"#),
        &p("가"),
    );
    let (text, rem) = import(&pkg);
    let r = edit(&rem, &text, "가", "가 $x$", CAPS).unwrap();
    match DocxEngine.export(&r.text, &r.remainder) {
        Err(EngineError::Refused(m)) => assert!(m.contains("prefix m:"), "{m}"),
        other => panic!("{:?}", other.map(|_| ())),
    }
}

fn tracked() -> ExportOptions {
    ExportOptions::tracked(Reviewer::new("hanji", "2026-12-05T00:00:00Z"))
}

#[test]
fn tracked_changes_keep_an_untouched_equation_and_refuse_an_edited_one() {
    let pkg = both();
    let (text, rem) = import(&pkg);
    let r = edit(&rem, &text, "근의 공식", "근의 공식은", CAPS).unwrap();
    let mut h = History::new(&text, &rem).unwrap();
    h.push(&r).unwrap();
    let out = DocxEngine
        .export_with(&r.text, &r.remainder, &tracked(), Some(&h))
        .unwrap();
    let x = doc_xml(&out);
    assert!(x.contains(&display(&frac("3", "4"))), "{x}");
    assert!(
        x.contains(&format!("<m:oMath>{}</m:oMath>", sup("r", "2"))),
        "{x}"
    );

    let r = edit(&rem, &text, "$r^2$", "$r^3$", CAPS).unwrap();
    let mut h = History::new(&text, &rem).unwrap();
    let m = match h.push(&r) {
        Err(EngineError::Refused(m)) => m,
        Ok(()) => match DocxEngine.export_with(&r.text, &r.remainder, &tracked(), Some(&h)) {
            Err(EngineError::Refused(m)) => m,
            other => panic!("{:?}", other.map(|_| ())),
        },
        Err(e) => panic!("{e}"),
    };
    assert!(
        m.contains("equation") && m.contains("without tracked"),
        "{m}"
    );
}

fn corpus_file(stem: &str) -> Vec<u8> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../prototype/remainder/corpus")
        .join(format!("{stem}.docx"));
    std::fs::read(root).unwrap()
}

#[test]
fn the_corpus_equations_are_latex() {
    for (stem, latex) in [
        (
            "loadAndSave",
            "\n$(x+a)^n=\\sum_{k=0}^{n}\\binom{n}{k}x^ka^{n-k}$\n",
        ),
        ("testWORD_2006ml", "\n$\\frac{3}{4}$\n"),
    ] {
        let pkg = corpus_file(stem);
        let (text, rem) = import(&pkg);
        assert!(text.contains(latex), "{stem}: {text}");
        assert!(!text.contains("kind=\"math\""), "{stem}");
        let out = DocxEngine.export(&text, &rem).unwrap();
        assert_eq!(import(&out).0, text, "{stem}");
    }
}

#[test]
fn a_corpus_equation_edit_keeps_its_fonts() {
    let pkg = corpus_file("loadAndSave");
    let (_, out) = exported(&pkg, "a^{n-k}", "a^{n-k+1}");
    let x = doc_xml(&out);
    assert!(x.contains("<m:t>n-k+1</m:t>"), "{x}");
    assert!(x.contains("<m:chr m:val=\"∑\"/>"));
    assert!(!x.contains("<w:i/></w:rPr></m:ctrlPr>"), "{x}");
    assert!(x.contains("<m:ctrlPr><w:rPr><w:rFonts w:ascii=\"Cambria Math\" w:hAnsi=\"Cambria Math\"/></w:rPr></m:ctrlPr>"));
}

#[test]
fn a_bare_equation_alone_in_its_paragraph_is_display_and_keeps_its_bytes() {
    let pkg = docx(&format!(
        "<w:p><m:oMath>{}</m:oMath></w:p>{}",
        sup("e", "x"),
        p("끝")
    ));
    let (text, rem) = import(&pkg);
    assert!(text.contains("\n$e^x$\n"), "{text}");
    let out = DocxEngine.export(&text, &rem).unwrap();
    assert_eq!(doc_xml(&out), doc_xml(&pkg));
    let (_, out) = exported(&pkg, "$e^x$", "$e^y$");
    assert!(doc_xml(&out).contains("<w:p><m:oMathPara><m:oMath>"));
}

#[test]
fn an_equation_beside_an_empty_run_is_still_alone() {
    let rpr = "<w:r><w:rPr><w:lang w:val=\"ko-KR\"/></w:rPr></w:r>";
    let pkg = docx(&format!(
        "<w:p><m:oMathPara><m:oMath>{}</m:oMath></m:oMathPara>{rpr}</w:p><w:p><m:oMath>{}</m:oMath>{rpr}</w:p>",
        frac("1", "2"),
        sup("e", "x")
    ));
    let (text, rem) = import(&pkg);
    assert!(text.contains("\n$\\frac{1}{2}$\n\n$e^x$\n"), "{text}");
    let out = DocxEngine.export(&text, &rem).unwrap();
    assert_eq!(doc_xml(&out), doc_xml(&pkg));
}

#[test]
fn an_equation_in_a_table_cell_reads_and_edits() {
    let cell = |inner: &str| {
        format!("<w:tc><w:tcPr><w:tcW w:w=\"0\" w:type=\"auto\"/></w:tcPr>{inner}</w:tc>")
    };
    let tbl = format!(
        "<w:tbl><w:tblPr><w:tblW w:w=\"0\" w:type=\"auto\"/></w:tblPr><w:tblGrid><w:gridCol/><w:gridCol/></w:tblGrid><w:tr>{}{}</w:tr><w:tr>{}{}</w:tr></w:tbl>",
        cell(&p("식")),
        cell(&p("값")),
        cell(&display(&frac("1", "2"))),
        cell(&p("0.5"))
    );
    let pkg = docx(&tbl);
    let (text, rem) = import(&pkg);
    assert!(text.contains("| $\\frac{1}{2}$ | 0.5 |"), "{text}");
    let out = DocxEngine.export(&text, &rem).unwrap();
    assert_eq!(doc_xml(&out), doc_xml(&pkg));
    let (_, out) = exported(&pkg, "$\\frac{1}{2}$ | 0.5", "$\\frac{1}{4}$ | 0.25");
    assert!(doc_xml(&out).contains(&display(&frac("1", "4"))));
}

#[test]
fn an_equation_takes_no_bold_or_italic() {
    let pkg = docx(&p("가 나 다"));
    let (t, _) = exported(&pkg, "가 나 다", "**가 $x^2$ 다**");
    assert!(t.contains("**가** $x^2$ **다**"), "{t}");
}

#[test]
fn an_equation_inside_a_text_box_is_refused() {
    let inner = "<w:p><w:r><w:t>Hello world</w:t></w:r></w:p>";
    let tb = format!(
        r#"<mc:AlternateContent><mc:Choice Requires="wps"><w:drawing><wp:inline><wp:docPr id="1" name="Text Box 1"/><a:graphic><a:graphicData><wps:wsp><wps:txbx><w:txbxContent>{inner}</w:txbxContent></wps:txbx></wps:wsp></a:graphicData></a:graphic></wp:inline></w:drawing></mc:Choice><mc:Fallback><w:pict><v:shape id="tb1"><v:textbox><w:txbxContent>{inner}</w:txbxContent></v:textbox></v:shape></w:pict></mc:Fallback></mc:AlternateContent>"#
    );
    let pkg = docx(&format!(
        "<w:p>{}<w:r>{tb}</w:r>{}</w:p>",
        run("before "),
        run(" after")
    ));
    let m = refused(&pkg, "Hello world", "Hello $x$ world");
    assert!(m.contains("text box"), "{m}");
}
