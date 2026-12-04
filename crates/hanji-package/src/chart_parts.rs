//! A Presentation's or Document's chart as package parts (DESIGN.md §5.2,
//! §5.3): the chart part a slide or document relates to, the embedded
//! workbook its data is kept in, and a new chart's parts as PowerPoint and
//! Word write them. A write changes the chart part and its workbook
//! together, so the drawn chart and *Edit Data* agree.

use std::collections::BTreeMap;

use hanji_core::Part;

use crate::chart::{self as core, ChartType, DataTable};
use crate::{opc, xml};

const REL_PACKAGE: &str = "package";

/// A slide's or document's relationship to its chart.
pub const REL_CHART: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart";
const REL_EMBEDDED: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/package";
const REL_STYLE: &str = "http://schemas.microsoft.com/office/2011/relationships/chartStyle";
const REL_COLORS: &str = "http://schemas.microsoft.com/office/2011/relationships/chartColorStyle";
/// A chart part's content type.
pub const CT_CHART: &str = "application/vnd.openxmlformats-officedocument.drawingml.chart+xml";
/// A chart style part's content type.
pub const CT_STYLE: &str = "application/vnd.ms-office.chartstyle+xml";
/// A chart colours part's content type.
pub const CT_COLORS: &str = "application/vnd.ms-office.chartcolorstyle+xml";
/// An embedded workbook's content type.
pub const CT_XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
/// A relationships part's content type.
pub const CT_RELS: &str = "application/vnd.openxmlformats-package.relationships+xml";

const DOS_TIME: u32 = 0x0021_0000;

/// A new chart starts from what PowerPoint for Mac 16's *Insert › Chart ›
/// Column* wrote on 2026-12-04: its chart part, chart style and colours,
/// and its embedded workbook (without document properties), whose data
/// the new chart's then replaces. Word's chart parts are the same kinds.
const CHART_XML: &[u8] = include_bytes!("../chart/chart.xml");
const STYLE_XML: &[u8] = include_bytes!("../chart/style.xml");
const COLORS_XML: &[u8] = include_bytes!("../chart/colors.xml");

macro_rules! workbook {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_bytes!(concat!("../chart/workbook/", $name)) as &[u8])),*]
    };
}

const WORKBOOK: &[(&str, &[u8])] = workbook!(
    "[Content_Types].xml",
    "_rels/.rels",
    "xl/workbook.xml",
    "xl/_rels/workbook.xml.rels",
    "xl/worksheets/sheet1.xml",
    "xl/worksheets/_rels/sheet1.xml.rels",
    "xl/theme/theme1.xml",
    "xl/styles.xml",
    "xl/sharedStrings.xml",
    "xl/tables/table1.xml",
);

/// A part to put in the package: its name, its bytes and its content type.
pub type NewPart = (String, Vec<u8>, &'static str);

/// The names of a new chart's parts.
#[derive(Clone, Debug)]
pub struct NewParts {
    pub chart: String,
    pub style: String,
    pub colors: String,
    pub workbook: String,
}

/// Where a shown chart's data is: its chart part, its embedded workbook,
/// the sheet that holds the data, and the data as the chart caches it.
#[derive(Clone, Debug)]
pub struct Source {
    pub chart_part: String,
    pub workbook_part: String,
    pub sheet: String,
    pub chart: core::Chart,
    pub table: DataTable,
}

/// The chart part of relationship `rid` of `part`, when it is a chart whose
/// data the text can show: one type the text names, its embedded workbook
/// in the package in the usual layout. `None` keeps it a placeholder.
#[must_use]
pub fn source(parts: &[Part], part: &str, rid: &str) -> Option<Source> {
    let rel = opc::rels_of(parts, part)
        .into_iter()
        .find(|r| r.id == rid && !r.external)?;
    let chart_part = opc::resolve_target(part, &rel.target);
    let data = &parts.iter().find(|p| p.name == chart_part)?.data;
    let doc = xml::parse(data).ok()?;
    let chart = core::read(&doc.root)?;
    let (sheet, table) = core::table_of(&chart)?;
    let ext = doc.root.elements().find(|e| e.local() == "externalData")?;
    let ext_id = ext.get("r:id")?;
    let wb = opc::rels_of(parts, &chart_part)
        .into_iter()
        .find(|r| r.id == ext_id)?;
    if wb.external || wb.short_type() != REL_PACKAGE {
        return None;
    }
    let workbook_part = opc::resolve_target(&chart_part, &wb.target);
    parts.iter().find(|p| p.name == workbook_part)?;
    Some(Source {
        chart_part,
        workbook_part,
        sheet,
        chart,
        table,
    })
}

/// The charts of `part` whose data the text can show, by relationship id.
#[must_use]
pub fn sources(parts: &[Part], part: &str) -> BTreeMap<String, Source> {
    opc::rels_of(parts, part)
        .into_iter()
        .filter(|r| !r.external && r.short_type() == "chart")
        .filter_map(|r| {
            let src = source(parts, part, &r.id)?;
            Some((r.id, src))
        })
        .collect()
}

/// The parts of a new chart of type `ty`, titled `title` and holding
/// `table`, named `names`, with their content types: its chart part and
/// relationships, chart style, colours and embedded workbook.
pub fn new_parts(
    ty: ChartType,
    title: Option<&str>,
    table: &DataTable,
    names: &NewParts,
) -> Result<Vec<NewPart>, String> {
    let mut doc = xml::parse(CHART_XML).map_err(|e| format!("the chart template: {e}"))?;
    let template = core::read(&doc.root).ok_or("the chart template does not read")?;
    let (sheet, old) = core::table_of(&template).ok_or("the chart template has no table")?;
    core::set_type(&mut doc.root, ty)?;
    core::set_title(&mut doc.root, title)?;
    core::set_series(&mut doc.root, &core::refs_for(&sheet, table))?;
    let book: Vec<Part> = WORKBOOK
        .iter()
        .map(|(name, data)| Part {
            name: name.to_string(),
            data: data.to_vec(),
            dos_time: DOS_TIME,
            external_attr: 0,
            deflate: true,
        })
        .collect();
    let book = crate::package::write(&book).map_err(|e| e.to_string())?;
    let book = core::write_workbook(&book, &sheet, &old, table)?;
    let rel = |id: &str, ty: &str, target: &str| opc::Rel {
        id: id.into(),
        ty: ty.into(),
        target: opc::relative_target(&names.chart, target),
        external: false,
    };
    let rels = opc::write_rels(&[
        rel("rId3", REL_EMBEDDED, &names.workbook),
        rel("rId2", REL_COLORS, &names.colors),
        rel("rId1", REL_STYLE, &names.style),
    ]);
    Ok(vec![
        (names.chart.clone(), xml::write_doc(&doc), CT_CHART),
        (opc::rels_part(&names.chart), rels, CT_RELS),
        (names.style.clone(), STYLE_XML.to_vec(), CT_STYLE),
        (names.colors.clone(), COLORS_XML.to_vec(), CT_COLORS),
        (names.workbook.clone(), book, CT_XLSX),
    ])
}

/// Writes type `ty`, title `title` and `table` into the chart `src` and
/// its embedded workbook: the changed parts, to put in the package.
/// Nothing when the chart already shows them.
pub fn write(
    parts: &[Part],
    src: &Source,
    ty: ChartType,
    title: Option<&str>,
    table: &DataTable,
) -> Result<Vec<(String, Vec<u8>)>, String> {
    let retitle = title != src.chart.title.as_deref();
    if ty == src.chart.ty && !retitle && *table == src.table {
        return Ok(vec![]);
    }
    let data = &parts
        .iter()
        .find(|p| p.name == src.chart_part)
        .ok_or("the chart part is missing")?
        .data;
    let mut doc = xml::parse(data).map_err(|e| format!("the chart part: {e}"))?;
    if ty != src.chart.ty {
        core::set_type(&mut doc.root, ty)?;
    }
    if retitle {
        core::set_title(&mut doc.root, title)?;
    }
    let mut out = vec![];
    if *table != src.table {
        core::set_series(&mut doc.root, &core::refs_for(&src.sheet, table))?;
        let wb = &parts
            .iter()
            .find(|p| p.name == src.workbook_part)
            .ok_or("the chart's workbook is missing")?
            .data;
        let bytes = core::write_workbook(wb, &src.sheet, &src.table, table)?;
        out.push((src.workbook_part.clone(), bytes));
    }
    out.insert(0, (src.chart_part.clone(), xml::write_doc(&doc)));
    Ok(out)
}

/// The next free name `{base}{n}{suffix}` among `taken`, `n` from 1 (or
/// none at all when `bare` and `{base}{suffix}` is free, as Word names its
/// first embedded workbook).
#[must_use]
pub fn next_name<'a>(
    taken: impl IntoIterator<Item = &'a str>,
    base: &str,
    suffix: &str,
    bare: bool,
) -> String {
    let mut any = false;
    let mut max = 0u32;
    for name in taken {
        let Some(mid) = name.strip_prefix(base).and_then(|r| r.strip_suffix(suffix)) else {
            continue;
        };
        if mid.is_empty() {
            any = true;
        } else if let Ok(n) = mid.parse::<u32>() {
            any = true;
            max = max.max(n);
        }
    }
    if bare && !any {
        return format!("{base}{suffix}");
    }
    format!("{base}{}{suffix}", max + 1)
}
