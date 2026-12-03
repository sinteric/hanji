//! What an image file says about itself: its type, its size in pixels and
//! the resolution it stores, read from its header. Nothing is decoded.

/// An image's type, size in pixels and stored resolution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Info {
    /// The extension a part of this type takes (`png`, `jpeg`, `gif`, `bmp`).
    pub ext: &'static str,
    pub content_type: &'static str,
    pub width: u32,
    pub height: u32,
    /// Pixels per inch across and down, where the file stores them.
    pub dpi: Option<(f64, f64)>,
}

/// Pixels per inch where the file stores none: what Hancom and Word assume
/// for a new picture.
pub const DEFAULT_DPI: f64 = 96.0;

/// EMU per inch.
const EMU_PER_INCH: f64 = 914_400.0;

impl Info {
    /// Its own size in EMU, width and height, at its stored resolution or
    /// else [`DEFAULT_DPI`].
    pub fn natural_emu(&self) -> (i64, i64) {
        let (dx, dy) = self
            .dpi
            .filter(|(x, y)| *x >= 1.0 && *y >= 1.0)
            .unwrap_or((DEFAULT_DPI, DEFAULT_DPI));
        (
            (self.width as f64 * EMU_PER_INCH / dx).round() as i64,
            (self.height as f64 * EMU_PER_INCH / dy).round() as i64,
        )
    }
}

/// An image's extension and content type from its first bytes.
pub fn kind(d: &[u8]) -> Option<(&'static str, &'static str)> {
    if d.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(("png", "image/png"))
    } else if d.starts_with(&[0xff, 0xd8, 0xff]) {
        Some(("jpeg", "image/jpeg"))
    } else if d.starts_with(b"GIF87a") || d.starts_with(b"GIF89a") {
        Some(("gif", "image/gif"))
    } else if d.starts_with(b"BM") && d.len() > 26 {
        Some(("bmp", "image/bmp"))
    } else {
        None
    }
}

/// Type, pixel size and resolution of a PNG, JPEG, GIF or BMP image;
/// `None` for anything else, or a header too short to say.
pub fn info(d: &[u8]) -> Option<Info> {
    let (ext, content_type) = kind(d)?;
    let ((width, height), dpi) = match ext {
        "png" => png(d)?,
        "jpeg" => jpeg(d)?,
        "gif" => ((u16le(d, 6)? as u32, u16le(d, 8)? as u32), None),
        _ => bmp(d)?,
    };
    (width > 0 && height > 0).then_some(Info {
        ext,
        content_type,
        width,
        height,
        dpi,
    })
}

type Header = ((u32, u32), Option<(f64, f64)>);

fn u16le(d: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(d.get(at..at + 2)?.try_into().ok()?))
}

fn u16be(d: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(d.get(at..at + 2)?.try_into().ok()?))
}

fn u32be(d: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(d.get(at..at + 4)?.try_into().ok()?))
}

fn i32le(d: &[u8], at: usize) -> Option<i32> {
    Some(i32::from_le_bytes(d.get(at..at + 4)?.try_into().ok()?))
}

/// `IHDR`, and `pHYs` in pixels per metre.
fn png(d: &[u8]) -> Option<Header> {
    let size = (u32be(d, 16)?, u32be(d, 20)?);
    let mut at = 8;
    let mut dpi = None;
    while let (Some(len), Some(ty)) = (u32be(d, at), d.get(at + 4..at + 8)) {
        if ty == b"IDAT" || ty == b"IEND" {
            break;
        }
        if ty == b"pHYs" && len >= 9 && d.get(at + 16) == Some(&1) {
            let (x, y) = (u32be(d, at + 8)?, u32be(d, at + 12)?);
            dpi = Some((x as f64 * 0.0254, y as f64 * 0.0254));
        }
        at += 12 + len as usize;
    }
    Some((size, dpi))
}

/// The first `SOFn` frame, and a JFIF `APP0` density in dots per inch or
/// per centimetre.
fn jpeg(d: &[u8]) -> Option<Header> {
    let mut at = 2;
    let mut dpi = None;
    loop {
        while d.get(at) == Some(&0xff) && d.get(at + 1) == Some(&0xff) {
            at += 1;
        }
        if d.get(at) != Some(&0xff) {
            return None;
        }
        let marker = *d.get(at + 1)?;
        if marker == 0xd8 || (0xd0..=0xd7).contains(&marker) || marker == 0x01 {
            at += 2;
            continue;
        }
        let len = u16be(d, at + 2)? as usize;
        let seg = at + 4;
        if marker == 0xe0 && d.get(seg..seg + 5) == Some(b"JFIF\0") {
            let (unit, x, y) = (*d.get(seg + 7)?, u16be(d, seg + 8)?, u16be(d, seg + 10)?);
            dpi = match unit {
                1 => Some((x as f64, y as f64)),
                2 => Some((x as f64 * 2.54, y as f64 * 2.54)),
                _ => None,
            };
        }
        let sof = matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc);
        if sof {
            let (h, w) = (u16be(d, seg + 1)?, u16be(d, seg + 3)?);
            return Some(((w as u32, h as u32), dpi));
        }
        if marker == 0xd9 || marker == 0xda {
            return None;
        }
        at += 2 + len;
    }
}

/// `BITMAPINFOHEADER` (or the old core header): width, height (negative
/// for a top-down bitmap) and pixels per metre.
fn bmp(d: &[u8]) -> Option<Header> {
    let header = i32le(d, 14)?;
    if header == 12 {
        return Some(((u16le(d, 18)? as u32, u16le(d, 20)? as u32), None));
    }
    let (w, h) = (i32le(d, 18)?, i32le(d, 22)?);
    let (x, y) = (i32le(d, 38).unwrap_or(0), i32le(d, 42).unwrap_or(0));
    let dpi = (x > 0 && y > 0).then_some((x as f64 * 0.0254, y as f64 * 0.0254));
    Some(((w.unsigned_abs(), h.unsigned_abs()), dpi))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_bytes(w: u32, h: u32, ppm: Option<u32>) -> Vec<u8> {
        let mut d = b"\x89PNG\r\n\x1a\n".to_vec();
        d.extend(13u32.to_be_bytes());
        d.extend(b"IHDR");
        d.extend(w.to_be_bytes());
        d.extend(h.to_be_bytes());
        d.extend([8, 6, 0, 0, 0]);
        d.extend([0; 4]);
        if let Some(p) = ppm {
            d.extend(9u32.to_be_bytes());
            d.extend(b"pHYs");
            d.extend(p.to_be_bytes());
            d.extend(p.to_be_bytes());
            d.push(1);
            d.extend([0; 4]);
        }
        d.extend(0u32.to_be_bytes());
        d.extend(b"IEND");
        d.extend([0; 4]);
        d
    }

    #[test]
    fn png_size_and_resolution() {
        let i = info(&png_bytes(192, 96, None)).unwrap();
        assert_eq!((i.ext, i.width, i.height, i.dpi), ("png", 192, 96, None));
        assert_eq!(i.natural_emu(), (1_828_800, 914_400));
        let i = info(&png_bytes(300, 150, Some(5906))).unwrap();
        let (x, _) = i.dpi.unwrap();
        assert!((x - 150.0).abs() < 0.1);
        assert_eq!(i.natural_emu(), (1_828_649, 914_324));
    }

    #[test]
    fn jpeg_frame_and_jfif_density() {
        let mut d = vec![0xff, 0xd8, 0xff, 0xe0, 0, 16];
        d.extend(b"JFIF\0");
        d.extend([1, 1, 1, 0, 72, 0, 72, 0, 0]);
        d.extend([0xff, 0xc0, 0, 11, 8, 0, 50, 0, 100, 3, 0, 0, 0, 0]);
        let i = info(&d).unwrap();
        assert_eq!((i.ext, i.width, i.height), ("jpeg", 100, 50));
        assert_eq!(i.dpi, Some((72.0, 72.0)));
        assert_eq!(i.natural_emu(), (1_270_000, 635_000));
    }

    #[test]
    fn gif_and_bmp() {
        let mut g = b"GIF89a".to_vec();
        g.extend([10, 0, 20, 0, 0, 0, 0]);
        let i = info(&g).unwrap();
        assert_eq!((i.width, i.height, i.dpi), (10, 20, None));
        let mut b = b"BM".to_vec();
        b.extend([0; 12]);
        b.extend(40i32.to_le_bytes());
        b.extend(4i32.to_le_bytes());
        b.extend((-3i32).to_le_bytes());
        b.extend([0; 12]);
        b.extend(3780i32.to_le_bytes());
        b.extend(3780i32.to_le_bytes());
        b.extend([0; 8]);
        let i = info(&b).unwrap();
        assert_eq!((i.ext, i.width, i.height), ("bmp", 4, 3));
        assert!((i.dpi.unwrap().0 - 96.0).abs() < 0.1);
        assert_eq!(info(b"not an image"), None);
    }
}
