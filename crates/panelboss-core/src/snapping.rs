//! Cursor snapping: to the grid, and — when close enough — to panel edges and
//! the centres of other features. X and Y snap independently.

use crate::math::{snap, GRID_MM};
use crate::model::Panel;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Snapped {
    pub x: f64,
    pub y: f64,
    /// Set when X snapped to an edge or feature (not just the grid): the mm
    /// position at which to draw a vertical guide line.
    pub hint_x: Option<f64>,
    /// Likewise for Y and a horizontal guide line.
    pub hint_y: Option<f64>,
}

/// Snap a position in mm.
///
/// `threshold_mm` is how close the position must be to an edge or feature
/// centre for that to win over the grid. `exclude_id` skips one feature —
/// the one being dragged, which must not snap to itself.
pub fn smart_snap(
    panel: &Panel,
    x: f64,
    y: f64,
    threshold_mm: f64,
    exclude_id: Option<&str>,
) -> Snapped {
    let mut out = Snapped {
        x: snap(x, GRID_MM),
        y: snap(y, GRID_MM),
        hint_x: None,
        hint_y: None,
    };
    let (mut best_x, mut best_y) = (threshold_mm, threshold_mm);

    let mut try_x = |target: f64, out: &mut Snapped| {
        let d = (x - target).abs();
        if d < best_x {
            best_x = d;
            out.x = target;
            out.hint_x = Some(target);
        }
    };
    let mut try_y = |target: f64, out: &mut Snapped| {
        let d = (y - target).abs();
        if d < best_y {
            best_y = d;
            out.y = target;
            out.hint_y = Some(target);
        }
    };

    for edge in [0.0, panel.width] {
        try_x(edge, &mut out);
    }
    for edge in [0.0, panel.height] {
        try_y(edge, &mut out);
    }
    for f in &panel.features {
        if exclude_id == Some(f.id()) {
            continue;
        }
        let (fx, fy) = f.position();
        try_x(fx, &mut out);
        try_y(fy, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Feature, PanelSpec};

    fn panel() -> Panel {
        let mut p = Panel::new(PanelSpec::Eurorack3U);
        let mut a = Feature::round_hole(20.3, 50.0, 6.0);
        a.set_id("a".into());
        p.features.push(a);
        p
    }

    #[test]
    fn grid_only_when_nothing_is_near() {
        let s = smart_snap(&panel(), 10.26, 80.7, 1.0, None);
        assert_eq!(
            s,
            Snapped {
                x: 10.5,
                y: 80.5,
                hint_x: None,
                hint_y: None
            }
        );
    }

    #[test]
    fn axes_snap_independently() {
        // X is near the feature centre (off-grid at 20.3); Y is not near anything.
        let s = smart_snap(&panel(), 20.6, 80.7, 1.0, None);
        assert_eq!(
            s,
            Snapped {
                x: 20.3,
                y: 80.5,
                hint_x: Some(20.3),
                hint_y: None
            }
        );
    }

    #[test]
    fn panel_edges_snap() {
        let s = smart_snap(&panel(), 40.1, 0.4, 1.0, None);
        assert_eq!(
            s,
            Snapped {
                x: 40.3,
                y: 0.0,
                hint_x: Some(40.3),
                hint_y: Some(0.0)
            }
        );
    }

    #[test]
    fn nearest_candidate_wins_and_dragged_feature_is_excluded() {
        let mut p = panel();
        let mut b = Feature::round_hole(21.0, 50.0, 6.0);
        b.set_id("b".into());
        p.features.push(b);

        assert_eq!(smart_snap(&p, 20.8, 10.0, 1.0, None).x, 21.0);
        assert_eq!(smart_snap(&p, 20.8, 10.0, 1.0, Some("b")).x, 20.3);
        assert_eq!(
            smart_snap(&p, 20.8, 10.0, 0.1, Some("b")).x,
            21.0,
            "outside threshold: grid"
        );
    }
}
