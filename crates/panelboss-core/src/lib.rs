//! PanelBoss core: the panel data model, document state (undo/redo, feature
//! mutations) and the SVG / DXF / STEP exporters.
//!
//! Everything is in millimetres, measured from the panel's top-left corner
//! with Y increasing downward. This crate has no UI dependencies.

pub mod checks;
pub mod document;
pub mod export;
pub mod gauge;
pub mod math;
pub mod model;
pub mod numfmt;
pub mod snapping;
pub mod specs;
pub mod standards;

pub use document::{Document, LoadError, MountingStyle};
pub use export::{export_dxf, export_json, export_stp, export_svg};
pub use model::{
    Feature, Gauge, GaugeConfig, GaugeShape, MountingHole, MountingSlot, Panel, PanelSpec,
    RectCutout, RoundHole, TextLabel,
};
