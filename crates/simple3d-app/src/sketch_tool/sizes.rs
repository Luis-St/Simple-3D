//! The sizes a drawing gesture's next click sets, so they can be typed rather than pointed at: which
//! ones there are after the clicks so far, what they are at a place, and where the click goes for
//! given ones.

use super::shapes::{angle_of, ccw, gap, on_circle};
use super::*;
use simple3d_sketch::{ConstraintKind, Shape};

/// Shorter than this, in millimetres, is nothing.
const TINY: f64 = 1e-9;

/// A size's name, and whether it is an angle in degrees rather than a length in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Size {
    pub label: &'static str,
    pub angle: bool,
}

/// What the next click sets. A `scale` is how far the click lies per millimetre of the size shown: a
/// half where the size runs to both sides of what is clicked from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Plan {
    /// How far from a place, and for what has a direction, which way.
    Polar { from: [f64; 2], label: &'static str, scale: f64, turned: bool },
    /// How far across and up from a place.
    Box { from: [f64; 2], scale: f64 },
    /// How far to the side of the line through two places.
    Across { a: [f64; 2], b: [f64; 2], label: &'static str, scale: f64 },
    /// How far round a centre from a start, counter-clockwise.
    Sweep { centre: [f64; 2], start: [f64; 2] },
    /// How wide a band along a circle is.
    Ring { centre: [f64; 2], radius: f64 },
}

/// A typed length to be held by a dimension on what the gesture adds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hold {
    Between([f64; 2], [f64; 2], f64),
    Radius([f64; 2], f64),
    Diameter([f64; 2], f64),
}

fn polar(from: [f64; 2], label: &'static str) -> Plan {
    Plan::Polar { from, label, scale: 1.0, turned: true }
}

/// What `draw`'s next click sets after `clicks`; `None` when it is not a size, as for the first
/// click and the third point of a circle.
pub(crate) fn plan(draw: Draw, clicks: &[Click]) -> Option<Plan> {
    let last = clicks.last()?.at;
    let first = clicks[0].at;
    Some(match (draw, clicks.len()) {
        (Draw::Line | Draw::TangentArc | Draw::Spline | Draw::Bspline, _) => polar(last, "Length"),
        (Draw::CentreLine, 1) => Plan::Polar { from: first, label: "Length", scale: 0.5, turned: true },
        (Draw::ThreePointRectangle | Draw::Slot | Draw::OverallSlot | Draw::ThreePointArc, 1) => polar(first, "Length"),
        (Draw::ThreePointCircle, 1) => polar(first, "Length"),
        (Draw::Circle, 1) => Plan::Polar { from: first, label: "Radius", scale: 1.0, turned: false },
        (Draw::Arc | Draw::ArcSlot | Draw::Polygon, 1) => polar(first, "Radius"),
        (Draw::CircumscribedPolygon, 1) => polar(first, "Inner radius"),
        (Draw::TwoPointCircle, 1) => polar(first, "Diameter"),
        (Draw::Ellipse | Draw::EllipseArc, 1) => polar(first, "Long radius"),
        (Draw::Rectangle | Draw::RoundedRectangle, 1) => Plan::Box { from: first, scale: 1.0 },
        (Draw::CenterRectangle, 1) => Plan::Box { from: first, scale: 0.5 },
        (Draw::ThreePointRectangle, 2) => Plan::Across { a: first, b: last, label: "Width", scale: 1.0 },
        (Draw::Slot | Draw::OverallSlot, 2) => Plan::Across { a: first, b: last, label: "Width", scale: 0.5 },
        (Draw::Ellipse, 2) => Plan::Across { a: first, b: last, label: "Short radius", scale: 1.0 },
        (Draw::Arc | Draw::ArcSlot, 2) => Plan::Sweep { centre: first, start: last },
        (Draw::ArcSlot, 3) => Plan::Ring { centre: first, radius: gap(first, clicks[1].at) },
        _ => return None,
    })
}

/// The unit direction from `a` to `b`, along X when they meet.
fn direction(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let length = gap(a, b);
    if length < TINY {
        return [1.0, 0.0];
    }
    [(b[0] - a[0]) / length, (b[1] - a[1]) / length]
}

/// The side `v` is on, the positive one when it is on neither.
fn side(v: f64) -> f64 {
    if v < 0.0 {
        -1.0
    } else {
        1.0
    }
}

/// How far `at` lies along the line from `a` to `b`, and to the left of it.
fn beside(a: [f64; 2], b: [f64; 2], at: [f64; 2]) -> (f64, f64) {
    let (d, v) = (direction(a, b), [at[0] - a[0], at[1] - a[1]]);
    (v[0] * d[0] + v[1] * d[1], v[1] * d[0] - v[0] * d[1])
}

impl Plan {
    /// The sizes, in the order they are typed.
    pub(crate) fn sizes(&self) -> Vec<Size> {
        let length = |label| Size { label, angle: false };
        let angle = |label| Size { label, angle: true };
        match *self {
            Plan::Polar { label, turned: false, .. } | Plan::Across { label, .. } => vec![length(label)],
            Plan::Polar { label, .. } => vec![length(label), angle("Angle")],
            Plan::Box { .. } => vec![length("Width"), length("Height")],
            Plan::Sweep { .. } => vec![angle("Sweep")],
            Plan::Ring { .. } => vec![length("Width")],
        }
    }

    /// The sizes a click at `at` gives; the second is unused where there is only one.
    pub(crate) fn measure(&self, at: [f64; 2]) -> [f64; 2] {
        match *self {
            Plan::Polar { from, scale, .. } => {
                [gap(from, at) / scale, angle_of(from, at).to_degrees().rem_euclid(360.0)]
            }
            Plan::Box { from, scale } => [(at[0] - from[0]).abs() / scale, (at[1] - from[1]).abs() / scale],
            Plan::Across { a, b, scale, .. } => [beside(a, b, at).1.abs() / scale, 0.0],
            Plan::Sweep { centre, start } => [ccw(angle_of(centre, start), angle_of(centre, at)).to_degrees(), 0.0],
            Plan::Ring { centre, radius } => [(gap(centre, at) - radius).abs() * 2.0, 0.0],
        }
    }

    /// Where the click goes for the `typed` sizes, the others and the side it is on taken from
    /// `at`. A negative length goes to the other side.
    pub(crate) fn place(&self, at: [f64; 2], typed: [Option<f64>; 2]) -> [f64; 2] {
        match *self {
            Plan::Polar { from, scale, .. } => {
                let length = typed[0].map_or(gap(from, at), |v| v * scale);
                let d = match typed[1] {
                    Some(angle) => compass(angle),
                    None => direction(from, at),
                };
                [from[0] + d[0] * length, from[1] + d[1] * length]
            }
            Plan::Box { from, scale } => [0, 1].map(|k| {
                let out = at[k] - from[k];
                from[k] + typed[k].map_or(out, |v| side(out) * v * scale)
            }),
            Plan::Across { a, b, scale, .. } => {
                let (along, out) = beside(a, b, at);
                let out = typed[0].map_or(out, |v| side(out) * v * scale);
                let d = direction(a, b);
                [a[0] + d[0] * along - d[1] * out, a[1] + d[1] * along + d[0] * out]
            }
            Plan::Sweep { centre, start } => match typed[0] {
                Some(sweep) => on_circle(centre, gap(centre, start), angle_of(centre, start) + sweep.to_radians()),
                None => at,
            },
            Plan::Ring { centre, radius } => match typed[0] {
                Some(width) => on_circle(centre, radius + width.abs() / 2.0, angle_of(centre, at)),
                None => at,
            },
        }
    }

    /// The dimensions that hold the `typed` lengths of `draw` clicked at `at`, for those a dimension
    /// can measure on what the tool adds.
    pub(crate) fn holds(&self, draw: Draw, at: [f64; 2], typed: [Option<f64>; 2]) -> Vec<Hold> {
        let Some(length) = typed[0].map(f64::abs).or(matches!(self, Plan::Box { .. }).then_some(0.0)) else {
            return Vec::new();
        };
        let opposite = |p: [f64; 2], about: [f64; 2]| [2.0 * about[0] - p[0], 2.0 * about[1] - p[1]];
        match (*self, draw) {
            // A spline's points are joined by a bend, and these tools' clicks leave no points behind.
            (_, Draw::Spline | Draw::Bspline | Draw::OverallSlot | Draw::CircumscribedPolygon) => Vec::new(),
            (Plan::Polar { from, .. }, Draw::CentreLine) => vec![Hold::Between(opposite(at, from), at, length)],
            (Plan::Polar { from, .. }, Draw::Circle | Draw::Arc | Draw::Polygon) => vec![Hold::Radius(from, length)],
            (Plan::Polar { from, .. }, Draw::TwoPointCircle) => {
                vec![Hold::Diameter([(from[0] + at[0]) / 2.0, (from[1] + at[1]) / 2.0], length)]
            }
            (Plan::Polar { from, .. }, _) => vec![Hold::Between(from, at, length)],
            (Plan::Box { from, .. }, _) => {
                let far = if draw == Draw::CenterRectangle { opposite(at, from) } else { from };
                let sides = [[far[0], at[1]], [at[0], far[1]]];
                (0..2).filter_map(|k| Some(Hold::Between(sides[k], at, typed[k]?.abs()))).collect()
            }
            (Plan::Across { a, b, .. }, Draw::ThreePointRectangle) => {
                let out = beside(a, b, at).1;
                let d = direction(a, b);
                vec![Hold::Between(b, [b[0] - d[1] * out, b[1] + d[0] * out], length)]
            }
            (Plan::Across { a, .. }, Draw::Slot) => vec![Hold::Radius(a, length / 2.0)],
            _ => Vec::new(),
        }
    }
}

/// The unit direction at `angle` degrees, exactly along the axes at the quarter turns.
fn compass(angle: f64) -> [f64; 2] {
    match angle.rem_euclid(360.0) {
        0.0 => [1.0, 0.0],
        90.0 => [0.0, 1.0],
        180.0 => [-1.0, 0.0],
        270.0 => [0.0, -1.0],
        turn => [turn.to_radians().cos(), turn.to_radians().sin()],
    }
}

impl Hold {
    /// The dimension this stands for on the curves newer than `newest`, if it finds what it measures.
    pub(crate) fn kind(self, sketch: &Sketch, newest: CurveId) -> Option<ConstraintKind> {
        let near = |p: [f64; 2], q: [f64; 2]| gap(p, q) < 1e-6;
        let curves = || sketch.curves.iter().filter(|c| c.id > newest);
        let point = |at: [f64; 2]| curves().flat_map(|c| c.shape.points()).find(|&p| near(sketch.at(p), at));
        let round = |centre: [f64; 2], radius: f64| {
            let fits = |shape: &Shape| match *shape {
                Shape::Circle { center, radius: r } => near(sketch.at(center), centre) && (r - radius).abs() < 1e-6,
                Shape::Arc { center, start, .. } => {
                    let c = sketch.at(center);
                    near(c, centre) && (gap(c, sketch.at(start)) - radius).abs() < 1e-6
                }
                _ => false,
            };
            curves().find(|c| fits(&c.shape)).map(|c| c.id)
        };
        Some(match self {
            Hold::Between(p, q, value) => ConstraintKind::Distance { a: point(p)?, b: point(q)?, value },
            Hold::Radius(centre, value) => ConstraintKind::Radius { curve: round(centre, value)?, value },
            Hold::Diameter(centre, value) => ConstraintKind::Diameter { curve: round(centre, value / 2.0)?, value },
        })
    }
}
