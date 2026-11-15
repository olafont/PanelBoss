//! Design-rule checks: what would stop a panel being made, or stop it fitting
//! the rack it was designed for.
//!
//! The standard-specific rules come from [`crate::standards`]. The minimum
//! wall is a fabrication rule of thumb, not part of any standard.

use crate::model::{Feature, Panel, PanelSpec};
use crate::standards::{eurorack_grid_offset, eurorack_hp, eurorack_width, Zone};

/// Thinnest strip of material to leave between two cuts, or between a cut and
/// the panel edge. Below this, thin aluminium and FR4 tear or burn through.
pub const MIN_WALL_MM: f64 = 0.7;

/// Slack when comparing dimensions against a standard.
const DIMENSION_TOLERANCE_MM: f64 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// The panel cannot be made as drawn.
    Error,
    /// It can be made, but probably won't fit or work as intended.
    Warning,
    /// Worth knowing; nothing is wrong.
    Info,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub severity: Severity,
    pub message: String,
    /// Ids of the features involved; empty for issues with the panel itself.
    pub features: Vec<String>,
}

/// A through-cut in panel coordinates: an axis-aligned box grown outward by
/// `r`. That one shape covers all three cuts — a circle is a point grown by
/// its radius, a rectangle is a box grown by nothing, and a slot is the line
/// between its end centres grown by the end radius.
#[derive(Debug, Clone, Copy)]
struct Cut {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    r: f64,
}

impl Cut {
    fn circle(cx: f64, cy: f64, r: f64) -> Cut {
        Cut {
            x0: cx,
            y0: cy,
            x1: cx,
            y1: cy,
            r,
        }
    }

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Cut {
        Cut {
            x0,
            y0,
            x1,
            y1,
            r: 0.0,
        }
    }

    fn of(f: &Feature) -> Option<Cut> {
        match f {
            Feature::RoundHole(h) => Some(Cut::circle(h.x, h.y, h.diameter / 2.0)),
            Feature::MountingHole(h) => Some(Cut::circle(h.x, h.y, h.diameter / 2.0)),
            Feature::MountingSlot(s) => {
                let (tx, ty) = s.half_travel();
                Some(Cut {
                    x0: s.x - tx,
                    y0: s.y - ty,
                    x1: s.x + tx,
                    y1: s.y + ty,
                    r: s.end_radius(),
                })
            }
            Feature::RectCutout(r) => Some(Cut::rect(
                r.x - r.width / 2.0,
                r.y - r.height / 2.0,
                r.x + r.width / 2.0,
                r.y + r.height / 2.0,
            )),
            Feature::TextLabel(_) | Feature::Gauge(_) => None,
        }
    }

    fn bounds(self) -> (f64, f64, f64, f64) {
        (
            self.x0 - self.r,
            self.y0 - self.r,
            self.x1 + self.r,
            self.y1 + self.r,
        )
    }

    /// Material left between the cut and the nearest panel edge. Negative
    /// when the cut crosses the edge.
    fn edge_gap(self, width: f64, height: f64) -> f64 {
        let (x0, y0, x1, y1) = self.bounds();
        x0.min(y0).min(width - x1).min(height - y1)
    }

    /// Material left between two cuts. Zero or negative when they touch or overlap.
    fn gap(self, other: Cut) -> f64 {
        // Distance between the two boxes, then take off what each is grown by.
        let dx = (other.x0 - self.x1).max(self.x0 - other.x1);
        let dy = (other.y0 - self.y1).max(self.y0 - other.y1);
        let boxes = if dx <= 0.0 && dy <= 0.0 {
            dx.max(dy) // overlapping: how deep, as a negative number
        } else {
            dx.max(0.0).hypot(dy.max(0.0))
        };
        boxes - self.r - other.r
    }

    fn overlaps_zone(self, zone: &Zone) -> bool {
        self.gap(Cut::rect(
            zone.x,
            zone.y,
            zone.x + zone.width,
            zone.y + zone.height,
        )) < 0.0
    }
}

pub(crate) fn describe(f: &Feature) -> String {
    let (x, y) = f.position();
    let name = match f {
        Feature::RoundHole(_) => "Round hole",
        Feature::RectCutout(_) => "Cutout",
        Feature::MountingHole(_) => "Mounting hole",
        Feature::MountingSlot(_) => "Mounting slot",
        Feature::TextLabel(_) => "Label",
        Feature::Gauge(_) => "Gauge",
    };
    match f {
        Feature::TextLabel(t) if !t.text.is_empty() => format!("Label \"{}\"", t.text),
        _ => format!("{name} at {x:.1}, {y:.1}"),
    }
}

/// Run every check. Issues come back most severe first.
pub fn check(panel: &Panel) -> Vec<Issue> {
    let mut issues = Vec::new();
    check_dimensions(panel, &mut issues);
    check_placement(panel, &mut issues);
    check_spacing(panel, &mut issues);
    check_zones(panel, &mut issues);
    check_mounting(panel, &mut issues);
    issues.sort_by_key(|i| i.severity); // stable: keeps each group's order
    issues
}

/// Panel size against the standard.
fn check_dimensions(panel: &Panel, issues: &mut Vec<Issue>) {
    let spec = panel.spec;
    let mut report = |severity, message: String| {
        issues.push(Issue {
            severity,
            message,
            features: Vec::new(),
        });
    };

    if let (Some(standard), Some(expected)) = (spec.standard(), spec.standard_height()) {
        if (panel.height - expected).abs() > DIMENSION_TOLERANCE_MM {
            report(
                Severity::Warning,
                format!(
                    "Panel is {:.2} mm tall; {standard} panels are {expected:.2} mm.",
                    panel.height
                ),
            );
        }
    }

    if spec.is_eurorack() {
        let hp = eurorack_hp(panel.width);
        let expected = eurorack_width(hp as f64);
        let excess = panel.width - expected;
        if excess > DIMENSION_TOLERANCE_MM {
            report(
                Severity::Warning,
                format!(
                    "Panel is {:.2} mm wide; {hp} HP panels are {expected:.2} mm. It may bind \
                     against its neighbours.",
                    panel.width
                ),
            );
        } else if excess < -DIMENSION_TOLERANCE_MM {
            report(
                Severity::Info,
                format!(
                    "Panel is {:.2} mm wide; {hp} HP panels are {expected:.2} mm. It will leave \
                     a gap.",
                    panel.width
                ),
            );
        }
    }
}

/// Features against the panel outline.
fn check_placement(panel: &Panel, issues: &mut Vec<Issue>) {
    let (w, h) = (panel.width, panel.height);
    for f in &panel.features {
        let id = vec![f.id().to_string()];
        match Cut::of(f) {
            Some(cut) => {
                let gap = cut.edge_gap(w, h);
                let (x0, y0, x1, y1) = cut.bounds();
                if x1 <= 0.0 || y1 <= 0.0 || x0 >= w || y0 >= h {
                    issues.push(Issue {
                        severity: Severity::Error,
                        message: format!("{} is outside the panel.", describe(f)),
                        features: id,
                    });
                } else if gap < 0.0 {
                    issues.push(Issue {
                        severity: Severity::Error,
                        message: format!("{} crosses the panel edge.", describe(f)),
                        features: id,
                    });
                } else if gap < MIN_WALL_MM {
                    issues.push(Issue {
                        severity: Severity::Warning,
                        message: format!(
                            "{} leaves only {gap:.2} mm to the panel edge (minimum {MIN_WALL_MM} mm).",
                            describe(f)
                        ),
                        features: id,
                    });
                }
            }
            None => {
                let (x, y) = f.position();
                if x < 0.0 || y < 0.0 || x > w || y > h {
                    issues.push(Issue {
                        severity: Severity::Warning,
                        message: format!("{} is off the panel.", describe(f)),
                        features: id,
                    });
                }
            }
        }
    }
}

/// Cuts against each other.
fn check_spacing(panel: &Panel, issues: &mut Vec<Issue>) {
    let cuts: Vec<(&Feature, Cut)> = panel
        .features
        .iter()
        .filter_map(|f| Cut::of(f).map(|c| (f, c)))
        .collect();

    for (i, (a, cut_a)) in cuts.iter().enumerate() {
        for (b, cut_b) in &cuts[i + 1..] {
            let gap = cut_a.gap(*cut_b);
            if gap >= MIN_WALL_MM {
                continue;
            }
            let features = vec![a.id().to_string(), b.id().to_string()];
            if gap <= 0.0 {
                issues.push(Issue {
                    severity: Severity::Error,
                    message: format!(
                        "{} overlaps {}.",
                        describe(a),
                        lowercase_first(&describe(b))
                    ),
                    features,
                });
            } else {
                issues.push(Issue {
                    severity: Severity::Warning,
                    message: format!(
                        "{} is {gap:.2} mm from {} (minimum {MIN_WALL_MM} mm).",
                        describe(a),
                        lowercase_first(&describe(b))
                    ),
                    features,
                });
            }
        }
    }
}

/// Component cuts over rack hardware.
fn check_zones(panel: &Panel, issues: &mut Vec<Issue>) {
    let zones = panel.spec.keep_out_zones(panel.width, panel.height);
    for f in panel.features.iter().filter(|f| !f.is_mounting()) {
        let Some(cut) = Cut::of(f) else { continue };
        if let Some(zone) = zones.iter().find(|z| cut.overlaps_zone(z)) {
            issues.push(Issue {
                severity: Severity::Warning,
                message: format!(
                    "{} sits over the {}; a part mounted there will not clear it.",
                    describe(f),
                    zone.kind.label()
                ),
                features: vec![f.id().to_string()],
            });
        }
    }
}

/// One line of a [`MountingReport`].
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    /// False if this is a departure from the standard.
    pub ok: bool,
    pub message: String,
    /// Ids of the features involved; empty for findings about the panel.
    pub features: Vec<String>,
}

/// The result of checking a panel's mounting holes and slots against the
/// standard its format follows.
#[derive(Debug, Clone, PartialEq)]
pub struct MountingReport {
    /// The standard checked against; `None` for formats that have none, in
    /// which case there are no findings.
    pub standard: Option<&'static str>,
    pub findings: Vec<Finding>,
}

impl MountingReport {
    /// True when there is a standard and nothing departs from it.
    pub fn passes(&self) -> bool {
        self.standard.is_some() && self.findings.iter().all(|f| f.ok)
    }

    pub fn problems(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(|f| !f.ok)
    }
}

/// Check every mounting hole and slot against the standard: that it is at a
/// position the rails or rack posts have a thread for, that the screw fits
/// through it, and that each rail or post has enough of them.
pub fn mounting_report(panel: &Panel) -> MountingReport {
    let spec = panel.spec;
    let Some(standard) = spec.standard() else {
        return MountingReport {
            standard: None,
            findings: Vec::new(),
        };
    };
    let (width, height) = (panel.width, panel.height);
    let standard_diameter = spec.mounting_hole_diameter();
    let mut findings = Vec::new();

    // The two places the panel is held: the rails for Eurorack, the posts
    // for a 19" rack. Count the well-placed holes at each.
    let places = spec.mounting_places();
    let mut well_placed = [0usize; 2];
    let mut any = false;

    for f in &panel.features {
        // Where the screw can sit (a point for a hole, a short run for a
        // slot) and the narrowest opening it has to pass through.
        let (x, y, half_travel, opening) = match f {
            Feature::MountingHole(h) => (h.x, h.y, (0.0, 0.0), h.diameter),
            Feature::MountingSlot(s) => (s.x, s.y, s.half_travel(), s.width.min(s.height)),
            _ => continue,
        };
        any = true;
        let id = vec![f.id().to_string()];

        let placed =
            spec.reaches_mounting_position(x, y, half_travel, width, height) != Some(false);
        if placed {
            well_placed[spec.mounting_place(x, y, width, height)] += 1;
            findings.push(Finding {
                ok: true,
                message: format!("{} is at a {standard} position.", describe(f)),
                features: id.clone(),
            });
        } else {
            let off_grid = eurorack_grid_offset(x).abs();
            let detail = if spec.is_eurorack() && off_grid > half_travel.0 + 0.05 {
                format!(" It is {off_grid:.2} mm off the 5.08 mm hole grid.")
            } else {
                String::new()
            };
            findings.push(Finding {
                ok: false,
                message: format!("{} is not at a {standard} position.{detail}", describe(f)),
                features: id.clone(),
            });
        }

        if opening < standard_diameter - DIMENSION_TOLERANCE_MM {
            findings.push(Finding {
                ok: false,
                message: format!(
                    "{} is {opening:.2} mm across; {standard} mounting holes are \
                     {standard_diameter:.2} mm, so the screw may not pass.",
                    describe(f)
                ),
                features: id,
            });
        }
    }

    if !any {
        findings.push(Finding {
            ok: false,
            message: "No mounting holes yet.".to_string(),
            features: Vec::new(),
        });
        return MountingReport {
            standard: Some(standard),
            findings,
        };
    }

    // How many each place needs, and what that rule is called.
    let needed = spec.mounting_holes_needed_per_place(width);
    let rule = if spec.is_eurorack() {
        format!("at {} HP the panel needs", eurorack_hp(width))
    } else {
        "a rack panel needs".to_string()
    };
    for (place, &count) in places.iter().zip(&well_placed) {
        let holes = |n: usize| if n == 1 { "hole" } else { "holes" };
        if count >= needed {
            findings.push(Finding {
                ok: true,
                message: format!(
                    "{place}: {count} mounting {} ({needed} needed).",
                    holes(count)
                ),
                features: Vec::new(),
            });
        } else {
            findings.push(Finding {
                ok: false,
                message: format!(
                    "{place} has {count} mounting {} at a standard position; {rule} {needed}.",
                    holes(count)
                ),
                features: Vec::new(),
            });
        }
    }

    MountingReport {
        standard: Some(standard),
        findings,
    }
}

/// Mounting holes against the standard: the problems from
/// [`mounting_report`], as issues.
fn check_mounting(panel: &Panel, issues: &mut Vec<Issue>) {
    let report = mounting_report(panel);
    let has_mounting = panel.features.iter().any(Feature::is_mounting);
    for finding in report.problems() {
        issues.push(Issue {
            // A panel with no mounting holes yet is unfinished, not wrong.
            severity: if has_mounting {
                Severity::Warning
            } else {
                Severity::Info
            },
            message: finding.message.clone(),
            features: finding.features.clone(),
        });
    }
}

fn lowercase_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// The most severe issue each feature is involved in.
pub fn worst_by_feature(issues: &[Issue]) -> std::collections::HashMap<&str, Severity> {
    let mut worst = std::collections::HashMap::new();
    for issue in issues {
        for id in &issue.features {
            worst
                .entry(id.as_str())
                .and_modify(|s: &mut Severity| *s = (*s).min(issue.severity))
                .or_insert(issue.severity);
        }
    }
    worst
}

impl PanelSpec {
    /// A new, empty panel of this format passes every check except the
    /// reminder that it has no mounting holes yet.
    #[cfg(test)]
    fn blank(self) -> Panel {
        Panel::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Document, MountingStyle};

    fn messages(panel: &Panel, severity: Severity) -> Vec<String> {
        check(panel)
            .into_iter()
            .filter(|i| i.severity == severity)
            .map(|i| i.message)
            .collect()
    }

    fn panel_with(spec: PanelSpec, features: Vec<Feature>) -> Panel {
        let mut doc = Document::new();
        doc.set_panel(spec);
        doc.auto_mounting_holes();
        for f in features {
            doc.add_feature(f);
        }
        doc.panel
    }

    fn eurorack(hp: f64, style: MountingStyle) -> Document {
        let mut doc = Document::new();
        doc.set_panel(PanelSpec::Eurorack3U);
        doc.panel.width = eurorack_width(hp);
        doc.auto_mounting(style);
        doc
    }

    fn problems(panel: &Panel) -> Vec<String> {
        mounting_report(panel)
            .problems()
            .map(|f| f.message.clone())
            .collect()
    }

    #[test]
    fn auto_mounting_passes_the_mounting_check() {
        for hp in [2.0, 4.0, 8.0, 10.0, 12.0, 42.0] {
            for style in [MountingStyle::Holes, MountingStyle::Slots] {
                let doc = eurorack(hp, style);
                let report = mounting_report(&doc.panel);
                assert_eq!(report.standard, Some("Doepfer A-100"));
                assert!(
                    report.passes(),
                    "{hp} HP {style:?}: {:?}",
                    problems(&doc.panel)
                );
            }
        }
        for spec in [
            PanelSpec::Eurorack1U,
            PanelSpec::Rack1U,
            PanelSpec::Rack2U,
            PanelSpec::Rack3U,
        ] {
            let panel = panel_with(spec, vec![]);
            assert!(
                mounting_report(&panel).passes(),
                "{spec:?}: {:?}",
                problems(&panel)
            );
        }
    }

    #[test]
    fn mounting_check_reports_each_hole_and_each_rail() {
        let doc = eurorack(12.0, MountingStyle::Holes);
        let report = mounting_report(&doc.panel);
        let messages: Vec<&str> = report.findings.iter().map(|f| f.message.as_str()).collect();
        assert_eq!(
            messages,
            [
                "Mounting hole at 7.5, 3.0 is at a Doepfer A-100 position.",
                "Mounting hole at 7.5, 125.5 is at a Doepfer A-100 position.",
                "Mounting hole at 53.2, 3.0 is at a Doepfer A-100 position.",
                "Mounting hole at 53.2, 125.5 is at a Doepfer A-100 position.",
                "Top rail: 2 mounting holes (2 needed).",
                "Bottom rail: 2 mounting holes (2 needed).",
            ]
        );
        // Findings about a hole name it, so the app can select it.
        assert_eq!(report.findings[0].features.len(), 1);
        assert!(report.findings[4].features.is_empty());
    }

    #[test]
    fn mounting_check_catches_a_missing_hole() {
        let mut doc = eurorack(12.0, MountingStyle::Holes);
        let first = doc.panel.features[0].id().to_string();
        doc.remove_feature(&first);
        assert_eq!(
            problems(&doc.panel),
            ["Top rail has 1 mounting hole at a standard position; at 12 HP the panel needs 2."]
        );
        // The same shows up in the always-on checks.
        assert_eq!(
            messages(&doc.panel, Severity::Warning),
            problems(&doc.panel)
        );

        // Below 10 HP auto mounting still places four, but one per rail is
        // enough to pass: losing one top hole is fine, losing both is not.
        let mut narrow = eurorack(8.0, MountingStyle::Holes);
        assert_eq!(narrow.panel.features.len(), 4);
        let top: Vec<String> = narrow
            .panel
            .features
            .iter()
            .filter(|f| f.position().1 < 60.0)
            .map(|f| f.id().to_string())
            .collect();
        narrow.remove_feature(&top[0]);
        assert!(mounting_report(&narrow.panel).passes());
        narrow.remove_feature(&top[1]);
        assert_eq!(
            problems(&narrow.panel),
            ["Top rail has 0 mounting holes at a standard position; at 8 HP the panel needs 1."]
        );
    }

    #[test]
    fn mounting_check_catches_a_misplaced_hole() {
        let mut doc = eurorack(12.0, MountingStyle::Holes);
        if let Some(f) = doc.panel.features.first_mut() {
            f.set_position(9.0, 3.0);
        }
        assert_eq!(
            problems(&doc.panel),
            [
                "Mounting hole at 9.0, 3.0 is not at a Doepfer A-100 position. \
                 It is 1.50 mm off the 5.08 mm hole grid.",
                "Top rail has 1 mounting hole at a standard position; at 12 HP the panel needs 2.",
            ]
        );

        // Right column, wrong height: not on a rail at all.
        let mut doc = eurorack(12.0, MountingStyle::Holes);
        if let Some(f) = doc.panel.features.first_mut() {
            f.set_position(7.5, 20.0);
        }
        assert_eq!(
            problems(&doc.panel)[0],
            "Mounting hole at 7.5, 20.0 is not at a Doepfer A-100 position."
        );
    }

    #[test]
    fn mounting_check_catches_a_hole_too_small_for_the_screw() {
        let mut doc = eurorack(8.0, MountingStyle::Holes);
        if let Some(Feature::MountingHole(h)) = doc.panel.features.first_mut() {
            h.diameter = 2.5;
        }
        assert_eq!(
            problems(&doc.panel),
            [
                "Mounting hole at 7.5, 3.0 is 2.50 mm across; Doepfer A-100 mounting holes \
              are 3.20 mm, so the screw may not pass."
            ]
        );
        // A larger hole still lets the screw through.
        if let Some(Feature::MountingHole(h)) = doc.panel.features.first_mut() {
            h.diameter = 3.5;
        }
        assert!(mounting_report(&doc.panel).passes());
    }

    #[test]
    fn mounting_check_has_nothing_to_say_without_a_standard_or_holes() {
        let custom = panel_with(PanelSpec::Custom, vec![]);
        let report = mounting_report(&custom);
        assert_eq!(report.standard, None);
        assert!(report.findings.is_empty());
        assert!(!report.passes());

        let empty = Panel::new(PanelSpec::Eurorack3U);
        assert_eq!(problems(&empty), ["No mounting holes yet."]);
        assert_eq!(messages(&empty, Severity::Info), ["No mounting holes yet."]);
    }

    #[test]
    fn a_standard_panel_with_auto_holes_is_clean() {
        for spec in PanelSpec::ALL {
            let panel = panel_with(spec, vec![]);
            assert_eq!(check(&panel), vec![], "{spec:?}");
        }
    }

    #[test]
    fn blank_panel_only_asks_for_mounting_holes() {
        let issues = check(&PanelSpec::Eurorack3U.blank());
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].severity, Severity::Info);
        assert!(
            check(&PanelSpec::Custom.blank()).is_empty(),
            "no standard, nothing to ask"
        );
    }

    #[test]
    fn nominal_width_and_wrong_height_are_flagged() {
        let mut panel = panel_with(PanelSpec::Eurorack3U, vec![]);
        panel.width = 40.64; // 8 × 5.08, the old default
        panel.height = 133.35;
        let warnings = messages(&panel, Severity::Warning);
        assert!(warnings
            .iter()
            .any(|m| m.contains("133.35 mm tall") && m.contains("128.50")));
        assert!(warnings
            .iter()
            .any(|m| m.contains("40.64 mm wide") && m.contains("40.30")));
    }

    #[test]
    fn cut_outside_the_panel_is_an_error() {
        let panel = panel_with(
            PanelSpec::Eurorack3U,
            vec![Feature::round_hole(60.0, 60.0, 6.0)],
        );
        assert_eq!(
            messages(&panel, Severity::Error),
            ["Round hole at 60.0, 60.0 is outside the panel."]
        );
    }

    #[test]
    fn cut_crossing_the_edge_is_an_error() {
        let panel = panel_with(
            PanelSpec::Eurorack3U,
            vec![Feature::round_hole(39.0, 60.0, 6.0)],
        );
        assert_eq!(
            messages(&panel, Severity::Error),
            ["Round hole at 39.0, 60.0 crosses the panel edge."]
        );
    }

    #[test]
    fn thin_wall_to_the_edge_is_a_warning() {
        let panel = panel_with(
            PanelSpec::Eurorack3U,
            vec![Feature::rect_cutout(5.3, 60.0, 10.0, 10.0)],
        );
        let warnings = messages(&panel, Severity::Warning);
        assert_eq!(warnings.len(), 1);
        assert!(
            warnings[0].contains("only 0.30 mm to the panel edge"),
            "{warnings:?}"
        );
    }

    #[test]
    fn overlapping_and_crowded_cuts() {
        let panel = panel_with(
            PanelSpec::Eurorack3U,
            vec![
                Feature::round_hole(15.0, 40.0, 6.0),
                Feature::round_hole(19.0, 40.0, 6.0), // overlaps the first
                Feature::round_hole(15.0, 60.0, 6.0),
                Feature::rect_cutout(23.2, 60.0, 10.0, 6.0), // 0.2 mm from the third
                Feature::round_hole(15.0, 80.0, 6.0),
                Feature::round_hole(25.0, 80.0, 6.0), // comfortably apart
            ],
        );
        assert_eq!(
            messages(&panel, Severity::Error),
            ["Round hole at 15.0, 40.0 overlaps round hole at 19.0, 40.0."]
        );
        let warnings = messages(&panel, Severity::Warning);
        assert_eq!(warnings.len(), 1);
        assert!(
            warnings[0].contains("is 0.20 mm from cutout at 23.2, 60.0"),
            "{warnings:?}"
        );
    }

    #[test]
    fn gaps_between_cuts() {
        let a = Cut::rect(0.0, 0.0, 10.0, 10.0);
        assert_eq!(a.gap(Cut::rect(12.0, 2.0, 20.0, 8.0)), 2.0, "side by side");
        assert_eq!(
            a.gap(Cut::rect(13.0, 14.0, 20.0, 20.0)),
            5.0,
            "corner to corner"
        );
        assert!(
            a.gap(Cut::rect(4.0, 4.0, 6.0, 6.0)) < 0.0,
            "one inside the other"
        );
        assert_eq!(a.gap(Cut::circle(15.0, 5.0, 2.0)), 3.0, "rect to circle");
        assert_eq!(
            Cut::circle(0.0, 0.0, 1.0).gap(Cut::circle(3.0, 4.0, 1.5)),
            2.5
        );

        // A horizontal slot, 10 × 4, centred on the origin: ends at x = ±5.
        let slot = Cut::of(&Feature::mounting_slot(0.0, 0.0, 10.0, 4.0)).unwrap();
        assert_eq!(slot.bounds(), (-5.0, -2.0, 5.0, 2.0));
        assert_eq!(
            slot.gap(Cut::circle(8.0, 0.0, 1.0)),
            2.0,
            "off the rounded end"
        );
        assert_eq!(
            slot.gap(Cut::circle(0.0, 5.0, 1.0)),
            2.0,
            "off the straight side"
        );
        // Past the corner of its bounding box the rounded end gives extra room.
        let corner = slot.gap(Cut::circle(6.0, 3.0, 0.5));
        assert!(
            (corner - (3.0_f64.hypot(3.0) - 2.5)).abs() < 1e-12,
            "{corner}"
        );
    }

    #[test]
    fn component_over_the_rail_is_flagged_but_mounting_holes_are_not() {
        let panel = panel_with(
            PanelSpec::Eurorack3U,
            vec![
                Feature::round_hole(25.0, 6.0, 6.0),  // in the top rail zone
                Feature::round_hole(25.0, 20.0, 6.0), // clear of it
            ],
        );
        assert_eq!(
            messages(&panel, Severity::Warning),
            ["Round hole at 25.0, 6.0 sits over the rail; a part mounted there will not clear it."]
        );
    }

    #[test]
    fn off_grid_mounting_hole_is_flagged() {
        let mut panel = panel_with(PanelSpec::Eurorack3U, vec![]);
        panel.features.retain(|f| f.position().0 < 20.0);
        // Where the old auto-placement put the right-hand holes on an 8 HP panel.
        let mut hole = Feature::mounting_hole(33.14, 3.0, 3.2);
        hole.set_id("old".into());
        panel.features.push(hole);

        let issues = check(&panel);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].features, ["old"]);
        assert!(issues[0]
            .message
            .contains("not at a Doepfer A-100 position"));
        assert!(issues[0]
            .message
            .contains("0.24 mm off the 5.08 mm hole grid"));
    }

    #[test]
    fn a_slot_forgives_what_a_hole_does_not() {
        let mut panel = panel_with(PanelSpec::Eurorack3U, vec![]);
        panel.features.retain(|f| f.position().0 < 20.0);
        // 0.24 mm off the grid, but with 1 mm of play either way.
        panel
            .features
            .push(Feature::mounting_slot(33.14, 3.0, 5.2, 3.2));
        assert_eq!(check(&panel), vec![]);

        // A slot nowhere near a rail position is still wrong.
        panel
            .features
            .push(Feature::mounting_slot(20.0, 60.0, 5.2, 3.2));
        let warnings = messages(&panel, Severity::Warning);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].starts_with("Mounting slot at 20.0, 60.0 is not at a Doepfer A-100"));
    }

    #[test]
    fn auto_slots_are_clean_on_every_format() {
        for spec in PanelSpec::ALL {
            let mut doc = Document::new();
            doc.set_panel(spec);
            doc.auto_mounting(crate::document::MountingStyle::Slots);
            assert_eq!(check(&doc.panel), vec![], "{spec:?}");
        }
    }

    #[test]
    fn labels_and_gauges_off_the_panel() {
        let panel = panel_with(
            PanelSpec::Eurorack3U,
            vec![
                Feature::text_label(60.0, 20.0, "OUT", 3.0),
                Feature::text_label(20.0, 20.0, "IN", 3.0),
            ],
        );
        assert_eq!(
            messages(&panel, Severity::Warning),
            ["Label \"OUT\" is off the panel."]
        );
    }

    #[test]
    fn issues_are_sorted_and_summarised_per_feature() {
        let mut panel = panel_with(PanelSpec::Eurorack3U, vec![]);
        for (id, f) in [
            ("rail", Feature::round_hole(25.0, 6.0, 6.0)), // warning
            ("edge", Feature::round_hole(39.5, 60.0, 6.0)), // error
        ] {
            let mut f = f;
            f.set_id(id.into());
            panel.features.push(f);
        }
        let issues = check(&panel);
        assert_eq!(issues[0].severity, Severity::Error);
        let worst = worst_by_feature(&issues);
        assert_eq!(worst.get("edge"), Some(&Severity::Error));
        assert_eq!(worst.get("rail"), Some(&Severity::Warning));
    }
}
