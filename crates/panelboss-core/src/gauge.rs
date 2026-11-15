//! Gauge scale geometry shared by rendering and the exporters.
//!
//! Positions along the scale are fractions: 0 = start, 1 = end.

use crate::model::GaugeConfig;
use crate::numfmt::{js_number, to_fixed};

/// Sweeps smaller than this (in degrees) draw nothing for a round gauge.
pub const MIN_SWEEP_DEG: f64 = 0.1;

/// Fractions for each major tick mark (`tick_count + 1` values, 0..=1).
pub fn tick_fracs(g: &GaugeConfig) -> Vec<f64> {
    let n = g.tick_count as f64;
    (0..=g.tick_count).map(|i| i as f64 / n).collect()
}

/// Fractions for every sub-tick mark between major ticks.
pub fn sub_tick_fracs(g: &GaugeConfig) -> Vec<f64> {
    let n = g.tick_count as f64;
    let per = g.sub_tick_count as f64 + 1.0;
    let mut out = Vec::with_capacity((g.tick_count * g.sub_tick_count) as usize);
    for i in 0..g.tick_count {
        for j in 1..=g.sub_tick_count {
            out.push((i as f64 + j as f64 / per) / n);
        }
    }
    out
}

/// Text for the label at the given major tick: integers print bare, anything
/// else with two decimals.
pub fn label_value(g: &GaugeConfig, tick_index: usize) -> String {
    let v = g.label_initial + tick_index as f64 * g.label_increment;
    if v.is_finite() && v.fract() == 0.0 {
        js_number(v)
    } else {
        to_fixed(v, 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractions() {
        let g = GaugeConfig {
            tick_count: 2,
            sub_tick_count: 1,
            ..Default::default()
        };
        assert_eq!(tick_fracs(&g), vec![0.0, 0.5, 1.0]);
        assert_eq!(sub_tick_fracs(&g), vec![0.25, 0.75]);
    }

    #[test]
    fn labels() {
        let g = GaugeConfig {
            label_initial: -1.0,
            label_increment: 0.5,
            ..Default::default()
        };
        assert_eq!(label_value(&g, 0), "-1");
        assert_eq!(label_value(&g, 1), "-0.50");
        assert_eq!(label_value(&g, 2), "0");
        assert_eq!(label_value(&g, 5), "1.50");
    }
}
