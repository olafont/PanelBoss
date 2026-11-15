//! Golden tests: the exporters must reproduce the reference files in
//! `tests/fixtures` byte for byte.
//!
//! The reference files were produced by the original TypeScript exporters of
//! the PanelBoss web app, which this crate replaced; they pin the output so
//! files exported today match the ones users already have.
//!
//! After an intended change to the output, regenerate with
//! `UPDATE_SNAPSHOTS=1 cargo test -p panelboss-core --test golden`
//! and review the diff.

use std::fs;
use std::path::{Path, PathBuf};

use panelboss_core::{export_dxf, export_json, export_stp, export_svg, Document, Panel};

/// The timestamp written into the reference STEP files.
const GOLDEN_TIMESTAMP: &str = "2026-01-01T00:00:00.000Z";

fn fixtures() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut paths: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("fixtures directory exists")
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    paths.sort();
    assert!(paths.len() >= 5, "expected fixtures in {}", dir.display());
    paths
}

fn load(path: &Path) -> Panel {
    serde_json::from_str(&fs::read_to_string(path).unwrap())
        .unwrap_or_else(|e| panic!("{} does not parse: {e}", path.display()))
}

/// Compare line by line so a failure points at the first differing line
/// instead of dumping two multi-kilobyte strings.
fn assert_same(actual: &str, golden_path: &Path) {
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        fs::write(golden_path, actual).unwrap();
        return;
    }
    let expected = fs::read_to_string(golden_path)
        .unwrap_or_else(|e| panic!("missing golden file {}: {e}", golden_path.display()));
    if actual == expected {
        return;
    }
    let (mut a, mut e) = (actual.lines(), expected.lines());
    for n in 1.. {
        match (a.next(), e.next()) {
            (Some(x), Some(y)) if x == y => continue,
            (x, y) => panic!(
                "{} differs at line {n}\n  expected: {:?}\n    actual: {:?}",
                golden_path.display(),
                y,
                x
            ),
        }
    }
}

#[test]
fn svg_matches_golden() {
    for path in fixtures() {
        assert_same(&export_svg(&load(&path)), &path.with_extension("svg"));
    }
}

#[test]
fn dxf_matches_golden() {
    for path in fixtures() {
        assert_same(&export_dxf(&load(&path)), &path.with_extension("dxf"));
    }
}

#[test]
fn stp_matches_golden() {
    for path in fixtures() {
        assert_same(
            &export_stp(&load(&path), GOLDEN_TIMESTAMP),
            &path.with_extension("stp"),
        );
    }
}

/// Project files written by the original web app load, and survive a save/load cycle
/// with every field intact.
#[test]
fn json_round_trips() {
    for path in fixtures() {
        let original = fs::read_to_string(&path).unwrap();
        let panel = load(&path);

        let saved = export_json(&panel);
        let reloaded: Panel = serde_json::from_str(&saved).unwrap();
        assert_eq!(reloaded, panel, "{}", path.display());

        // Nothing in the original file is dropped or altered on save.
        let before: serde_json::Value = serde_json::from_str(&original).unwrap();
        let after: serde_json::Value = serde_json::from_str(&saved).unwrap();
        assert!(
            json_eq(&before, &after),
            "{} changed on save",
            path.display()
        );

        let mut doc = Document::new();
        doc.load_project(&original).unwrap();
        assert_eq!(doc.panel, panel);
    }
}

/// Structural equality that treats `3` and `3.0` as the same number.
fn json_eq(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    use serde_json::Value::*;
    match (a, b) {
        (Number(x), Number(y)) => x.as_f64() == y.as_f64(),
        (Array(x), Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| json_eq(x, y)),
        (Object(x), Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).is_some_and(|w| json_eq(v, w)))
        }
        _ => a == b,
    }
}
