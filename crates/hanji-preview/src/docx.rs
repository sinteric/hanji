//! Experimental DOCX pages through the shared layout, font and output pipeline.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use hanji_package::{package, xml};
use oxml_layout::{FontFile, FontId};

use crate::fonts::{FontResolver, Fonts, Metrics, Script, Source};
use crate::{
    finish_preview_with_limits, sfnt, FaceInfo, FontOptions, FontsReport, ImageLimits, Preview,
};

/// DOCX preview with caller font bytes and deterministic bundled fallbacks.
/// Layout uses the accepted revision view. No document is edited or saved.
pub fn render_with_fonts(bytes: &[u8], options: &FontOptions) -> Result<Preview, String> {
    render_with_fonts_and_limits(bytes, options, ImageLimits::default())
}

/// Portable DOCX preview with configurable embedded-image decoded-byte budgets.
pub fn render_with_fonts_and_limits(
    bytes: &[u8],
    options: &FontOptions,
    limits: ImageLimits,
) -> Result<Preview, String> {
    limits.validate()?;
    let document = open_document(bytes)?;
    let embedded = embedded_fonts(&document);
    let fonts = Fonts::from_options(options, &embedded)?;
    finish_preview_with_limits(build(&document, bytes, &fonts)?, limits)
}

/// The DOCX layout for [`crate::page::Layout`]: the same fonts and layout as
/// [`render_with_fonts_and_limits`], prepared for the display list.
pub(crate) fn layout(
    bytes: &[u8],
    options: &FontOptions,
    limits: ImageLimits,
) -> Result<Preview, String> {
    limits.validate()?;
    let document = open_document(bytes)?;
    let embedded = embedded_fonts(&document);
    let fonts = Fonts::from_options(options, &embedded)?;
    crate::finish_layout(build(&document, bytes, &fonts)?, limits)
}

/// DOCX preview using the optional native font-directory/system adapter.
#[cfg(all(feature = "host-fonts", not(target_family = "wasm")))]
pub fn render_native(bytes: &[u8], options: &crate::Options) -> Result<Preview, String> {
    render_native_with_limits(bytes, options, ImageLimits::default())
}

/// Native DOCX preview with configurable embedded-image decoded-byte budgets.
#[cfg(all(feature = "host-fonts", not(target_family = "wasm")))]
pub fn render_native_with_limits(
    bytes: &[u8],
    options: &crate::Options,
    limits: ImageLimits,
) -> Result<Preview, String> {
    limits.validate()?;
    let document = open_document(bytes)?;
    let embedded = embedded_fonts(&document);
    let fonts = Fonts::load(&options.font_dirs, &embedded, options.system_fonts);
    finish_preview_with_limits(build(&document, bytes, &fonts)?, limits)
}

/// Load a DOCX for layout, preview or page count.
///
/// A vertical (tbRl) body keeps its written margin band, as in Word 16.114
/// and rdocx's default. Hanji no longer turns on the fork's opt-in
/// header/footer clearance reservation.
fn open_document(bytes: &[u8]) -> Result<rdocx::Document, String> {
    rdocx::Document::from_bytes(bytes).map_err(|e| format!("rdocx cannot open the document: {e}"))
}

fn embedded_fonts(document: &rdocx::Document) -> Vec<FontFile> {
    document
        .fonts()
        .into_iter()
        .flat_map(|font| {
            font.embedded_fonts
                .into_iter()
                .filter(|f| !f.data.is_empty())
                .map(move |f| FontFile {
                    family: font.name.clone(),
                    data: f.data.into(),
                })
        })
        .collect()
}

struct RequestedFonts {
    families: BTreeMap<String, Script>,
    chars: BTreeSet<char>,
    symbol_bullet: bool,
}

fn attr(element: &xml::Element, name: &str) -> Option<String> {
    element
        .attrs
        .iter()
        .find(|(n, _)| xml::local_name(n) == name)
        .map(|(_, v)| xml::unescape(v))
}

fn child<'a>(element: &'a xml::Element, name: &str) -> Option<&'a xml::Element> {
    element.elements().find(|e| e.local() == name)
}

fn requested_fonts(bytes: &[u8]) -> Result<RequestedFonts, String> {
    let mut requested = BTreeMap::from([
        ("Arial".to_string(), Script::Latin),
        ("Calibri".to_string(), Script::Latin),
        ("Times New Roman".to_string(), Script::Latin),
    ]);
    let mut observed = BTreeMap::new();
    let mut east_asian: BTreeMap<String, usize> = BTreeMap::new();
    let mut in_latin_runs: BTreeMap<String, usize> = BTreeMap::new();
    let mut chars = BTreeSet::new();
    let mut has_hangul = false;
    let mut symbol_charset = false;
    let mut symbol_bullet = false;
    for part in package::read(bytes)? {
        if !part.name.starts_with("word/") || !part.name.ends_with(".xml") {
            continue;
        }
        let tree = xml::parse(&part.data).map_err(|e| format!("{}: {e}", part.name))?;
        tree.root.walk(&mut |element| {
            if part.name == "word/fontTable.xml" && element.local() == "font" {
                symbol_charset |= attr(element, "name").as_deref() == Some("Symbol")
                    && child(element, "charset")
                        .and_then(|e| attr(e, "val"))
                        .as_deref()
                        == Some("02");
            }
            if part.name == "word/numbering.xml" && element.local() == "lvl" {
                symbol_bullet |= child(element, "numFmt")
                    .and_then(|e| attr(e, "val"))
                    .as_deref()
                    == Some("bullet")
                    && child(element, "lvlText")
                        .and_then(|e| attr(e, "val"))
                        .as_deref()
                        == Some("\u{F0B7}")
                    && child(element, "rPr")
                        .and_then(|e| child(e, "rFonts"))
                        .and_then(|e| attr(e, "ascii"))
                        .as_deref()
                        == Some("Symbol");
            }
            if element.local() == "t" {
                chars.extend(element.text_of(&[&element.name]).chars());
            } else if element.local() == "lvlText" {
                if let Some(value) = attr(element, "val") {
                    chars.extend(value.chars());
                }
            }
            if element.local() == "r" {
                let mut text = String::new();
                element.walk(&mut |child| {
                    if child.local() == "t" {
                        text.push_str(&child.text_of(&[&child.name]));
                    }
                });
                has_hangul |= text.chars().any(crate::fonts::is_hangul);
                if !text.is_empty() {
                    let script = Script::of(&text);
                    element.walk(&mut |child| {
                        if child.local() != "rFonts" {
                            return;
                        }
                        for (name, value) in &child.attrs {
                            let active = match xml::local_name(name) {
                                "eastAsia" => script != Script::Latin,
                                _ => false,
                            };
                            let family = xml::unescape(value);
                            if !active && xml::local_name(name) == "eastAsia" {
                                *in_latin_runs.entry(family.clone()).or_default() += 1;
                            }
                            if active && !family.is_empty() {
                                observed
                                    .entry(family)
                                    .and_modify(|old| *old = prefer_script(*old, script))
                                    .or_insert(script);
                            }
                        }
                    });
                }
            }
            if element.local() == "rFonts" {
                for (name, value) in &element.attrs {
                    let script = match xml::local_name(name) {
                        "ascii" | "hAnsi" | "cs" => Script::Latin,
                        "eastAsia" => Script::Hangul,
                        _ => continue,
                    };
                    let family = xml::unescape(value);
                    if xml::local_name(name) == "eastAsia" {
                        *east_asian.entry(family.clone()).or_default() += 1;
                    }
                    if !family.is_empty() {
                        requested
                            .entry(family)
                            .and_modify(|s| {
                                if script == Script::Hangul {
                                    *s = script;
                                }
                            })
                            .or_insert(script);
                    }
                }
            } else if matches!(element.local(), "latin" | "ea" | "cs") {
                if let Some(family) = element.get("typeface").filter(|f| !f.is_empty()) {
                    requested
                        .entry(family)
                        .or_insert(if element.local() == "ea" {
                            Script::Hangul
                        } else {
                            Script::Latin
                        });
                }
            }
        });
    }
    for (family, script) in &mut requested {
        let named = east_asian.get(family);
        if named.is_some() && named == in_latin_runs.get(family) {
            *script = Script::Latin;
        }
    }
    // East Asian style declarations do not imply Korean text. Prefer the
    // actual run script when a family is explicit, then the document script
    // for inherited East Asian styles.
    if !has_hangul {
        for script in requested.values_mut() {
            if *script == Script::Hangul {
                *script = Script::Cjk;
            }
        }
    }
    requested.extend(observed);
    Ok(RequestedFonts {
        families: requested,
        chars,
        symbol_bullet: symbol_charset && symbol_bullet,
    })
}

fn prefer_script(left: Script, right: Script) -> Script {
    match (left, right) {
        (Script::Hangul, _) | (_, Script::Hangul) => Script::Hangul,
        (Script::Cjk, _) | (_, Script::Cjk) => Script::Cjk,
        _ => Script::Latin,
    }
}

fn build(
    document: &rdocx::Document,
    bytes: &[u8],
    resolver: &dyn FontResolver,
) -> Result<Preview, String> {
    let mut files = Vec::new();
    let mut infos = Vec::new();
    let mut warnings = resolver.warnings().to_vec();
    warnings.push("DOCX preview is experimental: pagination and Word-specific layout may differ from Word; inspect rendering diagnostics.".into());
    let requested_fonts = requested_fonts(bytes)?;
    for (requested, script) in requested_fonts.families {
        let mut physical_styles = std::collections::BTreeSet::new();
        for (bold, italic) in [(false, false), (true, false), (false, true), (true, true)] {
            let face = resolver.resolve_font(&requested, script, bold, italic);
            let draws_script = face.is_some();
            let Some(face) =
                face.or_else(|| resolver.resolve_font(&requested, Script::Latin, bold, italic))
            else {
                continue;
            };
            let parsed = ttf_parser::Face::parse(&face.font.data, face.font.face_index)
                .map_err(|e| format!("font {requested}: {e}"))?;
            let style = (parsed.is_bold(), parsed.is_italic());
            if !physical_styles.insert(style) {
                continue;
            }
            let mut data = sfnt::build(
                &face.font.data,
                face.font.face_index,
                &sfnt::Adjust {
                    family: requested.clone(),
                    bold: style.0,
                    italic: style.1,
                    line: face
                        .line
                        .filter(|_| draws_script)
                        .map(|[ascent, descent]| sfnt::Line::Borrowed { ascent, descent }),
                    ea_advance: face.ea_advance.filter(|_| draws_script),
                },
            )?;
            // A Windows Symbol bullet is a font code, not a generic Unicode
            // bullet. Bridge only an explicit Symbol/charset-02 numbering
            // request to a verified legacy mapping in that same physical face.
            // The original U+F0B7 text, outlines and metrics remain unchanged.
            if requested_fonts.symbol_bullet
                && requested == "Symbol"
                && face.family == "Symbol"
                && face.metrics == Metrics::Original
            {
                if let Some(adapted) = sfnt::symbol_bullet_encoding(&data)? {
                    data = adapted;
                }
            }
            files.push(FontFile {
                family: requested.clone(),
                data: data.into(),
            });
            infos.push(FaceInfo {
                requested: requested.clone(),
                script,
                drawn: draws_script.then_some(face.family),
                source: draws_script.then_some(face.source),
                metrics: if draws_script {
                    face.metrics
                } else {
                    Metrics::Substitute
                },
            });
        }
    }
    // The deterministic renderer searches only the faces handed to it. Supply
    // available coverage fallbacks for real source characters absent from all
    // current faces, instead of assuming its small bundled subsets are complete.
    // The engine retains shaping, source spans and pagination ownership.
    for c in requested_fonts
        .chars
        .into_iter()
        .filter(|c| !c.is_whitespace() && !c.is_control())
    {
        let text = c.to_string();
        if files
            .iter()
            .any(|f| crate::fonts::covers_text(&f.data, 0, &text))
        {
            continue;
        }
        let script = Script::of(&text);
        let Some(face) = resolver.resolve_font_for_text("Arial", script, false, false, &text)
        else {
            continue;
        };
        if !crate::fonts::covers_text(&face.font.data, face.font.face_index, &text) {
            continue;
        }
        // Keep the physical family distinct; replacing Arial wholesale with a
        // Gothic-only font would lose Latin text. Report this as an engine
        // fallback family, not a claim about the original authored request.
        let parsed = ttf_parser::Face::parse(&face.font.data, face.font.face_index)
            .map_err(|e| format!("fallback font {}: {e}", face.family))?;
        let data = sfnt::build(
            &face.font.data,
            face.font.face_index,
            &sfnt::Adjust {
                family: face.family.clone(),
                bold: parsed.is_bold(),
                italic: parsed.is_italic(),
                line: None,
                ea_advance: None,
            },
        )?;
        infos.push(FaceInfo {
            requested: face.family.clone(),
            script,
            drawn: Some(face.family.clone()),
            source: Some(face.source),
            metrics: Metrics::Substitute,
        });
        files.push(FontFile {
            family: face.family,
            data: data.into(),
        });
    }
    let refs: Vec<_> = files
        .iter()
        .map(|f| (f.family.as_str(), f.data.as_ref()))
        .collect();
    let layout = document
        .layout_with_fonts_and_bundled_fallback(&refs)
        .map_err(|e| format!("rdocx cannot lay out the document: {e}"))?
        .into_layout_result();
    let faces: HashMap<FontId, FaceInfo> = layout
        .fonts
        .iter()
        .map(|font| {
            let info = files
                .iter()
                .zip(&infos)
                .find(|(file, _)| {
                    file.family == font.family && file.data.as_ref() == font.data.as_ref()
                })
                .map(|(_, info)| info.clone())
                .unwrap_or_else(|| FaceInfo {
                    requested: font.family.clone(),
                    script: Script::Latin,
                    drawn: Some(font.family.clone()),
                    source: Some(Source::Bundled),
                    metrics: Metrics::Substitute,
                });
            (font.id, info)
        })
        .collect();
    if faces
        .values()
        .any(|f| f.script == Script::Hangul && f.drawn.is_none())
    {
        warnings.push(crate::NO_KOREAN_FONT.into());
    }
    Ok(Preview {
        layout,
        image_limits: ImageLimits::default(),
        image_plan: crate::images::ImagePlan::default(),
        faces,
        chars: vec![],
        page_subsets: vec![],
        document_subsets: vec![],
        fonts: FontsReport::default(),
        warnings,
        diagnostics: vec![],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font_discovery_package(text_xml: &str) -> Vec<u8> {
        // Use a nonstandard prefix so discovery keeps matching local names.
        let document = format!(
            r#"<x:document xmlns:x="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><x:body><x:p><x:r><x:rPr><x:rFonts x:eastAsia="Run East Asian"/></x:rPr>{text_xml}</x:r></x:p></x:body></x:document>"#
        );
        let styles = r#"<x:styles xmlns:x="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><x:docDefaults><x:rPrDefault><x:rPr><x:rFonts x:eastAsia="Inherited East Asian"/></x:rPr></x:rPrDefault></x:docDefaults></x:styles>"#;
        let parts = [
            ("word/document.xml", document.as_bytes()),
            ("word/styles.xml", styles.as_bytes()),
        ]
        .into_iter()
        .map(|(name, data)| hanji_core::Part {
            name: name.into(),
            data: data.into(),
            dos_time: 0,
            external_attr: 0,
            deflate: false,
        })
        .collect::<Vec<_>>();
        package::write(&parts).unwrap()
    }

    #[test]
    fn a_substitute_is_laid_out_with_the_line_its_resolver_borrows() {
        // Draws every request with Carlito, as a substitute for the requested
        // face, with `line` as that face's ascent and descent.
        struct Substitute(Option<[f64; 2]>);
        impl FontResolver for Substitute {
            fn resolve_font(
                &self,
                _: &str,
                _: Script,
                _: bool,
                _: bool,
            ) -> Option<crate::ResolvedFont> {
                let carlito = oxml_layout::bundled_fonts::bundled_font_data()
                    .into_iter()
                    .find(|(family, _)| *family == "Carlito")?
                    .1;
                Some(
                    crate::ResolvedFont::new(
                        "Carlito",
                        Source::Bundled,
                        Metrics::Table,
                        crate::FontData::new(carlito),
                    )
                    .with_line(self.0),
                )
            }
        }
        let document = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:rPr><w:rFonts w:ascii="맑은 고딕" w:hAnsi="맑은 고딕"/></w:rPr><w:t>Line</w:t></w:r></w:p></w:body></w:document>"#;
        let mut parts = package::read(include_bytes!(
            "../../../prototype/preview/baseline/08-docx-new-report-en.docx"
        ))
        .unwrap();
        parts
            .iter_mut()
            .find(|part| part.name == "word/document.xml")
            .unwrap()
            .data = document.as_bytes().into();
        let bytes = package::write(&parts).unwrap();
        let parsed = open_document(&bytes).unwrap();
        // The ascent and descent rdocx was handed for the requested face.
        let line = |resolver: &Substitute| {
            let preview = build(&parsed, &bytes, resolver).unwrap();
            let font = preview
                .layout
                .fonts
                .iter()
                .find(|font| font.family == "맑은 고딕")
                .expect("the requested face lays the text out");
            let face = ttf_parser::Face::parse(&font.data, font.face_index).unwrap();
            let em = f64::from(face.units_per_em());
            let hhea = face.tables().hhea;
            (
                f64::from(hhea.ascender) / em,
                f64::from(-hhea.descender) / em,
                hhea.line_gap,
            )
        };
        // 맑은 고딕's own, from the alias table.
        let (ascent, descent, gap) = line(&Substitute(Some([1.08838, 0.24170])));
        assert!((ascent - 1.08838).abs() < 0.001, "{ascent}");
        assert!((descent - 0.24170).abs() < 0.001, "{descent}");
        assert_eq!(gap, 0);
        // With no line to borrow, the substitute keeps its own.
        let carlito = ttf_parser::Face::parse(
            oxml_layout::bundled_fonts::bundled_font_data()
                .into_iter()
                .find(|(family, _)| *family == "Carlito")
                .unwrap()
                .1,
            0,
        )
        .unwrap();
        let em = f64::from(carlito.units_per_em());
        let (ascent, descent, _) = line(&Substitute(None));
        assert!((ascent - f64::from(carlito.ascender()) / em).abs() < 0.001);
        assert!((descent - f64::from(-carlito.descender()) / em).abs() < 0.001);
    }

    #[test]
    fn cdata_only_hangul_requests_run_and_inherited_hangul_fonts() {
        let bytes = font_discovery_package("<x:t><![CDATA[한글]]></x:t>");
        let original = bytes.clone();
        let requested = requested_fonts(&bytes).unwrap();
        assert_eq!(requested.chars, "한글".chars().collect());
        assert_eq!(
            requested.families.get("Run East Asian"),
            Some(&Script::Hangul)
        );
        assert_eq!(
            requested.families.get("Inherited East Asian"),
            Some(&Script::Hangul)
        );
        assert_eq!(bytes, original);
    }

    #[test]
    fn mixed_text_and_cdata_contribute_coverage_and_run_script() {
        let bytes = font_discovery_package(
            "<x:t>日&amp;<![CDATA[한😀]]>&#x41;<!--ignored--><?ignored data?><![CDATA[]]></x:t><x:t><![CDATA[글]]>끝</x:t>",
        );
        let requested = requested_fonts(&bytes).unwrap();
        assert_eq!(requested.chars, "日&한😀A글끝".chars().collect());
        assert_eq!(
            requested.families.get("Run East Asian"),
            Some(&Script::Hangul)
        );
        assert_eq!(
            requested.families.get("Inherited East Asian"),
            Some(&Script::Hangul)
        );
    }

    #[test]
    fn cdata_entity_spelling_stays_literal_for_coverage_and_script() {
        let bytes =
            font_discovery_package("<x:t><![CDATA[&amp; &#xAC00; &#65; <tag>]]>&amp;&#66;</x:t>");
        let requested = requested_fonts(&bytes).unwrap();
        assert_eq!(
            requested.chars,
            "&amp; &#xAC00; &#65; <tag>&B".chars().collect()
        );
        assert!(!requested.chars.contains(&'가'));
        assert_eq!(
            requested.families.get("Run East Asian"),
            Some(&Script::Latin)
        );
        assert_eq!(
            requested.families.get("Inherited East Asian"),
            Some(&Script::Cjk)
        );
    }

    #[test]
    fn cdata_preview_matches_equivalent_escaped_text() {
        fn document_bytes(text: &str) -> Vec<u8> {
            let mut parts = package::read(include_bytes!(
                "../../../prototype/preview/baseline/08-docx-new-report-en.docx"
            ))
            .unwrap();
            let xml = format!(
                r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t xml:space="preserve">{text}</w:t></w:r></w:p></w:body></w:document>"#
            );
            parts
                .iter_mut()
                .find(|part| part.name == "word/document.xml")
                .unwrap()
                .data = xml.into_bytes();
            package::write(&parts).unwrap()
        }

        for (payload, escaped, expected) in [
            ("<![CDATA[한글]]>", "한글", "한글"),
            ("日&amp;<![CDATA[한😀]]>&#x41;", "日&amp;한😀A", "日&한😀A"),
            (
                "<![CDATA[&amp; &#xAC00; &#65; <tag>]]>",
                "&amp;amp; &amp;#xAC00; &amp;#65; &lt;tag&gt;",
                "&amp; &#xAC00; &#65; <tag>",
            ),
            ("\u{feff}text", "&#xFEFF;text", "\u{feff}text"),
            ("<![CDATA[\u{feff}text]]>", "&#xFEFF;text", "\u{feff}text"),
            ("<![CDATA[]]>\u{feff}text", "&#xFEFF;text", "\u{feff}text"),
            (
                "&lt;![CDATA[&amp;amp;]]&gt;",
                "&lt;![CDATA[&amp;amp;]]&gt;",
                "<![CDATA[&amp;]]>",
            ),
            (
                "<![CDATA[]]>ordinary &amp; text",
                "ordinary &amp; text",
                "ordinary & text",
            ),
        ] {
            let bytes = document_bytes(payload);
            let original = bytes.clone();
            let parsed = rdocx::Document::from_bytes(&bytes).unwrap();
            assert_eq!(parsed.paragraphs()[0].text(), expected, "{payload:?}");
            let options = FontOptions::default();
            let preview = render_with_fonts(&bytes, &options).unwrap();
            let control = render_with_fonts(&document_bytes(escaped), &options).unwrap();
            assert_eq!(preview.page_count(), control.page_count());
            assert_eq!(
                preview.fonts.missing_glyphs_total,
                control.fonts.missing_glyphs_total
            );
            assert_eq!(
                serde_json::to_value(&preview.fonts).unwrap(),
                serde_json::to_value(&control.fonts).unwrap()
            );
            assert_eq!(preview.html("CDATA control"), control.html("CDATA control"));
            for page in 0..preview.page_count() {
                for format in [crate::PageFormat::Svg, crate::PageFormat::Png { dpi: 72.0 }] {
                    let output = preview.render_page(page, format).unwrap();
                    let expected_output = control.render_page(page, format).unwrap();
                    match (output.data, expected_output.data) {
                        (crate::PageData::Svg(actual), crate::PageData::Svg(expected)) => {
                            assert_eq!(actual, expected, "{payload:?}");
                        }
                        (crate::PageData::Png(actual), crate::PageData::Png(expected)) => {
                            assert_eq!(actual, expected, "{payload:?}");
                        }
                        _ => panic!("control returned a different output format"),
                    }
                }
            }
            assert_eq!(bytes, original);
            assert_eq!(
                package::read(&bytes).unwrap(),
                package::read(&original).unwrap()
            );
        }
    }

    #[test]
    fn a_font_that_only_latin_runs_name_is_a_latin_font() {
        let named = |text: &str| {
            let package = font_discovery_package(&format!("<x:t>{text}</x:t>"));
            requested_fonts(&package).unwrap().families["Run East Asian"]
        };
        assert_eq!(named("let a = 1;"), Script::Latin);
        assert_eq!(named("let 값 = 1;"), Script::Hangul);
    }

    #[test]
    fn japanese_runs_do_not_request_a_hangul_font() {
        let bytes = include_bytes!(
            "../../../prototype/preview/baseline/04-docx-untouched-testword-various.docx"
        );
        let requested = requested_fonts(bytes).unwrap().families;
        assert_eq!(requested.get("MS Mincho"), Some(&Script::Cjk));
        assert_eq!(requested.get("Arial"), Some(&Script::Latin));
    }
}
