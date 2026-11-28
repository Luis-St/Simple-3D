//! The display-mode glyphs and the section view: how the model is drawn, shown on the same cube
//! the view glyphs turn, so shaded, shaded with edges and wireframe differ at a glance.

use super::paint_sketch::dashed;
use super::paint_toolbar_view::CUBE;
use super::*;

/// The cube's three visible faces: top, left, right.
const FACES: [[usize; 4]; 3] = [[0, 1, 2, 3], [3, 2, 6, 7], [2, 1, 5, 6]];

/// Draw `glyph` if it is one of these; whether it was.
pub(super) fn paint(pen: &Pen<'_>, glyph: Glyph) -> bool {
    match glyph {
        // Faces lit from above, no lines.
        Glyph::Shaded => faces(pen, [1.0, 0.62, 0.36]),
        // The same faces, dimmer, under their edges.
        Glyph::ShadedEdges => {
            faces(pen, [0.50, 0.30, 0.16]);
            edges(pen);
        }
        // Edges only, the hidden ones dashed.
        Glyph::Wireframe => {
            edges(pen);
            let c = CUBE;
            for to in [c[0], c[5], c[7]] {
                dashed(pen, c[4], to, 2);
            }
        }
        Glyph::Grid => {
            for t in [1.0 / 3.0, 2.0 / 3.0] {
                let at = 0.10 + t * 0.80;
                pen.line(&[(0.10, at), (0.90, at)]);
                pen.line(&[(at, 0.10), (at, 0.90)]);
            }
            pen.closed(&[(0.10, 0.10), (0.90, 0.10), (0.90, 0.90), (0.10, 0.90)]);
        }
        // A block cut by a plane: the kept half solid and hatched where it is cut, the other dashed.
        Glyph::Section => {
            pen.line(&[(0.50, 0.16), (0.12, 0.16), (0.12, 0.84), (0.50, 0.84)]);
            for (a, b) in [((0.50, 0.16), (0.88, 0.16)), ((0.88, 0.16), (0.88, 0.84)), ((0.88, 0.84), (0.50, 0.84))] {
                dashed(pen, a, b, 2);
            }
            pen.line(&[(0.50, 0.04), (0.50, 0.96)]);
            for (a, b) in [((0.12, 0.44), (0.40, 0.16)), ((0.12, 0.74), (0.50, 0.36)), ((0.28, 0.84), (0.50, 0.62))] {
                pen.line(&[a, b]);
            }
        }
        _ => return false,
    }
    true
}

/// The visible faces filled, each at its share of the pen's colour.
fn faces(pen: &Pen<'_>, shades: [f32; 3]) {
    for (face, shade) in FACES.iter().zip(shades) {
        pen.filled(&face.map(|i| CUBE[i]), pen.colour.gamma_multiply(shade));
    }
}

/// The cube's visible edges.
fn edges(pen: &Pen<'_>) {
    let c = CUBE;
    pen.closed(&[c[0], c[1], c[5], c[6], c[7], c[3]]);
    pen.line(&[c[3], c[2], c[1]]);
    pen.line(&[c[2], c[6]]);
}
