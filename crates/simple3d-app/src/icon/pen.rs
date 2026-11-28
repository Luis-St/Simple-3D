//! The pen the glyphs are drawn with.

use super::*;
use egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2};

/// Draw `glyph` centred in `rect` in the largest square that fits, undistorted.
pub fn draw(painter: &Painter, rect: Rect, glyph: Glyph, colour: Color32) {
    // Whole pixels for the square and the stroke, so the straight edges can be laid on the pixel grid.
    let ppp = painter.pixels_per_point();
    let side = (rect.width().min(rect.height()) * ppp).round() / ppp;
    let min = (rect.center() - Vec2::splat(side / 2.0)).to_vec2() * ppp;
    let square = Rect::from_min_size((min.round() / ppp).to_pos2(), Vec2::splat(side));
    let width = (side * ppp / 16.0 * 1.5).floor().max(1.0) / ppp;
    let pen = Pen { painter, square, stroke: Stroke::new(width, colour), colour };
    paint(&pen, glyph);
}

pub(crate) struct Pen<'a> {
    pub(super) painter: &'a Painter,
    pub(super) square: Rect,
    pub(super) stroke: Stroke,
    pub(super) colour: Color32,
}

impl Pen<'_> {
    /// Unit coordinates, (0,0) top-left to (1,1) bottom-right, so all glyphs share weight and margin.
    pub(super) fn at(&self, x: f32, y: f32) -> Pos2 {
        self.square.lerp_inside(egui::vec2(x, y))
    }

    pub(super) fn line(&self, points: &[(f32, f32)]) {
        let points = self.crisp(points, false, self.stroke_offset());
        self.painter.add(egui::Shape::line(points, self.stroke));
    }

    pub(super) fn closed(&self, points: &[(f32, f32)]) {
        let points = self.crisp(points, true, self.stroke_offset());
        self.painter.add(egui::Shape::closed_line(points, self.stroke));
    }

    pub(super) fn filled(&self, points: &[(f32, f32)], colour: Color32) {
        let points = self.crisp(points, true, 0.0);
        self.painter.add(egui::Shape::convex_polygon(points, colour, Stroke::NONE));
    }

    pub(super) fn circle(&self, cx: f32, cy: f32, r: f32) {
        let ppp = self.painter.pixels_per_point();
        let offset = self.stroke_offset();
        let centre = self.at(cx, cy).to_vec2() * ppp;
        let centre = ((centre - Vec2::splat(offset)).round() + Vec2::splat(offset)) / ppp;
        let radius = (r * self.square.width() * ppp).round() / ppp;
        self.painter.circle_stroke(centre.to_pos2(), radius, self.stroke);
    }

    pub(super) fn disc(&self, cx: f32, cy: f32, r: f32, colour: Color32) {
        self.painter.circle_filled(self.at(cx, cy), r * self.square.width(), colour);
    }

    /// An ellipse as a polyline, for round solids seen at an angle.
    pub(super) fn ellipse(&self, cx: f32, cy: f32, rx: f32, ry: f32, from: f32, to: f32) {
        let steps = 28;
        let points: Vec<(f32, f32)> = (0..=steps)
            .map(|i| {
                let t = from + (to - from) * i as f32 / steps as f32;
                (cx + rx * t.cos(), cy + ry * t.sin())
            })
            .collect();
        // A curve, so its points stay where they fall rather than kink onto the grid.
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.painter.add(egui::Shape::line(points, self.stroke));
    }

    pub(super) fn arrow(&self, from: (f32, f32), to: (f32, f32)) {
        self.line(&[from, to]);
        let dir = egui::vec2(to.0 - from.0, to.1 - from.1).normalized() * 0.26;
        let side = egui::vec2(-dir.y, dir.x) * 0.62;
        self.filled(
            &[to, (to.0 - dir.x + side.x, to.1 - dir.y + side.y), (to.0 - dir.x - side.x, to.1 - dir.y - side.y)],
            self.colour,
        );
    }
}

impl Pen<'_> {
    /// Where on a pixel a line's centre falls for its edges to meet pixel edges: on a boundary for an
    /// even width, mid-pixel for an odd one.
    fn stroke_offset(&self) -> f32 {
        let pixels = (self.stroke.width * self.painter.pixels_per_point()).round() as i32;
        if pixels % 2 == 1 {
            0.5
        } else {
            0.0
        }
    }

    /// The points in screen space, each horizontal and vertical edge moved onto the pixel grid so it
    /// draws sharp instead of smeared over two pixels. Slanted edges and curves are left alone.
    fn crisp(&self, points: &[(f32, f32)], closed: bool, offset: f32) -> Vec<Pos2> {
        let ppp = self.painter.pixels_per_point();
        let px: Vec<Pos2> = points.iter().map(|&(x, y)| (self.at(x, y).to_vec2() * ppp).to_pos2()).collect();
        let snap = |v: f32| (v - offset).round() + offset;
        let n = px.len();
        let neighbours = |i: usize| {
            let before = if i > 0 {
                Some(i - 1)
            } else if closed {
                Some(n - 1)
            } else {
                None
            };
            let after = if i + 1 < n {
                Some(i + 1)
            } else if closed {
                Some(0)
            } else {
                None
            };
            [before, after].into_iter().flatten().filter(move |&j| j != i)
        };
        (0..n)
            .map(|i| {
                let mut p = px[i];
                if neighbours(i).any(|j| (px[j].x - px[i].x).abs() < 0.01) {
                    p.x = snap(p.x);
                }
                if neighbours(i).any(|j| (px[j].y - px[i].y).abs() < 0.01) {
                    p.y = snap(p.y);
                }
                (p.to_vec2() / ppp).to_pos2()
            })
            .collect()
    }
}
