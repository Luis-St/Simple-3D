//! The glyphs of the modelling tools added after the first set (issues 73, 74, 88, 122), and the
//! pencil that changes a list entry (issue 125).

use super::*;

pub(super) fn paint(pen: &Pen<'_>, glyph: Glyph) {
    match glyph {
        // A slab with its top face lifted along the arrow.
        Glyph::PushPull => {
            pen.closed(&[(0.10, 0.66), (0.50, 0.50), (0.90, 0.66), (0.50, 0.82)]);
            pen.line(&[(0.10, 0.66), (0.10, 0.76), (0.50, 0.92), (0.90, 0.76), (0.90, 0.66)]);
            pen.line(&[(0.50, 0.82), (0.50, 0.92)]);
            pen.arrow((0.50, 0.62), (0.50, 0.08));
        }
        // A brush whose tip rests on the bump it raised in a surface.
        Glyph::Brush => {
            let bump: Vec<(f32, f32)> = (0..=24)
                .map(|i| {
                    let x = 0.04 + 0.92 * i as f32 / 24.0;
                    let t = (x - 0.34) / 0.16;
                    (x, 0.90 - 0.18 * (-t * t).exp())
                })
                .collect();
            pen.line(&bump);
            // Along the brush from its tip, and across it.
            let at = |along: f32, across: f32| {
                let k = std::f32::consts::FRAC_1_SQRT_2;
                let (d, n) = ((k, -k), (k, k));
                (0.34 + along * d.0 + across * n.0, 0.66 + along * d.1 + across * n.1)
            };
            pen.closed(&[at(0.0, 0.0), at(0.16, 0.09), at(0.24, 0.09), at(0.24, -0.09), at(0.16, -0.09)]);
            pen.closed(&[at(0.24, 0.09), at(0.34, 0.09), at(0.34, -0.09), at(0.24, -0.09)]);
            pen.closed(&[at(0.34, 0.05), at(0.72, 0.05), at(0.72, -0.05), at(0.34, -0.05)]);
        }
        // A square with its top right corner rounded off.
        Glyph::Round => {
            pen.line(&[(0.48, 0.14), (0.14, 0.14), (0.14, 0.86), (0.86, 0.86), (0.86, 0.52)]);
            pen.ellipse(0.48, 0.52, 0.38, 0.38, -TAU * 0.25, 0.0);
        }
        // An L-shaped outline and the lines it was swept along.
        Glyph::Extrusion => {
            let front = [(0.10, 0.40), (0.30, 0.40), (0.30, 0.70), (0.62, 0.70), (0.62, 0.90), (0.10, 0.90)];
            pen.closed(&front);
            let (dx, dy) = (0.26, -0.26);
            for &(x, y) in &front[..4] {
                pen.line(&[(x, y), (x + dx, y + dy)]);
            }
            pen.line(&[(0.10 + dx, 0.40 + dy), (0.30 + dx, 0.40 + dy), (0.30 + dx, 0.70 + dy)]);
            pen.line(&[(0.30 + dx, 0.70 + dy), (0.62 + dx, 0.70 + dy), (0.62 + dx, 0.90 + dy), (0.62, 0.90)]);
        }
        // A flag shape and its mirror image either side of a dashed line.
        Glyph::Mirror => {
            for i in 0..4 {
                let y = 0.08 + i as f32 * 0.23;
                pen.line(&[(0.50, y), (0.50, y + 0.13)]);
            }
            pen.closed(&[(0.40, 0.22), (0.40, 0.80), (0.08, 0.80)]);
            pen.closed(&[(0.60, 0.22), (0.60, 0.80), (0.92, 0.80)]);
        }
        // A pencil lying from bottom left to top right, its point at the bottom.
        Glyph::Edit => {
            pen.closed(&[(0.70, 0.10), (0.90, 0.30), (0.34, 0.86), (0.14, 0.66)]);
            pen.line(&[(0.14, 0.66), (0.10, 0.90), (0.34, 0.86)]);
            pen.line(&[(0.58, 0.22), (0.78, 0.42)]);
        }
        // A profile of three lines and an arc, its corners marked as the points it is drawn from.
        Glyph::Sketch => {
            pen.line(&[(0.40, 0.86), (0.14, 0.86), (0.14, 0.14), (0.40, 0.14)]);
            pen.ellipse(0.40, 0.50, 0.46, 0.36, -TAU * 0.25, TAU * 0.25);
            for (x, y) in [(0.14, 0.86), (0.14, 0.14), (0.40, 0.14), (0.40, 0.86)] {
                pen.disc(x, y, 0.06, pen.colour);
            }
        }
        // The same profile lifted into a slab.
        Glyph::SketchSolid => {
            pen.line(&[(0.30, 0.90), (0.10, 0.90), (0.10, 0.40), (0.30, 0.40)]);
            pen.ellipse(0.30, 0.65, 0.30, 0.25, -TAU * 0.25, TAU * 0.25);
            let (dx, dy) = (0.26, -0.26);
            pen.line(&[(0.10, 0.40), (0.10 + dx, 0.40 + dy), (0.30 + dx, 0.40 + dy)]);
            pen.ellipse(0.30 + dx, 0.65 + dy, 0.30, 0.25, -TAU * 0.25, 0.0);
            pen.line(&[(0.60, 0.65), (0.60 + dx, 0.65 + dy)]);
        }
        _ => {}
    }
}
