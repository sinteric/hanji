//! Charts as `<chart …/>` lines (DESIGN.md §6 round 11 B): a chart frame
//! whose chart keeps its data in an embedded workbook in the usual layout
//! shows its type, title and data; a write changes the chart part and the
//! embedded workbook together, so the slide and *Edit Data* agree.

use std::collections::BTreeMap;

use hanji_core::Part;
use hanji_format::chart::{ChartData, DataSeries};
use hanji_format::ChartItem;
use hanji_package::chart::{ChartType, DataTable};
use hanji_package::chart_parts;
use hanji_package::xml::{self, Element};

use crate::pml::c_nv_pr;

pub use hanji_package::chart_parts::{
    NewPart, NewParts, CT_CHART, CT_COLORS, CT_RELS, CT_STYLE, CT_XLSX, REL_CHART,
};

const CHART_URI: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";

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

/// The parts of a new chart showing `w`, named `names`, with their
/// content types: its chart part and relationships, chart style, colours
/// and embedded workbook.
pub fn new_parts(w: &ChartItem, names: &NewParts) -> Result<Vec<NewPart>, String> {
    let ty = ChartType::from_name(&w.ty).ok_or_else(|| hanji_format::chart::type_problem(&w.ty))?;
    chart_parts::new_parts(ty, w.title.as_deref(), &table_of(&w.data), names)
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
    chart_parts::sources(parts, part)
        .into_iter()
        .map(|(rid, src)| {
            (
                rid,
                Shown {
                    ty: src.chart.ty.name().to_string(),
                    title: src.chart.title.clone(),
                    data: data_of(&src.table),
                },
            )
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
    let src = chart_parts::source(parts, part, &rid)
        .ok_or("this chart is kept as it is (it is not shown as a <chart/>)")?;
    let ty = ChartType::from_name(&w.ty).ok_or_else(|| hanji_format::chart::type_problem(&w.ty))?;
    chart_parts::write(parts, &src, ty, w.title.as_deref(), &table_of(&w.data))
}
