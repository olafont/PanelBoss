//! Export snapshots for mounting slots.
//!
//! Slots were never in the original web app, so unlike `tests/fixtures`
//! these files are this crate's own output, checked once by other means: the
//! STEP solid loads as valid in OpenCascade and SolidCraft with the exact
//! expected volume, and the DXF outlines flatten to the right size and area.
//!
//! After an intended change to the output, regenerate with
//! `UPDATE_SNAPSHOTS=1 cargo test -p panelboss-core --test slots`
//! and re-validate the result.

use std::fs;
use std::path::Path;

use panelboss_core::{export_dxf, export_stp, export_svg, Panel};

const TIMESTAMP: &str = "2026-01-01T00:00:00.000Z";

fn snapshot(name: &str, actual: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/slots")
        .join(name);
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        fs::write(&path, actual).unwrap();
        return;
    }
    let expected = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("missing snapshot {}: {e}", path.display()));
    let first_diff = actual
        .lines()
        .zip(expected.lines())
        .position(|(a, e)| a != e);
    assert!(
        actual == expected,
        "{name} differs from its snapshot (first differing line: {:?})",
        first_diff.map(|n| n + 1)
    );
}

fn panel() -> Panel {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/slots/slots.json");
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn slot_exports_match_snapshots() {
    let panel = panel();
    snapshot("slots.svg", &export_svg(&panel));
    snapshot("slots.dxf", &export_dxf(&panel));
    snapshot("slots.stp", &export_stp(&panel, TIMESTAMP));
}

#[test]
fn slot_shapes_in_each_format() {
    let panel = panel();

    // SVG: a rectangle with fully rounded ends.
    let svg = export_svg(&panel);
    assert!(svg.contains(
        r#"<rect x="4.9000" y="1.4000" width="5.2000" height="3.2000" rx="1.6000" ry="1.6000""#
    ));

    // DXF: one closed polyline of four vertices, two of them starting a semicircle.
    let dxf = export_dxf(&panel);
    let horizontal = "0\nLWPOLYLINE\n8\nUser.1\n90\n4\n70\n1\n\
        10\n6.500000\n20\n123.900000\n\
        10\n8.500000\n20\n123.900000\n42\n1.000000\n\
        10\n8.500000\n20\n127.100000\n\
        10\n6.500000\n20\n127.100000\n42\n1.000000\n";
    assert!(dxf.contains(horizontal), "horizontal slot outline");
    // A slot as long as it is wide is exported as a plain circle.
    assert!(dxf.contains("0\nCIRCLE\n8\nUser.1\n10\n30.000000\n20\n38.500000\n30\n0\n40\n3.000000"));

    // STEP: each true slot adds two half-cylinder walls and two flat ones.
    let stp = export_stp(&panel, TIMESTAMP);
    let count = |needle: &str| stp.matches(needle).count();
    // 5 slots × 2 + (1 round slot + 1 round hole) × 1 shared cylinder each
    assert_eq!(count("CYLINDRICAL_SURFACE"), 12);
    assert_eq!(count("ADVANCED_FACE"), 34);
}
