//! DXF export — AC1015 (AutoCAD 2000), units mm, Y increases upward.
//!
//! The panel outline and each rectangular cutout are single closed
//! `LWPOLYLINE`s so they can be used directly as a KiCad board outline.

use crate::gauge::{label_value, sub_tick_fracs, tick_fracs, MIN_SWEEP_DEG};
use crate::math::polar_to_xy;
use crate::model::{Feature, Gauge, GaugeShape, MountingSlot, Panel};
use crate::numfmt::to_fixed;

/// Layer for the panel outline, holes and cutouts.
pub const LAYER_CUT: &str = "User.1";
/// Layer for labels and gauges.
pub const LAYER_SILK: &str = "User.2";

fn fd(n: f64) -> String {
    to_fixed(n, 6)
}

// Entity builders. All coordinates are in DXF space (Y up).

fn lwpolyline(pts: &[(f64, f64)], layer: &str) -> String {
    let mut parts = vec![
        "0".to_string(),
        "LWPOLYLINE".to_string(),
        "8".to_string(),
        layer.to_string(),
        "90".to_string(),
        pts.len().to_string(),
        "70".to_string(),
        "1".to_string(),
    ];
    for (x, y) in pts {
        parts.extend(["10".to_string(), fd(*x), "20".to_string(), fd(*y)]);
    }
    parts.join("\n")
}

/// A closed outline of straight sides and semicircular ends, as one
/// `LWPOLYLINE`. Each vertex is `(x, y, bulge)`; the bulge shapes the segment
/// that leaves that vertex: 0 is straight, 1 is a counter-clockwise semicircle.
fn lwpolyline_bulged(vertices: &[(f64, f64, f64)], layer: &str) -> String {
    let mut parts = vec![
        "0".to_string(),
        "LWPOLYLINE".to_string(),
        "8".to_string(),
        layer.to_string(),
        "90".to_string(),
        vertices.len().to_string(),
        "70".to_string(),
        "1".to_string(),
    ];
    for &(x, y, bulge) in vertices {
        parts.extend(["10".to_string(), fd(x), "20".to_string(), fd(y)]);
        if bulge != 0.0 {
            parts.extend(["42".to_string(), fd(bulge)]);
        }
    }
    parts.join("\n")
}

/// A mounting slot centred on `(cx, cy)` in DXF space. The outline runs
/// counter-clockwise, so each rounded end is a bulge of +1.
fn slot(cx: f64, cy: f64, m: &MountingSlot, layer: &str) -> String {
    let r = m.end_radius();
    if m.is_round() {
        return circle(cx, cy, r, layer);
    }
    let (tx, ty) = m.half_travel();
    let vertices = if tx > 0.0 {
        // Horizontal: along the bottom, round the right end, back along the top, round the left.
        [
            (cx - tx, cy - r, 0.0),
            (cx + tx, cy - r, 1.0),
            (cx + tx, cy + r, 0.0),
            (cx - tx, cy + r, 1.0),
        ]
    } else {
        // Vertical: up the right side, round the top, down the left side, round the bottom.
        [
            (cx + r, cy - ty, 0.0),
            (cx + r, cy + ty, 1.0),
            (cx - r, cy + ty, 0.0),
            (cx - r, cy - ty, 1.0),
        ]
    };
    lwpolyline_bulged(&vertices, layer)
}

fn line(x1: f64, y1: f64, x2: f64, y2: f64, layer: &str) -> String {
    [
        "0",
        "LINE",
        "8",
        layer,
        "10",
        &fd(x1),
        "20",
        &fd(y1),
        "30",
        "0",
        "11",
        &fd(x2),
        "21",
        &fd(y2),
        "31",
        "0",
    ]
    .join("\n")
}

fn circle(cx: f64, cy: f64, r: f64, layer: &str) -> String {
    [
        "0",
        "CIRCLE",
        "8",
        layer,
        "10",
        &fd(cx),
        "20",
        &fd(cy),
        "30",
        "0",
        "40",
        &fd(r),
    ]
    .join("\n")
}

fn arc(cx: f64, cy: f64, r: f64, start_deg: f64, end_deg: f64, layer: &str) -> String {
    [
        "0",
        "ARC",
        "8",
        layer,
        "10",
        &fd(cx),
        "20",
        &fd(cy),
        "30",
        "0",
        "40",
        &fd(r),
        "50",
        &fd(start_deg),
        "51",
        &fd(end_deg),
    ]
    .join("\n")
}

fn text(x: f64, y: f64, content: &str, height: f64, layer: &str) -> String {
    // Group 72=1 (centre H), 73=2 (middle V) — requires second alignment point (11,21)
    [
        "0",
        "TEXT",
        "8",
        layer,
        "10",
        &fd(x),
        "20",
        &fd(y),
        "30",
        "0",
        "40",
        &fd(height),
        "1",
        content,
        "72",
        "1",
        "73",
        "2",
        "11",
        &fd(x),
        "21",
        &fd(y),
        "31",
        "0",
    ]
    .join("\n")
}

fn gauge(g: &Gauge, fy: &dyn Fn(f64) -> f64, out: &mut Vec<String>) {
    let (cx, cy) = (g.x, g.y);
    let c = &g.config;

    match c.shape {
        GaugeShape::Round => {
            let r = c.radius;
            let sweep = c.end_angle - c.start_angle;
            if sweep.abs() < MIN_SWEEP_DEG {
                return;
            }

            if c.baseline {
                // DXF arcs run counter-clockwise from 3 o'clock; panel angles
                // run clockwise from 12 o'clock.
                let to_dxf = |panel_angle: f64| ((90.0 - panel_angle) % 360.0 + 360.0) % 360.0;
                out.push(arc(
                    cx,
                    fy(cy),
                    r,
                    to_dxf(c.end_angle),
                    to_dxf(c.start_angle),
                    LAYER_SILK,
                ));
            }

            for (i, frac) in tick_fracs(c).into_iter().enumerate() {
                let angle = c.start_angle + frac * sweep;
                let (ox, oy) = polar_to_xy(cx, cy, r, angle);
                let (ix, iy) = polar_to_xy(cx, cy, r - c.tick_length, angle);
                out.push(line(ox, fy(oy), ix, fy(iy), LAYER_SILK));
                if c.labeling {
                    let (lx, ly) = polar_to_xy(cx, cy, r + c.label_spacing, angle);
                    out.push(text(
                        lx,
                        fy(ly),
                        &label_value(c, i),
                        c.label_font_size,
                        LAYER_SILK,
                    ));
                }
            }

            for frac in sub_tick_fracs(c) {
                let angle = c.start_angle + frac * sweep;
                let (ox, oy) = polar_to_xy(cx, cy, r, angle);
                let (ix, iy) = polar_to_xy(cx, cy, r - c.sub_tick_length, angle);
                out.push(line(ox, fy(oy), ix, fy(iy), LAYER_SILK));
            }
        }
        GaugeShape::Linear => {
            let len = c.radius;
            let x1 = cx - len / 2.0;
            let x2 = cx + len / 2.0;
            if c.baseline {
                out.push(line(x1, fy(cy), x2, fy(cy), LAYER_SILK));
            }

            for (i, frac) in tick_fracs(c).into_iter().enumerate() {
                let tx = x1 + frac * len;
                out.push(line(tx, fy(cy), tx, fy(cy + c.tick_length), LAYER_SILK));
                if c.labeling {
                    out.push(text(
                        tx,
                        fy(cy + c.tick_length + c.label_spacing),
                        &label_value(c, i),
                        c.label_font_size,
                        LAYER_SILK,
                    ));
                }
            }

            for frac in sub_tick_fracs(c) {
                let tx = x1 + frac * len;
                out.push(line(tx, fy(cy), tx, fy(cy + c.sub_tick_length), LAYER_SILK));
            }
        }
    }
}

fn feature(f: &Feature, fy: &dyn Fn(f64) -> f64, out: &mut Vec<String>) {
    match f {
        Feature::RoundHole(h) => out.push(circle(h.x, fy(h.y), h.diameter / 2.0, LAYER_CUT)),
        Feature::MountingHole(h) => out.push(circle(h.x, fy(h.y), h.diameter / 2.0, LAYER_CUT)),
        Feature::MountingSlot(m) => out.push(slot(m.x, fy(m.y), m, LAYER_CUT)),
        Feature::RectCutout(c) => {
            let (l, r) = (c.x - c.width / 2.0, c.x + c.width / 2.0);
            let (t, b) = (fy(c.y - c.height / 2.0), fy(c.y + c.height / 2.0));
            out.push(lwpolyline(&[(l, t), (r, t), (r, b), (l, b)], LAYER_CUT));
        }
        Feature::TextLabel(t) => out.push(text(t.x, fy(t.y), &t.text, t.font_size, LAYER_SILK)),
        Feature::Gauge(g) => gauge(g, fy, out),
    }
}

pub fn export_dxf(panel: &Panel) -> String {
    let (w, h) = (panel.width, panel.height);
    let fy = move |y: f64| h - y; // panel Y (down) → DXF Y (up)

    // Panel outline as a single closed LWPOLYLINE
    let mut entities = vec![lwpolyline(
        &[(0.0, h), (w, h), (w, 0.0), (0.0, 0.0)],
        LAYER_CUT,
    )];
    for f in &panel.features {
        feature(f, &fy, &mut entities);
    }
    let entities = entities.join("\n");

    [
        "0",
        "SECTION",
        "2",
        "HEADER",
        "9",
        "$ACADVER",
        "1",
        "AC1015",
        "9",
        "$INSUNITS",
        "70",
        "4",
        "0",
        "ENDSEC",
        "0",
        "SECTION",
        "2",
        "ENTITIES",
        &entities,
        "0",
        "ENDSEC",
        "0",
        "EOF",
    ]
    .join("\n")
}
