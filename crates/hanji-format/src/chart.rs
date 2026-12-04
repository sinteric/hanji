//! A chart's line (DESIGN.md §6 round 11 B): its type, and its data
//! (Presentations, Documents) or its ranges (Spreadsheets) as two
//! attributes, `categories` and `series`.
//!
//! Data: `categories="1분기|2분기"`, `series="매출: 1.2|2.1; 비용: 1.8|"`.
//! A series is its name, a colon and one value per category; an empty value
//! is a gap. `\` escapes a `|`, `;`, `:` or `\` in a name.
//!
//! Ranges: `categories=매출!$B$4:$B$18`,
//! `series="매출!D3: 매출!$D$4:$D$18; \"목표\": 매출!$G$4:$G$18"`. A series is
//! its name (a cell reference or a text in double quotes), a colon and its
//! values range; a series without a name is its values range alone.

/// The chart types a chart line may name, as the gallery names them.
pub const CHART_TYPES: &[&str] = &[
    "column",
    "stacked-column",
    "percent-column",
    "bar",
    "stacked-bar",
    "percent-bar",
    "line",
    "stacked-line",
    "area",
    "stacked-area",
    "pie",
    "doughnut",
    "scatter",
];

/// A chart's data as its embedded sheet holds it: categories down, series
/// across.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ChartData {
    pub categories: Vec<String>,
    pub series: Vec<DataSeries>,
}

/// One series: its name and one value per category, `None` for a gap.
/// A value is a number as written (`1.2`, `-3`, `1e6`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct DataSeries {
    pub name: String,
    pub values: Vec<Option<String>>,
}

/// A Spreadsheet chart series' name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SeriesName {
    /// A cell reference (`매출!D3`), as written.
    Ref(String),
    /// A text (`"목표"`), without its quotes.
    Text(String),
    /// No name.
    None,
}

/// A Spreadsheet chart series: its name and its values range.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RangeSeries {
    pub name: SeriesName,
    pub values: String,
}

/// Whether `ty` is a chart type a line may name.
pub fn is_chart_type(ty: &str) -> bool {
    CHART_TYPES.contains(&ty)
}

/// The error for a type a line may not name.
pub fn type_problem(ty: &str) -> String {
    format!(
        "type={ty} is not a chart type the text writes; a chart's type is one of {}. A 3-D, combo, radar or stock chart is kept as it is and cannot be written.",
        CHART_TYPES.join(", ")
    )
}

/// Whether `s` is a number a chart plots: digits with an optional sign,
/// decimal point and exponent (`12.4`, `-3`, `1.5E+3`).
pub fn is_number(s: &str) -> bool {
    let s = s.strip_prefix(['-', '+']).unwrap_or(s);
    let (mantissa, exp) = match s.find(['e', 'E']) {
        Some(k) => (&s[..k], Some(&s[k + 1..])),
        None => (s, None),
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    if int.is_empty() && frac.is_empty() || !digits(int) || !digits(frac) {
        return false;
    }
    match exp {
        None => true,
        Some(e) => {
            let e = e.strip_prefix(['-', '+']).unwrap_or(e);
            !e.is_empty() && digits(e)
        }
    }
}

fn split_escaped(s: &str, sep: char) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            out.last_mut().expect("starts with one part").push('\\');
            if let Some(n) = it.next() {
                out.last_mut().expect("starts with one part").push(n);
            }
        } else if c == sep {
            out.push(String::new());
        } else {
            out.last_mut().expect("starts with one part").push(c);
        }
    }
    out
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            if let Some(n) = it.next() {
                out.push(n);
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn escape(s: &str, special: &[char]) -> String {
    let mut out = String::new();
    for c in s.chars() {
        if c == '\\' || special.contains(&c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

const DATA_FORM: &str = "categories=\"1분기|2분기|3분기\" series=\"매출: 1.2|2.1|3.3; 비용: 1.8||2.4\" (a series is its name, a colon and one value per category, separated by |; series are separated by ;)";

/// Reads a chart's `categories` and `series` attributes.
pub fn parse_data(categories: &str, series: &str) -> Result<ChartData, String> {
    let cats: Vec<String> = split_escaped(categories, '|')
        .iter()
        .map(|c| unescape(c.trim()))
        .collect();
    if categories.trim().is_empty() {
        return Err(format!("a chart has at least one category: {DATA_FORM}."));
    }
    if series.trim().is_empty() {
        return Err(format!("a chart has at least one series: {DATA_FORM}."));
    }
    let mut out = vec![];
    for part in split_escaped(series, ';') {
        let part = part.trim();
        if part.is_empty() {
            return Err(format!(
                "series=\"…\" has an empty series between two ;: {DATA_FORM}."
            ));
        }
        let named = split_escaped(part, ':');
        if named.len() < 2 {
            return Err(format!(
                "the series \"{}\" has no colon after its name: {DATA_FORM}.",
                unescape(part)
            ));
        }
        if named.len() > 2 {
            return Err(format!(
                "the series \"{}\" has more than one colon; a colon in a name is written \\: : {DATA_FORM}.",
                unescape(part)
            ));
        }
        let name = unescape(named[0].trim());
        let values: Vec<Option<String>> = split_escaped(&named[1], '|')
            .iter()
            .map(|v| Some(unescape(v.trim())).filter(|v| !v.is_empty()))
            .collect();
        if let Some(bad) = values.iter().flatten().find(|v| !is_number(v)) {
            return Err(format!(
                "\"{bad}\" in the series \"{name}\" is not a number; a chart plots numbers: write a plain number (12.4, -3, 1500) with no thousands separator, unit or %, or leave the value empty for a gap."
            ));
        }
        if values.len() != cats.len() {
            return Err(format!(
                "the series \"{name}\" has {} values for {} categories; a series has one value per category, in the order of categories=\"…\" (an empty value is a gap).",
                values.len(),
                cats.len()
            ));
        }
        out.push(DataSeries { name, values });
    }
    Ok(ChartData {
        categories: cats,
        series: out,
    })
}

/// A chart's data as its `categories` and `series` attribute values,
/// before the attribute escaping of the line.
pub fn data_attrs(d: &ChartData) -> (String, String) {
    let cats = d
        .categories
        .iter()
        .map(|c| escape(c, &['|']))
        .collect::<Vec<_>>()
        .join("|");
    let series = d
        .series
        .iter()
        .map(|s| {
            let vals = s
                .values
                .iter()
                .map(|v| v.as_deref().unwrap_or(""))
                .collect::<Vec<_>>()
                .join("|");
            format!("{}: {vals}", escape(&s.name, &['|', ';', ':']))
        })
        .collect::<Vec<_>>()
        .join("; ");
    (cats, series)
}

const RANGES_FORM: &str = "series=\"매출!D3: 매출!$D$4:$D$18; \\\"목표\\\": 매출!$G$4:$G$18\" (a series is its name, a cell or a text in quotes, a colon, a space and its values range; series are separated by ;)";

fn split_outside_quotes(s: &str, sep: char) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quote: Option<char> = None;
    for c in s.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == sep => {
                out.push(String::new());
                continue;
            }
            None => {}
        }
        out.last_mut().expect("starts with one part").push(c);
    }
    out
}

fn name_split(part: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    let chars: Vec<(usize, char)> = part.char_indices().collect();
    let mut first_bang = None;
    for (k, &(at, c)) in chars.iter().enumerate() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == ':' => {
                if chars.get(k + 1).is_some_and(|n| n.1 == ' ') {
                    return Some(at);
                }
                if first_bang.is_none() && part[at + 1..].contains('!') {
                    first_bang = Some(at);
                }
            }
            None => {}
        }
    }
    first_bang
}

/// Splits a range reference into its sheet (unquoted) and its cells, or
/// says what is wrong with it.
pub fn split_range(r: &str) -> Result<(String, String), String> {
    let r = r.trim();
    let Some(bang) = r.rfind('!') else {
        return Err(format!(
            "\"{r}\" is not a range of a sheet; a chart's range names its sheet, as 매출!$B$4:$B$18."
        ));
    };
    let (sheet, cells) = (&r[..bang], &r[bang + 1..]);
    let sheet = match sheet.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
        Some(q) => q.replace("''", "'"),
        None => sheet.to_string(),
    };
    if sheet.is_empty() {
        return Err(format!(
            "\"{r}\" names no sheet; a chart's range names its sheet, as 매출!$B$4:$B$18."
        ));
    }
    let cell = |c: &str| {
        let c = c.strip_prefix('$').unwrap_or(c);
        let letters = c.bytes().take_while(u8::is_ascii_uppercase).count();
        let rest = &c[letters..];
        let rest = rest.strip_prefix('$').unwrap_or(rest);
        (1..=3).contains(&letters)
            && !rest.is_empty()
            && rest.bytes().all(|b| b.is_ascii_digit())
            && !rest.starts_with('0')
    };
    let ok = match cells.split_once(':') {
        Some((a, b)) => cell(a) && cell(b),
        None => cell(cells),
    };
    if !ok {
        return Err(format!(
            "\"{r}\" is not a range; a chart's range is a sheet's cells, as 매출!$B$4:$B$18."
        ));
    }
    Ok((sheet, cells.to_string()))
}

/// Reads a Spreadsheet chart's `series` attribute.
pub fn parse_ranges(series: &str) -> Result<Vec<RangeSeries>, String> {
    if series.trim().is_empty() {
        return Err(format!("a chart has at least one series: {RANGES_FORM}."));
    }
    let mut out = vec![];
    for part in split_outside_quotes(series, ';') {
        let part = part.trim();
        if part.is_empty() {
            return Err(format!(
                "series=\"…\" has an empty series between two ;: {RANGES_FORM}."
            ));
        }
        let (name, values) = match name_split(part) {
            Some(at) => (part[..at].trim(), part[at + 1..].trim()),
            None => ("", part),
        };
        let name = if name.is_empty() {
            SeriesName::None
        } else if let Some(t) = name.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
            SeriesName::Text(t.replace("\"\"", "\""))
        } else {
            split_range(name)?;
            SeriesName::Ref(name.to_string())
        };
        split_range(values)?;
        out.push(RangeSeries {
            name,
            values: values.to_string(),
        });
    }
    Ok(out)
}

/// A Spreadsheet chart's `series` attribute value, before the attribute
/// escaping of the line.
pub fn ranges_attr(series: &[RangeSeries]) -> String {
    series
        .iter()
        .map(|s| match &s.name {
            SeriesName::Ref(r) => format!("{r}: {}", s.values),
            SeriesName::Text(t) => format!("\"{}\": {}", t.replace('"', "\"\""), s.values),
            SeriesName::None => s.values.clone(),
        })
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_round_trips_with_escapes_and_gaps() {
        let d = parse_data(
            "2026/1분기|유지보수, 교육|a\\|b",
            "개인 고객: 42|47|; 비\\:용: 1.8|-2|1e3",
        )
        .unwrap();
        assert_eq!(d.categories, ["2026/1분기", "유지보수, 교육", "a|b"]);
        assert_eq!(d.series[0].values[2], None);
        assert_eq!(d.series[1].name, "비:용");
        let (c, s) = data_attrs(&d);
        assert_eq!(parse_data(&c, &s).unwrap(), d);
        assert_eq!(s, "개인 고객: 42|47|; 비\\:용: 1.8|-2|1e3");
    }

    #[test]
    fn data_errors_say_what_is_wrong() {
        let e = parse_data("a|b", "x: 1|2|3").unwrap_err();
        assert!(e.contains("3 values for 2 categories"), "{e}");
        let e = parse_data("a|b", "x: 1|1,200").unwrap_err();
        assert!(e.contains("not a number"), "{e}");
        let e = parse_data("a|b", "x 1|2").unwrap_err();
        assert!(e.contains("no colon"), "{e}");
        assert!(parse_data("a", "").is_err());
    }

    #[test]
    fn numbers() {
        for ok in ["1", "-3", "12.4", ".5", "5.", "1e6", "1.5E+3", "+2"] {
            assert!(is_number(ok), "{ok}");
        }
        for bad in ["", "-", ".", "1,200", "10%", "1e", "abc", "1 2"] {
            assert!(!is_number(bad), "{bad}");
        }
    }

    #[test]
    fn ranges_round_trip() {
        let s = "매출!D3: 매출!$D$4:$D$18; \"목표\": 매출!$G$4:$G$18; 'My: Sheet'!$B$2:$B$5";
        let r = parse_ranges(s).unwrap();
        assert_eq!(r[0].name, SeriesName::Ref("매출!D3".into()));
        assert_eq!(r[1].name, SeriesName::Text("목표".into()));
        assert_eq!(r[2].name, SeriesName::None);
        assert_eq!(ranges_attr(&r), s);
        let r = parse_ranges("매출!D3:매출!$D$4:$D$18").unwrap();
        assert_eq!(r[0].values, "매출!$D$4:$D$18");
        assert_eq!(split_range("'a''b'!$A$1").unwrap().0, "a'b");
        assert!(parse_ranges("매출!$D$4:$D$X").is_err());
        assert!(parse_ranges("$D$4:$D$8").is_err());
    }
}
