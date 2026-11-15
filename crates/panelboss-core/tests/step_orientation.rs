//! The exported STEP solid must be oriented as ISO 10303-42 requires.
//!
//! Byte snapshots cannot tell a well-oriented shell from a badly oriented
//! one, and most CAD readers repair orientation silently, so this test reads
//! the exported file back and checks two things:
//!
//! 1. every edge is used exactly once in each direction, and
//! 2. on every planar face the outer loop runs counter-clockwise about the
//!    face's topological normal and inner loops run clockwise.
//!
//! A loop's direction as used in a face is given by its oriented edges,
//! reversed if the bound's orientation flag is `.F.`. The topological normal
//! is the surface normal, flipped if the face's `same_sense` is `.F.`.

use std::collections::HashMap;
use std::f64::consts::TAU;
use std::fs;
use std::path::Path;

use panelboss_core::{export_stp, Panel};

type V3 = [f64; 3];

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// The simple (`#id = NAME(args);`) entities of a STEP file.
struct Step {
    entities: HashMap<usize, (String, String)>,
}

impl Step {
    fn parse(text: &str) -> Self {
        let mut entities = HashMap::new();
        for line in text.lines() {
            let Some((id, rest)) = line.strip_prefix('#').and_then(|l| l.split_once(" = ")) else {
                continue;
            };
            let Some((name, args)) = rest.split_once('(') else {
                continue;
            };
            if name.is_empty() {
                continue; // complex entity, e.g. the unit definitions
            }
            let args = args.trim_end_matches(';').trim_end_matches(')');
            entities.insert(id.parse().unwrap(), (name.to_string(), args.to_string()));
        }
        Self { entities }
    }

    fn name(&self, id: usize) -> &str {
        &self.entities[&id].0
    }

    fn args(&self, id: usize) -> &str {
        &self.entities[&id].1
    }

    /// Every `#id` reference in an entity's arguments, in order.
    fn refs(&self, id: usize) -> Vec<usize> {
        self.args(id)
            .split('#')
            .skip(1)
            .map(|s| {
                let digits: String = s.chars().take_while(char::is_ascii_digit).collect();
                digits.parse().unwrap()
            })
            .collect()
    }

    /// The trailing `.T.` / `.F.` flag of an entity.
    fn flag(&self, id: usize) -> bool {
        self.args(id).ends_with(".T.")
    }

    /// Coordinates of a CARTESIAN_POINT or DIRECTION.
    fn triple(&self, id: usize) -> V3 {
        let args = self.args(id);
        let list = &args[args.rfind('(').unwrap() + 1..];
        let v: Vec<f64> = list
            .trim_end_matches(')')
            .split(',')
            .map(|n| n.parse().unwrap())
            .collect();
        [v[0], v[1], v[2]]
    }

    /// Origin, axis and reference direction of an AXIS2_PLACEMENT_3D.
    fn placement(&self, id: usize) -> (V3, V3, V3) {
        let r = self.refs(id);
        (self.triple(r[0]), self.triple(r[1]), self.triple(r[2]))
    }

    fn vertex(&self, id: usize) -> V3 {
        self.triple(self.refs(id)[0])
    }

    /// Points along an EDGE_CURVE in the direction it is used, including
    /// both ends. Arcs are sampled so that loop areas come out right.
    fn edge_points(&self, edge: usize, forward: bool) -> Vec<V3> {
        let r = self.refs(edge);
        let (start, end, curve) = (self.vertex(r[0]), self.vertex(r[1]), r[2]);
        assert!(self.flag(edge), "the exporter only writes same-sense edges");

        let mut points = vec![start, end];
        if self.name(curve) == "CIRCLE" {
            let (origin, axis, x) = self.placement(self.refs(curve)[0]);
            let y = cross(axis, x);
            let radius: f64 = self
                .args(curve)
                .rsplit(',')
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let angle = |p: V3| dot(sub(p, origin), y).atan2(dot(sub(p, origin), x));
            // A circle runs counter-clockwise about its axis.
            let from = angle(start);
            let mut to = angle(end);
            if to <= from + 1e-9 {
                to += TAU;
            }
            const STEPS: usize = 16;
            points = (0..=STEPS)
                .map(|k| {
                    let a = from + (to - from) * k as f64 / STEPS as f64;
                    std::array::from_fn(|i| origin[i] + radius * (a.cos() * x[i] + a.sin() * y[i]))
                })
                .collect();
        }
        if !forward {
            points.reverse();
        }
        points
    }
}

/// Panics with a description if the solid in `stp` is not well oriented.
fn assert_well_oriented(stp: &str, what: &str) {
    let step = Step::parse(stp);
    let mut edge_uses: HashMap<usize, Vec<bool>> = HashMap::new();
    let mut faces = 0;

    let mut face_ids: Vec<usize> = step
        .entities
        .keys()
        .copied()
        .filter(|&id| step.name(id) == "ADVANCED_FACE")
        .collect();
    face_ids.sort_unstable();

    for face in face_ids {
        faces += 1;
        let same_sense = step.flag(face);
        let mut refs = step.refs(face);
        let surface = refs.pop().unwrap();

        // Signed area of each bound about the topological normal.
        let mut areas = Vec::new();
        for bound in refs {
            let bound_forward = step.flag(bound);
            let mut oriented = step.refs(step.refs(bound)[0]);
            if !bound_forward {
                oriented.reverse();
            }
            let mut polygon: Vec<V3> = Vec::new();
            for oe in oriented {
                let edge = *step.refs(oe).last().unwrap();
                let forward = step.flag(oe) == bound_forward;
                edge_uses.entry(edge).or_default().push(forward);
                let points = step.edge_points(edge, forward);
                polygon.extend(&points[..points.len() - 1]);
            }
            if step.name(surface) == "PLANE" {
                let (_, normal, _) = step.placement(step.refs(surface)[0]);
                let mut twice_area = [0.0; 3];
                for (i, &p) in polygon.iter().enumerate() {
                    let c = cross(p, polygon[(i + 1) % polygon.len()]);
                    for k in 0..3 {
                        twice_area[k] += c[k];
                    }
                }
                let sign = if same_sense { 0.5 } else { -0.5 };
                areas.push((step.name(bound).to_string(), sign * dot(twice_area, normal)));
            }
        }
        for (kind, area) in areas {
            if kind == "FACE_OUTER_BOUND" {
                assert!(
                    area > 0.0,
                    "{what}: outer loop of face #{face} runs clockwise"
                );
            } else {
                assert!(
                    area < 0.0,
                    "{what}: inner loop of face #{face} runs counter-clockwise"
                );
            }
        }
    }

    assert!(faces >= 6, "{what}: no solid found");
    for (edge, mut uses) in edge_uses {
        uses.sort_unstable();
        assert!(
            uses == [false, true],
            "{what}: edge #{edge} is not used once in each direction ({uses:?})"
        );
    }
}

fn panels(dir: &str) -> Vec<(String, Panel)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
    let mut out: Vec<(String, Panel)> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .map(|p| {
            let panel = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
            (p.display().to_string(), panel)
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

#[test]
fn exported_solids_are_well_oriented() {
    let mut all = panels("tests/fixtures");
    all.extend(panels("tests/slots"));
    assert!(all.len() >= 6);
    for (name, panel) in all {
        assert_well_oriented(&export_stp(&panel, "2026-01-01T00:00:00.000Z"), &name);
    }
}

/// The check itself must be able to fail: flipping one wall loop is caught.
#[test]
fn a_flipped_loop_is_detected() {
    let (_, panel) = panels("tests/slots").remove(0);
    let stp = export_stp(&panel, "2026-01-01T00:00:00.000Z");
    let line = stp
        .lines()
        .rfind(|l| l.contains("FACE_OUTER_BOUND") && l.ends_with(".F.);"))
        .expect("a reversed wall bound");
    let broken = stp.replace(line, &line.replace(".F.);", ".T.);"));
    let caught = std::panic::catch_unwind(|| assert_well_oriented(&broken, "broken")).is_err();
    assert!(caught);
}
