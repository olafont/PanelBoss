//! The mechanical standards a panel has to fit, as data.
//!
//! Sources:
//! - **Eurorack 3U** — Doepfer A-100 mechanical details
//!   (<https://www.doepfer.de/a100_man/a100m_e.htm>): panel height, the table of
//!   real panel widths, hole diameter and positions, hole count by width.
//! - **Eurorack 1U** — Intellijel 1U technical specifications
//!   (<https://intellijel.com/support/1u-technical-specifications/>): panel
//!   height, hole positions, and the maximum PCB heights that give the rail zones.
//! - **19" rack** — EIA-310 as summarised in Wikipedia's "Rack unit" and
//!   "19-inch rack" articles: unit height, panel height rule, hole pattern.
//!
//! Everything is in mm from the panel's top-left corner, Y down.

use crate::model::PanelSpec;

// ---------------------------------------------------------------------------
// Eurorack
// ---------------------------------------------------------------------------

/// One horizontal pitch unit (1/5 inch).
pub const HP_MM: f64 = 5.08;
/// One rack unit (1.75 inch).
pub const U_MM: f64 = 44.45;

pub const EURORACK_3U_HEIGHT_MM: f64 = 128.5;
pub const EURORACK_1U_HEIGHT_MM: f64 = 39.65;

pub const EURORACK_HOLE_DIAMETER_MM: f64 = 3.2;
/// Mounting hole centres sit this far from the top and bottom panel edges.
pub const EURORACK_HOLE_EDGE_MM: f64 = 3.0;
/// The first mounting hole column, from the left panel edge. Further columns
/// are whole multiples of [`HP_MM`] away, so screws line up with the rail's
/// threaded strip.
pub const EURORACK_FIRST_HOLE_X_MM: f64 = 7.5;

/// Tallest PCB that fits between the rails, 3U and 1U. The strips of panel
/// above and below it sit over the rails.
pub const EURORACK_3U_MAX_PCB_MM: f64 = 110.0;
pub const EURORACK_1U_MAX_PCB_MM: f64 = 22.5;

/// Sideways play a Eurorack mounting slot adds over a round hole, in total.
/// Not from Doepfer's spec, which only draws round holes; slots are common
/// practice because rails and sliding nuts are rarely exactly on the grid.
pub const EURORACK_SLOT_TRAVEL_MM: f64 = 2.0;

/// Panels this wide or wider need four mounting holes; narrower ones can do
/// with two. Doepfer: "up to 10 HP two mounting holes are sufficient … from 10/12 HP
/// usually four".
pub const EURORACK_FOUR_HOLES_FROM_HP: f64 = 10.0;
/// Width from which auto mounting places four holes rather than two. Doepfer
/// only requires four from 10 HP, but most makers fit four well below that:
/// a panel held by two screws on one side can twist and lift at the other.
/// Below 6 HP the second column would sit within a few mm of the first.
pub const EURORACK_AUTO_FOUR_HOLES_FROM_HP: f64 = 6.0;

/// Doepfer's published panel widths: (HP, actual width in mm). Real panels
/// are a few tenths of a millimetre narrower than HP × 5.08 so that
/// neighbours don't bind.
const DOEPFER_WIDTHS: [(f64, f64); 16] = [
    (1.0, 5.0),
    (1.5, 7.5),
    (2.0, 9.8),
    (4.0, 20.0),
    (6.0, 30.0),
    (8.0, 40.3),
    (10.0, 50.5),
    (12.0, 60.6),
    (14.0, 70.8),
    (16.0, 80.9),
    (18.0, 91.3),
    (20.0, 101.3),
    (21.0, 106.3),
    (22.0, 111.4),
    (28.0, 141.9),
    (42.0, 213.0),
];

/// Clearance taken off the nominal width for sizes Doepfer's table omits.
const EURORACK_WIDTH_CLEARANCE_MM: f64 = 0.3;

/// Real panel width for a module `hp` wide: Doepfer's figure where the table
/// has one, otherwise nominal less 0.3 mm, to the nearest 0.1 mm.
pub fn eurorack_width(hp: f64) -> f64 {
    if let Some(&(_, width)) = DOEPFER_WIDTHS.iter().find(|(h, _)| (h - hp).abs() < 1e-9) {
        return width;
    }
    ((hp * HP_MM - EURORACK_WIDTH_CLEARANCE_MM) * 10.0).round() / 10.0
}

/// The whole number of HP a panel of this width occupies in the rack.
pub fn eurorack_hp(width: f64) -> u32 {
    (width / HP_MM).round().max(1.0) as u32
}

/// How far `x` is from the nearest mounting-hole column of the HP grid.
pub fn eurorack_grid_offset(x: f64) -> f64 {
    let steps = (x - EURORACK_FIRST_HOLE_X_MM) / HP_MM;
    (steps - steps.round()) * HP_MM
}

// ---------------------------------------------------------------------------
// 19" rack
// ---------------------------------------------------------------------------

pub const RACK_WIDTH_MM: f64 = 482.6;
/// Horizontal distance between the left and right mounting hole centres (18 5/16 in).
pub const RACK_HOLE_SPAN_MM: f64 = 465.14;
/// Clear opening between the rack posts (17.75 in). The panel outside it —
/// the "ears" — lies over the posts.
pub const RACK_OPENING_MM: f64 = 450.85;
/// A panel is 1/32 in shorter than its nominal height so adjacent panels clear.
pub const RACK_PANEL_CLEARANCE_MM: f64 = 0.79;
/// Hole centres within each rack unit, from the top of the unit: the
/// 5/8 – 5/8 – 1/2 inch pattern.
pub const RACK_HOLE_PATTERN_MM: [f64; 3] = [6.35, 22.225, 38.1];
/// Clearance hole for the M6 and 10-32 screws racks use.
pub const RACK_HOLE_DIAMETER_MM: f64 = 6.5;

/// Sideways play a rack mounting slot adds over a round hole, in total.
/// EIA-310 fixes where the screws go, not the shape of the panel's holes.
pub const RACK_SLOT_TRAVEL_MM: f64 = 4.0;

/// Real height of a panel `units` rack units tall.
pub fn rack_panel_height(units: u32) -> f64 {
    // Rounded to 0.01 mm so the figure is the one a drawing would show (43.66, not 43.660000000000004).
    ((units as f64 * U_MM - RACK_PANEL_CLEARANCE_MM) * 100.0).round() / 100.0
}

// ---------------------------------------------------------------------------
// Per-format rules
// ---------------------------------------------------------------------------

/// A mounting hole a standard calls for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoleSpec {
    pub x: f64,
    pub y: f64,
    pub diameter: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoneKind {
    /// Panel area lying over a Eurorack mounting rail.
    Rail,
    /// Panel area lying over a 19" rack post.
    RackEar,
}

impl ZoneKind {
    pub fn label(self) -> &'static str {
        match self {
            ZoneKind::Rail => "rail",
            ZoneKind::RackEar => "rack post",
        }
    }
}

/// A region of the panel with rack hardware directly behind it. Mounting
/// holes belong here; anything with a body behind the panel does not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Zone {
    pub kind: ZoneKind,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl PanelSpec {
    pub const ALL: [PanelSpec; 6] = [
        PanelSpec::Eurorack3U,
        PanelSpec::Eurorack1U,
        PanelSpec::Rack1U,
        PanelSpec::Rack2U,
        PanelSpec::Rack3U,
        PanelSpec::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PanelSpec::Eurorack3U => "Eurorack 3U",
            PanelSpec::Eurorack1U => "Eurorack 1U (Intellijel)",
            PanelSpec::Rack1U => "19\" Rack 1U",
            PanelSpec::Rack2U => "19\" Rack 2U",
            PanelSpec::Rack3U => "19\" Rack 3U",
            PanelSpec::Custom => "Custom",
        }
    }

    /// The standard this format follows, for display.
    pub fn standard(self) -> Option<&'static str> {
        match self {
            PanelSpec::Eurorack3U => Some("Doepfer A-100"),
            PanelSpec::Eurorack1U => Some("Intellijel 1U"),
            PanelSpec::Rack1U | PanelSpec::Rack2U | PanelSpec::Rack3U => Some("EIA-310"),
            PanelSpec::Custom => None,
        }
    }

    /// Width is set in HP and follows the Eurorack width table.
    pub fn is_eurorack(self) -> bool {
        matches!(self, PanelSpec::Eurorack3U | PanelSpec::Eurorack1U)
    }

    /// Number of rack units for the 19" formats.
    pub fn rack_units(self) -> Option<u32> {
        match self {
            PanelSpec::Rack1U => Some(1),
            PanelSpec::Rack2U => Some(2),
            PanelSpec::Rack3U => Some(3),
            _ => None,
        }
    }

    /// Width of a new panel in mm (8 HP for Eurorack).
    pub fn width(self) -> f64 {
        match self {
            PanelSpec::Eurorack3U | PanelSpec::Eurorack1U => eurorack_width(8.0),
            PanelSpec::Rack1U | PanelSpec::Rack2U | PanelSpec::Rack3U => RACK_WIDTH_MM,
            PanelSpec::Custom => 100.0,
        }
    }

    /// Height of a new panel in mm.
    pub fn height(self) -> f64 {
        self.standard_height().unwrap_or(100.0)
    }

    /// The height the standard fixes, if this format has one.
    pub fn standard_height(self) -> Option<f64> {
        match self {
            PanelSpec::Eurorack3U => Some(EURORACK_3U_HEIGHT_MM),
            PanelSpec::Eurorack1U => Some(EURORACK_1U_HEIGHT_MM),
            PanelSpec::Custom => None,
            rack => rack.rack_units().map(rack_panel_height),
        }
    }

    /// Diameter of a mounting hole for this format's screws.
    pub fn mounting_hole_diameter(self) -> f64 {
        match self {
            PanelSpec::Rack1U | PanelSpec::Rack2U | PanelSpec::Rack3U => RACK_HOLE_DIAMETER_MM,
            _ => EURORACK_HOLE_DIAMETER_MM,
        }
    }

    /// `(width, height)` of a mounting slot for this format: the round hole
    /// stretched sideways, so a panel can shift to meet its neighbours.
    pub fn mounting_slot_size(self) -> (f64, f64) {
        let diameter = self.mounting_hole_diameter();
        let travel = match self {
            PanelSpec::Rack1U | PanelSpec::Rack2U | PanelSpec::Rack3U => RACK_SLOT_TRAVEL_MM,
            _ => EURORACK_SLOT_TRAVEL_MM,
        };
        (diameter + travel, diameter)
    }

    /// The mounting holes the standard calls for on a panel of this size.
    pub fn mounting_holes(self, width: f64, height: f64) -> Vec<HoleSpec> {
        let mut holes = Vec::new();
        match self {
            PanelSpec::Eurorack3U | PanelSpec::Eurorack1U => {
                let hp = eurorack_hp(width) as f64;
                // Left column: 7.5 mm in, or one grid step earlier on panels
                // too narrow for that. Either way it is on the rail's grid.
                let left = if hp >= 3.0 {
                    EURORACK_FIRST_HOLE_X_MM
                } else {
                    EURORACK_FIRST_HOLE_X_MM - HP_MM
                };
                let mut columns = vec![left];
                if hp >= EURORACK_AUTO_FOUR_HOLES_FROM_HP {
                    // Mirror of the left column, kept on the grid.
                    columns.push(EURORACK_FIRST_HOLE_X_MM + (hp - 3.0) * HP_MM);
                }
                for x in columns {
                    for y in [EURORACK_HOLE_EDGE_MM, height - EURORACK_HOLE_EDGE_MM] {
                        holes.push(HoleSpec {
                            x,
                            y,
                            diameter: EURORACK_HOLE_DIAMETER_MM,
                        });
                    }
                }
            }
            PanelSpec::Rack1U | PanelSpec::Rack2U | PanelSpec::Rack3U => {
                let units = self.rack_units().unwrap_or(1);
                let inset = (RACK_WIDTH_MM - RACK_HOLE_SPAN_MM) / 2.0;
                // The outer two holes of each unit.
                for unit in 0..units {
                    for x in [inset, width - inset] {
                        for in_unit in [RACK_HOLE_PATTERN_MM[0], RACK_HOLE_PATTERN_MM[2]] {
                            holes.push(HoleSpec {
                                x,
                                y: rack_hole_y(unit, in_unit),
                                diameter: RACK_HOLE_DIAMETER_MM,
                            });
                        }
                    }
                }
            }
            PanelSpec::Custom => {
                // No standard: M3 holes 5 mm in from each corner.
                let inset = 5.0;
                let span = |size: f64| {
                    if size > inset * 2.0 + 5.0 {
                        vec![inset, size - inset]
                    } else {
                        vec![size / 2.0]
                    }
                };
                for x in span(width) {
                    for y in span(height) {
                        holes.push(HoleSpec {
                            x,
                            y,
                            diameter: 3.2,
                        });
                    }
                }
            }
        }
        holes
    }

    /// Whether `(x, y)` is a position the standard allows for a mounting
    /// hole. `None` for formats with no standard. Looser than
    /// [`Self::mounting_holes`]: any column on the HP grid, any hole of the
    /// rack pattern.
    pub fn is_mounting_position(self, x: f64, y: f64, width: f64, height: f64) -> Option<bool> {
        self.reaches_mounting_position(x, y, (0.0, 0.0), width, height)
    }

    /// Like [`Self::is_mounting_position`], for a slot centred on `(x, y)`
    /// whose screw can sit up to `half_travel` away along X and Y: true when
    /// a standard position lies within that reach.
    pub fn reaches_mounting_position(
        self,
        x: f64,
        y: f64,
        half_travel: (f64, f64),
        width: f64,
        height: f64,
    ) -> Option<bool> {
        const TOLERANCE_MM: f64 = 0.05;
        let (reach_x, reach_y) = (half_travel.0 + TOLERANCE_MM, half_travel.1 + TOLERANCE_MM);
        let near_x = |a: f64, b: f64| (a - b).abs() <= reach_x;
        let near = |a: f64, b: f64| (a - b).abs() <= reach_y;
        match self {
            PanelSpec::Eurorack3U | PanelSpec::Eurorack1U => Some(
                eurorack_grid_offset(x).abs() <= reach_x
                    && (near(y, EURORACK_HOLE_EDGE_MM) || near(y, height - EURORACK_HOLE_EDGE_MM)),
            ),
            PanelSpec::Rack1U | PanelSpec::Rack2U | PanelSpec::Rack3U => {
                let inset = (RACK_WIDTH_MM - RACK_HOLE_SPAN_MM) / 2.0;
                let on_column = near_x(x, inset) || near_x(x, width - inset);
                let on_row = (0..self.rack_units().unwrap_or(1)).any(|unit| {
                    RACK_HOLE_PATTERN_MM
                        .iter()
                        .any(|&in_unit| near(y, rack_hole_y(unit, in_unit)))
                });
                Some(on_column && on_row)
            }
            PanelSpec::Custom => None,
        }
    }

    /// The standard mounting position nearest to `(x, y)`: where a stray
    /// mounting hole should move to. `None` for formats with no standard.
    pub fn nearest_mounting_position(
        self,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
    ) -> Option<(f64, f64)> {
        let nearest = |to: f64, candidates: &[f64]| {
            candidates
                .iter()
                .copied()
                .min_by(|a, b| (a - to).abs().total_cmp(&(b - to).abs()))
        };
        match self {
            PanelSpec::Eurorack3U | PanelSpec::Eurorack1U => {
                // Grid columns that leave the hole a sound wall to the side edges.
                let margin = EURORACK_HOLE_DIAMETER_MM / 2.0 + 0.7;
                let first_step = ((margin - EURORACK_FIRST_HOLE_X_MM) / HP_MM).ceil() as i64;
                let last_step =
                    ((width - margin - EURORACK_FIRST_HOLE_X_MM) / HP_MM).floor() as i64;
                let mut columns: Vec<f64> = (first_step..=last_step)
                    .map(|k| EURORACK_FIRST_HOLE_X_MM + k as f64 * HP_MM)
                    .collect();
                if columns.is_empty() {
                    // Too narrow for that: the standard's own column.
                    columns = self
                        .mounting_holes(width, height)
                        .iter()
                        .map(|h| h.x)
                        .collect();
                }
                let rows = [EURORACK_HOLE_EDGE_MM, height - EURORACK_HOLE_EDGE_MM];
                Some((nearest(x, &columns)?, nearest(y, &rows)?))
            }
            PanelSpec::Rack1U | PanelSpec::Rack2U | PanelSpec::Rack3U => {
                let inset = (RACK_WIDTH_MM - RACK_HOLE_SPAN_MM) / 2.0;
                let rows: Vec<f64> = (0..self.rack_units().unwrap_or(1))
                    .flat_map(|unit| RACK_HOLE_PATTERN_MM.map(|in_unit| rack_hole_y(unit, in_unit)))
                    .collect();
                Some((nearest(x, &[inset, width - inset])?, nearest(y, &rows)?))
            }
            PanelSpec::Custom => None,
        }
    }

    /// Names of the two places a panel of this format is held: the rails
    /// for Eurorack, the posts for a 19" rack.
    pub fn mounting_places(self) -> [&'static str; 2] {
        if self.is_eurorack() {
            ["Top rail", "Bottom rail"]
        } else {
            ["Left post", "Right post"]
        }
    }

    /// Which of [`Self::mounting_places`] a mounting hole at `(x, y)` belongs to.
    pub fn mounting_place(self, x: f64, y: f64, width: f64, height: f64) -> usize {
        if self.is_eurorack() {
            usize::from(y > height / 2.0)
        } else {
            usize::from(x > width / 2.0)
        }
    }

    /// How many mounting holes each place needs on a panel this wide.
    /// Doepfer: one per rail up to 10 HP, two from there. For 19" racks, two
    /// per post is common practice rather than part of EIA-310.
    pub fn mounting_holes_needed_per_place(self, width: f64) -> usize {
        if self.is_eurorack() && (eurorack_hp(width) as f64) < EURORACK_FOUR_HOLES_FROM_HP {
            1
        } else {
            2
        }
    }

    /// Regions of the panel that sit over rack hardware.
    pub fn keep_out_zones(self, width: f64, height: f64) -> Vec<Zone> {
        let max_pcb = match self {
            PanelSpec::Eurorack3U => EURORACK_3U_MAX_PCB_MM,
            PanelSpec::Eurorack1U => EURORACK_1U_MAX_PCB_MM,
            PanelSpec::Rack1U | PanelSpec::Rack2U | PanelSpec::Rack3U => {
                let ear = (RACK_WIDTH_MM - RACK_OPENING_MM) / 2.0;
                if width <= ear * 2.0 {
                    return Vec::new();
                }
                return [0.0, width - ear]
                    .map(|x| Zone {
                        kind: ZoneKind::RackEar,
                        x,
                        y: 0.0,
                        width: ear,
                        height,
                    })
                    .to_vec();
            }
            PanelSpec::Custom => return Vec::new(),
        };
        let band = (height - max_pcb) / 2.0;
        if band <= 0.0 {
            return Vec::new();
        }
        [0.0, height - band]
            .map(|y| Zone {
                kind: ZoneKind::Rail,
                x: 0.0,
                y,
                width,
                height: band,
            })
            .to_vec()
    }
}

/// Y of a rack mounting hole on the panel. The pattern is measured from the
/// top of the rack unit; the panel starts half its clearance below that.
fn rack_hole_y(unit: u32, in_unit: f64) -> f64 {
    unit as f64 * U_MM + in_unit - RACK_PANEL_CLEARANCE_MM / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn eurorack_widths_follow_doepfer_table() {
        assert_eq!(eurorack_width(8.0), 40.3);
        assert_eq!(eurorack_width(2.0), 9.8);
        assert_eq!(eurorack_width(42.0), 213.0);
        // Not in the table: nominal less 0.3 mm.
        assert_eq!(eurorack_width(3.0), 14.9);
        assert_eq!(eurorack_width(84.0), 426.4);
    }

    #[test]
    fn hp_round_trips_through_width() {
        for hp in 1..=84 {
            assert_eq!(eurorack_hp(eurorack_width(hp as f64)), hp);
        }
        assert_eq!(
            eurorack_hp(40.64),
            8,
            "nominal widths still read as the right HP"
        );
    }

    #[test]
    fn eurorack_holes_narrow_panel_has_two_on_the_left() {
        // From 6 HP there is room for a second column, and it gets one.
        for (hp, count) in [(2.0, 2), (4.0, 2), (5.0, 2), (6.0, 4), (8.0, 4), (10.0, 4)] {
            let holes = PanelSpec::Eurorack3U.mounting_holes(eurorack_width(hp), 128.5);
            assert_eq!(holes.len(), count, "{hp} HP");
        }
        let eight = PanelSpec::Eurorack3U.mounting_holes(eurorack_width(8.0), 128.5);
        assert!(close(eight[2].x, 7.5 + 5.0 * HP_MM));

        let holes = PanelSpec::Eurorack3U.mounting_holes(eurorack_width(4.0), 128.5);
        assert_eq!(
            holes,
            vec![
                HoleSpec {
                    x: 7.5,
                    y: 3.0,
                    diameter: 3.2
                },
                HoleSpec {
                    x: 7.5,
                    y: 125.5,
                    diameter: 3.2
                },
            ]
        );
    }

    #[test]
    fn eurorack_holes_wide_panel_has_four_on_the_hp_grid() {
        let width = eurorack_width(12.0);
        let holes = PanelSpec::Eurorack3U.mounting_holes(width, 128.5);
        assert_eq!(holes.len(), 4);
        let right = holes[2].x;
        assert!(
            close(right, 7.5 + 9.0 * HP_MM),
            "right column is N × 5.08 from the left"
        );
        // …which leaves it about as far from the right edge as the left is from the left.
        assert!((width - right - 7.5).abs() < 0.2);
        for h in &holes {
            assert!(eurorack_grid_offset(h.x).abs() < 1e-9);
        }
    }

    #[test]
    fn eurorack_holes_stay_on_grid_and_on_panel_at_every_width() {
        for hp in 1..=84 {
            let width = eurorack_width(hp as f64);
            for h in PanelSpec::Eurorack3U.mounting_holes(width, 128.5) {
                assert!(eurorack_grid_offset(h.x).abs() < 1e-9, "{hp} HP off grid");
                let wall = (h.x - h.diameter / 2.0).min(width - h.x - h.diameter / 2.0);
                assert!(wall > 0.6, "{hp} HP hole too close to the edge: {wall}");
            }
        }
    }

    #[test]
    fn intellijel_1u_holes() {
        let holes = PanelSpec::Eurorack1U.mounting_holes(eurorack_width(12.0), 39.65);
        assert_eq!(
            holes[0],
            HoleSpec {
                x: 7.5,
                y: 3.0,
                diameter: 3.2
            }
        );
        assert!(
            close(holes[1].y - holes[0].y, 33.65),
            "Intellijel's hole-to-hole distance"
        );
    }

    #[test]
    fn rack_panel_heights() {
        assert!(close(rack_panel_height(1), 43.66));
        assert!(close(PanelSpec::Rack3U.height(), 132.56));
    }

    #[test]
    fn rack_holes_follow_eia_pattern() {
        let holes = PanelSpec::Rack2U.mounting_holes(RACK_WIDTH_MM, rack_panel_height(2));
        assert_eq!(holes.len(), 8);
        // Left and right columns are 18 5/16 in apart, centred on the panel.
        assert!(close(holes[2].x - holes[0].x, RACK_HOLE_SPAN_MM));
        assert!(close(holes[0].x, RACK_WIDTH_MM - holes[2].x));
        // Outer holes of a unit are 1.25 in apart and centred on a 1U panel.
        assert!(close(holes[1].y - holes[0].y, 31.75));
        assert!(close(holes[0].y, rack_panel_height(1) - holes[1].y));
        // The second unit repeats the first, one U lower.
        assert!(close(holes[4].y - holes[0].y, U_MM));
    }

    #[test]
    fn generated_holes_are_valid_mounting_positions() {
        for spec in PanelSpec::ALL {
            let (w, h) = (spec.width(), spec.height());
            for hole in spec.mounting_holes(w, h) {
                assert_ne!(
                    spec.is_mounting_position(hole.x, hole.y, w, h),
                    Some(false),
                    "{spec:?}"
                );
            }
        }
        let e = PanelSpec::Eurorack3U;
        assert_eq!(
            e.is_mounting_position(33.14, 3.0, 40.64, 128.5),
            Some(false),
            "off grid"
        );
        assert_eq!(e.is_mounting_position(32.9, 3.0, 40.3, 128.5), Some(true));
        assert_eq!(
            e.is_mounting_position(7.5, 10.0, 40.3, 128.5),
            Some(false),
            "wrong row"
        );
        assert_eq!(
            PanelSpec::Custom.is_mounting_position(1.0, 1.0, 50.0, 50.0),
            None
        );
    }

    #[test]
    fn slots_are_the_hole_stretched_sideways() {
        assert_eq!(PanelSpec::Eurorack3U.mounting_slot_size(), (5.2, 3.2));
        assert_eq!(PanelSpec::Rack1U.mounting_slot_size(), (10.5, 6.5));
    }

    #[test]
    fn a_slot_reaches_a_position_its_centre_misses() {
        let e = PanelSpec::Eurorack3U;
        // Centre 0.24 mm off the grid: wrong for a hole, fine for a slot with 1 mm of play.
        assert_eq!(e.is_mounting_position(33.14, 3.0, 40.3, 128.5), Some(false));
        assert_eq!(
            e.reaches_mounting_position(33.14, 3.0, (1.0, 0.0), 40.3, 128.5),
            Some(true)
        );
        // Play along X does not excuse the wrong row.
        assert_eq!(
            e.reaches_mounting_position(7.5, 4.0, (1.0, 0.0), 40.3, 128.5),
            Some(false)
        );
    }

    #[test]
    fn rail_zones_frame_the_pcb_area() {
        let zones = PanelSpec::Eurorack3U.keep_out_zones(40.3, 128.5);
        assert_eq!(zones.len(), 2);
        assert!(close(zones[0].height, 9.25));
        assert!(close(zones[1].y - zones[0].height, EURORACK_3U_MAX_PCB_MM));

        let zones = PanelSpec::Eurorack1U.keep_out_zones(40.3, 39.65);
        assert!(close(zones[1].y - zones[0].height, EURORACK_1U_MAX_PCB_MM));

        let ears = PanelSpec::Rack1U.keep_out_zones(RACK_WIDTH_MM, 43.66);
        assert!(close(ears[1].x - ears[0].width, RACK_OPENING_MM));
        assert!(PanelSpec::Custom.keep_out_zones(100.0, 100.0).is_empty());
    }
}
