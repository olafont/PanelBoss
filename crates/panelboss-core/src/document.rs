//! Document state: the panel being edited, the selection, and undo/redo.
//!
//! As in the web app, most mutations do not record history themselves — the
//! caller invokes [`Document::push_undo`] once at the start of a user gesture
//! (so a drag is one undo step, not hundreds). The exceptions, which record
//! their own step, are [`Document::load_project`] and
//! [`Document::auto_mounting_holes`].

use std::fmt;

use uuid::Uuid;

use crate::checks::{describe, MIN_WALL_MM};
use crate::model::{Feature, Panel, PanelSpec};

const MAX_UNDO: usize = 50;

/// Which shape [`Document::auto_mounting`] places.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountingStyle {
    /// Round holes, as the standards draw them.
    Holes,
    /// Oblong slots, which give sideways play.
    Slots,
}

#[derive(Debug, Clone, Default)]
pub struct Document {
    pub panel: Panel,
    pub selected_id: Option<String>,
    undo_stack: Vec<Panel>,
    redo_stack: Vec<Panel>,
}

#[derive(Debug)]
pub struct LoadError(serde_json::Error);

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid project file: {}", self.0)
    }
}

impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

impl Document {
    pub fn new() -> Self {
        Self::default()
    }

    // -----------------------------------------------------------------------
    // Undo / redo
    // -----------------------------------------------------------------------

    /// Record the current panel as an undo step and clear the redo history.
    pub fn push_undo(&mut self) {
        self.push_undo_snapshot(self.panel.clone());
    }

    /// Record an earlier state of the panel as an undo step. For edits that
    /// are applied first and only then known to have changed something.
    pub fn push_undo_snapshot(&mut self, before: Panel) {
        self.undo_stack.push(before);
        if self.undo_stack.len() > MAX_UNDO {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo(&mut self) {
        if let Some(previous) = self.undo_stack.pop() {
            let current = std::mem::replace(&mut self.panel, previous);
            self.redo_stack.push(current);
            self.drop_stale_selection();
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            let current = std::mem::replace(&mut self.panel, next);
            self.undo_stack.push(current);
            self.drop_stale_selection();
        }
    }

    fn drop_stale_selection(&mut self) {
        if let Some(id) = &self.selected_id {
            if !self.panel.features.iter().any(|f| f.id() == id) {
                self.selected_id = None;
            }
        }
    }

    // -----------------------------------------------------------------------
    // Features
    // -----------------------------------------------------------------------

    /// Add a feature, assigning it a fresh id. Returns the id.
    pub fn add_feature(&mut self, mut feature: Feature) -> String {
        let id = new_id();
        feature.set_id(id.clone());
        self.panel.features.push(feature);
        id
    }

    pub fn remove_feature(&mut self, id: &str) {
        if let Some(idx) = self.panel.features.iter().position(|f| f.id() == id) {
            self.panel.features.remove(idx);
            if self.selected_id.as_deref() == Some(id) {
                self.selected_id = None;
            }
        }
    }

    pub fn feature(&self, id: &str) -> Option<&Feature> {
        self.panel.features.iter().find(|f| f.id() == id)
    }

    pub fn feature_mut(&mut self, id: &str) -> Option<&mut Feature> {
        self.panel.features.iter_mut().find(|f| f.id() == id)
    }

    pub fn selected_feature(&self) -> Option<&Feature> {
        self.feature(self.selected_id.as_deref()?)
    }

    pub fn selected_feature_mut(&mut self) -> Option<&mut Feature> {
        let id = self.selected_id.clone()?;
        self.feature_mut(&id)
    }

    // -----------------------------------------------------------------------
    // Panel
    // -----------------------------------------------------------------------

    /// Replace the panel with a project file's contents, as one undo step.
    /// On error the document is left untouched.
    pub fn load_project(&mut self, json: &str) -> Result<(), LoadError> {
        let mut panel: Panel = serde_json::from_str(json).map_err(LoadError)?;
        // Every feature needs an id to be selectable; hand-edited files may omit them.
        for f in &mut panel.features {
            if f.id().is_empty() {
                f.set_id(new_id());
            }
        }
        self.push_undo();
        self.panel = panel;
        self.drop_stale_selection();
        Ok(())
    }

    /// The project file contents for the current panel.
    pub fn to_json(&self) -> String {
        crate::export::export_json(&self.panel)
    }

    /// Switch panel format, resetting width and height to the spec's nominal size.
    pub fn set_panel(&mut self, spec: PanelSpec) {
        self.panel.spec = spec;
        self.panel.width = spec.width();
        self.panel.height = spec.height();
    }

    /// Replace all mounting holes and slots with round holes at the positions
    /// the panel's standard calls for, as one undo step.
    pub fn auto_mounting_holes(&mut self) {
        self.auto_mounting(MountingStyle::Holes);
    }

    /// Replace all mounting holes and slots with the set the panel's standard
    /// calls for (see [`PanelSpec::mounting_holes`]), as one undo step.
    pub fn auto_mounting(&mut self, style: MountingStyle) {
        self.push_undo();
        self.panel.features.retain(|f| !f.is_mounting());

        let panel = &self.panel;
        let (slot_w, slot_h) = panel.spec.mounting_slot_size();
        // A slot is used only where it leaves a sound wall to the panel edge;
        // on the narrowest panels it would not, and a round hole goes in.
        let slot_fits = |x: f64| {
            x - slot_w / 2.0 >= MIN_WALL_MM && x + slot_w / 2.0 <= panel.width - MIN_WALL_MM
        };
        let features: Vec<Feature> = panel
            .spec
            .mounting_holes(panel.width, panel.height)
            .into_iter()
            .map(|hole| {
                if style == MountingStyle::Slots && slot_fits(hole.x) {
                    Feature::mounting_slot(hole.x, hole.y, slot_w, slot_h)
                } else {
                    Feature::mounting_hole(hole.x, hole.y, hole.diameter)
                }
            })
            .collect();
        for feature in features {
            self.add_feature(feature);
        }
        self.drop_stale_selection();
    }

    /// Bring the mounting holes and slots into line with the panel's
    /// standard, changing as little as possible: move the ones that are off
    /// position to the nearest standard position, widen the ones too small
    /// for the screw, drop any that end up on top of another, and add holes
    /// where a rail or post has too few.
    ///
    /// Returns a description of each change. If there are any they form one
    /// undo step; if there are none (nothing was wrong, or the format has
    /// no standard) the document is untouched.
    pub fn fix_mounting(&mut self) -> Vec<String> {
        let spec = self.panel.spec;
        if spec.standard().is_none() {
            return Vec::new();
        }
        let before = self.panel.clone();
        let (width, height) = (self.panel.width, self.panel.height);
        let standard_diameter = spec.mounting_hole_diameter();
        let mut changes = Vec::new();

        // Where a feature's screw can sit: its centre and reach along X and Y.
        let reach = |f: &Feature| match f {
            Feature::MountingHole(h) => Some((h.x, h.y, (0.0, 0.0))),
            Feature::MountingSlot(s) => Some((s.x, s.y, s.half_travel())),
            _ => None,
        };
        let well_placed = |f: &Feature| {
            reach(f).is_some_and(|(x, y, travel)| {
                spec.reaches_mounting_position(x, y, travel, width, height) != Some(false)
            })
        };

        // 1. Position and size.
        for f in &mut self.panel.features {
            let Some((x, y, _)) = reach(f) else { continue };
            if !well_placed(f) {
                if let Some((nx, ny)) = spec.nearest_mounting_position(x, y, width, height) {
                    let was = describe(f);
                    f.set_position(nx, ny);
                    changes.push(format!("Moved {} to {nx:.1}, {ny:.1}.", lowercase(&was)));
                }
            }
            const TOLERANCE_MM: f64 = 0.05;
            match f {
                Feature::MountingHole(h) if h.diameter < standard_diameter - TOLERANCE_MM => {
                    let was = h.diameter;
                    h.diameter = standard_diameter;
                    changes.push(format!(
                        "Widened {} from {was:.2} to {standard_diameter:.2} mm.",
                        lowercase(&describe(f))
                    ));
                }
                Feature::MountingSlot(s)
                    if s.width.min(s.height) < standard_diameter - TOLERANCE_MM =>
                {
                    let was = s.width.min(s.height);
                    // Keep the slot's travel: grow both sides by the same amount.
                    let grow = standard_diameter - was;
                    s.width += grow;
                    s.height += grow;
                    changes.push(format!(
                        "Widened {} from {was:.2} to {standard_diameter:.2} mm.",
                        lowercase(&describe(f))
                    ));
                }
                _ => {}
            }
        }

        // 2. Two holes moved onto the same spot: keep the first.
        let mut kept: Vec<(f64, f64)> = Vec::new();
        let mut duplicates = Vec::new();
        for f in &self.panel.features {
            let Some((x, y, _)) = reach(f) else { continue };
            if kept
                .iter()
                .any(|&(kx, ky)| (kx - x).abs() < 0.05 && (ky - y).abs() < 0.05)
            {
                duplicates.push(f.id().to_string());
                changes.push(format!(
                    "Removed {}, which was on top of another.",
                    lowercase(&describe(f))
                ));
            } else {
                kept.push((x, y));
            }
        }
        self.panel
            .features
            .retain(|f| !duplicates.iter().any(|id| id == f.id()));

        // 3. Enough holes at each rail or post.
        let needed = spec.mounting_holes_needed_per_place(width);
        let mut counts = [0usize; 2];
        for f in self.panel.features.iter().filter(|f| well_placed(f)) {
            if let Some((x, y, _)) = reach(f) {
                counts[spec.mounting_place(x, y, width, height)] += 1;
            }
        }
        for hole in spec.mounting_holes(width, height) {
            let place = spec.mounting_place(hole.x, hole.y, width, height);
            if counts[place] >= needed {
                continue;
            }
            // Already served by a hole there, or by a slot that reaches it.
            let taken = self.panel.features.iter().any(|f| {
                reach(f).is_some_and(|(x, y, travel)| {
                    (x - hole.x).abs() <= travel.0 + 0.05 && (y - hole.y).abs() <= travel.1 + 0.05
                })
            });
            if taken {
                continue;
            }
            self.add_feature(Feature::mounting_hole(hole.x, hole.y, hole.diameter));
            counts[place] += 1;
            changes.push(format!(
                "Added a mounting hole at {:.1}, {:.1}.",
                hole.x, hole.y
            ));
        }

        if !changes.is_empty() {
            self.push_undo_snapshot(before);
            self.drop_stale_selection();
        }
        changes
    }
}

fn lowercase(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mounting(doc: &Document) -> Vec<(f64, f64, f64)> {
        doc.panel
            .features
            .iter()
            .filter_map(|f| match f {
                Feature::MountingHole(h) => Some((h.x, h.y, h.diameter)),
                _ => None,
            })
            .collect()
    }

    fn passes(doc: &Document) -> bool {
        crate::checks::mounting_report(&doc.panel).passes()
    }

    fn eurorack(hp: f64) -> Document {
        let mut doc = Document::new();
        doc.set_panel(PanelSpec::Eurorack3U);
        doc.panel.width = crate::standards::eurorack_width(hp);
        doc
    }

    #[test]
    fn fix_mounting_leaves_a_good_panel_alone() {
        let mut doc = eurorack(12.0);
        doc.auto_mounting_holes();
        let before = doc.panel.clone();
        let undo_steps = doc.undo_stack.len();
        assert_eq!(doc.fix_mounting(), Vec::<String>::new());
        assert_eq!(doc.panel, before);
        assert_eq!(doc.undo_stack.len(), undo_steps);

        // No standard, nothing to fix.
        let mut custom = Document::new();
        custom.set_panel(PanelSpec::Custom);
        custom.add_feature(Feature::mounting_hole(50.0, 50.0, 1.0));
        assert_eq!(custom.fix_mounting(), Vec::<String>::new());
        assert!(!custom.can_undo());
    }

    #[test]
    fn fix_mounting_moves_widens_and_adds() {
        // A panel drawn on the nominal 40.64 mm width, as the old app made
        // them: the right-hand holes are 0.24 mm off the grid.
        let mut doc = eurorack(8.0);
        doc.panel.width = 40.64;
        for (x, y) in [(7.5, 3.0), (33.14, 3.0), (7.5, 125.5), (33.14, 125.5)] {
            doc.add_feature(Feature::mounting_hole(x, y, 3.2));
        }
        let knob = doc.add_feature(Feature::round_hole(20.0, 60.0, 7.0));
        assert!(!passes(&doc));
        assert_eq!(
            doc.fix_mounting(),
            [
                "Moved mounting hole at 33.1, 3.0 to 32.9, 3.0.",
                "Moved mounting hole at 33.1, 125.5 to 32.9, 125.5.",
            ]
        );
        assert!(passes(&doc));
        // Nothing else is touched.
        assert_eq!(doc.panel.features.len(), 5);
        assert_eq!(doc.feature(&knob).unwrap().position(), (20.0, 60.0));

        // A hole too small for the screw, and a rail one hole short.
        let mut doc = eurorack(12.0);
        doc.auto_mounting_holes();
        if let Some(Feature::MountingHole(h)) = doc.panel.features.first_mut() {
            h.diameter = 2.5;
        }
        let last = doc.panel.features.last().unwrap().id().to_string();
        doc.remove_feature(&last);
        assert_eq!(
            doc.fix_mounting(),
            [
                "Widened mounting hole at 7.5, 3.0 from 2.50 to 3.20 mm.",
                "Added a mounting hole at 53.2, 125.5.",
            ]
        );
        assert!(passes(&doc));
        assert_eq!(mounting(&doc).len(), 4);
    }

    #[test]
    fn fix_mounting_is_one_undo_step() {
        let mut doc = eurorack(12.0);
        doc.add_feature(Feature::mounting_hole(9.0, 20.0, 2.0));
        let before = doc.panel.clone();
        assert!(!doc.fix_mounting().is_empty());
        assert!(passes(&doc));
        doc.undo();
        assert_eq!(doc.panel, before);
        assert!(!doc.can_undo());
    }

    #[test]
    fn fix_mounting_merges_holes_that_land_on_the_same_spot() {
        let mut doc = eurorack(8.0);
        doc.add_feature(Feature::mounting_hole(7.0, 2.0, 3.2));
        doc.add_feature(Feature::mounting_hole(8.5, 4.5, 3.2));
        assert_eq!(
            doc.fix_mounting(),
            [
                "Moved mounting hole at 7.0, 2.0 to 7.5, 3.0.",
                "Moved mounting hole at 8.5, 4.5 to 7.5, 3.0.",
                "Removed mounting hole at 7.5, 3.0, which was on top of another.",
                "Added a mounting hole at 7.5, 125.5.",
            ]
        );
        assert!(passes(&doc));
        assert_eq!(mounting(&doc), [(7.5, 3.0, 3.2), (7.5, 125.5, 3.2)]);
    }

    #[test]
    fn fix_mounting_always_ends_in_a_pass() {
        let strays = [
            (0.0, 0.0),
            (1.0, 64.0),
            (9.0, 3.0),
            (20.3, 60.0),
            (500.0, 500.0),
            (-5.0, 130.0),
            (240.0, 20.0),
        ];
        for spec in PanelSpec::ALL {
            if spec.standard().is_none() {
                continue;
            }
            for hp in [2.0, 3.0, 8.0, 10.0, 20.0, 84.0] {
                for count in 0..=strays.len() {
                    let mut doc = Document::new();
                    doc.set_panel(spec);
                    if spec.is_eurorack() {
                        doc.panel.width = crate::standards::eurorack_width(hp);
                    }
                    for (i, &(x, y)) in strays[..count].iter().enumerate() {
                        doc.add_feature(if i % 2 == 0 {
                            Feature::mounting_hole(x, y, 1.0 + i as f64)
                        } else {
                            Feature::mounting_slot(x, y, 4.0, 2.0)
                        });
                    }
                    doc.fix_mounting();
                    let report = crate::checks::mounting_report(&doc.panel);
                    assert!(
                        report.passes(),
                        "{spec:?} {hp} HP with {count} strays: {:?}",
                        report.problems().collect::<Vec<_>>()
                    );
                    // Fixing a fixed panel changes nothing.
                    assert_eq!(doc.fix_mounting(), Vec::<String>::new());
                }
            }
        }
    }

    #[test]
    fn add_select_remove() {
        let mut doc = Document::new();
        let a = doc.add_feature(Feature::round_hole(10.0, 20.0, 6.35));
        let b = doc.add_feature(Feature::text_label(5.0, 5.0, "OUT", 3.0));
        assert_ne!(a, b);
        assert_eq!(doc.feature(&a).unwrap().position(), (10.0, 20.0));

        doc.selected_id = Some(a.clone());
        doc.selected_feature_mut().unwrap().set_position(11.0, 21.0);
        assert_eq!(doc.selected_feature().unwrap().position(), (11.0, 21.0));

        doc.remove_feature(&a);
        assert_eq!(doc.selected_id, None);
        assert_eq!(doc.panel.features.len(), 1);
    }

    #[test]
    fn undo_redo() {
        let mut doc = Document::new();
        assert!(!doc.can_undo());

        doc.push_undo();
        let id = doc.add_feature(Feature::round_hole(1.0, 1.0, 3.0));
        doc.selected_id = Some(id.clone());

        doc.undo();
        assert!(doc.panel.features.is_empty());
        assert_eq!(
            doc.selected_id, None,
            "selection of a vanished feature is dropped"
        );
        assert!(doc.can_redo() && !doc.can_undo());

        doc.redo();
        assert_eq!(doc.panel.features[0].id(), id);

        // A new edit clears the redo history.
        doc.undo();
        doc.push_undo();
        assert!(!doc.can_redo());
    }

    #[test]
    fn undo_history_is_capped() {
        let mut doc = Document::new();
        for i in 0..(MAX_UNDO + 10) {
            doc.push_undo();
            doc.panel.width = i as f64;
        }
        let mut steps = 0;
        while doc.can_undo() {
            doc.undo();
            steps += 1;
        }
        assert_eq!(steps, MAX_UNDO);
    }

    #[test]
    fn auto_mounting_holes_replace_existing_and_undo() {
        let mut doc = Document::new();
        doc.add_feature(Feature::mounting_hole(1.0, 1.0, 3.2)); // replaced
        doc.add_feature(Feature::round_hole(20.0, 60.0, 6.35)); // kept
        doc.auto_mounting_holes();
        // 8 HP: four holes, the right column on the grid.
        assert_eq!(
            mounting(&doc),
            vec![
                (7.5, 3.0, 3.2),
                (7.5, 125.5, 3.2),
                (32.9, 3.0, 3.2),
                (32.9, 125.5, 3.2)
            ]
        );
        assert_eq!(doc.panel.features.len(), 5);

        doc.undo();
        assert_eq!(mounting(&doc), vec![(1.0, 1.0, 3.2)]);
    }

    #[test]
    fn auto_mounting_slots() {
        let mut doc = Document::new();
        doc.auto_mounting_holes();
        doc.auto_mounting(MountingStyle::Slots);
        // The round holes are replaced, not added to.
        assert!(mounting(&doc).is_empty());
        let slots: Vec<_> = doc
            .panel
            .features
            .iter()
            .filter_map(|f| match f {
                Feature::MountingSlot(s) => Some((s.x, s.y, s.width, s.height)),
                _ => None,
            })
            .collect();
        assert_eq!(
            slots,
            vec![
                (7.5, 3.0, 5.2, 3.2),
                (7.5, 125.5, 5.2, 3.2),
                (32.9, 3.0, 5.2, 3.2),
                (32.9, 125.5, 5.2, 3.2)
            ]
        );
        assert_eq!(doc.panel.features.len(), 4);
    }

    #[test]
    fn auto_mounting_slots_fall_back_to_holes_on_a_panel_too_narrow() {
        let mut doc = Document::new();
        doc.panel.width = crate::standards::eurorack_width(1.0); // 5 mm: narrower than a slot
        doc.auto_mounting(MountingStyle::Slots);
        assert_eq!(mounting(&doc).len(), 2);
    }

    #[test]
    fn auto_mounting_holes_follow_the_panel_format() {
        let mut doc = Document::new();
        doc.set_panel(PanelSpec::Rack2U);
        doc.auto_mounting_holes();
        assert_eq!(mounting(&doc).len(), 8);

        doc.set_panel(PanelSpec::Custom);
        doc.auto_mounting_holes();
        assert_eq!(
            mounting(&doc),
            vec![
                (5.0, 5.0, 3.2),
                (5.0, 95.0, 3.2),
                (95.0, 5.0, 3.2),
                (95.0, 95.0, 3.2)
            ]
        );
    }

    #[test]
    fn load_project_rejects_garbage_and_keeps_state() {
        let mut doc = Document::new();
        doc.add_feature(Feature::round_hole(1.0, 1.0, 3.0));
        assert!(doc.load_project("{\"width\": \"wide\"}").is_err());
        assert!(doc.load_project("not json").is_err());
        assert_eq!(doc.panel.features.len(), 1);
        assert!(!doc.can_undo());
    }

    #[test]
    fn load_project_is_undoable_and_round_trips() {
        let mut doc = Document::new();
        doc.set_panel(PanelSpec::Rack1U);
        doc.add_feature(Feature::gauge(50.0, 20.0, Default::default()));
        doc.add_feature(Feature::rect_cutout(100.0, 22.0, 30.0, 10.0));
        let json = doc.to_json();

        let mut other = Document::new();
        other.load_project(&json).unwrap();
        assert_eq!(other.panel, doc.panel);

        other.undo();
        assert_eq!(other.panel, Panel::default());
    }
}
