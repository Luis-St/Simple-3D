//! The ribbon's glyphs for files, history, the clipboard, the palette and the settings (issue 78):
//! commands that had only a menu entry until the toolbar gave every feature an icon.

use super::paint_sketch::dashed;
use super::*;

/// Draw `glyph` if it is one of these; whether it was.
pub(super) fn paint(pen: &Pen<'_>, glyph: Glyph) -> bool {
    match glyph {
        // A page with a folded corner and a plus on it.
        Glyph::New => {
            page(pen);
            plus(pen, 0.46, 0.62, 0.14);
        }
        // A folder, its flap open.
        Glyph::Open => {
            pen.line(&[(0.10, 0.84), (0.10, 0.18), (0.36, 0.18), (0.44, 0.28), (0.80, 0.28), (0.80, 0.42)]);
            pen.closed(&[(0.10, 0.84), (0.24, 0.42), (0.94, 0.42), (0.80, 0.84)]);
        }
        Glyph::Save => floppy(pen, 1.0),
        // The disk, smaller, with a plus: save under a new name.
        Glyph::SaveAs => {
            floppy(pen, 0.74);
            plus(pen, 0.80, 0.80, 0.13);
        }
        // An arrow into a tray, or out of it.
        Glyph::Import => {
            tray(pen);
            pen.arrow((0.50, 0.06), (0.50, 0.60));
        }
        Glyph::Export => {
            tray(pen);
            pen.arrow((0.50, 0.64), (0.50, 0.06));
        }
        // A curved arrow turning back, and its mirror image going on.
        Glyph::Undo => {
            pen.ellipse(0.58, 0.58, 0.28, 0.28, -TAU * 0.25, TAU * 0.25);
            pen.line(&[(0.58, 0.86), (0.30, 0.86)]);
            pen.arrow((0.58, 0.30), (0.08, 0.30));
        }
        Glyph::Redo => {
            pen.ellipse(0.42, 0.58, 0.28, 0.28, TAU * 0.25, TAU * 0.75);
            pen.line(&[(0.42, 0.86), (0.70, 0.86)]);
            pen.arrow((0.42, 0.30), (0.92, 0.30));
        }
        // Two sheets, one over the other.
        Glyph::Copy => {
            pen.line(&[(0.62, 0.30), (0.62, 0.10), (0.10, 0.10), (0.10, 0.62), (0.30, 0.62)]);
            pen.closed(&[(0.34, 0.34), (0.90, 0.34), (0.90, 0.90), (0.34, 0.90)]);
        }
        Glyph::Scissors => {
            pen.circle(0.26, 0.76, 0.14);
            pen.circle(0.74, 0.76, 0.14);
            pen.line(&[(0.34, 0.64), (0.72, 0.08)]);
            pen.line(&[(0.66, 0.64), (0.28, 0.08)]);
        }
        // A clipboard with its clip.
        Glyph::Paste => {
            pen.closed(&[(0.16, 0.18), (0.84, 0.18), (0.84, 0.92), (0.16, 0.92)]);
            pen.closed(&[(0.36, 0.08), (0.64, 0.08), (0.64, 0.26), (0.36, 0.26)]);
            pen.line(&[(0.30, 0.48), (0.70, 0.48)]);
            pen.line(&[(0.30, 0.66), (0.62, 0.66)]);
        }
        // A square and a copy of it beside, with a plus.
        Glyph::Duplicate => {
            pen.closed(&[(0.08, 0.08), (0.52, 0.08), (0.52, 0.52), (0.08, 0.52)]);
            pen.closed(&[(0.40, 0.40), (0.92, 0.40), (0.92, 0.92), (0.40, 0.92)]);
            plus(pen, 0.66, 0.66, 0.12);
        }
        // Three squares, each as far on as the last.
        Glyph::RepeatDuplicate => {
            for i in 0..3 {
                let o = 0.06 + i as f32 * 0.29;
                pen.closed(&[(o, o), (o + 0.30, o), (o + 0.30, o + 0.30), (o, o + 0.30)]);
            }
        }
        // A list with an arrow taking a row up, or down.
        Glyph::MoveUp | Glyph::MoveDown => {
            for y in [0.22, 0.50, 0.78] {
                pen.line(&[(0.10, y), (0.50, y)]);
            }
            if glyph == Glyph::MoveUp {
                pen.arrow((0.76, 0.88), (0.76, 0.10));
            } else {
                pen.arrow((0.76, 0.12), (0.76, 0.90));
            }
        }
        Glyph::MoreShapes => {
            pen.closed(&[(0.08, 0.10), (0.42, 0.10), (0.42, 0.44), (0.08, 0.44)]);
            pen.circle(0.75, 0.27, 0.18);
            pen.closed(&[(0.25, 0.56), (0.44, 0.90), (0.06, 0.90)]);
            plus(pen, 0.75, 0.74, 0.16);
        }
        Glyph::NewComponent => {
            pen.closed(&[(0.08, 0.36), (0.52, 0.36), (0.52, 0.80), (0.08, 0.80)]);
            pen.line(&[(0.30, 0.36), (0.30, 0.12), (0.74, 0.12), (0.74, 0.40)]);
            plus(pen, 0.78, 0.78, 0.14);
        }
        // A box inside a dashed selection frame, with a plus: what is selected goes on the palette.
        Glyph::LibrarySelection => {
            let frame = [(0.06, 0.06), (0.70, 0.06), (0.70, 0.70), (0.06, 0.70)];
            for i in 0..4 {
                dashed(pen, frame[i], frame[(i + 1) % 4], 3);
            }
            pen.closed(&[(0.22, 0.22), (0.54, 0.22), (0.54, 0.54), (0.22, 0.54)]);
            plus(pen, 0.80, 0.80, 0.13);
        }
        // Three boxes stacked, with a plus: the whole project goes on the palette.
        Glyph::LibraryProject => {
            pen.closed(&[(0.08, 0.48), (0.38, 0.48), (0.38, 0.78), (0.08, 0.78)]);
            pen.closed(&[(0.38, 0.48), (0.68, 0.48), (0.68, 0.78), (0.38, 0.78)]);
            pen.closed(&[(0.23, 0.18), (0.53, 0.18), (0.53, 0.48), (0.23, 0.48)]);
            plus(pen, 0.82, 0.24, 0.12);
        }
        // A keyboard: two rows of keys and a space bar.
        Glyph::Keyboard => {
            pen.closed(&[(0.06, 0.24), (0.94, 0.24), (0.94, 0.78), (0.06, 0.78)]);
            for (row, keys) in [(0.38, 4), (0.52, 4)] {
                for i in 0..keys {
                    let x = 0.18 + i as f32 * 0.19;
                    pen.line(&[(x, row), (x + 0.07, row)]);
                }
            }
            pen.line(&[(0.28, 0.66), (0.72, 0.66)]);
        }
        // A horseshoe magnet.
        Glyph::Magnet => {
            pen.ellipse(0.50, 0.50, 0.32, 0.32, 0.0, TAU * 0.5);
            pen.ellipse(0.50, 0.50, 0.12, 0.12, 0.0, TAU * 0.5);
            for x in [0.18, 0.62] {
                pen.closed(&[(x, 0.14), (x + 0.20, 0.14), (x + 0.20, 0.50), (x, 0.50)]);
                pen.line(&[(x, 0.28), (x + 0.20, 0.28)]);
            }
        }
        // A window with a tab sticking out of its top.
        Glyph::OpenTarget => {
            pen.closed(&[(0.08, 0.30), (0.92, 0.30), (0.92, 0.88), (0.08, 0.88)]);
            pen.line(&[(0.08, 0.30), (0.08, 0.12), (0.44, 0.12), (0.44, 0.30)]);
        }
        // A chip with pins on every side.
        Glyph::Engine => {
            pen.closed(&[(0.24, 0.24), (0.76, 0.24), (0.76, 0.76), (0.24, 0.76)]);
            pen.closed(&[(0.40, 0.40), (0.60, 0.40), (0.60, 0.60), (0.40, 0.60)]);
            for t in [0.36, 0.50, 0.64] {
                pen.line(&[(t, 0.24), (t, 0.08)]);
                pen.line(&[(t, 0.76), (t, 0.92)]);
                pen.line(&[(0.24, t), (0.08, t)]);
                pen.line(&[(0.76, t), (0.92, t)]);
            }
        }
        // A ball with its motion lines behind it, cut short.
        Glyph::ReduceMotion => {
            pen.circle(0.70, 0.50, 0.22);
            pen.line(&[(0.06, 0.34), (0.38, 0.34)]);
            pen.line(&[(0.16, 0.50), (0.40, 0.50)]);
            pen.line(&[(0.06, 0.66), (0.38, 0.66)]);
        }
        // An i in a circle.
        Glyph::About => {
            pen.circle(0.50, 0.50, 0.42);
            pen.disc(0.50, 0.30, 0.06, pen.colour);
            pen.line(&[(0.50, 0.44), (0.50, 0.74)]);
        }
        _ => return false,
    }
    true
}

/// A plus centred at (x, y), `r` to each side.
pub(super) fn plus(pen: &Pen<'_>, x: f32, y: f32, r: f32) {
    pen.line(&[(x - r, y), (x + r, y)]);
    pen.line(&[(x, y - r), (x, y + r)]);
}

/// A page with its top right corner folded.
fn page(pen: &Pen<'_>) {
    pen.closed(&[(0.16, 0.06), (0.62, 0.06), (0.84, 0.28), (0.84, 0.94), (0.16, 0.94)]);
    pen.line(&[(0.62, 0.06), (0.62, 0.28), (0.84, 0.28)]);
}

/// A floppy disk scaled from the top left corner by `k`.
fn floppy(pen: &Pen<'_>, k: f32) {
    let s = |x: f32, y: f32| (0.08 + (x - 0.08) * k, 0.08 + (y - 0.08) * k);
    pen.closed(&[s(0.08, 0.08), s(0.76, 0.08), s(0.92, 0.24), s(0.92, 0.92), s(0.08, 0.92)]);
    pen.closed(&[s(0.28, 0.08), s(0.66, 0.08), s(0.66, 0.32), s(0.28, 0.32)]);
    pen.closed(&[s(0.24, 0.56), s(0.76, 0.56), s(0.76, 0.92), s(0.24, 0.92)]);
}

/// An open tray along the bottom.
fn tray(pen: &Pen<'_>) {
    pen.line(&[(0.10, 0.60), (0.10, 0.90), (0.90, 0.90), (0.90, 0.60)]);
}
