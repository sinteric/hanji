//! DrawingML charts (a `c:chartSpace` part) as data: the chart's type, title
//! and series, the edits that change them the way Excel and PowerPoint write
//! them, and the embedded workbook a Presentation's or Document's chart keeps
//! its data in. Elements are matched by local name, so a chart written with
//! the chart namespace as its default namespace reads like a `c:` one.

use std::collections::{HashMap, HashSet};

use hanji_core::Part;

use crate::xml::{self, Doc, Element, Node};
use crate::{opc, package};

/// A chart type, named as the application's chart gallery names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChartType {
    Column,
    StackedColumn,
    PercentColumn,
    Bar,
    StackedBar,
    PercentBar,
    Line,
    StackedLine,
    Area,
    StackedArea,
    Pie,
    Doughnut,
    Scatter,
}

const TYPES: [ChartType; 13] = [
    ChartType::Column,
    ChartType::StackedColumn,
    ChartType::PercentColumn,
    ChartType::Bar,
    ChartType::StackedBar,
    ChartType::PercentBar,
    ChartType::Line,
    ChartType::StackedLine,
    ChartType::Area,
    ChartType::StackedArea,
    ChartType::Pie,
    ChartType::Doughnut,
    ChartType::Scatter,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
    Fill,
    Stroke,
    Slice,
}

impl ChartType {
    /// The gallery name: `column`, `stacked-column`, `percent-column`, `bar`,
    /// `stacked-bar`, `percent-bar`, `line`, `stacked-line`, `area`,
    /// `stacked-area`, `pie`, `doughnut` or `scatter`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            ChartType::Column => "column",
            ChartType::StackedColumn => "stacked-column",
            ChartType::PercentColumn => "percent-column",
            ChartType::Bar => "bar",
            ChartType::StackedBar => "stacked-bar",
            ChartType::PercentBar => "percent-bar",
            ChartType::Line => "line",
            ChartType::StackedLine => "stacked-line",
            ChartType::Area => "area",
            ChartType::StackedArea => "stacked-area",
            ChartType::Pie => "pie",
            ChartType::Doughnut => "doughnut",
            ChartType::Scatter => "scatter",
        }
    }

    /// The type a gallery name ([`ChartType::name`]) names.
    #[must_use]
    pub fn from_name(name: &str) -> Option<ChartType> {
        TYPES.into_iter().find(|t| t.name() == name)
    }

    fn plot(self) -> &'static str {
        match self {
            ChartType::Column
            | ChartType::StackedColumn
            | ChartType::PercentColumn
            | ChartType::Bar
            | ChartType::StackedBar
            | ChartType::PercentBar => "barChart",
            ChartType::Line | ChartType::StackedLine => "lineChart",
            ChartType::Area | ChartType::StackedArea => "areaChart",
            ChartType::Pie => "pieChart",
            ChartType::Doughnut => "doughnutChart",
            ChartType::Scatter => "scatterChart",
        }
    }

    fn plot_order(self) -> &'static [&'static str] {
        match self.plot() {
            "barChart" => BAR_CHART,
            "lineChart" => LINE_CHART,
            "areaChart" => AREA_CHART,
            "pieChart" => PIE_CHART,
            "doughnutChart" => DOUGHNUT_CHART,
            _ => SCATTER_CHART,
        }
    }

    fn ser_order(self) -> &'static [&'static str] {
        match self.plot() {
            "barChart" => BAR_SER,
            "lineChart" => LINE_SER,
            "areaChart" => AREA_SER,
            "pieChart" | "doughnutChart" => PIE_SER,
            _ => SCATTER_SER,
        }
    }

    fn bar_dir(self) -> Option<&'static str> {
        match self {
            ChartType::Column | ChartType::StackedColumn | ChartType::PercentColumn => Some("col"),
            ChartType::Bar | ChartType::StackedBar | ChartType::PercentBar => Some("bar"),
            _ => None,
        }
    }

    fn grouping(self) -> Option<&'static str> {
        match self {
            ChartType::Column | ChartType::Bar => Some("clustered"),
            ChartType::StackedColumn
            | ChartType::StackedBar
            | ChartType::StackedLine
            | ChartType::StackedArea => Some("stacked"),
            ChartType::PercentColumn | ChartType::PercentBar => Some("percentStacked"),
            ChartType::Line | ChartType::Area => Some("standard"),
            _ => None,
        }
    }

    fn family(self) -> Family {
        match self.plot() {
            "lineChart" | "scatterChart" => Family::Stroke,
            "pieChart" | "doughnutChart" => Family::Slice,
            _ => Family::Fill,
        }
    }

    fn has_axes(self) -> bool {
        self.family() != Family::Slice
    }

    fn horizontal(self) -> bool {
        self.bar_dir() == Some("bar")
    }
}

/// A series name: a reference to a cell with its cached text, a literal, or none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Text {
    Ref { f: String, cached: String },
    Literal(String),
    None,
}

/// A series' categories or values: the reference they come from (`None` for a
/// literal list) and the cached points, `None` for a gap. Numbers are kept as
/// the text the file or the caller gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Values {
    pub f: Option<String>,
    pub points: Vec<Option<String>>,
}

/// One series. For a scatter chart the categories are its x values and the
/// values its y values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Series {
    pub name: Text,
    pub categories: Option<Values>,
    pub values: Values,
}

/// What a chart shows as text: its type, its own title and its series.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chart {
    pub ty: ChartType,
    pub title: Option<String>,
    pub series: Vec<Series>,
}

/// The data of an embedded sheet in the usual layout: categories down column
/// A from row 2, one series per column from B with its name in row 1.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DataTable {
    pub categories: Vec<String>,
    pub series: Vec<(String, Vec<Option<String>>)>,
}

const A_NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const C16_NS: &str = "http://schemas.microsoft.com/office/drawing/2014/chart";
const C16_URI: &str = "{C3380CC4-5D6E-409C-BE32-E72D297353CC}";
const UNSUPPORTED: &str =
    "the chart is not a type hanji can change (a combination, 3-D or other chart)";
const MAX_POINTS: usize = 1 << 20;
const MAX_ROWS: usize = 1_048_576;
const MAX_COLS: usize = 16_384;
const FIRST_AXIS_IDS: [u64; 2] = [1_262_616_576, 1_262_618_368];

const CHART: &[&str] = &[
    "title",
    "autoTitleDeleted",
    "pivotFmts",
    "view3D",
    "floor",
    "sideWall",
    "backWall",
    "plotArea",
    "legend",
    "plotVisOnly",
    "dispBlanksAs",
    "showDLblsOverMax",
    "extLst",
];
const TITLE: &[&str] = &["tx", "layout", "overlay", "spPr", "txPr", "extLst"];
const BAR_CHART: &[&str] = &[
    "barDir",
    "grouping",
    "varyColors",
    "ser",
    "dLbls",
    "gapWidth",
    "overlap",
    "serLines",
    "axId",
    "extLst",
];
const LINE_CHART: &[&str] = &[
    "grouping",
    "varyColors",
    "ser",
    "dLbls",
    "dropLines",
    "hiLowLines",
    "upDownBars",
    "marker",
    "smooth",
    "axId",
    "extLst",
];
const AREA_CHART: &[&str] = &[
    "grouping",
    "varyColors",
    "ser",
    "dLbls",
    "dropLines",
    "axId",
    "extLst",
];
const PIE_CHART: &[&str] = &["varyColors", "ser", "dLbls", "firstSliceAng", "extLst"];
const DOUGHNUT_CHART: &[&str] = &[
    "varyColors",
    "ser",
    "dLbls",
    "firstSliceAng",
    "holeSize",
    "extLst",
];
const SCATTER_CHART: &[&str] = &[
    "scatterStyle",
    "varyColors",
    "ser",
    "dLbls",
    "axId",
    "extLst",
];
const BAR_SER: &[&str] = &[
    "idx",
    "order",
    "tx",
    "spPr",
    "invertIfNegative",
    "pictureOptions",
    "dPt",
    "dLbls",
    "trendline",
    "errBars",
    "cat",
    "val",
    "shape",
    "extLst",
];
const LINE_SER: &[&str] = &[
    "idx",
    "order",
    "tx",
    "spPr",
    "marker",
    "dPt",
    "dLbls",
    "trendline",
    "errBars",
    "cat",
    "val",
    "smooth",
    "extLst",
];
const AREA_SER: &[&str] = &[
    "idx",
    "order",
    "tx",
    "spPr",
    "pictureOptions",
    "dPt",
    "dLbls",
    "trendline",
    "errBars",
    "cat",
    "val",
    "extLst",
];
const PIE_SER: &[&str] = &[
    "idx",
    "order",
    "tx",
    "spPr",
    "explosion",
    "dPt",
    "dLbls",
    "cat",
    "val",
    "extLst",
];
const SCATTER_SER: &[&str] = &[
    "idx",
    "order",
    "tx",
    "spPr",
    "marker",
    "dPt",
    "dLbls",
    "trendline",
    "errBars",
    "xVal",
    "yVal",
    "smooth",
    "extLst",
];
const ANY_SER: &[&str] = &[
    "idx",
    "order",
    "tx",
    "spPr",
    "invertIfNegative",
    "pictureOptions",
    "explosion",
    "marker",
    "dPt",
    "dLbls",
    "trendline",
    "errBars",
    "cat",
    "val",
    "xVal",
    "yVal",
    "shape",
    "smooth",
    "bubbleSize",
    "bubble3D",
    "extLst",
];
const DLBLS: &[&str] = &[
    "dLbl",
    "delete",
    "numFmt",
    "spPr",
    "txPr",
    "dLblPos",
    "showLegendKey",
    "showVal",
    "showCatName",
    "showSerName",
    "showPercent",
    "showBubbleSize",
    "separator",
    "showLeaderLines",
    "leaderLines",
    "extLst",
];
const AX_SHARED: &[&str] = &[
    "axId",
    "scaling",
    "delete",
    "axPos",
    "majorGridlines",
    "minorGridlines",
    "title",
    "numFmt",
    "majorTickMark",
    "minorTickMark",
    "tickLblPos",
    "spPr",
    "txPr",
    "crossAx",
    "crosses",
    "crossesAt",
];
const VAL_AX: &[&str] = &[
    "axId",
    "scaling",
    "delete",
    "axPos",
    "majorGridlines",
    "minorGridlines",
    "title",
    "numFmt",
    "majorTickMark",
    "minorTickMark",
    "tickLblPos",
    "spPr",
    "txPr",
    "crossAx",
    "crosses",
    "crossesAt",
    "crossBetween",
    "majorUnit",
    "minorUnit",
    "dispUnits",
    "extLst",
];
const AXES: &[&str] = &["catAx", "valAx", "dateAx", "serAx"];
const COLOR_VARIATIONS: &[&[(&str, &str)]] = &[
    &[],
    &[("lumMod", "60000")],
    &[("lumMod", "80000"), ("lumOff", "20000")],
    &[("lumMod", "80000")],
    &[("lumMod", "60000"), ("lumOff", "40000")],
    &[("lumMod", "50000")],
    &[("lumMod", "70000"), ("lumOff", "30000")],
    &[("lumMod", "70000")],
    &[("lumMod", "50000"), ("lumOff", "50000")],
];

fn kid<'a>(e: &'a Element, local: &str) -> Option<&'a Element> {
    e.elements().find(|x| x.local() == local)
}

fn kid_mut<'a>(e: &'a mut Element, local: &str) -> Option<&'a mut Element> {
    e.elements_mut().find(|x| x.local() == local)
}

fn kids<'a>(e: &'a Element, local: &'a str) -> impl Iterator<Item = &'a Element> + 'a {
    e.elements().filter(move |x| x.local() == local)
}

fn val_of(e: &Element, local: &str) -> Option<String> {
    kid(e, local).and_then(|x| x.get("val"))
}

fn text(e: &Element) -> String {
    let mut s = String::new();
    for n in &e.children {
        match n {
            Node::Text(t) => s.push_str(&xml::unescape(t)),
            Node::CData(t) => s.push_str(t),
            _ => {}
        }
    }
    s
}

fn remove_kids(e: &mut Element, locals: &[&str]) {
    e.children
        .retain(|n| !matches!(n, Node::El(x) if locals.contains(&x.local())));
}

fn replace_or_insert(parent: &mut Element, el: Element, order: &[&str]) {
    match kid_mut(parent, el.local()) {
        Some(old) => *old = el,
        None => xml::insert_ordered(parent, el, order),
    }
}

fn set_val(parent: &mut Element, local: &str, v: &str, order: &[&str], ns: &Ns) {
    match kid_mut(parent, local) {
        Some(e) => e.set("val", v),
        None => xml::insert_ordered(parent, ns.cv(local, v), order),
    }
}

fn prefix_of(name: &str) -> String {
    name.rsplit_once(':')
        .map_or(String::new(), |(p, _)| format!("{p}:"))
}

fn rename(e: &mut Element, local: &str) {
    e.name = format!("{}{local}", prefix_of(&e.name));
}

fn with(mut e: Element, children: Vec<Element>) -> Element {
    e.children.extend(children.into_iter().map(Node::El));
    e
}

fn leaf(mut e: Element, s: &str) -> Element {
    if !s.is_empty() {
        e.children.push(Node::Text(xml::escape_text(s)));
    }
    e
}

struct Ns {
    c: String,
    a: String,
}

impl Ns {
    fn of(root: &mut Element) -> Ns {
        let c = prefix_of(&root.name);
        let bound = root.attrs.iter().find_map(|(k, v)| {
            xml::ns_prefix(k).filter(|p| !p.is_empty() && xml::unescape(v) == A_NS)
        });
        let a = match bound {
            Some(p) => format!("{p}:"),
            None => {
                let p = if root.attr("xmlns:a").is_none() {
                    "a"
                } else {
                    "dml"
                };
                root.attrs.push((format!("xmlns:{p}"), A_NS.to_string()));
                format!("{p}:")
            }
        };
        Ns { c, a }
    }

    fn c(&self, local: &str) -> Element {
        Element::new(&format!("{}{local}", self.c))
    }

    fn cv(&self, local: &str, v: &str) -> Element {
        self.c(local).with_attr("val", v)
    }

    fn a(&self, local: &str) -> Element {
        Element::new(&format!("{}{local}", self.a))
    }
}

/// The chart a `c:chartSpace` root shows, or `None` when hanji cannot show
/// it as data: more than one plot (a combination chart), a 3-D or other type
/// [`ChartType`] does not name, a percent-stacked line or area chart,
/// multi-level categories, or a series without values.
#[must_use]
pub fn read(chart_space: &Element) -> Option<Chart> {
    let chart = kid(chart_space, "chart")?;
    let plot = plot_of(chart_space)?;
    let ty = type_of(plot)?;
    let scatter = ty == ChartType::Scatter;
    let series = kids(plot, "ser")
        .map(|s| series_of(s, scatter))
        .collect::<Option<Vec<_>>>()?;
    Some(Chart {
        ty,
        title: title_of(chart),
        series,
    })
}

/// A short label for the chart a `c:chartSpace` root shows, for a
/// placeholder's summary: its type and its title, `pie "Sales"`. A type
/// [`ChartType`] does not name keeps its element's name (`bar3D`); more than
/// one plot is `combination`.
#[must_use]
pub fn label(chart_space: &Element) -> String {
    let plots: Vec<&Element> = plot_area(chart_space)
        .map(|a| {
            a.elements()
                .filter(|e| e.local().ends_with("Chart"))
                .collect()
        })
        .unwrap_or_default();
    let ty = match plots.as_slice() {
        [] => "chart".to_string(),
        [p] => type_of(p).map_or_else(
            || p.local().trim_end_matches("Chart").to_string(),
            |t| t.name().to_string(),
        ),
        _ => "combination".to_string(),
    };
    match kid(chart_space, "chart").and_then(title_of) {
        Some(t) => format!("{ty} \"{}\"", crate::clip(&t, 30)),
        None => ty,
    }
}

fn plot_area(root: &Element) -> Option<&Element> {
    kid(kid(root, "chart")?, "plotArea")
}

fn plot_area_mut(root: &mut Element) -> Option<&mut Element> {
    kid_mut(kid_mut(root, "chart")?, "plotArea")
}

fn plot_position(area: &Element) -> Option<usize> {
    let mut plots = area
        .children
        .iter()
        .enumerate()
        .filter(|(_, n)| matches!(n, Node::El(e) if e.local().ends_with("Chart")));
    let (k, n) = plots.next()?;
    if plots.next().is_some() {
        return None;
    }
    match n {
        Node::El(e) => type_of(e).map(|_| k),
        _ => None,
    }
}

fn plot_of(root: &Element) -> Option<&Element> {
    let area = plot_area(root)?;
    match area.children.get(plot_position(area)?)? {
        Node::El(e) => Some(e),
        _ => None,
    }
}

fn type_of(plot: &Element) -> Option<ChartType> {
    let grouping = val_of(plot, "grouping");
    match plot.local() {
        "barChart" => {
            let dir = val_of(plot, "barDir").unwrap_or_else(|| "col".into());
            let grouping = grouping.unwrap_or_else(|| "clustered".into());
            match (dir.as_str(), grouping.as_str()) {
                ("col", "clustered" | "standard") => Some(ChartType::Column),
                ("col", "stacked") => Some(ChartType::StackedColumn),
                ("col", "percentStacked") => Some(ChartType::PercentColumn),
                ("bar", "clustered" | "standard") => Some(ChartType::Bar),
                ("bar", "stacked") => Some(ChartType::StackedBar),
                ("bar", "percentStacked") => Some(ChartType::PercentBar),
                _ => None,
            }
        }
        "lineChart" => match grouping.as_deref().unwrap_or("standard") {
            "standard" => Some(ChartType::Line),
            "stacked" => Some(ChartType::StackedLine),
            _ => None,
        },
        "areaChart" => match grouping.as_deref().unwrap_or("standard") {
            "standard" => Some(ChartType::Area),
            "stacked" => Some(ChartType::StackedArea),
            _ => None,
        },
        "pieChart" => Some(ChartType::Pie),
        "doughnutChart" => Some(ChartType::Doughnut),
        "scatterChart" => Some(ChartType::Scatter),
        _ => None,
    }
}

fn data_names(scatter: bool) -> (&'static str, &'static str) {
    if scatter {
        ("xVal", "yVal")
    } else {
        ("cat", "val")
    }
}

fn series_of(ser: &Element, scatter: bool) -> Option<Series> {
    let (cat, val) = data_names(scatter);
    let name = match kid(ser, "tx") {
        None => Text::None,
        Some(tx) => match (kid(tx, "strRef"), kid(tx, "v")) {
            (Some(r), _) => Text::Ref {
                f: kid(r, "f").map(text).unwrap_or_default(),
                cached: joined(points_of(kid(r, "strCache"))?),
            },
            (None, Some(v)) => Text::Literal(text(v)),
            (None, None) => Text::None,
        },
    };
    let categories = match kid(ser, cat) {
        None => None,
        Some(c) => Some(values_of(c)?),
    };
    let values = values_of(kid(ser, val)?)?;
    Some(Series {
        name,
        categories,
        values,
    })
}

fn joined(points: Vec<Option<String>>) -> String {
    points.into_iter().flatten().collect::<Vec<_>>().join(" ")
}

fn values_of(holder: &Element) -> Option<Values> {
    let data = holder.elements().next()?;
    let f = || Some(kid(data, "f").map(text).unwrap_or_default());
    match data.local() {
        "numRef" => Some(Values {
            f: f(),
            points: points_of(kid(data, "numCache"))?,
        }),
        "strRef" => Some(Values {
            f: f(),
            points: points_of(kid(data, "strCache"))?,
        }),
        "numLit" | "strLit" => Some(Values {
            f: None,
            points: points_of(Some(data))?,
        }),
        _ => None,
    }
}

fn points_of(cache: Option<&Element>) -> Option<Vec<Option<String>>> {
    let Some(cache) = cache else {
        return Some(vec![]);
    };
    let pts = kids(cache, "pt")
        .map(|p| {
            let i = p.get("idx")?.trim().parse::<usize>().ok()?;
            Some((i, kid(p, "v").map(text).unwrap_or_default()))
        })
        .collect::<Option<Vec<_>>>()?;
    let n = match val_of(cache, "ptCount") {
        Some(n) => n.trim().parse::<usize>().ok()?,
        None => pts.iter().map(|p| p.0 + 1).max().unwrap_or(0),
    };
    if n > MAX_POINTS {
        return None;
    }
    let mut out = vec![None; n];
    for (i, v) in pts {
        if let Some(slot) = out.get_mut(i) {
            *slot = Some(v);
        }
    }
    Some(out)
}

fn title_of(chart: &Element) -> Option<String> {
    let tx = kid(kid(chart, "title")?, "tx")?;
    let s = match kid(tx, "rich") {
        Some(rich) => kids(rich, "p")
            .map(paragraph_text)
            .collect::<Vec<_>>()
            .join("\n"),
        None => joined(points_of(kid(kid(tx, "strRef")?, "strCache"))?),
    };
    (!s.trim().is_empty()).then_some(s)
}

fn paragraph_text(p: &Element) -> String {
    let mut s = String::new();
    for e in p.elements() {
        match e.local() {
            "r" | "fld" => s.push_str(&kid(e, "t").map(text).unwrap_or_default()),
            "br" => s.push('\n'),
            _ => {}
        }
    }
    s
}

/// Change the chart's type as Excel's *Change Chart Type* writes it: the plot
/// element is rewritten for the new type, every series is kept with the
/// per-series elements the new type allows, and the axes are removed (pie,
/// doughnut), added (from a pie or doughnut) or kept. An unchanged type
/// changes nothing. Fails on a chart [`read`] does not show.
pub fn set_type(root: &mut Element, ty: ChartType) -> Result<(), String> {
    let from = read(root).ok_or(UNSUPPORTED)?.ty;
    if from == ty {
        return Ok(());
    }
    let ns = Ns::of(root);
    let mut used = HashSet::new();
    root.walk(&mut |e| {
        if matches!(e.local(), "axId" | "crossAx") {
            if let Some(v) = e.get("val") {
                used.insert(v);
            }
        }
    });
    let area = plot_area_mut(root).ok_or(UNSUPPORTED)?;
    let k = plot_position(area).ok_or(UNSUPPORTED)?;
    let Node::El(old) = area.children.remove(k) else {
        return Err(UNSUPPORTED.into());
    };
    let old_ids: Vec<String> = kids(&old, "axId").filter_map(|e| e.get("val")).collect();
    let mut order = vec!["layout", ty.plot()];
    order.extend(AXES);
    order.extend(["dTable", "spPr", "extLst"]);
    let ids = if !ty.has_axes() {
        remove_kids(area, AXES);
        vec![]
    } else if from.has_axes() && old_ids.len() == 2 {
        convert_axes(area, &old_ids, from, ty, &ns);
        old_ids
    } else {
        let ids = fresh_ids(&used);
        for ax in new_axes(ty, &ids, &ns) {
            xml::insert_ordered(area, ax, &order);
        }
        ids
    };
    let plot = rebuild_plot(&old, from, ty, &ids, &ns);
    xml::insert_ordered(area, plot, &order);
    Ok(())
}

fn fresh_ids(used: &HashSet<String>) -> Vec<String> {
    let mut ids = vec![];
    for start in FIRST_AXIS_IDS {
        let mut id = start;
        while used.contains(&id.to_string()) || ids.contains(&id.to_string()) {
            id += 1;
        }
        ids.push(id.to_string());
    }
    ids
}

fn new_axes(ty: ChartType, ids: &[String], ns: &Ns) -> Vec<Element> {
    let c = &ns.c;
    let (x, y) = (&ids[0], &ids[1]);
    let (x_pos, y_pos) = if ty.horizontal() {
        ("l", "b")
    } else {
        ("b", "l")
    };
    let shared = |id: &str, pos: &str, grid: bool, cross: &str| {
        format!(
            "<{c}axId val=\"{id}\"/><{c}scaling><{c}orientation val=\"minMax\"/></{c}scaling>\
             <{c}delete val=\"0\"/><{c}axPos val=\"{pos}\"/>{}\
             <{c}numFmt formatCode=\"General\" sourceLinked=\"1\"/><{c}majorTickMark val=\"out\"/>\
             <{c}minorTickMark val=\"none\"/><{c}tickLblPos val=\"nextTo\"/>\
             <{c}crossAx val=\"{cross}\"/><{c}crosses val=\"autoZero\"/>",
            if grid {
                format!("<{c}majorGridlines/>")
            } else {
                String::new()
            }
        )
    };
    let scatter = ty == ChartType::Scatter;
    let between = if scatter { "midCat" } else { "between" };
    let first = if scatter {
        format!(
            "<{c}valAx>{}<{c}crossBetween val=\"midCat\"/></{c}valAx>",
            shared(x, x_pos, false, y)
        )
    } else {
        format!(
            "<{c}catAx>{}<{c}auto val=\"1\"/><{c}lblAlgn val=\"ctr\"/><{c}lblOffset val=\"100\"/>\
             <{c}noMultiLvlLbl val=\"0\"/></{c}catAx>",
            shared(x, x_pos, false, y)
        )
    };
    let second = format!(
        "<{c}valAx>{}<{c}crossBetween val=\"{between}\"/></{c}valAx>",
        shared(y, y_pos, true, x)
    );
    vec![xml::fragment(&first), xml::fragment(&second)]
}

fn convert_axes(area: &mut Element, ids: &[String], from: ChartType, ty: ChartType, ns: &Ns) {
    let flip = from.horizontal() != ty.horizontal();
    for ax in area.elements_mut() {
        if !AXES.contains(&ax.local()) {
            continue;
        }
        let Some(id) = val_of(ax, "axId") else {
            continue;
        };
        let first = id == ids[0];
        if !first && id != ids[1] {
            continue;
        }
        let order: &[&str] = if ax.local() == "valAx" {
            VAL_AX
        } else {
            AX_SHARED
        };
        if first && ty == ChartType::Scatter && ax.local() != "valAx" {
            *ax = shared_axis(ax, "valAx", ns);
            ax.children.push(Node::El(ns.cv("crossBetween", "midCat")));
        } else if first && from == ChartType::Scatter && ty != ChartType::Scatter {
            *ax = shared_axis(ax, "catAx", ns);
            for (k, v) in [
                ("auto", "1"),
                ("lblAlgn", "ctr"),
                ("lblOffset", "100"),
                ("noMultiLvlLbl", "0"),
            ] {
                ax.children.push(Node::El(ns.cv(k, v)));
            }
        } else if !first && ax.local() == "valAx" {
            if ty == ChartType::Scatter {
                set_val(ax, "crossBetween", "midCat", order, ns);
            } else if from == ChartType::Scatter {
                set_val(ax, "crossBetween", "between", order, ns);
            }
        }
        if flip {
            let pos = match (first, ty.horizontal()) {
                (true, true) | (false, false) => "l",
                _ => "b",
            };
            set_val(ax, "axPos", pos, AX_SHARED, ns);
        }
    }
}

fn shared_axis(ax: &Element, local: &str, ns: &Ns) -> Element {
    let mut out = ns.c(local);
    out.children = ax
        .elements()
        .filter(|e| AX_SHARED.contains(&e.local()))
        .cloned()
        .map(Node::El)
        .collect();
    out
}

fn rebuild_plot(old: &Element, from: ChartType, ty: ChartType, ids: &[String], ns: &Ns) -> Element {
    let same_plot = from.plot() == ty.plot();
    let mut kids_out: Vec<Element> = vec![];
    if let Some(d) = ty.bar_dir() {
        kids_out.push(ns.cv("barDir", d));
    }
    if ty == ChartType::Scatter {
        kids_out.push(ns.cv("scatterStyle", "lineMarker"));
    }
    if let Some(g) = ty.grouping() {
        kids_out.push(ns.cv("grouping", g));
    }
    let vary = if ty.family() == Family::Slice {
        "1"
    } else {
        "0"
    };
    kids_out.push(ns.cv("varyColors", vary));
    kids_out.extend(kids(old, "ser").map(|s| convert_ser(s, from, ty, ns)));
    kids_out.push(data_labels(old, ty, ns));
    let old_kid = |local: &str| kid(old, local).cloned();
    match ty.plot() {
        "barChart" => {
            kids_out.push(
                old_kid("gapWidth")
                    .filter(|_| same_plot)
                    .unwrap_or_else(|| ns.cv("gapWidth", "150")),
            );
            if ty.grouping() != Some("clustered") {
                kids_out.push(ns.cv("overlap", "100"));
            } else if same_plot && from.grouping() == Some("clustered") {
                kids_out.extend(old_kid("overlap"));
            }
        }
        "lineChart" if same_plot => {
            for local in ["dropLines", "hiLowLines", "upDownBars", "marker", "smooth"] {
                kids_out.extend(old_kid(local));
            }
        }
        "lineChart" => kids_out.push(ns.cv("smooth", "0")),
        "areaChart" if same_plot => kids_out.extend(old_kid("dropLines")),
        "pieChart" | "doughnutChart" => {
            kids_out.push(
                old_kid("firstSliceAng")
                    .filter(|_| from.family() == Family::Slice)
                    .unwrap_or_else(|| ns.cv("firstSliceAng", "0")),
            );
            if ty == ChartType::Doughnut {
                kids_out.push(
                    old_kid("holeSize")
                        .filter(|_| from == ChartType::Doughnut)
                        .unwrap_or_else(|| ns.cv("holeSize", "50")),
                );
            }
        }
        _ => {}
    }
    kids_out.extend(ids.iter().map(|id| ns.cv("axId", id)));
    kids_out.extend(old_kid("extLst"));
    with(ns.c(ty.plot()), kids_out)
}

fn drop_label_positions(e: &mut Element) {
    e.walk_mut(&mut |x| remove_kids(x, &["dLblPos"]));
}

fn data_labels(old: &Element, ty: ChartType, ns: &Ns) -> Element {
    let mut d = kid(old, "dLbls").cloned().unwrap_or_else(|| {
        let flags = [
            "showLegendKey",
            "showVal",
            "showCatName",
            "showSerName",
            "showPercent",
            "showBubbleSize",
        ];
        with(ns.c("dLbls"), flags.iter().map(|f| ns.cv(f, "0")).collect())
    });
    drop_label_positions(&mut d);
    if ty.family() == Family::Slice {
        if kid(&d, "delete").is_none() && kid(&d, "showLeaderLines").is_none() {
            xml::insert_ordered(&mut d, ns.cv("showLeaderLines", "1"), DLBLS);
        }
    } else {
        remove_kids(&mut d, &["showLeaderLines", "leaderLines"]);
    }
    d
}

fn ser_index(ser: &Element) -> usize {
    val_of(ser, "idx")
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0)
}

fn convert_ser(ser: &Element, from: ChartType, ty: ChartType, ns: &Ns) -> Element {
    let order = ty.ser_order();
    let to_scatter = ty == ChartType::Scatter;
    let family_change = from.family() != ty.family();
    let slice_change = (from.family() == Family::Slice) != (ty.family() == Family::Slice);
    let idx = ser_index(ser);
    let mut kept: Vec<Element> = vec![];
    for e in ser.elements() {
        let mut e = e.clone();
        let local = match (e.local(), to_scatter) {
            ("cat", true) => "xVal",
            ("val", true) => "yVal",
            ("xVal", false) => "cat",
            ("yVal", false) => "val",
            (l, _) => l,
        }
        .to_string();
        rename(&mut e, &local);
        if ANY_SER.contains(&local.as_str()) && !order.contains(&local.as_str()) {
            continue;
        }
        if local == "dPt" && slice_change {
            continue;
        }
        if local == "spPr" && family_change {
            let color = (from.family() != Family::Slice)
                .then(|| series_color_of(&e))
                .flatten();
            e = family_shape(ty.family(), color, idx, ns);
        }
        drop_label_positions(&mut e);
        kept.push(e);
    }
    let has = |kept: &[Element], local: &str| kept.iter().any(|e| e.local() == local);
    match ty.plot() {
        "barChart" if !has(&kept, "invertIfNegative") => {
            kept.push(ns.cv("invertIfNegative", "0"));
        }
        "lineChart" => {
            if !has(&kept, "marker") {
                kept.push(with(ns.c("marker"), vec![ns.cv("symbol", "none")]));
            }
            if !has(&kept, "smooth") {
                kept.push(ns.cv("smooth", "0"));
            }
        }
        "scatterChart" if !has(&kept, "smooth") => kept.push(ns.cv("smooth", "0")),
        _ => {}
    }
    let rank = |e: &Element| {
        order
            .iter()
            .position(|x| *x == e.local())
            .unwrap_or(order.len())
    };
    kept.sort_by_key(|e| rank(e));
    with(ser.shell(), kept)
}

fn series_color_of(sp: &Element) -> Option<Element> {
    let fill = kid(sp, "solidFill").or_else(|| kid(kid(sp, "ln")?, "solidFill"))?;
    fill.elements().next().cloned()
}

fn series_color(idx: usize, ns: &Ns) -> Element {
    let variation = COLOR_VARIATIONS[(idx / 6) % COLOR_VARIATIONS.len()];
    with(
        ns.a("schemeClr")
            .with_attr("val", &format!("accent{}", idx % 6 + 1)),
        variation
            .iter()
            .map(|(k, v)| ns.a(k).with_attr("val", v))
            .collect(),
    )
}

fn family_shape(family: Family, color: Option<Element>, idx: usize, ns: &Ns) -> Element {
    let color = color.unwrap_or_else(|| series_color(idx, ns));
    let fill = |c: Element| with(ns.a("solidFill"), vec![c]);
    let parts = match family {
        Family::Fill => vec![
            fill(color),
            with(ns.a("ln"), vec![ns.a("noFill")]),
            ns.a("effectLst"),
        ],
        Family::Stroke => vec![
            with(
                ns.a("ln").with_attr("w", "28575").with_attr("cap", "rnd"),
                vec![fill(color), ns.a("round")],
            ),
            ns.a("effectLst"),
        ],
        Family::Slice => vec![
            with(
                ns.a("ln").with_attr("w", "19050"),
                vec![fill(ns.a("schemeClr").with_attr("val", "lt1"))],
            ),
            ns.a("effectLst"),
        ],
    };
    with(ns.c("spPr"), parts)
}

fn has_accent(e: &Element) -> bool {
    let mut found = false;
    e.walk(&mut |x| {
        found |= x.local() == "schemeClr" && x.get("val").is_some_and(|v| v.starts_with("accent"));
    });
    found
}

fn recolor(e: &Element, idx: usize, ns: &Ns) -> Element {
    let mut e = e.clone();
    e.walk_mut(&mut |x| {
        for n in &mut x.children {
            if let Node::El(c) = n {
                if c.local() == "schemeClr" && c.get("val").is_some_and(|v| v.starts_with("accent"))
                {
                    let mut fresh = series_color(idx, ns);
                    fresh.name = format!("{}schemeClr", prefix_of(&c.name));
                    *c = fresh;
                }
            }
        }
    });
    e
}

/// Set the chart's own title: `None` removes it (and sets `autoTitleDeleted`,
/// so no series name shows as an automatic title); a text writes it as Excel
/// does, one paragraph per line, keeping an existing title's layout, shape
/// and text properties and its first run's properties.
pub fn set_title(root: &mut Element, title: Option<&str>) -> Result<(), String> {
    if kid(root, "chart").is_none() {
        return Err("the chart part has no c:chart".into());
    }
    let Some(title) = title else {
        let ns = Ns {
            c: prefix_of(&root.name),
            a: String::new(),
        };
        let chart = kid_mut(root, "chart").ok_or("the chart part has no c:chart")?;
        remove_kids(chart, &["title"]);
        set_val(chart, "autoTitleDeleted", "1", CHART, &ns);
        return Ok(());
    };
    let lang = val_of(root, "lang").unwrap_or_else(|| "en-US".into());
    let ns = Ns::of(root);
    let chart = kid_mut(root, "chart").ok_or("the chart part has no c:chart")?;
    let mut t = match chart
        .children
        .iter()
        .position(|n| matches!(n, Node::El(e) if e.local() == "title"))
    {
        Some(k) => match chart.children.remove(k) {
            Node::El(e) => e,
            _ => ns.c("title"),
        },
        None => ns.c("title"),
    };
    let rich = kid(&t, "tx").and_then(|tx| kid(tx, "rich"));
    let first_p = rich.and_then(|r| kid(r, "p"));
    let body = rich
        .and_then(|r| kid(r, "bodyPr"))
        .cloned()
        .unwrap_or_else(|| ns.a("bodyPr"));
    let list = rich
        .and_then(|r| kid(r, "lstStyle"))
        .cloned()
        .unwrap_or_else(|| ns.a("lstStyle"));
    let para = first_p
        .and_then(|p| kid(p, "pPr"))
        .cloned()
        .unwrap_or_else(|| with(ns.a("pPr"), vec![ns.a("defRPr")]));
    let run = first_p
        .and_then(|p| kid(p, "r"))
        .and_then(|r| kid(r, "rPr"))
        .cloned()
        .unwrap_or_else(|| {
            let r = ns.a("rPr").with_attr("lang", &lang);
            if lang == "en-US" {
                r
            } else {
                r.with_attr("altLang", "en-US")
            }
        });
    let mut rich_kids = vec![body, list];
    for line in title.split('\n') {
        let mut p = vec![para.clone()];
        if !line.is_empty() {
            p.push(with(ns.a("r"), vec![run.clone(), leaf(ns.a("t"), line)]));
        }
        rich_kids.push(with(ns.a("p"), p));
    }
    let tx = with(ns.c("tx"), vec![with(ns.c("rich"), rich_kids)]);
    replace_or_insert(&mut t, tx, TITLE);
    if kid(&t, "overlay").is_none() {
        xml::insert_ordered(&mut t, ns.cv("overlay", "0"), TITLE);
    }
    xml::insert_ordered(chart, t, CHART);
    set_val(chart, "autoTitleDeleted", "0", CHART, &ns);
    Ok(())
}

/// Make the chart's series match `series`: existing series are updated by
/// position (name, categories, values, their references and caches), new ones
/// are added with the next index and order, the look of the next series and
/// their own unique id, and series beyond `series` are removed. Fails when a
/// value is not a number, or on a chart [`read`] does not show.
pub fn set_series(root: &mut Element, series: &[Series]) -> Result<(), String> {
    for s in series {
        check_numbers(&s.values.points)?;
    }
    let ty = read(root).ok_or(UNSUPPORTED)?.ty;
    let ns = Ns::of(root);
    let area = plot_area_mut(root).ok_or(UNSUPPORTED)?;
    let k = plot_position(area).ok_or(UNSUPPORTED)?;
    let Some(Node::El(plot)) = area.children.get_mut(k) else {
        return Err(UNSUPPORTED.into());
    };
    let positions: Vec<usize> = plot
        .children
        .iter()
        .enumerate()
        .filter(|(_, n)| matches!(n, Node::El(e) if e.local() == "ser"))
        .map(|(i, _)| i)
        .collect();
    for &p in positions.iter().skip(series.len()).rev() {
        plot.children.remove(p);
    }
    for (s, &p) in series.iter().zip(&positions) {
        if let Node::El(e) = &mut plot.children[p] {
            update_ser(e, s, ty, &ns);
        }
    }
    for s in series.iter().skip(positions.len()) {
        let e = new_ser(plot, s, ty, &ns);
        xml::insert_ordered(plot, e, ty.plot_order());
    }
    Ok(())
}

fn check_numbers(points: &[Option<String>]) -> Result<(), String> {
    match points.iter().flatten().find(|p| !is_number(p)) {
        Some(p) => Err(format!("\"{p}\" is not a number; a chart plots numbers")),
        None => Ok(()),
    }
}

fn is_number(s: &str) -> bool {
    let s = s.trim();
    let s = s.strip_prefix(['-', '+']).unwrap_or(s);
    let (mantissa, exponent) = match s.find(['e', 'E']) {
        Some(k) => (&s[..k], Some(&s[k + 1..])),
        None => (s, None),
    };
    let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if !digits(int) || !digits(frac) || int.is_empty() && frac.is_empty() {
        return false;
    }
    match exponent {
        None => true,
        Some(e) => {
            let e = e.strip_prefix(['-', '+']).unwrap_or(e);
            !e.is_empty() && digits(e)
        }
    }
}

fn update_ser(ser: &mut Element, s: &Series, ty: ChartType, ns: &Ns) {
    let order = ty.ser_order();
    let (cat, val) = data_names(ty == ChartType::Scatter);
    match &s.name {
        Text::None => remove_kids(ser, &["tx"]),
        Text::Literal(v) => {
            replace_or_insert(ser, with(ns.c("tx"), vec![leaf(ns.c("v"), v)]), order);
        }
        Text::Ref { f, cached } => {
            let old = kid(ser, "tx").and_then(|t| kid(t, "strRef"));
            let point = (!cached.is_empty()).then(|| cached.clone());
            let r = data_element(ns, "strRef", Some(f), &[point], old, None);
            replace_or_insert(ser, with(ns.c("tx"), vec![r]), order);
        }
    }
    set_data(ser, cat, s.categories.as_ref(), false, order, ns);
    set_data(ser, val, Some(&s.values), true, order, ns);
}

fn set_data(
    ser: &mut Element,
    local: &str,
    values: Option<&Values>,
    numeric: bool,
    order: &[&str],
    ns: &Ns,
) {
    let Some(v) = values else {
        remove_kids(ser, &[local]);
        return;
    };
    let old = kid(ser, local).and_then(|h| h.elements().next());
    let old_kind = old.map(|o| o.local());
    let as_number = v.points.iter().flatten().all(|p| is_number(p))
        && (local == "xVal" || old_kind.is_some_and(|k| k.starts_with("num")));
    let kind = match (&v.f, numeric || as_number) {
        (Some(_), true) => "numRef",
        (None, true) => "numLit",
        (Some(_), false) => "strRef",
        (None, false) => "strLit",
    };
    let same = old.filter(|o| o.local() == kind);
    let format = kind.starts_with("num").then(|| {
        same.and_then(|o| {
            if kind == "numLit" {
                Some(o)
            } else {
                kid(o, "numCache")
            }
        })
        .and_then(|c| kid(c, "formatCode"))
        .map(text)
        .unwrap_or_else(|| "General".into())
    });
    let points: Vec<Option<String>> = if kind.starts_with("num") {
        v.points
            .iter()
            .map(|p| p.as_ref().map(|x| x.trim().to_string()))
            .collect()
    } else {
        v.points.clone()
    };
    let data = data_element(ns, kind, v.f.as_deref(), &points, same, format.as_deref());
    match kid_mut(ser, local) {
        Some(h) => h.children = vec![Node::El(data)],
        None => xml::insert_ordered(ser, with(ns.c(local), vec![data]), order),
    }
}

fn data_element(
    ns: &Ns,
    kind: &str,
    f: Option<&str>,
    points: &[Option<String>],
    old: Option<&Element>,
    format: Option<&str>,
) -> Element {
    let literal = kind.ends_with("Lit");
    let cache_name = if kind.starts_with("num") {
        "numCache"
    } else {
        "strCache"
    };
    let old_cache = old.and_then(|o| if literal { Some(o) } else { kid(o, cache_name) });
    let mut cache = vec![];
    if let Some(fc) = format {
        cache.push(leaf(ns.c("formatCode"), fc));
    }
    cache.push(ns.cv("ptCount", &points.len().to_string()));
    for (i, p) in points.iter().enumerate() {
        if let Some(p) = p {
            cache.push(with(
                ns.c("pt").with_attr("idx", &i.to_string()),
                vec![leaf(ns.c("v"), p)],
            ));
        }
    }
    cache.extend(old_cache.and_then(|c| kid(c, "extLst")).cloned());
    if literal {
        return with(ns.c(kind), cache);
    }
    let mut out = vec![
        leaf(ns.c("f"), f.unwrap_or_default()),
        with(ns.c(cache_name), cache),
    ];
    out.extend(old.and_then(|o| kid(o, "extLst")).cloned());
    with(ns.c(kind), out)
}

fn new_ser(plot: &Element, s: &Series, ty: ChartType, ns: &Ns) -> Element {
    let sers: Vec<&Element> = kids(plot, "ser").collect();
    let next = |local: &str| {
        sers.iter()
            .filter_map(|e| val_of(e, local)?.trim().parse::<usize>().ok())
            .max()
            .map_or(0, |m| m + 1)
    };
    let idx = next("idx");
    let order_no = next("order");
    let order = ty.ser_order();
    let mut e = with(
        ns.c("ser"),
        vec![
            ns.cv("idx", &idx.to_string()),
            ns.cv("order", &order_no.to_string()),
        ],
    );
    update_ser(&mut e, s, ty, ns);
    let last = sers.last().copied();
    if let Some(sp) = last.and_then(|l| kid(l, "spPr")) {
        let shape = if has_accent(sp) {
            recolor(sp, idx, ns)
        } else if ty.family() == Family::Slice {
            sp.clone()
        } else {
            family_shape(ty.family(), None, idx, ns)
        };
        xml::insert_ordered(&mut e, shape, order);
    }
    let marker = last
        .and_then(|l| kid(l, "marker"))
        .map(|m| recolor(m, idx, ns));
    match ty.plot() {
        "barChart" => xml::insert_ordered(&mut e, ns.cv("invertIfNegative", "0"), order),
        "lineChart" | "scatterChart" => {
            let none = with(ns.c("marker"), vec![ns.cv("symbol", "none")]);
            match (
                marker,
                ty == ChartType::Line || ty == ChartType::StackedLine,
            ) {
                (Some(m), _) => xml::insert_ordered(&mut e, m, order),
                (None, true) => xml::insert_ordered(&mut e, none, order),
                (None, false) => {}
            }
            xml::insert_ordered(&mut e, ns.cv("smooth", "0"), order);
        }
        _ => {}
    }
    if let Some((n, tail)) = unique_ids(&sers) {
        let id = format!("{{{:08X}-{tail}}}", n + 1);
        let ext = Element::new(&format!("{}ext", ns.c))
            .with_attr("uri", C16_URI)
            .with_attr("xmlns:c16", C16_NS);
        let ext = with(
            ext,
            vec![Element::new("c16:uniqueId").with_attr("val", &id)],
        );
        xml::insert_ordered(&mut e, with(ns.c("extLst"), vec![ext]), order);
    }
    e
}

fn unique_ids(sers: &[&Element]) -> Option<(u32, String)> {
    let mut best: Option<(u32, String)> = None;
    for s in sers {
        s.walk(&mut |x| {
            if x.local() != "uniqueId" {
                return;
            }
            let Some(v) = x.get("val") else {
                return;
            };
            let Some((head, tail)) = v
                .strip_prefix('{')
                .and_then(|v| v.strip_suffix('}'))
                .and_then(|v| v.split_once('-'))
            else {
                return;
            };
            if let Ok(n) = u32::from_str_radix(head, 16) {
                let max = best.as_ref().map_or(n, |b| b.0.max(n));
                best = Some((max, tail.to_string()));
            }
        });
    }
    best
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Area {
    sheet: String,
    c1: usize,
    r1: usize,
    c2: usize,
    r2: usize,
}

fn parse_cell(s: &str) -> Option<(usize, usize)> {
    let s = s.strip_prefix('$').unwrap_or(s);
    let k = s.find(|c: char| !c.is_ascii_alphabetic())?;
    let (letters, rest) = s.split_at(k);
    let digits = rest.strip_prefix('$').unwrap_or(rest);
    if letters.is_empty()
        || letters.len() > 3
        || digits.is_empty()
        || !digits.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let col = letters.bytes().fold(0usize, |n, b| {
        n * 26 + (b.to_ascii_uppercase() - b'A' + 1) as usize
    });
    let row = digits.parse::<usize>().ok()?;
    ((1..=MAX_COLS).contains(&col) && (1..=MAX_ROWS).contains(&row)).then_some((col, row))
}

fn parse_range(s: &str) -> Option<(usize, usize, usize, usize)> {
    let (a, b) = s.split_once(':').unwrap_or((s, s));
    let (c1, r1) = parse_cell(a)?;
    let (c2, r2) = parse_cell(b)?;
    Some((c1, r1, c2, r2))
}

fn parse_ref(f: &str) -> Option<Area> {
    let f = f.trim();
    let f = f.strip_prefix('=').unwrap_or(f);
    let (sheet, range) = if let Some(rest) = f.strip_prefix('\'') {
        let mut sheet = String::new();
        let mut chars = rest.char_indices();
        let mut end = None;
        while let Some((i, c)) = chars.next() {
            if c == '\'' {
                if rest[i + 1..].starts_with('\'') {
                    sheet.push('\'');
                    chars.next();
                } else {
                    end = Some(i + 1);
                    break;
                }
            } else {
                sheet.push(c);
            }
        }
        (sheet, rest[end?..].strip_prefix('!')?)
    } else {
        let (sheet, range) = f.rsplit_once('!')?;
        (sheet.to_string(), range)
    };
    let (c1, r1, c2, r2) = parse_range(range)?;
    Some(Area {
        sheet,
        c1,
        r1,
        c2,
        r2,
    })
}

fn column_name(mut n: usize) -> String {
    let mut s = vec![];
    while n > 0 {
        let d = (n - 1) % 26;
        s.push(b'A' + d as u8);
        n = (n - 1) / 26;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

fn cell_name(col: usize, row: usize) -> String {
    format!("{}{row}", column_name(col))
}

fn quote_sheet(sheet: &str) -> String {
    let upper = sheet.to_ascii_uppercase();
    let looks_like_reference = parse_cell(sheet).is_some()
        || upper == "R"
        || upper == "C"
        || upper.strip_prefix('R').is_some_and(|r| {
            r.split_once('C')
                .is_some_and(|(a, b)| a.bytes().chain(b.bytes()).all(|x| x.is_ascii_digit()))
        });
    let plain = !sheet.is_empty()
        && sheet
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '.')
        && !sheet.starts_with(|c: char| c.is_ascii_digit())
        && !looks_like_reference;
    if plain {
        sheet.to_string()
    } else {
        format!("'{}'", sheet.replace('\'', "''"))
    }
}

/// The chart's data as an embedded sheet's table, with that sheet's name,
/// when every series follows the usual layout on one sheet: its name in row 1
/// of column B, C, … in series order, the categories (the same for every
/// series) down column A from row 2, and its values down its own column over
/// the same rows. `None` otherwise.
#[must_use]
pub fn table_of(chart: &Chart) -> Option<(String, DataTable)> {
    let first = chart.series.first()?;
    let cat = first.categories.as_ref()?;
    let ca = parse_ref(cat.f.as_ref()?)?;
    if ca.c1 != 1 || ca.c2 != 1 || ca.r1 != 2 || ca.r2 < 2 {
        return None;
    }
    let n = ca.r2 - 1;
    let pad = |points: &[Option<String>]| -> Vec<Option<String>> {
        (0..n).map(|i| points.get(i).cloned().flatten()).collect()
    };
    let categories = pad(&cat.points)
        .into_iter()
        .map(Option::unwrap_or_default)
        .collect();
    let mut series = vec![];
    for (i, s) in chart.series.iter().enumerate() {
        let col = i + 2;
        let Text::Ref { f, cached } = &s.name else {
            return None;
        };
        let name = parse_ref(f)?;
        let at = |c1, r1, c2, r2| Area {
            sheet: ca.sheet.clone(),
            c1,
            r1,
            c2,
            r2,
        };
        let cats = s.categories.as_ref()?;
        let values = parse_ref(s.values.f.as_ref()?)?;
        if name != at(col, 1, col, 1)
            || parse_ref(cats.f.as_ref()?)? != ca
            || values != at(col, 2, col, ca.r2)
        {
            return None;
        }
        series.push((cached.clone(), pad(&s.values.points)));
    }
    Some((ca.sheet, DataTable { categories, series }))
}

/// The series of `table` in the usual layout on `sheet` ([`table_of`]), with
/// absolute references (`'My Sheet'!$B$2:$B$5`, the sheet quoted when it has
/// to be) and caches holding the table's text; an empty category is a gap.
#[must_use]
pub fn refs_for(sheet: &str, table: &DataTable) -> Vec<Series> {
    let q = quote_sheet(sheet);
    let n = table.categories.len();
    let last = n.max(1) + 1;
    let range = |col: usize| {
        let c = column_name(col);
        if last == 2 {
            format!("{q}!${c}$2")
        } else {
            format!("{q}!${c}$2:${c}${last}")
        }
    };
    let categories = Values {
        f: Some(range(1)),
        points: table
            .categories
            .iter()
            .map(|c| (!c.is_empty()).then(|| c.clone()))
            .collect(),
    };
    table
        .series
        .iter()
        .enumerate()
        .map(|(i, (name, values))| Series {
            name: Text::Ref {
                f: format!("{q}!${}$1", column_name(i + 2)),
                cached: name.clone(),
            },
            categories: Some(categories.clone()),
            values: Values {
                f: Some(range(i + 2)),
                points: (0..n).map(|j| values.get(j).cloned().flatten()).collect(),
            },
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Want {
    Str(String),
    Num(String),
}

fn want(t: &DataTable, row: usize, col: usize) -> Option<Want> {
    let text = |s: &String| (!s.is_empty()).then(|| Want::Str(s.clone()));
    match (row, col) {
        (1, 1) => None,
        (1, c) => t.series.get(c - 2).and_then(|s| text(&s.0)),
        (r, 1) => t.categories.get(r - 2).and_then(text),
        (r, c) => t
            .series
            .get(c - 2)?
            .1
            .get(r - 2)?
            .as_ref()
            .map(|v| Want::Num(v.trim().to_string())),
    }
}

struct Shared {
    part: Option<String>,
    doc: Option<Doc>,
    texts: Vec<String>,
    plain: HashMap<String, usize>,
    delta: i64,
}

impl Shared {
    fn load(parts: &[Part], part: Option<String>) -> Result<Shared, String> {
        let doc = match &part {
            Some(p) => Some(parse_part(parts, p)?),
            None => None,
        };
        let mut texts = vec![];
        let mut plain = HashMap::new();
        if let Some(d) = &doc {
            for (i, si) in kids(&d.root, "si").enumerate() {
                let mut s = String::new();
                for e in si.elements() {
                    match e.local() {
                        "t" => s.push_str(&text(e)),
                        "r" => s.push_str(&kid(e, "t").map(text).unwrap_or_default()),
                        _ => {}
                    }
                }
                if si.elements().count() == 1 && kid(si, "t").is_some() {
                    plain.entry(s.clone()).or_insert(i);
                }
                texts.push(s);
            }
        }
        Ok(Shared {
            part,
            doc,
            texts,
            plain,
            delta: 0,
        })
    }

    fn intern(&mut self, s: &str) -> Option<usize> {
        let doc = self.doc.as_mut()?;
        self.delta += 1;
        if let Some(&i) = self.plain.get(s) {
            return Some(i);
        }
        let px = prefix_of(&doc.root.name);
        let si = with(
            Element::new(&format!("{px}si")),
            vec![string_t(&format!("{px}t"), s)],
        );
        doc.root.children.push(Node::El(si));
        let i = self.texts.len();
        self.texts.push(s.to_string());
        self.plain.insert(s.to_string(), i);
        Some(i)
    }

    fn finish(mut self, parts: &mut [Part]) -> Result<(), String> {
        let (Some(part), Some(doc)) = (self.part.take(), self.doc.as_mut()) else {
            return Ok(());
        };
        if let Some(count) = doc.root.get("count") {
            let count = count.trim().parse::<i64>().unwrap_or(0) + self.delta;
            doc.root.set("count", &count.max(0).to_string());
        }
        if doc.root.get("uniqueCount").is_some() {
            doc.root.set("uniqueCount", &self.texts.len().to_string());
        }
        put_part(parts, &part, doc)
    }
}

fn string_t(name: &str, s: &str) -> Element {
    let t = Element::new(name);
    let t = if s.trim() != s {
        t.with_attr("xml:space", "preserve")
    } else {
        t
    };
    leaf(t, s)
}

fn parse_part(parts: &[Part], name: &str) -> Result<Doc, String> {
    let data =
        package::get(parts, name).ok_or_else(|| format!("the embedded workbook has no {name}"))?;
    xml::parse(data).map_err(|e| format!("{name}: {e}"))
}

fn put_part(parts: &mut [Part], name: &str, doc: &Doc) -> Result<(), String> {
    let p = parts
        .iter_mut()
        .find(|p| p.name == name)
        .ok_or_else(|| format!("the embedded workbook has no {name}"))?;
    p.data = xml::write_doc(doc);
    Ok(())
}

fn position(e: &Element) -> Option<(usize, usize)> {
    parse_cell(&e.get("r")?)
}

fn row_number(e: &Element) -> Option<usize> {
    e.get("r")?.trim().parse().ok()
}

fn find_cell(data: &Element, row: usize, col: usize) -> Option<&Element> {
    let r = kids(data, "row").find(|r| row_number(r) == Some(row))?;
    kids(r, "c").find(|c| position(c) == Some((col, row)))
}

/// Write `new` into the embedded workbook `xlsx` whose sheet `sheet` holds
/// `old` in the usual layout ([`table_of`]): changed cells are rewritten
/// (text as shared strings, or inline strings when the workbook has none;
/// numbers as written; a gap as no cell), each cell keeping its style, a new
/// row taking the style of the row above and a new column that of the column
/// to its left; cells of removed rows and columns go; the sheet's dimension
/// and an Excel table covering exactly the old data follow. Every other part
/// keeps its content. An unchanged table returns `xlsx` itself. Fails when a
/// value is not a number, a changed cell holds a formula, or a table only
/// overlaps the data.
pub fn write_workbook(
    xlsx: &[u8],
    sheet: &str,
    old: &DataTable,
    new: &DataTable,
) -> Result<Vec<u8>, String> {
    if old == new {
        return Ok(xlsx.to_vec());
    }
    for (_, values) in &new.series {
        check_numbers(values)?;
    }
    let (old_rows, old_cols) = (old.categories.len() + 1, old.series.len() + 1);
    let (new_rows, new_cols) = (new.categories.len() + 1, new.series.len() + 1);
    if new_rows > MAX_ROWS || new_cols > MAX_COLS {
        return Err("the chart's data does not fit in a sheet".into());
    }
    let mut parts = package::read(xlsx)?;
    let book = opc::rels_of(&parts, "")
        .into_iter()
        .find(|r| r.short_type() == "officeDocument" && !r.external)
        .map(|r| opc::resolve_target("", &r.target))
        .ok_or("the embedded workbook has no workbook part")?;
    let wb = parse_part(&parts, &book)?;
    let mut rid = None;
    wb.root.walk(&mut |e| {
        if rid.is_none() && e.local() == "sheet" && e.get("name").as_deref() == Some(sheet) {
            rid = e
                .attrs
                .iter()
                .find(|(k, _)| k.ends_with(":id"))
                .map(|(_, v)| xml::unescape(v));
        }
    });
    let rid = rid.ok_or_else(|| format!("the embedded workbook has no sheet {sheet:?}"))?;
    let rels = opc::rels_of(&parts, &book);
    let sheet_part = rels
        .iter()
        .find(|r| r.id == rid && !r.external)
        .map(|r| opc::resolve_target(&book, &r.target))
        .ok_or_else(|| format!("the sheet {sheet:?} has no part"))?;
    let sst_part = rels
        .iter()
        .find(|r| r.short_type() == "sharedStrings" && !r.external)
        .map(|r| opc::resolve_target(&book, &r.target));
    let mut shared = Shared::load(&parts, sst_part)?;
    let mut ws = parse_part(&parts, &sheet_part)?;
    let px = prefix_of(&ws.root.name);
    let data = kid_mut(&mut ws.root, "sheetData").ok_or("the sheet has no sheetData")?;
    for r in kids(data, "row") {
        let n = row_number(r).ok_or("a row of the embedded sheet has no number")?;
        if kids(r, "c").any(|c| position(c).is_none_or(|p| p.1 != n)) {
            return Err("a cell of the embedded sheet has no reference".into());
        }
    }
    let had_spans = kids(data, "row").any(|r| r.attr("spans").is_some());
    let rows = old_rows.max(new_rows);
    let cols = old_cols.max(new_cols);
    for r in 1..=rows {
        for c in 1..=cols {
            let in_old = r <= old_rows && c <= old_cols;
            let in_new = r <= new_rows && c <= new_cols;
            let target = if in_new { want(new, r, c) } else { None };
            if (r, c) == (1, 1)
                || !in_old && !in_new
                || in_old && in_new && want(old, r, c) == target
            {
                continue;
            }
            let grid = OldGrid {
                prefix: &px,
                rows: old_rows,
                cols: old_cols,
            };
            write_cell(data, &grid, (r, c), target, &mut shared)?;
        }
    }
    data.children.retain(|n| match n {
        Node::El(row) if row.local() == "row" => {
            row.has_elements() || row.attrs.iter().any(|(k, _)| k != "r" && k != "spans")
        }
        _ => true,
    });
    let mut bounds: Option<(usize, usize, usize, usize)> = None;
    for row in data.elements_mut().filter(|e| e.local() == "row") {
        let cols: Vec<usize> = kids(row, "c")
            .filter_map(|c| position(c).map(|p| p.0))
            .collect();
        let (Some(&lo), Some(&hi)) = (cols.iter().min(), cols.iter().max()) else {
            continue;
        };
        if had_spans {
            row.set("spans", &format!("{lo}:{hi}"));
        }
        let n = row_number(row).unwrap_or(1);
        bounds = Some(match bounds {
            None => (lo, n, hi, n),
            Some((a, b, c, d)) => (a.min(lo), b.min(n), c.max(hi), d.max(n)),
        });
    }
    let dimension = match bounds {
        None => "A1".to_string(),
        Some((c1, r1, c2, r2)) if (c1, r1) == (c2, r2) => cell_name(c1, r1),
        Some((c1, r1, c2, r2)) => format!("{}:{}", cell_name(c1, r1), cell_name(c2, r2)),
    };
    let header = find_cell(data, 1, 1)
        .map(|c| cell_text(c, &shared.texts))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| " ".into());
    if let Some(d) = kid_mut(&mut ws.root, "dimension") {
        d.set("ref", &dimension);
    }
    for rel in opc::rels_of(&parts, &sheet_part) {
        if rel.short_type() != "table" || rel.external {
            continue;
        }
        let part = opc::resolve_target(&sheet_part, &rel.target);
        let mut table = parse_part(&parts, &part)?;
        let Some(area) = table.root.get("ref").and_then(|r| parse_range(&r)) else {
            continue;
        };
        if area == (1, 1, old_cols, old_rows) {
            update_table(&mut table.root, &header, new, new_cols, new_rows)?;
            put_part(&mut parts, &part, &table)?;
        } else if overlaps(area, old_cols, old_rows) || overlaps(area, new_cols, new_rows) {
            return Err("a table in the embedded sheet overlaps the chart's data".into());
        }
    }
    put_part(&mut parts, &sheet_part, &ws)?;
    shared.finish(&mut parts)?;
    package::write(&parts)
}

fn overlaps(area: (usize, usize, usize, usize), cols: usize, rows: usize) -> bool {
    let (c1, r1, c2, r2) = area;
    c1.min(c2) <= cols && r1.min(r2) <= rows
}

fn cell_text(cell: &Element, shared: &[String]) -> String {
    let v = kid(cell, "v").map(text).unwrap_or_default();
    match cell.get("t").as_deref() {
        Some("s") => v
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|i| shared.get(i).cloned())
            .unwrap_or_default(),
        Some("inlineStr") => kid(cell, "is")
            .and_then(|is| kid(is, "t"))
            .map(text)
            .unwrap_or_default(),
        _ => v,
    }
}

struct OldGrid<'a> {
    prefix: &'a str,
    rows: usize,
    cols: usize,
}

fn write_cell(
    data: &mut Element,
    old: &OldGrid<'_>,
    (r, c): (usize, usize),
    target: Option<Want>,
    shared: &mut Shared,
) -> Result<(), String> {
    let (px, old_rows, old_cols) = (old.prefix, old.rows, old.cols);
    let name = cell_name(c, r);
    let existing = find_cell(data, r, c).cloned();
    if let Some(e) = &existing {
        if kid(e, "f").is_some() {
            return Err(format!("cell {name} of the embedded sheet holds a formula"));
        }
        if e.get("t").as_deref() == Some("s") {
            shared.delta -= 1;
        }
    }
    let Some(target) = target else {
        if let Some(row) = data
            .elements_mut()
            .find(|e| e.local() == "row" && row_number(e) == Some(r))
        {
            row.children.retain(
                |n| !matches!(n, Node::El(x) if x.local() == "c" && position(x) == Some((c, r))),
            );
        }
        return Ok(());
    };
    let style = match &existing {
        Some(e) => e.get("s"),
        None if c > old_cols && r <= old_rows => find_cell(data, r, c - 1).and_then(|x| x.get("s")),
        None if r > 1 => find_cell(data, r - 1, c).and_then(|x| x.get("s")),
        None => None,
    };
    let numeric_cell = existing.as_ref().is_some_and(|e| {
        matches!(e.get("t").as_deref(), None | Some("n")) && kid(e, "v").is_some()
    });
    let target = match target {
        Want::Str(s) if c == 1 && numeric_cell && is_number(&s) => Want::Num(s.trim().to_string()),
        t => t,
    };
    let mut cell = match &existing {
        Some(e) => {
            let mut x = e.shell();
            x.attrs
                .retain(|(k, _)| !matches!(k.as_str(), "t" | "cm" | "vm"));
            x
        }
        None => {
            let x = Element::new(&format!("{px}c")).with_attr("r", &name);
            match &style {
                Some(s) => x.with_attr("s", s),
                None => x,
            }
        }
    };
    match target {
        Want::Num(v) => cell
            .children
            .push(Node::El(leaf(Element::new(&format!("{px}v")), &v))),
        Want::Str(s) => match shared.intern(&s) {
            Some(i) => {
                cell.set("t", "s");
                cell.children.push(Node::El(leaf(
                    Element::new(&format!("{px}v")),
                    &i.to_string(),
                )));
            }
            None => {
                cell.set("t", "inlineStr");
                cell.children.push(Node::El(with(
                    Element::new(&format!("{px}is")),
                    vec![string_t(&format!("{px}t"), &s)],
                )));
            }
        },
    }
    let row_at = data
        .children
        .iter()
        .position(|n| matches!(n, Node::El(e) if e.local() == "row" && row_number(e) == Some(r)));
    let row_at = match row_at {
        Some(k) => k,
        None => {
            let k = data
                .children
                .iter()
                .position(|n| matches!(n, Node::El(e) if e.local() == "row" && row_number(e).is_some_and(|x| x > r)))
                .unwrap_or(data.children.len());
            data.children.insert(
                k,
                Node::El(Element::new(&format!("{px}row")).with_attr("r", &r.to_string())),
            );
            k
        }
    };
    let Node::El(row) = &mut data.children[row_at] else {
        return Err("the embedded sheet's row is not an element".into());
    };
    let existing_at = row
        .children
        .iter()
        .position(|n| matches!(n, Node::El(x) if x.local() == "c" && position(x) == Some((c, r))));
    match existing_at {
        Some(k) => row.children[k] = Node::El(cell),
        None => {
            let k = row
                .children
                .iter()
                .position(|n| matches!(n, Node::El(x) if x.local() == "c" && position(x).is_some_and(|p| p.0 > c)))
                .unwrap_or(row.children.len());
            row.children.insert(k, Node::El(cell));
        }
    }
    Ok(())
}

fn update_table(
    root: &mut Element,
    header: &str,
    new: &DataTable,
    cols: usize,
    rows: usize,
) -> Result<(), String> {
    let r = format!("A1:{}", cell_name(cols, rows));
    root.set("ref", &r);
    if let Some(f) = kid_mut(root, "autoFilter") {
        f.set("ref", &r);
    }
    let mut names = vec![header.to_string()];
    names.extend(new.series.iter().map(|s| s.0.clone()));
    let mut seen = HashSet::new();
    for n in &names {
        if n.is_empty() || !seen.insert(n.to_lowercase()) {
            return Err(format!(
                "a series name in an Excel table must be unique and not empty: {n:?}"
            ));
        }
    }
    let columns = kid_mut(root, "tableColumns").ok_or("the table has no tableColumns")?;
    let px = prefix_of(&columns.name);
    let positions: Vec<usize> = columns
        .children
        .iter()
        .enumerate()
        .filter(|(_, n)| matches!(n, Node::El(e) if e.local() == "tableColumn"))
        .map(|(i, _)| i)
        .collect();
    for &p in positions.iter().skip(names.len()).rev() {
        columns.children.remove(p);
    }
    for (name, &p) in names.iter().zip(&positions).skip(1) {
        if let Node::El(e) = &mut columns.children[p] {
            if e.get("name").as_deref() != Some(name) {
                e.set("name", name);
            }
        }
    }
    let mut next = kids(columns, "tableColumn")
        .filter_map(|e| e.get("id")?.trim().parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    let at = columns
        .children
        .iter()
        .rposition(|n| matches!(n, Node::El(e) if e.local() == "tableColumn"))
        .map_or(columns.children.len(), |k| k + 1);
    for (k, name) in names.iter().skip(positions.len()).enumerate() {
        next += 1;
        let e = Element::new(&format!("{px}tableColumn"))
            .with_attr("id", &next.to_string())
            .with_attr("name", name);
        columns.children.insert(at + k, Node::El(e));
    }
    columns.set("count", &names.len().to_string());
    Ok(())
}
