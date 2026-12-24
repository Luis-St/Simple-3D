//! What the hole tool drills: the settings kept between holes and between runs.

use crate::primitive::ParamValue;
use serde::{Deserialize, Serialize};

/// What a hole widens to at the surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoleHead {
    #[default]
    Plain,
    Countersunk,
    Counterbored,
}

impl HoleHead {
    pub const ALL: [HoleHead; 3] = [HoleHead::Plain, HoleHead::Countersunk, HoleHead::Counterbored];

    pub fn label(self) -> &'static str {
        match self {
            HoleHead::Plain => "Plain",
            HoleHead::Countersunk => "Countersunk",
            HoleHead::Counterbored => "Counterbored",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            HoleHead::Plain => "The same width all the way down.",
            HoleHead::Countersunk => "Widens in a cone at the surface, for a flat-headed screw.",
            HoleHead::Counterbored => "Widens in a step at the surface, for a screw with a cylindrical head.",
        }
    }
}

/// A screw size: the hole it passes through and the seat of its head, in millimetres. Clearance
/// holes are ISO 273 medium, countersinks ISO 10642, counterbores DIN 974-1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrewSize {
    pub name: &'static str,
    pub clearance: f64,
    pub countersink: f64,
    pub counterbore: f64,
    pub counterbore_depth: f64,
}

const fn screw(name: &'static str, clearance: f64, countersink: f64, bore: f64, depth: f64) -> ScrewSize {
    ScrewSize { name, clearance, countersink, counterbore: bore, counterbore_depth: depth }
}

pub const SCREW_SIZES: [ScrewSize; 5] = [
    screw("M3", 3.4, 6.5, 6.5, 3.4),
    screw("M4", 4.5, 9.0, 8.0, 4.4),
    screw("M5", 5.5, 11.2, 10.0, 5.4),
    screw("M6", 6.6, 13.5, 11.0, 6.4),
    screw("M8", 9.0, 18.0, 15.0, 8.6),
];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HoleSettings {
    pub head: HoleHead,
    pub diameter: f64,
    /// The countersink's width at the surface.
    pub countersink: f64,
    pub counterbore: f64,
    pub counterbore_depth: f64,
    /// All the way through the object rather than `depth` deep.
    pub through: bool,
    pub depth: f64,
}

impl Default for HoleSettings {
    fn default() -> Self {
        HoleSettings {
            head: HoleHead::Plain,
            diameter: 5.0,
            countersink: 11.2,
            counterbore: 10.0,
            counterbore_depth: 5.4,
            through: true,
            depth: 10.0,
        }
    }
}

impl HoleSettings {
    /// These settings for a screw, every head's seat included, so switching the head keeps the fit.
    pub fn for_screw(self, size: &ScrewSize) -> HoleSettings {
        HoleSettings {
            diameter: size.clearance,
            countersink: size.countersink,
            counterbore: size.counterbore,
            counterbore_depth: size.counterbore_depth,
            ..self
        }
    }

    /// The screw these settings are for, if they are exactly one's, as far as the chosen head shows.
    pub fn screw(&self) -> Option<&'static ScrewSize> {
        SCREW_SIZES.iter().find(|size| {
            let seat = match self.head {
                HoleHead::Plain => true,
                HoleHead::Countersunk => self.countersink == size.countersink,
                HoleHead::Counterbored => {
                    self.counterbore == size.counterbore && self.counterbore_depth == size.counterbore_depth
                }
            };
            self.diameter == size.clearance && seat
        })
    }

    /// How wide the hole is at the surface; a head narrower than the hole is the hole's width.
    pub fn width(&self) -> f64 {
        match self.head {
            HoleHead::Plain => self.diameter,
            HoleHead::Countersunk => self.countersink.max(self.diameter),
            HoleHead::Counterbored => self.counterbore.max(self.diameter),
        }
    }

    /// The `screw_hole` primitive's parameters for a hole `length` long.
    pub fn params(&self, length: f64) -> Vec<(&'static str, ParamValue)> {
        let head = match self.head {
            HoleHead::Countersunk => 0,
            HoleHead::Counterbored => 1,
            HoleHead::Plain => 2,
        };
        vec![
            ("head", ParamValue::Choice(head)),
            ("shaft_diameter", ParamValue::Length(self.diameter)),
            ("head_diameter", ParamValue::Length(self.countersink)),
            ("bore_diameter", ParamValue::Length(self.counterbore)),
            ("bore_depth", ParamValue::Length(self.counterbore_depth)),
            ("length", ParamValue::Length(length)),
        ]
    }
}
