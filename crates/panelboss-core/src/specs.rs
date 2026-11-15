//! Display scale and component hole presets. Panel formats and their
//! mechanical rules live in [`crate::standards`].

/// Base pixels-per-mm at zoom = 1.
pub const DEFAULT_SCALE: f64 = 3.5;

pub struct HolePreset {
    pub label: &'static str,
    /// mm
    pub diameter: f64,
}

pub const HOLE_PRESETS: [HolePreset; 7] = [
    HolePreset {
        label: "3.5mm jack (Thonkiconn)",
        diameter: 6.35,
    },
    HolePreset {
        label: "6.35mm jack",
        diameter: 9.5,
    },
    HolePreset {
        label: "Alpha 9mm pot",
        diameter: 7.0,
    },
    HolePreset {
        label: "Alpha 16mm pot",
        diameter: 8.0,
    },
    HolePreset {
        label: "3mm LED",
        diameter: 3.2,
    },
    HolePreset {
        label: "5mm LED",
        diameter: 5.2,
    },
    HolePreset {
        label: "M3 mounting hole",
        diameter: 3.2,
    },
];
