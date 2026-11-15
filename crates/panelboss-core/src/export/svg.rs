//! SVG export — units mm, Y increases downward (SVG convention).
//! `cut` group: panel outline + holes/cutouts. `silk` group: labels + gauges.

use crate::gauge::{label_value, sub_tick_fracs, tick_fracs, MIN_SWEEP_DEG};
use crate::math::polar_to_xy;
use crate::model::{Feature, Gauge, GaugeShape, Panel};
use crate::numfmt::{js_number, to_fixed};

fn fmt(n: f64) -> String {
    to_fixed(n, 4)
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn circle(x: f64, y: f64, diameter: f64) -> String {
    format!(
        r##"<circle cx="{}" cy="{}" r="{}" fill="none" stroke="#000" stroke-width="0.1"/>"##,
        fmt(x),
        fmt(y),
        fmt(diameter / 2.0)
    )
}

fn line(x1: f64, y1: f64, x2: f64, y2: f64, stroke_width: &str) -> String {
    format!(
        r##"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#000" stroke-width="{stroke_width}"/>"##,
        fmt(x1),
        fmt(y1),
        fmt(x2),
        fmt(y2)
    )
}

const MAJOR: &str = "0.1";
const MINOR: &str = "0.07";

fn gauge(g: &Gauge, silk: &mut Vec<String>) {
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
                let (x1, y1) = polar_to_xy(cx, cy, r, c.start_angle);
                let (x2, y2) = polar_to_xy(cx, cy, r, c.end_angle);
                let large = if sweep.abs() > 180.0 { 1 } else { 0 };
                let cw = if sweep > 0.0 { 1 } else { 0 };
                silk.push(format!(
                    r##"<path d="M {} {} A {} {} 0 {large} {cw} {} {}" fill="none" stroke="#000" stroke-width="0.1"/>"##,
                    fmt(x1),
                    fmt(y1),
                    fmt(r),
                    fmt(r),
                    fmt(x2),
                    fmt(y2)
                ));
            }

            for (i, frac) in tick_fracs(c).into_iter().enumerate() {
                let angle = c.start_angle + frac * (c.end_angle - c.start_angle);
                let (ox, oy) = polar_to_xy(cx, cy, r, angle);
                let (ix, iy) = polar_to_xy(cx, cy, r - c.tick_length, angle);
                silk.push(line(ox, oy, ix, iy, MAJOR));
                if c.labeling {
                    let (lx, ly) = polar_to_xy(cx, cy, r + c.label_spacing, angle);
                    let rot = if c.label_rotate {
                        format!(
                            r#" transform="rotate({},{},{})""#,
                            js_number(angle),
                            fmt(lx),
                            fmt(ly)
                        )
                    } else {
                        String::new()
                    };
                    silk.push(format!(
                        r#"<text x="{}" y="{}" font-size="{}"{rot}>{}</text>"#,
                        fmt(lx),
                        fmt(ly),
                        fmt(c.label_font_size),
                        label_value(c, i)
                    ));
                }
            }

            for frac in sub_tick_fracs(c) {
                let angle = c.start_angle + frac * (c.end_angle - c.start_angle);
                let (ox, oy) = polar_to_xy(cx, cy, r, angle);
                let (ix, iy) = polar_to_xy(cx, cy, r - c.sub_tick_length, angle);
                silk.push(line(ox, oy, ix, iy, MINOR));
            }
        }
        GaugeShape::Linear => {
            let len = c.radius;
            let x1 = cx - len / 2.0;
            let x2 = cx + len / 2.0;
            if c.baseline {
                silk.push(line(x1, cy, x2, cy, MAJOR));
            }

            for (i, frac) in tick_fracs(c).into_iter().enumerate() {
                let tx = x1 + frac * len;
                silk.push(line(tx, cy, tx, cy + c.tick_length, MAJOR));
                if c.labeling {
                    silk.push(format!(
                        r#"<text x="{}" y="{}" font-size="{}">{}</text>"#,
                        fmt(tx),
                        fmt(cy + c.tick_length + c.label_spacing),
                        fmt(c.label_font_size),
                        label_value(c, i)
                    ));
                }
            }

            for frac in sub_tick_fracs(c) {
                let tx = x1 + frac * len;
                silk.push(line(tx, cy, tx, cy + c.sub_tick_length, MINOR));
            }
        }
    }
}

fn feature(f: &Feature, cuts: &mut Vec<String>, silk: &mut Vec<String>) {
    match f {
        Feature::RoundHole(h) => cuts.push(circle(h.x, h.y, h.diameter)),
        Feature::MountingHole(h) => cuts.push(circle(h.x, h.y, h.diameter)),
        // A rectangle whose corner radius is half its short side: fully rounded ends.
        Feature::MountingSlot(m) => cuts.push(format!(
            r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{r}" ry="{r}" fill="none" stroke="#000" stroke-width="0.1"/>"##,
            fmt(m.x - m.width / 2.0),
            fmt(m.y - m.height / 2.0),
            fmt(m.width),
            fmt(m.height),
            r = fmt(m.end_radius())
        )),
        Feature::RectCutout(r) => cuts.push(format!(
            r##"<rect x="{}" y="{}" width="{}" height="{}" fill="none" stroke="#000" stroke-width="0.1"/>"##,
            fmt(r.x - r.width / 2.0),
            fmt(r.y - r.height / 2.0),
            fmt(r.width),
            fmt(r.height)
        )),
        Feature::TextLabel(t) => silk.push(format!(
            r#"<text x="{}" y="{}" font-size="{}">{}</text>"#,
            fmt(t.x),
            fmt(t.y),
            fmt(t.font_size),
            escape_xml(&t.text)
        )),
        Feature::Gauge(g) => gauge(g, silk),
    }
}

pub fn export_svg(panel: &Panel) -> String {
    let (w, h) = (panel.width, panel.height);

    let mut cuts = vec![format!(
        r##"<rect x="0" y="0" width="{}" height="{}" fill="none" stroke="#000" stroke-width="0.1"/>"##,
        fmt(w),
        fmt(h)
    )];
    let mut silk = Vec::new();
    for f in &panel.features {
        feature(f, &mut cuts, &mut silk);
    }

    let mut out = vec![
        r#"<?xml version="1.0" encoding="UTF-8"?>"#.to_string(),
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}mm" height="{}mm" viewBox="0 0 {} {}">"#,
            fmt(w),
            fmt(h),
            fmt(w),
            fmt(h)
        ),
        "  <!-- PanelBoss export · units: mm -->".to_string(),
        r#"  <g id="cut">"#.to_string(),
    ];
    out.extend(cuts.iter().map(|s| format!("    {s}")));
    out.push("  </g>".to_string());
    if !silk.is_empty() {
        out.push(
            r##"  <g id="silk" font-family="monospace" text-anchor="middle" dominant-baseline="middle" fill="#888">"##
                .to_string(),
        );
        out.extend(silk.iter().map(|s| format!("    {s}")));
        out.push("  </g>".to_string());
    }
    out.push("</svg>".to_string());
    out.join("\n")
}
