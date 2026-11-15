//! Shared coordinate and geometry utilities used by rendering and export.

/// Default snapping grid in mm.
pub const GRID_MM: f64 = 0.5;

/// Snap a value to a grid. Halves round toward positive infinity, matching
/// JavaScript's `Math.round`.
pub fn snap(v: f64, grid: f64) -> f64 {
    let q = v / grid;
    let floor = q.floor();
    let rounded = if q - floor >= 0.5 { floor + 1.0 } else { floor };
    rounded * grid
}

/// Convert panel polar coordinates to Cartesian `(x, y)`.
///
/// `angle_deg`: 0 = 12 o'clock (top), positive = clockwise — the panel
/// convention used for gauge angles.
pub fn polar_to_xy(cx: f64, cy: f64, r: f64, angle_deg: f64) -> (f64, f64) {
    let rad = (angle_deg - 90.0) * std::f64::consts::PI / 180.0;
    (cx + r * rad.cos(), cy + r * rad.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_to_grid() {
        assert_eq!(snap(1.2, 0.5), 1.0);
        assert_eq!(snap(1.25, 0.5), 1.5);
        assert_eq!(snap(1.3, 0.5), 1.5);
        assert_eq!(snap(-1.25, 0.5), -1.0); // half rounds toward +inf
        assert_eq!(snap(7.0, 0.5), 7.0);
    }

    #[test]
    fn polar_convention() {
        let (x, y) = polar_to_xy(10.0, 10.0, 5.0, 0.0);
        assert!((x - 10.0).abs() < 1e-12 && (y - 5.0).abs() < 1e-12); // top
        let (x, y) = polar_to_xy(10.0, 10.0, 5.0, 90.0);
        assert!((x - 15.0).abs() < 1e-12 && (y - 10.0).abs() < 1e-12); // right
    }
}
