//! Presets of the 3D printing shapes. The fasteners follow the metric standards: nuts ISO 4032,
//! clearance holes ISO 273 medium, countersinks ISO 10642, counterbores DIN 974-1.

use super::preset;
use super::ShapePreset;
use crate::primitive::ParamValue::{Bool as B, Choice as C, Count as N, Length as L};

pub(super) static PRINTING: &[(&str, &[ShapePreset])] = &[
    (
        "hex_nut",
        &[
            preset("M4", &[("across_flats", L(7.0)), ("hole_diameter", L(4.0)), ("height", L(3.2))]),
            preset("M5", &[("across_flats", L(8.0)), ("hole_diameter", L(5.0)), ("height", L(4.7))]),
            preset("M6", &[("across_flats", L(10.0)), ("hole_diameter", L(6.0)), ("height", L(5.2))]),
            preset("M8", &[("across_flats", L(13.0)), ("hole_diameter", L(8.0)), ("height", L(6.8))]),
        ],
    ),
    (
        "hex_standoff",
        &[
            preset("M3, short", &[("height", L(5.0))]),
            preset("M3, long", &[("height", L(20.0))]),
            preset("M4", &[("across_flats", L(7.0)), ("hole_diameter", L(3.3))]),
            preset("Solid", &[("hole_diameter", L(0.0))]),
        ],
    ),
    ("screw_hole", SCREW_HOLES),
    (
        "threaded_rod",
        &[
            preset("M3", &[("diameter", L(3.0)), ("pitch", L(0.5))]),
            preset("M4", &[("diameter", L(4.0)), ("pitch", L(0.7))]),
            preset("M5", &[("diameter", L(5.0)), ("pitch", L(0.8))]),
            preset("M6", &[("diameter", L(6.0)), ("pitch", L(1.0))]),
            preset("M10", &[("diameter", L(10.0)), ("pitch", L(1.5))]),
            preset("M8 nut cutter", &[("use", C(1))]),
            preset("Lead screw Tr8 x 2", &[("pitch", L(2.0)), ("length", L(100.0)), ("form", C(1))]),
        ],
    ),
    (
        "spur_gear",
        &[
            preset("Pinion, 12 teeth", &[("teeth", N(12)), ("bore", L(3.0))]),
            preset("Wheel, 40 teeth", &[("teeth", N(40))]),
            preset("Helical", &[("teeth_form", C(1))]),
            preset("Herringbone", &[("teeth_form", C(1)), ("herringbone", B(true)), ("thickness", L(10.0))]),
            preset("With hub", &[("hub", C(1))]),
        ],
    ),
    (
        "internal_gear",
        &[
            preset("60 teeth", &[("teeth", N(60)), ("outer_diameter", L(70.0))]),
            preset("Helical", &[("teeth_form", C(1))]),
            preset("Herringbone", &[("teeth_form", C(1)), ("herringbone", B(true)), ("thickness", L(10.0))]),
        ],
    ),
    (
        "gear_rack",
        &[
            preset("Long, 50 teeth", &[("teeth", N(50))]),
            preset("Helical", &[("teeth_form", C(1))]),
            preset("Herringbone", &[("teeth_form", C(1)), ("herringbone", B(true)), ("thickness", L(10.0))]),
        ],
    ),
    (
        "bevel_gear",
        &[
            preset("2:1 wheel", &[("teeth", N(40)), ("mate_teeth", N(20))]),
            preset("2:1 pinion", &[("teeth", N(20)), ("mate_teeth", N(40))]),
        ],
    ),
    (
        "worm",
        &[
            preset("Two starts", &[("starts", N(2))]),
            preset("Long", &[("length", L(50.0))]),
            preset("Left-handed", &[("left_hand", B(true))]),
        ],
    ),
    (
        "sprocket",
        &[
            preset("06B chain", &[("pitch", L(9.525)), ("roller", L(6.35)), ("thickness", L(5.3))]),
            preset("08B chain", &[("pitch", L(12.7)), ("roller", L(8.51)), ("thickness", L(7.2))]),
            preset("Bicycle chain", &[("pitch", L(12.7)), ("roller", L(7.75)), ("thickness", L(2.1))]),
        ],
    ),
    (
        "spring",
        &[
            preset("Compression, ground ends", &[("ends", C(2))]),
            preset("Soft", &[("wire", L(1.0)), ("pitch", L(5.0)), ("turns", N(8))]),
            preset("Stiff", &[("diameter", L(16.0)), ("wire", L(3.0)), ("pitch", L(6.0))]),
        ],
    ),
];

const SCREW_HOLES: &[ShapePreset] = &[
    preset("M4 countersunk", &[("shaft_diameter", L(4.5)), ("head_diameter", L(9.0)), ("length", L(16.0))]),
    preset("M5 countersunk", &[("shaft_diameter", L(5.5)), ("head_diameter", L(11.2)), ("length", L(20.0))]),
    preset("M6 countersunk", &[("shaft_diameter", L(6.6)), ("head_diameter", L(13.5)), ("length", L(24.0))]),
    preset("M3 counterbored", &[("head", C(1)), ("bore_diameter", L(6.5)), ("bore_depth", L(3.4))]),
    preset(
        "M4 counterbored",
        &[
            ("head", C(1)),
            ("shaft_diameter", L(4.5)),
            ("bore_diameter", L(8.0)),
            ("bore_depth", L(4.4)),
            ("length", L(16.0)),
        ],
    ),
    preset(
        "M5 counterbored",
        &[
            ("head", C(1)),
            ("shaft_diameter", L(5.5)),
            ("bore_diameter", L(10.0)),
            ("bore_depth", L(5.4)),
            ("length", L(20.0)),
        ],
    ),
    preset("M3 plain", &[("head", C(2))]),
];
