//! Binary HWP through rhwp: HWP and HWPX are one document model in two
//! containers (HWP 5.0 is a CFB file of binary records, HWPX a zip of
//! OWPML), so hanji edits an .hwp as the HWPX rhwp writes for it, and can
//! write the result back as .hwp.
//!
//! [`to_hwpx`] reads an HWP 5.0 (or HWP 3.0) file with rhwp and writes it as
//! HWPX. [`to_hwp`] is the way back. Each direction is rhwp's own export
//! with its own `--verify` check: rhwp reads what it wrote and compares the
//! two document models, leaving out only the differences that are the two
//! containers' spelling of one thing. What did not cross is in
//! [`Converted::losses`]: rhwp's content-loss report, then the model
//! differences. A caller writes an .hwp only when that list is empty, so a
//! save that would lose content is never written silently.
//!
//! Only the containers are here. Neither direction touches the engine:
//! the engine imports and exports HWPX as it does for any .hwpx file.
//! [`is_hwp`] needs no rhwp; the conversions need the `hwp` feature.

#[cfg(feature = "hwp")]
use hanji_core::EngineError;

/// The first bytes of a CFB (OLE compound) file, which HWP 5.0 is.
const CFB_MAGIC: [u8; 8] = [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1];
/// The first bytes of an HWP 3.0 file.
const HWP3_MAGIC: &[u8] = b"HWP Document File";
/// How many model differences a loss list names before it says how many more.
#[cfg(feature = "hwp")]
const LISTED: usize = 20;

/// Whether `bytes` look like binary HWP by their header: a CFB container
/// (HWP 5.0, but also legacy .doc, .xls and .ppt, which rhwp then refuses)
/// or the HWP 3.0 signature.
pub fn is_hwp(bytes: &[u8]) -> bool {
    bytes.starts_with(&CFB_MAGIC) || bytes.starts_with(HWP3_MAGIC)
}

#[cfg(feature = "hwp")]
/// One direction's output, and what did not cross.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Converted {
    pub bytes: Vec<u8>,
    /// rhwp's content-loss entries, then the differences between the two
    /// models, each one line. Empty when nothing was lost.
    pub losses: Vec<String>,
}

#[cfg(feature = "hwp")]
fn package(m: String) -> EngineError {
    EngineError::Package(m)
}

/// rhwp's verification differences as loss lines, at most [`LISTED`] of
/// them and a count of the rest.
#[cfg(feature = "hwp")]
fn differences(diff: &rhwp::serializer::hwpx::roundtrip::IrDiff) -> Vec<String> {
    listed(diff, "the document model changed")
}

#[cfg(feature = "hwp")]
fn listed(diff: &rhwp::serializer::hwpx::roundtrip::IrDiff, what: &str) -> Vec<String> {
    let mut out: Vec<String> = diff
        .differences
        .iter()
        .take(LISTED)
        .map(|d| format!("{what}: {d}"))
        .collect();
    if diff.differences.len() > LISTED {
        out.push(format!(
            "and {} more model differences",
            diff.differences.len() - LISTED
        ));
    }
    out
}

#[cfg(feature = "hwp")]
fn reported(report: &rhwp::serializer::ContentLossReport) -> Vec<String> {
    report.losses().iter().map(|l| l.to_string()).collect()
}

/// An HWP file as HWPX (see the module documentation). This is rhwp's
/// `export-hwpx --verify`: its HWPX export, and the comparison of the file's
/// model with the model of the HWPX it wrote, without the differences that
/// are only the two containers' spelling of one thing.
#[cfg(feature = "hwp")]
pub fn to_hwpx(hwp: &[u8]) -> Result<Converted, EngineError> {
    use rhwp::document_core::DocumentCore;
    use rhwp::parser::FileFormat;
    use rhwp::serializer::hwpx::roundtrip as rt;
    let source = rhwp::parser::detect_format(hwp);
    match source {
        FileFormat::Hwp | FileFormat::Hwp3 => {}
        FileFormat::DrmProtected => {
            return Err(package(
                "the file is DRM-protected (an encrypted security container): open it in the program that protects it and save an unprotected copy".into(),
            ))
        }
        _ => return Err(package("not an HWP file: it has neither the HWP 5.0 (CFB) nor the HWP 3.0 header".into())),
    }
    let core = DocumentCore::from_bytes(hwp).map_err(|e| {
        package(format!(
            "rhwp cannot read it as HWP: {e} (a .doc, .xls or .ppt is a CFB file too, and hanji does not open those)"
        ))
    })?;
    let written = core
        .export_hwpx_native_with_report()
        .map_err(|e| package(format!("rhwp cannot write it as HWPX: {e}")))?;
    let (bytes, report) = written.into_parts();
    let mut losses = reported(&report);
    let back = DocumentCore::from_bytes(&bytes)
        .map_err(|e| package(format!("rhwp cannot read back the HWPX it wrote: {e}")))?;
    let expected = rt::hwpx_export_expected_document(&core.hwpx_export_expected_document());
    let reloaded = rt::hwpx_export_expected_document(back.document());
    let diff = rt::diff_exported_hwpx_documents(&expected, &reloaded);
    let diff = match source {
        FileFormat::Hwp3 => rt::strip_hwp3_to_hwpx_noise(&expected, &reloaded, diff),
        _ => rt::strip_hwp_to_hwpx_noise(diff),
    };
    losses.extend(differences(&diff));
    Ok(Converted { bytes, losses })
}

/// What writing `hwpx` as .hwp would change in `hwp`, the file it was read
/// from: [`to_hwp`]'s losses, then the differences between rhwp's model of
/// `hwp` and of the .hwp written, as rhwp parses the two files (without the
/// differences that are only the two containers' spelling of one thing).
/// Empty when the unedited file survives HWP to HWPX and back.
///
/// [`to_hwpx`] and [`to_hwp`] each check one direction against rhwp's
/// model of its input, and rhwp's model of an .hwp is not always the file:
/// opening it settles what Hancom would show (a section without a column
/// definition takes the default A4 page, an empty cell paragraph gets a line,
/// duplicate page-number controls collapse to one). rhwp's own .hwp save
/// writes the original records back; the way through HWPX cannot, so this
/// compares the two files themselves.
#[cfg(feature = "hwp")]
pub fn round_trip(hwp: &[u8], hwpx: &[u8]) -> Result<Vec<String>, EngineError> {
    use rhwp::serializer::hwpx::roundtrip as rt;
    let back = to_hwp(hwpx)?;
    let mut changes = back.losses;
    let parse = |b: &[u8]| {
        rhwp::parser::parse_document(b)
            .map_err(|e| package(format!("rhwp cannot parse the .hwp: {e}")))
    };
    let diff = rt::strip_hwpx_to_hwp_noise(rt::diff_documents(&parse(hwp)?, &parse(&back.bytes)?));
    changes.extend(listed(&diff, "the .hwp would come back changed"));
    Ok(changes)
}

/// An HWPX package as HWP 5.0, checked (see the module documentation). This
/// is rhwp's `convert --verify`: the HWPX-to-HWP adapter on a copy of the
/// model, the HWP write, and the comparison of the adapted model with the
/// model of the file it wrote, without the differences that are only the two
/// containers' spelling of one thing.
#[cfg(feature = "hwp")]
pub fn to_hwp(hwpx: &[u8]) -> Result<Converted, EngineError> {
    use rhwp::document_core::DocumentCore;
    use rhwp::serializer::hwpx::roundtrip as rt;
    let core = DocumentCore::from_bytes(hwpx)
        .map_err(|e| package(format!("rhwp cannot read the HWPX: {e}")))?;
    let snapshot = core.prepare_hwp_export_snapshot();
    let written = rhwp::serializer::serialize_document_with_report(snapshot.document())
        .map_err(|e| package(format!("rhwp cannot write it as HWP: {e}")))?;
    let (bytes, report) = written.into_parts();
    let mut losses = reported(&report);
    let back = DocumentCore::from_bytes(&bytes)
        .map_err(|e| package(format!("rhwp cannot read back the HWP it wrote: {e}")))?;
    let diff = rt::strip_hwpx_to_hwp_noise(rt::diff_exported_hwp_documents(
        snapshot.document(),
        back.document(),
    ));
    losses.extend(differences(&diff));
    Ok(Converted { bytes, losses })
}

/// `text`, the text of the HWPX package `hwpx`, as an .hwp written from it
/// is compared with it after reading it back: each placeholder's id blank,
/// and each picture part named by its bytes rather than its name.
///
/// A placeholder id names the preserved XML it stands for by its bytes, and
/// rhwp writes the same object again with other bytes (its own attribute
/// order and instance ids), which its own check compares as a model. A
/// picture part's name is the HWP storage id it came from (`BinData/image3.jpg`
/// for `BIN0003`), and rhwp numbers the storage ids from 1 when it writes
/// HWPX as HWP, so the same picture reads back as `BinData/image1.jpg`.
#[cfg(feature = "hwp")]
pub fn comparable_text(text: &str, hwpx: &[u8]) -> Result<String, EngineError> {
    let parts = crate::package::read(hwpx).map_err(package)?;
    let mut names: Vec<(&str, String)> = parts
        .iter()
        .filter(|p| p.name.starts_with("BinData/"))
        .map(|p| {
            let digest = hanji_core::remainder::fnv1a(p.data.iter().copied());
            (
                p.name.as_str(),
                format!("BinData/{digest:016x}-{}", p.data.len()),
            )
        })
        .collect();
    names.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    let mut out = without_keep_ids(text);
    for (name, digest) in names {
        out = out.replace(name, &digest);
    }
    Ok(out)
}

#[cfg(feature = "hwp")]
fn without_keep_ids(text: &str) -> String {
    const ID: &str = "<keep id=\"";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(k) = rest.find(ID) {
        out.push_str(&rest[..k + ID.len()]);
        rest = &rest[k + ID.len()..];
        rest = rest.find('"').map_or("", |e| &rest[e..]);
    }
    out.push_str(rest);
    out
}

#[cfg(all(test, feature = "hwp"))]
mod tests {
    use super::*;
    use hanji_core::Part;

    fn package(pictures: &[(&str, &[u8])]) -> Vec<u8> {
        let parts: Vec<Part> = pictures
            .iter()
            .map(|(name, data)| Part {
                name: name.to_string(),
                data: data.to_vec(),
                dos_time: 0,
                external_attr: 0,
                deflate: false,
            })
            .collect();
        crate::package::write(&parts).unwrap()
    }

    #[test]
    fn a_picture_is_compared_by_its_bytes_and_a_placeholder_without_its_id() {
        let three = package(&[("BinData/image3.jpg", b"jpeg")]);
        let one = package(&[("BinData/image1.jpg", b"jpeg")]);
        let other = package(&[("BinData/image1.jpg", b"png!")]);
        let text = |n: u32, id: &str| {
            format!("![](BinData/image{n}.jpg){{width=10pt}}<keep id=\"{id}\" kind=\"drawing\"/>\n")
        };
        let ours = comparable_text(&text(3, "a1"), &three).unwrap();
        assert_eq!(ours, comparable_text(&text(1, "b2"), &one).unwrap());
        assert_ne!(ours, comparable_text(&text(1, "a1"), &other).unwrap());
        let both = package(&[("BinData/image1.jpg", b"a"), ("BinData/image10.jpg", b"b")]);
        let t = comparable_text("BinData/image10.jpg BinData/image1.jpg", &both).unwrap();
        assert!(!t.contains("image"), "{t}");
        assert_ne!(t.split(' ').next(), t.split(' ').nth(1));
    }
}
