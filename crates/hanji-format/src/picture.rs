use crate::ast::{shown_pct, Crop, PER_PERCENT};
use crate::serialize::attr;

pub(crate) fn parse_crop(v: &str) -> Result<Crop, String> {
    let n: Vec<Option<f64>> = v.split_whitespace().map(crate::pres::parse_num).collect();
    let [Some(l), Some(t), Some(r), Some(b)] = n.as_slice() else {
        return Err(format!("crop=\"{v}\" is not a crop; it is four numbers, the percent of the image cut off at its left, top, right and bottom edges, such as crop=\"10 0 10 0\"."));
    };
    let k = |x: f64| (x * PER_PERCENT as f64).round() as i64;
    let c = Crop {
        l: k(*l),
        t: k(*t),
        r: k(*r),
        b: k(*b),
    };
    if c.l + c.r >= 100 * PER_PERCENT || c.t + c.b >= 100 * PER_PERCENT {
        return Err(format!("crop=\"{v}\" cuts off the whole image: left and right together, and top and bottom together, stay under 100."));
    }
    if [c.l, c.t, c.r, c.b]
        .iter()
        .any(|x| *x < -1000 * PER_PERCENT)
    {
        return Err(format!("crop=\"{v}\" has a value below -1000; a negative crop leaves space beside the image, at most ten times its size."));
    }
    Ok(c)
}

pub(crate) fn parse_mask(m: &str) -> Result<String, String> {
    if crate::presets::is_preset(m) {
        return Ok(m.to_string());
    }
    let near = crate::presets::near_presets(m);
    let hint = if near.is_empty() {
        " such as ellipse, roundRect, triangle, hexagon or star5".to_string()
    } else {
        format!(": {}", near.join(", "))
    };
    Err(format!(
        "mask=\"{m}\" is not a preset shape; a mask is a DrawingML preset name{hint}."
    ))
}

pub(crate) fn look_attrs(crop: Option<Crop>, mask: Option<&str>, alt: Option<&str>) -> String {
    let mut out = String::new();
    if let Some(c) = crop.filter(|c| !c.is_zero()) {
        out.push_str(&format!(
            " crop=\"{} {} {} {}\"",
            shown_pct(c.l),
            shown_pct(c.t),
            shown_pct(c.r),
            shown_pct(c.b)
        ));
    }
    if let Some(m) = mask {
        out.push_str(&format!(" mask=\"{}\"", attr(m)));
    }
    if let Some(a) = alt {
        out.push_str(&format!(
            " alt=\"{}\"",
            attr(a).replace('\n', "&#10;").replace('\r', "&#13;")
        ));
    }
    out
}
