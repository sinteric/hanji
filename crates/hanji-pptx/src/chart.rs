//! Charts as `<chart …/>` lines (DESIGN.md §6 round 11 B): a chart frame
//! whose chart keeps its data in an embedded workbook in the usual layout
//! shows its type, title and data; a write changes the chart part and the
//! embedded workbook together, so the slide and *Edit Data* agree.

use std::collections::BTreeMap;

use hanji_core::Part;
use hanji_format::chart::{ChartData, DataSeries};
use hanji_format::ChartItem;
use hanji_package::chart::{self as core, ChartType, DataTable};
use hanji_package::opc;
use hanji_package::xml::{self, Element};

use crate::pml::c_nv_pr;

const CHART_URI: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
const REL_PACKAGE: &str = "package";

/// A slide's relationship to its chart.
pub const REL_CHART: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart";
const REL_EMBEDDED: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/package";
const REL_STYLE: &str = "http://schemas.microsoft.com/office/2011/relationships/chartStyle";
const REL_COLORS: &str = "http://schemas.microsoft.com/office/2011/relationships/chartColorStyle";
pub const CT_CHART: &str = "application/vnd.openxmlformats-officedocument.drawingml.chart+xml";
pub const CT_STYLE: &str = "application/vnd.ms-office.chartstyle+xml";
pub const CT_COLORS: &str = "application/vnd.ms-office.chartcolorstyle+xml";
pub const CT_XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
pub const CT_RELS: &str = "application/vnd.openxmlformats-package.relationships+xml";

/// 1980-01-01 00:00 as a DOS date and time.
const DOS_TIME: u32 = 0x0021_0000;

/// A new chart starts from what PowerPoint for Mac 16's *Insert › Chart ›
/// Column* wrote on 2026-12-04: its chart part, chart style and colours,
/// and its embedded workbook (without document properties), whose data
/// the new chart's then replaces.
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

/// A new chart's frame at `g`, its relationship id set once its chart part is.
pub fn new_frame(g: &hanji_format::Geom) -> Element {
    let mut e = xml::fragment(concat!(
        "<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id=\"0\" name=\"Chart\"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr>",
        "<p:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/></p:xfrm>",
        "<a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/chart\">",
        "<c:chart xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" r:id=\"\"/>",
        "</a:graphicData></a:graphic></p:graphicFrame>"
    ));
    crate::geom::write(&mut e, g).expect("a new chart frame has p:xfrm");
    e
}

/// Sets the relationship id of the chart a frame shows.
pub fn set_frame_rid(el: &mut Element, rid: &str) -> Result<(), String> {
    let data = el
        .child_mut("a:graphic")
        .and_then(|g| g.child_mut("a:graphicData"))
        .ok_or("the chart frame has no a:graphicData")?;
    let chart = data
        .elements_mut()
        .find(|c| c.local() == "chart")
        .ok_or("the chart frame has no c:chart")?;
    chart.set("r:id", rid);
    Ok(())
}

/// A part to put in the package: its name, its bytes and its content type.
pub type NewPart = (String, Vec<u8>, &'static str);

/// The names of a new chart's parts.
pub struct NewParts {
    pub chart: String,
    pub style: String,
    pub colors: String,
    pub workbook: String,
}

/// The parts of a new chart showing `w`, named `names`, with their
/// content types: its chart part and relationships, chart style, colours
/// and embedded workbook.
pub fn new_parts(w: &ChartItem, names: &NewParts) -> Result<Vec<NewPart>, String> {
    let ty = ChartType::from_name(&w.ty).ok_or_else(|| hanji_format::chart::type_problem(&w.ty))?;
    let mut doc = xml::parse(CHART_XML).map_err(|e| format!("the chart template: {e}"))?;
    let template = core::read(&doc.root).ok_or("the chart template does not read")?;
    let (sheet, old) = core::table_of(&template).ok_or("the chart template has no table")?;
    let new = table_of(&w.data);
    core::set_type(&mut doc.root, ty)?;
    core::set_title(&mut doc.root, w.title.as_deref())?;
    core::set_series(&mut doc.root, &core::refs_for(&sheet, &new))?;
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
    let book = hanji_package::package::write(&book).map_err(|e| e.to_string())?;
    let book = core::write_workbook(&book, &sheet, &old, &new)?;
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

/// The relationship id of the chart a graphic frame shows.
pub fn frame_rid(el: &Element) -> Option<String> {
    if !el.is("p:graphicFrame") {
        return None;
    }
    let data = el.child("a:graphic")?.child("a:graphicData")?;
    if data.get("uri").as_deref() != Some(CHART_URI) {
        return None;
    }
    data.elements()
        .find(|c| c.local() == "chart")
        .and_then(|c| c.get("r:id"))
}

/// Where a shown chart's data is: its chart part, its embedded workbook,
/// the sheet that holds the data, and the data as the chart caches it.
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

/// The data the text shows for `t`.
pub fn data_of(t: &DataTable) -> ChartData {
    ChartData {
        categories: t.categories.clone(),
        series: t
            .series
            .iter()
            .map(|(name, values)| DataSeries {
                name: name.clone(),
                values: values.clone(),
            })
            .collect(),
    }
}

fn table_of(d: &ChartData) -> DataTable {
    DataTable {
        categories: d.categories.clone(),
        series: d
            .series
            .iter()
            .map(|s| (s.name.clone(), s.values.clone()))
            .collect(),
    }
}

/// What a chart shows: its type, its title and its data.
#[derive(Clone, Debug, Default)]
pub struct Shown {
    pub ty: String,
    pub title: Option<String>,
    pub data: ChartData,
}

/// The charts of `part` the text shows, by relationship id.
pub fn charts_of(parts: &[Part], part: &str) -> BTreeMap<String, Shown> {
    opc::rels_of(parts, part)
        .into_iter()
        .filter(|r| !r.external && r.short_type() == "chart")
        .filter_map(|r| {
            let src = source(parts, part, &r.id)?;
            Some((
                r.id,
                Shown {
                    ty: src.chart.ty.name().to_string(),
                    title: src.chart.title.clone(),
                    data: data_of(&src.table),
                },
            ))
        })
        .collect()
}

/// The chart a frame shows, as the text writes it, with the frame's box
/// `geom`: `None` when the text keeps it.
pub fn item(
    el: &Element,
    charts: &BTreeMap<String, Shown>,
    geom: Option<hanji_format::Geom>,
) -> Option<ChartItem> {
    let shown = charts.get(&frame_rid(el)?)?;
    let pr = c_nv_pr(el)?;
    let id = pr.get("id").filter(|v| v.parse::<u32>().is_ok())?;
    Some(ChartItem {
        id: format!("s{id}"),
        name: pr.get("name").unwrap_or_default(),
        geom,
        ty: shown.ty.clone(),
        title: shown.title.clone(),
        data: shown.data.clone(),
    })
}

/// Writes `w`'s type, title and data into the chart a frame shows and its
/// embedded workbook: the changed parts, to put in the package. Nothing
/// when the chart already shows them.
pub fn write(
    parts: &[Part],
    part: &str,
    el: &Element,
    w: &ChartItem,
) -> Result<Vec<(String, Vec<u8>)>, String> {
    let rid = frame_rid(el).ok_or("the chart frame has no chart")?;
    let src = source(parts, part, &rid)
        .ok_or("this chart is kept as it is (it is not shown as a <chart/>)")?;
    let ty = ChartType::from_name(&w.ty).ok_or_else(|| hanji_format::chart::type_problem(&w.ty))?;
    let new = table_of(&w.data);
    if ty == src.chart.ty && w.title == src.chart.title && new == src.table {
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
    if w.title != src.chart.title {
        core::set_title(&mut doc.root, w.title.as_deref())?;
    }
    let mut out = vec![];
    if new != src.table {
        core::set_series(&mut doc.root, &core::refs_for(&src.sheet, &new))?;
        let wb = &parts
            .iter()
            .find(|p| p.name == src.workbook_part)
            .ok_or("the chart's workbook is missing")?
            .data;
        let bytes = core::write_workbook(wb, &src.sheet, &src.table, &new)?;
        out.push((src.workbook_part.clone(), bytes));
    }
    out.insert(0, (src.chart_part, xml::write_doc(&doc)));
    Ok(out)
}
