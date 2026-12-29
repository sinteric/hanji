//! The docx engine: splits `word/document.xml` into model text and remainder
//! entries at the XML level, and puts them back. Every other part is copied
//! through. No I/O: package bytes in, package bytes out.
//!
//! rdocx is not used on the import/export path: its model is typed
//! (`CT_P`, `CT_RPr`, hyperlinks as run spans), so the original `pPr`/`rPr`
//! fragments, bookmarks and wrappers are not available as the XML the
//! remainder must store.

pub mod chart;
pub mod comment;
mod control;
pub mod drawing;
pub mod export;
pub mod form;
pub mod format;
pub mod import;
mod link;
mod math;
pub mod note;
pub mod numbering;
pub mod ooxml;
pub mod picture;
pub mod revision;
pub mod safety;
pub mod styles;
pub mod symbol;
pub mod track;

pub use hanji_package::{package, xml};
pub use link::{links, Link};
pub use track::{ExportOptions, History, Reviewer};

use std::collections::HashMap;

use hanji_core::{
    Capabilities, DocumentModel, Engine, EngineError, ImportOptions, ImportReport, Imported,
    Remainder, TextModel,
};
use hanji_format::{self as fmt, FrontMatter};
use serde::{Deserialize, Serialize};

use crate::ooxml::{DOC_PART, W_NS, W_NS_STRICT};

pub struct DocxEngine;

/// The Document grammar against a docx remainder: [`DocumentModel`], and
/// what Word does with an edit placement alone does not (a tracked move
/// whose text changed is an insertion and a deletion, §5.2).
pub struct DocxModel;

impl TextModel for DocxModel {
    fn resolve(
        &self,
        text: &str,
        rem: &Remainder,
        caps: Capabilities,
    ) -> Result<hanji_core::Resolved, Vec<fmt::Diagnostic>> {
        DocumentModel.resolve(text, rem, caps)
    }

    fn restyle(&self, new: &hanji_core::Resolved, rem: &mut Remainder) {
        DocumentModel.restyle(new, rem);
    }

    fn settle(
        &self,
        before: &Remainder,
        _old: &[hanji_core::Block],
        new: &[hanji_core::Block],
        after: &mut Remainder,
        report: &mut hanji_core::Report,
    ) {
        revision::settle(before, new, after, report);
    }
}

/// The parts of `document.xml` around the body, stored once.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct DocShell {
    prolog: String,
    epilog: String,
    /// `<w:document …>` start tag.
    root_open: String,
    root_name: String,
    before_body: String,
    /// `<w:body …>` start tag.
    body_open: String,
    after_body: String,
    /// The image relationships the document's pictures used at import: the
    /// ones a write may drop once no picture uses them (§5.2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) images: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) charts: Vec<String>,
}

impl DocShell {
    pub(crate) fn removable(&self) -> Vec<String> {
        self.images.iter().chain(&self.charts).cloned().collect()
    }

    pub(crate) fn of(rem: &Remainder) -> Result<DocShell, EngineError> {
        let s = rem
            .shell
            .first()
            .ok_or_else(|| EngineError::Package("remainder has no document shell".into()))?;
        serde_json::from_str(s).map_err(|e| EngineError::Package(e.to_string()))
    }

    fn declare_math(&mut self, rem: &Remainder) -> Result<(), EngineError> {
        match rem.namespaces.iter().find(|(p, _)| p == "m") {
            Some((_, uri)) if uri == math::MATH_NS => Ok(()),
            Some((_, uri)) => Err(EngineError::Refused(format!(
                "the document binds the prefix m: to {uri}, not to Office Math, so a new equation cannot be written"
            ))),
            None => {
                let at = self.root_open.len() - 1;
                self.root_open
                    .insert_str(at, &format!(" xmlns:m=\"{}\"", math::MATH_NS));
                Ok(())
            }
        }
    }

    /// `document.xml` around the body's children.
    pub(crate) fn document(&self, body: &[xml::Node]) -> String {
        let mut s = self.prolog.clone();
        s.push_str(&self.root_open);
        s.push_str(&self.before_body);
        s.push_str(&self.body_open);
        s.push_str(&xml::write_nodes(body));
        s.push_str("</w:body>");
        s.push_str(&self.after_body);
        s.push_str(&format!("</{}>", self.root_name));
        s.push_str(&self.epilog);
        s
    }
}

impl DocxEngine {
    /// Model text for resolved blocks and a remainder. It takes the blocks
    /// (`hanji_core::model::unresolve`).
    pub fn text_of(
        blocks: Vec<hanji_core::Block>,
        rem: &Remainder,
        template: Option<&str>,
    ) -> String {
        let front = FrontMatter::document("docx", template);
        let d = hanji_core::model::unresolve(blocks, &rem.styles, front, &|id| {
            rem.keep(id).cloned().expect("keep in remainder")
        });
        fmt::serialize(&d)
    }

    /// A new revision's blocks with what its text could not show (§5.2): a
    /// paragraph that had no text, and has now without writing its own
    /// `{…}`, keeps the formatting it had, and the text shows it from now
    /// on. `rem`'s entries stop marking a paragraph whose text shows it.
    /// An equation's LaTeX takes the spelling a read of the exported file
    /// gives it (§5.2), and a `<textbox>` of one paragraph becomes that
    /// paragraph's text, as a read shows a one-paragraph box (§5.1). A new
    /// link moves from the text into `rem`; one that cannot be written stays
    /// in the text, and the export says why.
    pub fn complete(blocks: &mut [hanji_core::Block], rem: &mut Remainder) {
        Self::complete_with_files(blocks, rem, &picture::Files::new());
    }

    /// [`DocxEngine::complete`] with the files the host hands the write, by
    /// the name a picture's `src` gives them (§5.2, a picture from a file):
    /// a new picture of a host's image shows the size the write gives it,
    /// as [`DocxEngine::export_with_files`] writes it. Pass the same files
    /// to both.
    pub fn complete_with_files(
        blocks: &mut [hanji_core::Block],
        rem: &mut Remainder,
        files: &picture::Files,
    ) {
        use hanji_core::{Block, Kind};
        use hanji_format::{styled, Cell, Inline, Props};
        picture::complete_sizes(blocks, rem, files);
        chart::complete_sizes(blocks, rem);
        math::canonicalize(blocks);
        drawing::canonicalize(blocks, rem);
        link::apply(blocks, rem);
        if !rem.styles.formatting {
            return;
        }
        let f = export::Fmt::new(&rem.styles, format::Theme::read(&rem.parts));
        let default_id = rem.styles.default_paragraph_id().to_string();
        let unshown = rem.first_by_path(|e| e.kind == Kind::Ppr && e.meta.unshown);
        let mut fill = |path: Vec<usize>, style: &str, content: &Inline, props: &mut Props| {
            if !styled::shows(content) {
                return;
            }
            // Each path comes once, so the first unshown entry is still unshown.
            let Some(&i) = unshown.get(&path) else {
                return;
            };
            let e = &mut rem.entries[i];
            e.meta.unshown = false;
            if props.is_empty() {
                let style = if style.is_empty() {
                    let id = e.meta.style.clone().unwrap_or_else(|| default_id.clone());
                    rem.styles
                        .paragraph_name(&id)
                        .unwrap_or(&rem.styles.default_paragraph)
                        .to_string()
                } else {
                    style.to_string()
                };
                let base = f.values.get(&style).cloned().unwrap_or_default();
                let size = base
                    .get(hanji_format::Key::Size)
                    .and_then(|v| v.length())
                    .unwrap_or(1000);
                if let Some(x) = e.xml.get(1).map(|x| xml::fragment(x)) {
                    *props = format::ppr_props(&x, size)
                        .only(&styled::PARA_OWN)
                        .diff(&base);
                }
            }
        };
        for (bi, b) in blocks.iter_mut().enumerate() {
            match b {
                Block::Para(p) => fill(vec![bi], &p.style, &p.content, &mut p.props),
                Block::Table(t) => {
                    for (ri, row) in t.rows.iter_mut().enumerate() {
                        for (ci, c) in row.iter_mut().enumerate() {
                            if let Cell::Text(ps) = c {
                                for (k, p) in ps.iter_mut().enumerate() {
                                    let style = p.style.clone().unwrap_or_default();
                                    fill(vec![bi, ri, ci, k], &style, &p.content, &mut p.props);
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Model blocks of an import (for tests and tools).
    pub fn split(
        package: &[u8],
        opts: &ImportOptions,
    ) -> Result<
        (
            Vec<hanji_core::Block>,
            Remainder,
            ImportReport,
            import::Stats,
        ),
        EngineError,
    > {
        let mut parts = package::read(package).map_err(EngineError::Package)?;
        let doc_data = package::get(&parts, DOC_PART)
            .ok_or_else(|| EngineError::Package(format!("no {DOC_PART}")))?;
        let mut doc =
            xml::parse(doc_data).map_err(|e| EngineError::Package(format!("{DOC_PART}: {e}")))?;
        let mut report = ImportReport::default();
        if opts.neutralise {
            safety::neutralise(&mut parts, &mut doc.root, &mut report)
                .map_err(EngineError::Package)?;
        }
        safety::surface(&parts, &doc.root, &mut report);
        let root = &doc.root;
        let w_prefix = root
            .attrs
            .iter()
            .find(|a| a.1 == W_NS || a.1 == W_NS_STRICT)
            .map(|a| a.0.as_str());
        if w_prefix != Some("xmlns:w") || root.name != "w:document" {
            return Err(EngineError::Package(
                "the WordprocessingML namespace must use the prefix w: (other prefixes are not supported yet)".into(),
            ));
        }
        let scope = xml::scope_of(root);
        let (mut styles, default_table) = styles::read(package::get(&parts, "word/styles.xml"));
        let fmt = format::Styles::read(&parts);
        fmt.lines_into(&mut styles);
        let numbering = numbering::Numbering::read(&parts);
        // A list item that names no style is in List Paragraph, as Word
        // gives a new item.
        styles.default_item = numbering
            .list_paragraph
            .as_deref()
            .and_then(|id| styles.paragraph_name(id))
            .map(str::to_string);
        let notes = notes(&parts);
        let shown = comment::shown(&parts);
        let shown_notes = note::shown(&parts);
        let body_at = root
            .children
            .iter()
            .position(|n| matches!(n, xml::Node::El(e) if e.is("w:body")));
        let Some(body_at) = body_at else {
            return Err(EngineError::Package("document.xml has no w:body".into()));
        };
        let xml::Node::El(body) = &root.children[body_at] else {
            unreachable!()
        };
        let mut split = import::Importer::new(
            &scope,
            styles,
            default_table,
            &notes,
            &shown,
            &shown_notes,
            &numbering,
            &fmt,
        )
        .with_images(picture::images(&parts))
        .with_charts(chart::sources(&parts))
        .with_chart_labels(chart::labels(&parts))
        .with_core(&parts)
        .body(body)
        .map_err(|e| EngineError::Package(format!("{DOC_PART}: {e}")))?;
        hanji_core::model::mark_shown(&mut split.styles, &split.blocks);
        let shell = DocShell {
            prolog: doc.prolog.clone(),
            epilog: doc.epilog.clone(),
            root_open: root.open_tag(),
            root_name: root.name.clone(),
            before_body: xml::write_nodes(&root.children[..body_at]),
            body_open: body.open_tag(),
            after_body: xml::write_nodes(&root.children[body_at + 1..]),
            images: picture_rels(&split.entries),
            charts: chart::rels(&split.entries),
        };
        let namespaces = root
            .attrs
            .iter()
            .filter_map(|(k, v)| xml::ns_prefix(k).map(|p| (p.to_string(), v.clone())))
            .collect();
        for p in &mut parts {
            if p.name == DOC_PART {
                p.data.clear();
            }
        }
        let rem = Remainder {
            format: "docx".into(),
            namespaces,
            shell: vec![serde_json::to_string(&shell).unwrap()],
            styles: split.styles,
            entries: split.entries,
            parts,
            next_id: split.next_id,
        };
        Ok((split.blocks, rem, report, split.stats))
    }
}

/// Comment, footnote and endnote text by id, for placeholder summaries.
fn notes(parts: &[hanji_core::Part]) -> HashMap<(String, String), String> {
    let mut out = HashMap::new();
    for (part, tag, kind) in [
        ("word/comments.xml", "w:comment", "comment"),
        ("word/footnotes.xml", "w:footnote", "footnote"),
        ("word/endnotes.xml", "w:endnote", "endnote"),
    ] {
        let Some(d) = package::get(parts, part).and_then(|d| xml::parse(d).ok()) else {
            continue;
        };
        for n in d.root.elements().filter(|e| e.is(tag)) {
            if let Some(id) = n.get("w:id") {
                out.insert(
                    (kind.to_string(), id),
                    hanji_package::clip(&n.text_of(&["w:t"]), 40),
                );
            }
        }
    }
    out
}

impl Engine for DocxEngine {
    fn format(&self) -> &'static str {
        "docx"
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities::DOCUMENT
    }

    fn import(&self, package: &[u8], opts: &ImportOptions) -> Result<Imported, EngineError> {
        let (blocks, remainder, report, _) = Self::split(package, opts)?;
        let text = Self::text_of(blocks, &remainder, opts.template.as_deref());
        Ok(Imported::new(text, remainder, report))
    }

    fn export(&self, text: &str, rem: &Remainder) -> Result<Vec<u8>, EngineError> {
        self.export_with_files(text, rem, &picture::Files::new())
    }
}

impl DocxEngine {
    /// [`Engine::export`] with the files the host hands the write, by the
    /// name a picture's `src` gives them (§5.2, a picture from a file).
    pub fn export_with_files(
        &self,
        text: &str,
        rem: &Remainder,
        files: &picture::Files,
    ) -> Result<Vec<u8>, EngineError> {
        let hanji_core::Resolved {
            mut blocks, styles, ..
        } = hanji_core::model_of(text, rem, self.capabilities()).map_err(EngineError::Invalid)?;
        let mut rem = rem.clone();
        hanji_core::model::restyle(&mut rem.styles, &styles, &blocks);
        picture::complete_sizes(&mut blocks, &rem, files);
        refuse(link::apply(&mut blocks, &mut rem))?;
        comment::apply(&mut rem.parts, &blocks, &rem.entries).map_err(EngineError::Refused)?;
        note::apply(&mut rem.parts, &blocks, &rem.entries).map_err(EngineError::Refused)?;
        revision::unpair(&mut rem, &blocks);
        let changes = control::changes(&blocks, &rem.entries).map_err(EngineError::Refused)?;
        control::apply(&mut rem.parts, &changes).map_err(EngineError::Refused)?;
        write_package(&rem, export_document_with(&blocks, &rem, files)?)
    }
}

fn refuse(reasons: Vec<String>) -> Result<(), EngineError> {
    if reasons.is_empty() {
        Ok(())
    } else {
        Err(EngineError::Refused(reasons.join("\n")))
    }
}

/// The relationship ids the picture wraps of `entries` show.
fn picture_rels(entries: &[hanji_core::Entry]) -> Vec<String> {
    let mut out: Vec<String> = entries
        .iter()
        .filter(|e| e.kind == hanji_core::Kind::Wrap && e.meta.tag == hanji_core::place::PICTURE)
        .filter_map(|e| picture::shown(&xml::fragment(e.xml.first()?)).map(|s| s.rid))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// What export writes: `word/document.xml`, `word/numbering.xml` when a
/// new list needed its own numbering, and `word/styles.xml` when the style
/// section changed a style or made one.
#[non_exhaustive]
pub struct Exported {
    pub document: Vec<u8>,
    pub numbering: Option<Vec<u8>>,
    pub styles: Option<Vec<u8>>,
    /// Pictures' relationships, new images and images no picture uses.
    pub pictures: picture::Changes,
}

/// The package: `rem`'s parts, with the exported ones in place.
pub fn write_package(rem: &Remainder, out: Exported) -> Result<Vec<u8>, EngineError> {
    let mut parts = rem.parts.clone();
    for p in &mut parts {
        if p.name == DOC_PART {
            p.data = out.document.clone();
        } else if p.name == numbering::NUMBERING_PART {
            if let Some(n) = &out.numbering {
                p.data = n.clone();
            }
        } else if p.name == "word/styles.xml" {
            if let Some(n) = &out.styles {
                p.data = n.clone();
            }
        }
    }
    if let Some(data) = out.styles {
        if package::get(&parts, "word/styles.xml").is_none() {
            add_styles_part(&mut parts, data)?;
        }
    }
    parts.retain(|p| !out.pictures.remove.contains(&p.name));
    for (name, data) in out.pictures.put {
        match parts.iter_mut().find(|p| p.name == name) {
            Some(p) => p.data = data,
            None => parts.push(hanji_core::Part {
                name,
                data,
                dos_time: parts.first().map_or(0, |p| p.dos_time),
                external_attr: 0,
                deflate: false,
            }),
        }
    }
    package::write(&parts).map_err(EngineError::Package)
}

/// Register a newly created styles part without replacing unrelated metadata.
fn add_styles_part(parts: &mut Vec<hanji_core::Part>, data: Vec<u8>) -> Result<(), EngineError> {
    use hanji_package::opc;
    use xml::{Element, Node};

    const NAME: &str = "word/styles.xml";
    const TYPE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml";
    const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles";
    const STRICT_REL: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships/styles";
    let strict =
        xml::parse(&data).is_ok_and(|d| d.root.get("xmlns:w").as_deref() == Some(W_NS_STRICT));
    let relation = if strict { STRICT_REL } else { REL };
    let parse = |name: &str, root: &str, ns: &str| -> Result<xml::Doc, EngineError> {
        let d = package::get(parts, name).and_then(|bytes| xml::parse(bytes).ok());
        d.filter(|d| {
            let xmlns = d
                .root
                .name
                .split_once(':')
                .map_or("xmlns".to_string(), |(p, _)| format!("xmlns:{p}"));
            d.root.local() == root && d.root.get(&xmlns).as_deref() == Some(ns)
        })
        .ok_or_else(|| {
            EngineError::Refused(format!(
                "{name} is missing or cannot be parsed, so the styles part cannot be registered"
            ))
        })
    };
    let qualified = |root: &Element, name: &str| {
        root.name.split_once(':').map_or_else(
            || name.to_string(),
            |(prefix, _)| format!("{prefix}:{name}"),
        )
    };
    let mut types = parse(
        opc::CT_PART,
        "Types",
        "http://schemas.openxmlformats.org/package/2006/content-types",
    )?;
    let rels_name = opc::rels_part(DOC_PART);
    const REL_TYPE: &str = "application/vnd.openxmlformats-package.relationships+xml";
    let mut added_types = vec![(NAME, TYPE)];
    if package::get(parts, &rels_name).is_none()
        && !types.root.elements().any(|e| {
            e.local() == "Default"
                && e.get("Extension").as_deref() == Some("rels")
                && e.get("ContentType").as_deref() == Some(REL_TYPE)
        })
    {
        added_types.push((rels_name.as_str(), REL_TYPE));
    }
    let mut changed_types = false;
    for (part, expected) in added_types {
        let path = format!("/{part}");
        let content_type = types
            .root
            .elements()
            .find(|e| {
                e.local() == "Override" && e.get("PartName").as_deref() == Some(path.as_str())
            })
            .map(|e| e.get("ContentType"));
        if let Some(content_type) = content_type {
            if content_type.as_deref() != Some(expected) {
                return Err(EngineError::Refused(format!(
                    "[Content_Types].xml names another content type for {part}"
                )));
            }
        } else {
            let name = qualified(&types.root, "Override");
            types.root.children.push(Node::El(
                Element::new(&name)
                    .with_attr("PartName", &path)
                    .with_attr("ContentType", expected),
            ));
            changed_types = true;
        }
    }
    let existing = opc::rels_of(parts, DOC_PART);
    let styles_rels: Vec<_> = existing
        .iter()
        .filter(|r| r.ty == REL || r.ty == STRICT_REL)
        .collect();
    if styles_rels.len() > 1
        || styles_rels
            .iter()
            .any(|r| r.external || opc::resolve_target(DOC_PART, &r.target) != NAME)
    {
        return Err(EngineError::Refused(format!(
            "{rels_name} already names another styles target"
        )));
    }
    let rels_data = if package::get(parts, &rels_name).is_some() {
        let mut d = parse(&rels_name, "Relationships", opc::RELS_NS)?;
        if styles_rels.is_empty() {
            let name = qualified(&d.root, "Relationship");
            d.root.children.push(Node::El(
                Element::new(&name)
                    .with_attr("Id", &opc::free_rel_id(&existing))
                    .with_attr("Type", relation)
                    .with_attr("Target", "styles.xml"),
            ));
            Some(xml::write_doc(&d))
        } else {
            None
        }
    } else {
        Some(opc::write_rels(&[opc::Rel {
            id: "rId1".into(),
            ty: relation.into(),
            target: "styles.xml".into(),
            external: false,
        }]))
    };
    let template = parts
        .iter()
        .find(|p| p.name == DOC_PART)
        .ok_or_else(|| EngineError::Package("package has no word/document.xml".into()))?;
    let (dos_time, external_attr) = (template.dos_time, template.external_attr);
    let mut put = |name: &str, data: Vec<u8>| {
        if let Some(p) = parts.iter_mut().find(|p| p.name == name) {
            p.data = data;
        } else {
            parts.push(hanji_core::Part {
                name: name.into(),
                data,
                dos_time,
                external_attr,
                deflate: true,
            });
        }
    };
    if changed_types {
        put(opc::CT_PART, xml::write_doc(&types));
    }
    if let Some(data) = rels_data {
        put(&rels_name, data);
    }
    put(NAME, data);
    Ok(())
}

/// `document.xml` (and numbering) for resolved blocks placed against `rem`.
/// The style section is `rem`'s (the text's, once re-anchored).
pub fn export_document(
    blocks: &[hanji_core::Block],
    rem: &Remainder,
) -> Result<Exported, EngineError> {
    export_document_with(blocks, rem, &picture::Files::new())
}

/// [`export_document`] with the files the host hands the write.
pub fn export_document_with(
    blocks: &[hanji_core::Block],
    rem: &Remainder,
    files: &picture::Files,
) -> Result<Exported, EngineError> {
    let mut shell = DocShell::of(rem)?;
    let plan = picture::Plan::new(blocks, rem, files).map_err(EngineError::Refused)?;
    let mut numbering = numbering::Numbering::read(&rem.parts);
    let lists = hanji_core::plan_lists(blocks, &rem.entries, &mut numbering)
        .map_err(EngineError::Refused)?;
    let (styles, styles_part) = written_styles(rem)?;
    let mut ex = export::Exporter::new(&styles, &rem.entries, &numbering, lists).pictures(&plan);
    if styles.formatting {
        ex = ex.formatted(export::Fmt::new(&styles, format::Theme::read(&rem.parts)));
    }
    let mut body = ex.body(blocks).map_err(EngineError::Refused)?;
    let changes = control::changes(blocks, &rem.entries).map_err(EngineError::Refused)?;
    control::sync_nodes(&mut body, &changes);
    if ex.wrote_math() {
        shell.declare_math(rem)?;
    }
    let document = shell.document(&body).into_bytes();
    let pictures = plan
        .changes(&document, &shell.removable())
        .map_err(EngineError::Refused)?;
    Ok(Exported {
        document,
        numbering: numbering.part(),
        styles: styles_part,
        pictures,
    })
}

/// The style set with new styles' ids, and `word/styles.xml` when the style
/// section changes it.
pub(crate) fn written_styles(
    rem: &Remainder,
) -> Result<(hanji_core::StyleSet, Option<Vec<u8>>), EngineError> {
    let mut styles = rem.styles.clone();
    if !styles.formatting {
        return Ok((styles, None));
    }
    let namespace = rem
        .namespaces
        .iter()
        .find(|(prefix, _)| prefix == "w")
        .map_or(W_NS, |(_, uri)| uri.as_str());
    let part = format::write_styles_in_namespace(&rem.parts, &mut styles, &[], namespace)
        .map_err(EngineError::Refused)?;
    Ok((styles, part))
}
