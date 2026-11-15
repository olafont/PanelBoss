//! Panel data model. Serialises to the same JSON as the original web app, so
//! existing project files load unchanged.

use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PanelSpec {
    #[default]
    #[serde(rename = "eurorack_3u")]
    Eurorack3U,
    /// Intellijel-format 1U tile.
    #[serde(rename = "eurorack_1u")]
    Eurorack1U,
    #[serde(rename = "rack_1u")]
    Rack1U,
    #[serde(rename = "rack_2u")]
    Rack2U,
    #[serde(rename = "rack_3u")]
    Rack3U,
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoundHole {
    #[serde(default)]
    pub id: String,
    /// mm from panel left edge (centre)
    pub x: f64,
    /// mm from panel top edge (centre)
    pub y: f64,
    /// mm
    pub diameter: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RectCutout {
    #[serde(default)]
    pub id: String,
    /// mm, centre
    pub x: f64,
    /// mm, centre
    pub y: f64,
    pub width: f64,
    pub height: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MountingHole {
    #[serde(default)]
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub diameter: f64,
}

/// An oblong mounting hole: a rectangle with fully rounded ends, which lets
/// the screw sit anywhere along its length. `width` and `height` are the
/// overall size; the longer one is the direction of travel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MountingSlot {
    #[serde(default)]
    pub id: String,
    /// mm, centre
    pub x: f64,
    /// mm, centre
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl MountingSlot {
    /// Radius of the rounded ends: half the shorter side.
    pub fn end_radius(&self) -> f64 {
        self.width.min(self.height) / 2.0
    }

    /// Half the distance between the centres of the two rounded ends, along
    /// X and along Y. One of the two is always zero.
    pub fn half_travel(&self) -> (f64, f64) {
        let r = self.end_radius();
        (self.width / 2.0 - r, self.height / 2.0 - r)
    }

    /// A slot as long as it is wide is just a round hole.
    pub fn is_round(&self) -> bool {
        let (tx, ty) = self.half_travel();
        tx.max(ty) < 1e-9
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextLabel {
    #[serde(default)]
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub text: String,
    /// mm
    pub font_size: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GaugeShape {
    Round,
    Linear,
}

/// Everything about a gauge except its identity and position — the part the
/// gauge dialog edits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GaugeConfig {
    pub shape: GaugeShape,
    /// mm: arc radius (round) or total length (linear)
    pub radius: f64,
    /// deg, 0 = 12 o'clock top, clockwise positive
    pub start_angle: f64,
    /// deg
    pub end_angle: f64,
    /// major intervals — marks = tick_count + 1
    #[serde(deserialize_with = "de_count")]
    pub tick_count: u32,
    /// mm
    pub tick_length: f64,
    /// sub-tick marks between each major pair
    #[serde(deserialize_with = "de_count")]
    pub sub_tick_count: u32,
    /// mm
    pub sub_tick_length: f64,
    pub baseline: bool,
    pub labeling: bool,
    pub label_initial: f64,
    pub label_increment: f64,
    /// mm, from arc/tick-end to label centre
    pub label_spacing: f64,
    /// mm
    pub label_font_size: f64,
    pub label_rotate: bool,
}

impl Default for GaugeConfig {
    fn default() -> Self {
        Self {
            shape: GaugeShape::Round,
            radius: 15.0,
            start_angle: -135.0,
            end_angle: 135.0,
            tick_count: 10,
            tick_length: 4.0,
            sub_tick_count: 4,
            sub_tick_length: 2.0,
            baseline: true,
            labeling: true,
            label_initial: 0.0,
            label_increment: 1.0,
            label_spacing: 2.0,
            label_font_size: 2.5,
            label_rotate: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gauge {
    #[serde(default)]
    pub id: String,
    pub x: f64,
    pub y: f64,
    #[serde(flatten)]
    pub config: GaugeConfig,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Feature {
    RoundHole(RoundHole),
    RectCutout(RectCutout),
    MountingHole(MountingHole),
    MountingSlot(MountingSlot),
    TextLabel(TextLabel),
    Gauge(Gauge),
}

impl Feature {
    pub fn id(&self) -> &str {
        match self {
            Feature::RoundHole(f) => &f.id,
            Feature::RectCutout(f) => &f.id,
            Feature::MountingHole(f) => &f.id,
            Feature::MountingSlot(f) => &f.id,
            Feature::TextLabel(f) => &f.id,
            Feature::Gauge(f) => &f.id,
        }
    }

    pub fn set_id(&mut self, id: String) {
        match self {
            Feature::RoundHole(f) => f.id = id,
            Feature::RectCutout(f) => f.id = id,
            Feature::MountingHole(f) => f.id = id,
            Feature::MountingSlot(f) => f.id = id,
            Feature::TextLabel(f) => f.id = id,
            Feature::Gauge(f) => f.id = id,
        }
    }

    /// Position in mm (the feature's centre / anchor point).
    pub fn position(&self) -> (f64, f64) {
        match self {
            Feature::RoundHole(f) => (f.x, f.y),
            Feature::RectCutout(f) => (f.x, f.y),
            Feature::MountingHole(f) => (f.x, f.y),
            Feature::MountingSlot(f) => (f.x, f.y),
            Feature::TextLabel(f) => (f.x, f.y),
            Feature::Gauge(f) => (f.x, f.y),
        }
    }

    pub fn set_position(&mut self, x: f64, y: f64) {
        let (fx, fy) = match self {
            Feature::RoundHole(f) => (&mut f.x, &mut f.y),
            Feature::RectCutout(f) => (&mut f.x, &mut f.y),
            Feature::MountingHole(f) => (&mut f.x, &mut f.y),
            Feature::MountingSlot(f) => (&mut f.x, &mut f.y),
            Feature::TextLabel(f) => (&mut f.x, &mut f.y),
            Feature::Gauge(f) => (&mut f.x, &mut f.y),
        };
        *fx = x;
        *fy = y;
    }

    /// A hole or slot that fixes the panel to the rack.
    pub fn is_mounting(&self) -> bool {
        matches!(self, Feature::MountingHole(_) | Feature::MountingSlot(_))
    }

    // Constructors for new features. The id is left empty; `Document::add_feature`
    // assigns one.

    pub fn round_hole(x: f64, y: f64, diameter: f64) -> Self {
        Feature::RoundHole(RoundHole {
            id: String::new(),
            x,
            y,
            diameter,
            label: None,
        })
    }

    pub fn mounting_hole(x: f64, y: f64, diameter: f64) -> Self {
        Feature::MountingHole(MountingHole {
            id: String::new(),
            x,
            y,
            diameter,
        })
    }

    pub fn mounting_slot(x: f64, y: f64, width: f64, height: f64) -> Self {
        Feature::MountingSlot(MountingSlot {
            id: String::new(),
            x,
            y,
            width,
            height,
        })
    }

    pub fn rect_cutout(x: f64, y: f64, width: f64, height: f64) -> Self {
        Feature::RectCutout(RectCutout {
            id: String::new(),
            x,
            y,
            width,
            height,
            label: None,
        })
    }

    pub fn text_label(x: f64, y: f64, text: impl Into<String>, font_size: f64) -> Self {
        Feature::TextLabel(TextLabel {
            id: String::new(),
            x,
            y,
            text: text.into(),
            font_size,
        })
    }

    pub fn gauge(x: f64, y: f64, config: GaugeConfig) -> Self {
        Feature::Gauge(Gauge {
            id: String::new(),
            x,
            y,
            config,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Panel {
    #[serde(default = "spec_when_missing")]
    pub spec: PanelSpec,
    /// mm
    pub width: f64,
    /// mm
    pub height: f64,
    pub features: Vec<Feature>,
}

impl Panel {
    /// A blank panel with the spec's nominal dimensions.
    pub fn new(spec: PanelSpec) -> Self {
        Self {
            spec,
            width: spec.width(),
            height: spec.height(),
            features: Vec::new(),
        }
    }
}

impl Default for Panel {
    fn default() -> Self {
        Self::new(PanelSpec::Eurorack3U)
    }
}

/// A file with dimensions but no spec is treated as a custom panel.
fn spec_when_missing() -> PanelSpec {
    PanelSpec::Custom
}

/// Accept any JSON number for a count and truncate it, as the web app did.
fn de_count<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    let v = f64::deserialize(d)?;
    if v.is_nan() || v < 0.0 {
        Ok(0)
    } else {
        Ok(v.min(u32::MAX as f64) as u32)
    }
}
