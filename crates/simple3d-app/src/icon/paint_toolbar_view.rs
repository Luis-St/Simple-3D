//! The ribbon's glyphs for views, display toggles, the layout and the modelling commands that had
//! only a menu entry (issue 78).

use super::paint_sketch::dashed;
use super::*;

/// The cube's corners: the top diamond, then the same corners a cube's height lower. Corner 4
/// (under the top's far corner) is the hidden one; the diamond is flatter than isometric so that
/// corner does not land on the top's near corner and its dashed edges stay apart.
pub(super) const CUBE: [(f32, f32); 8] =
    [(0.50, 0.08), (0.90, 0.26), (0.50, 0.44), (0.10, 0.26), (0.50, 0.56), (0.90, 0.74), (0.50, 0.92), (0.10, 0.74)];

/// Draw `glyph` if it is one of these; whether it was.
pub(super) fn paint(pen: &Pen<'_>, glyph: Glyph) -> bool {
    match glyph {
        // A small box above a slab, with the arrow it drops along.
        Glyph::OntoFace => {
            pen.closed(&[(0.06, 0.74), (0.50, 0.58), (0.94, 0.74), (0.50, 0.90)]);
            pen.closed(&[(0.36, 0.10), (0.64, 0.10), (0.64, 0.36), (0.36, 0.36)]);
            pen.arrow((0.50, 0.40), (0.50, 0.68));
        }
        // A box with a dashed cut through it and its halves drawn apart.
        Glyph::CutOnFace => {
            pen.line(&[(0.40, 0.20), (0.10, 0.20), (0.10, 0.80), (0.40, 0.80)]);
            pen.line(&[(0.60, 0.20), (0.90, 0.20), (0.90, 0.80), (0.60, 0.80)]);
            dashed(pen, (0.50, 0.04), (0.50, 0.96), 4);
        }
        // A slab seen from above with a hole in it, and the way it is drilled.
        Glyph::Hole => {
            pen.closed(&[(0.04, 0.66), (0.50, 0.42), (0.96, 0.66), (0.50, 0.92)]);
            pen.ellipse(0.50, 0.67, 0.17, 0.09, 0.0, TAU);
            pen.arrow((0.50, 0.06), (0.50, 0.58));
        }
        Glyph::More => {
            for x in [0.20, 0.50, 0.80] {
                pen.disc(x, 0.50, 0.08, pen.colour);
            }
        }
        // Two halves with arrows pushing them back together.
        Glyph::Rejoin => {
            pen.closed(&[(0.08, 0.40), (0.36, 0.40), (0.36, 0.92), (0.08, 0.92)]);
            pen.closed(&[(0.64, 0.40), (0.92, 0.40), (0.92, 0.92), (0.64, 0.92)]);
            pen.arrow((0.10, 0.18), (0.46, 0.18));
            pen.arrow((0.90, 0.18), (0.54, 0.18));
        }
        // A coarse polygon fanned from its centre: a mesh of few facets.
        Glyph::Simplify => {
            let corners: Vec<(f32, f32)> = (0..6)
                .map(|i| {
                    let a = TAU * (i as f32 / 6.0) - TAU * 0.25;
                    (0.50 + 0.42 * a.cos(), 0.50 + 0.42 * a.sin())
                })
                .collect();
            pen.closed(&corners);
            for corner in corners.iter().step_by(2) {
                pen.line(&[(0.50, 0.50), *corner]);
            }
        }
        // A wave over the surface it moves.
        Glyph::MeshFunction => {
            let wave: Vec<(f32, f32)> = (0..=24)
                .map(|i| {
                    let x = 0.08 + 0.84 * i as f32 / 24.0;
                    (x, 0.42 - 0.18 * ((x - 0.08) / 0.84 * TAU * 1.5).sin())
                })
                .collect();
            pen.line(&wave);
            pen.line(&[(0.08, 0.84), (0.92, 0.84)]);
        }
        // A mesh triangle turned into a box.
        Glyph::Reassemble => {
            pen.closed(&[(0.06, 0.06), (0.46, 0.06), (0.46, 0.46), (0.06, 0.46)]);
            pen.line(&[(0.06, 0.46), (0.46, 0.06)]);
            pen.line(&[(0.06, 0.26), (0.26, 0.06)]);
            pen.line(&[(0.26, 0.46), (0.46, 0.26)]);
            pen.arrow((0.40, 0.52), (0.58, 0.70));
            pen.closed(&[(0.54, 0.54), (0.94, 0.54), (0.94, 0.94), (0.54, 0.94)]);
        }
        // A tilted plane with its grid.
        Glyph::Workplane => {
            let (a, b, c, d) = ((0.04, 0.68), (0.36, 0.22), (0.96, 0.32), (0.64, 0.78));
            pen.closed(&[a, b, c, d]);
            for t in [1.0 / 3.0, 2.0 / 3.0] {
                pen.line(&[lerp(a, b, t), lerp(d, c, t)]);
                pen.line(&[lerp(a, d, t), lerp(b, c, t)]);
            }
        }
        // Corner brackets around everything, or around a filled selection.
        Glyph::FrameAll | Glyph::FrameSelection => {
            brackets(pen);
            if glyph == Glyph::FrameAll {
                pen.closed(&[(0.32, 0.36), (0.50, 0.28), (0.68, 0.36), (0.68, 0.62), (0.50, 0.72), (0.32, 0.62)]);
            } else {
                pen.filled(&[(0.38, 0.38), (0.62, 0.38), (0.62, 0.62), (0.38, 0.62)], pen.colour);
            }
        }
        Glyph::ViewTop => cube(pen, Some([0, 1, 2, 3]), false),
        Glyph::ViewFront => cube(pen, Some([3, 2, 6, 7]), false),
        Glyph::ViewRight => cube(pen, Some([2, 1, 5, 6]), false),
        Glyph::ViewBottom => cube(pen, Some([7, 4, 5, 6]), true),
        Glyph::ViewBack => cube(pen, Some([0, 1, 5, 4]), true),
        Glyph::ViewLeft => cube(pen, Some([3, 0, 4, 7]), true),
        Glyph::ViewIsometric => cube(pen, None, false),
        // The axis triad, the named axis drawn out with its letter large beside it.
        Glyph::AxisX | Glyph::AxisY | Glyph::AxisZ => {
            let origin = (0.14, 0.86);
            let ends = [(0.92, 0.86), (0.56, 0.48), (0.14, 0.08)];
            let index = match glyph {
                Glyph::AxisX => 0,
                Glyph::AxisY => 1,
                _ => 2,
            };
            let faint = Pen { stroke: egui::Stroke::new(pen.stroke.width, pen.colour.gamma_multiply(0.35)), ..*pen };
            for (i, end) in ends.iter().enumerate() {
                if i != index {
                    faint.line(&[origin, *end]);
                }
            }
            pen.arrow(origin, ends[index]);
            let name = ["X", "Y", "Z"][index];
            let at = [(0.78, 0.60), (0.82, 0.30), (0.48, 0.22)][index];
            let size = pen.square.width() * 0.50;
            pen.painter.text(
                pen.at(at.0, at.1),
                egui::Align2::CENTER_CENTER,
                name,
                egui::FontId::proportional(size),
                pen.colour,
            );
        }
        // A box in its dashed bounding frame.
        Glyph::BoundingBox => {
            let frame = [(0.06, 0.06), (0.94, 0.06), (0.94, 0.94), (0.06, 0.94)];
            for i in 0..4 {
                dashed(pen, frame[i], frame[(i + 1) % 4], 4);
            }
            pen.closed(&[(0.22, 0.36), (0.50, 0.22), (0.78, 0.36), (0.78, 0.64), (0.50, 0.78), (0.22, 0.64)]);
        }
        // A window with a dock down either side.
        Glyph::Docks => {
            pen.closed(&[(0.06, 0.14), (0.94, 0.14), (0.94, 0.86), (0.06, 0.86)]);
            pen.line(&[(0.30, 0.14), (0.30, 0.86)]);
            pen.line(&[(0.70, 0.14), (0.70, 0.86)]);
        }
        // The same window with a turning arrow in its middle: back to the first layout.
        Glyph::ResetLayout => {
            pen.closed(&[(0.06, 0.14), (0.94, 0.14), (0.94, 0.86), (0.06, 0.86)]);
            pen.ellipse(0.50, 0.52, 0.20, 0.20, TAU * 0.05, TAU * 0.80);
            pen.arrow((0.70, 0.44), (0.66, 0.32));
        }
        _ => return false,
    }
    true
}

fn lerp(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// The four corner brackets of a framing view.
fn brackets(pen: &Pen<'_>) {
    let (a, b, l) = (0.08, 0.92, 0.24);
    pen.line(&[(a, a + l), (a, a), (a + l, a)]);
    pen.line(&[(b - l, a), (b, a), (b, a + l)]);
    pen.line(&[(b, b - l), (b, b), (b - l, b)]);
    pen.line(&[(a + l, b), (a, b), (a, b - l)]);
}

/// The view cube with the face a view looks at shaded; a hidden face also shows its hidden edges.
fn cube(pen: &Pen<'_>, face: Option<[usize; 4]>, hidden: bool) {
    let c = CUBE;
    if let Some(face) = face {
        let shade = pen.colour.gamma_multiply(if hidden { 0.32 } else { 0.70 });
        pen.filled(&face.map(|i| c[i]), shade);
    }
    pen.closed(&[c[0], c[1], c[5], c[6], c[7], c[3]]);
    pen.line(&[c[3], c[2], c[1]]);
    pen.line(&[c[2], c[6]]);
    if hidden {
        for to in [c[0], c[5], c[7]] {
            dashed(pen, c[4], to, 2);
        }
    }
}
