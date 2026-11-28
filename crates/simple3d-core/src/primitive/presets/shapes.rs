//! Presets of the plain shapes, smallest first where they are sizes.

use super::preset;
use super::ShapePreset;
use crate::primitive::ParamValue::{Angle as A, Choice as C, Count as N, Length as L};

pub(super) static SHAPES: &[(&str, &[ShapePreset])] = &[
    (
        "box",
        &[
            preset("Small cube", &[("width", L(10.0)), ("depth", L(10.0)), ("height", L(10.0))]),
            preset("Large cube", &[("width", L(50.0)), ("depth", L(50.0)), ("height", L(50.0))]),
            preset("Slab", &[("width", L(100.0)), ("depth", L(100.0)), ("height", L(5.0))]),
            preset("Post", &[("width", L(10.0)), ("depth", L(10.0)), ("height", L(50.0))]),
            preset("Bar", &[("width", L(100.0)), ("depth", L(10.0)), ("height", L(10.0))]),
        ],
    ),
    (
        "rounded_box",
        &[
            preset("All edges rounded", &[("round_edges", C(1))]),
            preset("Vertical and top edges rounded", &[("round_edges", C(2))]),
            preset("Chamfered corners", &[("corner_style", C(1))]),
            preset(
                "Handheld case",
                &[("width", L(80.0)), ("depth", L(50.0)), ("height", L(25.0)), ("corner_radius", L(5.0))],
            ),
        ],
    ),
    (
        "chamfered_box",
        &[
            preset("Vertical edges", &[("edges", C(1))]),
            preset("Top and bottom edges", &[("edges", C(2))]),
            preset("Deep chamfer", &[("chamfer", L(5.0))]),
        ],
    ),
    (
        "wedge",
        &[
            preset("Ramp", &[("width", L(40.0)), ("height", L(10.0)), ("top_align", C(2))]),
            preset("Trapezoid", &[("top_width", L(10.0))]),
            preset("Gusset", &[("depth", L(4.0)), ("top_align", C(1))]),
        ],
    ),
    (
        "prism",
        &[
            preset("Triangle", &[("sides", N(3))]),
            preset("Octagon", &[("sides", N(8))]),
            preset("Hexagonal tube", &[("wall", L(2.0))]),
            preset("Twisted", &[("height", L(40.0)), ("twist", A(90.0))]),
        ],
    ),
    (
        "sphere",
        &[
            preset("Small ball", &[("diameter_x", L(10.0)), ("diameter_y", L(10.0)), ("diameter_z", L(10.0))]),
            preset("Large ball", &[("diameter_x", L(50.0)), ("diameter_y", L(50.0)), ("diameter_z", L(50.0))]),
            preset("Dome", &[("part", C(1))]),
            preset("Hollow dome", &[("part", C(1)), ("wall", L(2.0))]),
            preset("Ellipsoid", &[("diameter_x", L(40.0))]),
        ],
    ),
    (
        "spherical_cap",
        &[
            preset("Shallow dome", &[("size_mode", C(1)), ("base_diameter", L(30.0)), ("cap_height", L(4.0))]),
            preset("Hollow dome", &[("diameter", L(40.0)), ("cap_height", L(20.0)), ("wall", L(2.0))]),
        ],
    ),
    (
        "cylinder",
        &[
            preset("Pin", &[("diameter_x", L(5.0)), ("diameter_y", L(5.0)), ("height", L(20.0))]),
            preset("Rod", &[("diameter_x", L(10.0)), ("diameter_y", L(10.0)), ("height", L(100.0))]),
            preset("Wheel", &[("diameter_x", L(50.0)), ("diameter_y", L(50.0)), ("height", L(10.0))]),
            preset("Half cylinder", &[("sweep", A(180.0))]),
            preset("Quarter cylinder", &[("sweep", A(90.0))]),
            preset("Tapered", &[("top_size", N(50))]),
        ],
    ),
    (
        "tube",
        &[
            preset("Thin wall", &[("wall_thickness", L(1.0))]),
            preset("Pipe", &[("outer_diameter", L(25.0)), ("height", L(100.0))]),
            preset("Half pipe", &[("outer_diameter", L(25.0)), ("height", L(100.0)), ("sweep", A(180.0))]),
            preset(
                "Reducer",
                &[
                    ("outer_diameter", L(30.0)),
                    ("top", C(1)),
                    ("top_outer_diameter", L(20.0)),
                    ("top_inner_diameter", L(16.0)),
                ],
            ),
        ],
    ),
    (
        "capsule",
        &[preset("Short", &[("length", L(15.0))]), preset("Long", &[("diameter", L(20.0)), ("length", L(100.0))])],
    ),
    (
        "torus",
        &[
            preset("O-ring", &[("ring_diameter", L(20.0)), ("tube_diameter", L(2.0))]),
            preset("Thick ring", &[("tube_diameter", L(12.0))]),
            preset("Half ring", &[("sweep", A(180.0))]),
            preset("Pipe elbow", &[("ring_diameter", L(60.0)), ("tube_diameter", L(20.0)), ("sweep", A(90.0))]),
        ],
    ),
    (
        "cone",
        &[
            preset("Truncated", &[("top_diameter", L(10.0))]),
            preset("Spike", &[("bottom_diameter", L(10.0)), ("height", L(50.0))]),
            preset("Funnel", &[("bottom_diameter", L(10.0)), ("top_diameter", L(50.0)), ("wall", L(2.0))]),
            preset("Half cone", &[("sweep", A(180.0))]),
        ],
    ),
    (
        "pyramid",
        &[
            preset("Truncated", &[("top_width", L(10.0)), ("top_depth", L(10.0))]),
            preset("Obelisk", &[("height", L(60.0))]),
            preset("Leaning", &[("top_offset_x", L(10.0))]),
        ],
    ),
    (
        "regular_pyramid",
        &[
            preset("Three sides", &[("sides", N(3))]),
            preset("Eight sides", &[("sides", N(8))]),
            preset("Truncated", &[("top_diameter", L(10.0))]),
        ],
    ),
    ("tetrahedron", SOLID_SIZES),
    ("octahedron", SOLID_SIZES),
    ("dodecahedron", SOLID_SIZES),
    ("icosahedron", SOLID_SIZES),
    (
        "plate",
        &[
            preset("Rounded corners", &[("corner_radius", L(4.0))]),
            preset("Thin sheet", &[("width", L(100.0)), ("depth", L(100.0)), ("thickness", L(1.0))]),
            preset(
                "Credit card",
                &[("width", L(85.6)), ("depth", L(53.98)), ("thickness", L(0.8)), ("corner_radius", L(3.18))],
            ),
        ],
    ),
    (
        "disc",
        &[
            preset("Coaster", &[("diameter_x", L(90.0)), ("diameter_y", L(90.0)), ("thickness", L(4.0))]),
            preset("Half disc", &[("sweep", A(180.0))]),
            preset("Quarter disc", &[("sweep", A(90.0))]),
        ],
    ),
    ("ring", WASHERS),
    (
        "slot",
        &[
            preset("Rounded edges", &[("edge_rounding", L(1.0))]),
            preset("Frame", &[("wall", L(2.0))]),
            preset("Long", &[("length", L(80.0))]),
        ],
    ),
];

const SOLID_SIZES: &[ShapePreset] = &[
    preset("Small", &[("size", L(10.0))]),
    preset("Large", &[("size", L(50.0))]),
    preset("20 mm edges", &[("size_mode", C(1))]),
];

/// Flat washers after ISO 7089, given by their hole.
const WASHERS: &[ShapePreset] = &[
    preset(
        "M3 washer",
        &[("outer_diameter", L(7.0)), ("wall_mode", C(1)), ("inner_diameter", L(3.2)), ("thickness", L(0.5))],
    ),
    preset(
        "M4 washer",
        &[("outer_diameter", L(9.0)), ("wall_mode", C(1)), ("inner_diameter", L(4.3)), ("thickness", L(0.8))],
    ),
    preset(
        "M5 washer",
        &[("outer_diameter", L(10.0)), ("wall_mode", C(1)), ("inner_diameter", L(5.3)), ("thickness", L(1.0))],
    ),
    preset(
        "M6 washer",
        &[("outer_diameter", L(12.0)), ("wall_mode", C(1)), ("inner_diameter", L(6.4)), ("thickness", L(1.6))],
    ),
    preset(
        "M8 washer",
        &[("outer_diameter", L(16.0)), ("wall_mode", C(1)), ("inner_diameter", L(8.4)), ("thickness", L(1.6))],
    ),
    preset("Half ring", &[("sweep", A(180.0))]),
];
