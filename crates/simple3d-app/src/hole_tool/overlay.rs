//! The hole a click would drill, drawn on the face under the pointer.

use super::*;
use crate::theme::token;
use crate::view::View;

/// The segments a circle is drawn with.
const SEGMENTS: usize = 40;

/// The hole's width at the surface, the shaft inside it if it has a head, and a line out of the face
/// showing which way it is drilled.
pub(crate) fn draw(app: &App, painter: &egui::Painter, view: &View) {
    let Some(spot) = app.hole_tool.as_ref().and_then(|tool| tool.spot.as_ref()) else { return };
    let hole = &app.settings.last_hole;
    let circle = |diameter: f64, width: f32| {
        let (x, y) = (spot.turn.axis(0), spot.turn.axis(1));
        let points: Vec<egui::Pos2> = (0..SEGMENTS)
            .filter_map(|i| {
                let angle = std::f64::consts::TAU * i as f64 / SEGMENTS as f64;
                let at = spot.at + (x * angle.cos() + y * angle.sin()) * (diameter / 2.0);
                view.project(at).map(|(at, _)| at)
            })
            .collect();
        painter.add(egui::Shape::closed_line(points, egui::Stroke::new(width, token::ACCENT)));
    };
    circle(hole.width(), 2.0);
    if hole.width() > hole.diameter {
        circle(hole.diameter, 1.0);
    }
    let out = spot.at + spot.turn.axis(2) * hole.width();
    if let (Some((from, _)), Some((to, _))) = (view.project(spot.at), view.project(out)) {
        painter.line_segment([from, to], egui::Stroke::new(1.0_f32, token::ACCENT));
        painter.circle_filled(from, 2.0, token::ACCENT);
    }
}
