//! Fabrication exporters. Each takes a [`Panel`](crate::model::Panel) and
//! returns the file contents as a string.

mod dxf;
mod step;
mod svg;

pub use dxf::{export_dxf, LAYER_CUT, LAYER_SILK};
pub use step::{export_stp, iso8601_utc_now, PANEL_THICKNESS_MM};
pub use svg::export_svg;

use crate::model::Panel;

/// Project file contents: the panel as pretty-printed JSON.
pub fn export_json(panel: &Panel) -> String {
    serde_json::to_string_pretty(panel).expect("a Panel always serialises")
}
