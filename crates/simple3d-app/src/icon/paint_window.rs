//! The glyphs of the window group: recent files, the document tabs and the panels.

use super::*;

pub(super) fn paint(pen: &Pen<'_>, glyph: Glyph) -> bool {
    match glyph {
        // A page with a clock over its lower corner.
        Glyph::OpenRecent => {
            pen.line(&[(0.52, 0.90), (0.12, 0.90), (0.12, 0.08), (0.54, 0.08), (0.74, 0.28), (0.74, 0.44)]);
            pen.line(&[(0.54, 0.08), (0.54, 0.28), (0.74, 0.28)]);
            pen.circle(0.70, 0.70, 0.22);
            pen.line(&[(0.70, 0.58), (0.70, 0.70), (0.80, 0.76)]);
        }
        Glyph::CloseTab => {
            tab(pen, 0.10, 0.90);
            cross(pen, 0.50, 0.62, 0.14);
        }
        Glyph::PreviousTab => {
            tab(pen, 0.10, 0.90);
            pen.arrow((0.72, 0.62), (0.28, 0.62));
        }
        Glyph::NextTab => {
            tab(pen, 0.10, 0.90);
            pen.arrow((0.28, 0.62), (0.72, 0.62));
        }
        // A window with a side pane on each side, the left one rolled up to its title.
        Glyph::Panels => {
            window(pen);
            pen.line(&[(0.34, 0.30), (0.34, 0.86)]);
            pen.line(&[(0.66, 0.30), (0.66, 0.86)]);
            pen.line(&[(0.06, 0.46), (0.34, 0.46)]);
        }
        _ => return false,
    }
    true
}

/// A document tab: a raised label over a page, from `left` to `right`.
fn tab(pen: &Pen<'_>, left: f32, right: f32) {
    pen.line(&[(left, 0.90), (left, 0.14), (0.52, 0.14), (0.52, 0.32), (right, 0.32), (right, 0.90), (left, 0.90)]);
}

/// A window outline with its title bar.
fn window(pen: &Pen<'_>) {
    pen.closed(&[(0.06, 0.14), (0.94, 0.14), (0.94, 0.86), (0.06, 0.86)]);
    pen.line(&[(0.06, 0.30), (0.94, 0.30)]);
}

/// An x centred at (x, y), `r` to each side.
fn cross(pen: &Pen<'_>, x: f32, y: f32, r: f32) {
    pen.line(&[(x - r, y - r), (x + r, y + r)]);
    pen.line(&[(x - r, y + r), (x + r, y - r)]);
}
