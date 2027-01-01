//! The boxes beside the pointer that show a gesture's sizes and take the ones typed.

use super::sizes::Plan;
use super::*;
use crate::theme::token;
use simple3d_core::unit::{format_angle, format_length};

/// Where the row of boxes starts from the pointer, clear of it.
const FROM_POINTER: egui::Vec2 = egui::vec2(16.0, 14.0);
/// The gap between two boxes, and the margin inside one.
const BETWEEN: f32 = 4.0;
const PAD: egui::Vec2 = egui::vec2(5.0, 3.0);

/// A box for each of `plan`'s sizes: what is typed, else what a click at `at` gives. The one being
/// typed into is framed and has the caret; one that cannot be read is red.
pub(crate) fn draw(tool: &SketchTool, painter: &egui::Painter, plan: &Plan, at: [f64; 2], cursor: egui::Pos2) {
    let entry = &tool.entry;
    let shown = plan.measure(at);
    let small = egui::FontId::proportional(crate::theme::font::SMALL);
    let figures = egui::FontId::monospace(11.0);
    let boxes: Vec<_> = plan
        .sizes()
        .into_iter()
        .enumerate()
        .map(|(k, size)| {
            let typed = entry.open && !entry.typed[k].is_empty();
            let active = entry.open && entry.active == k;
            let wrong = typed && super::size_entry::parse(&entry.typed[k], size, tool.unit).is_none();
            let mut text = match (typed, size.angle) {
                (true, _) => entry.typed[k].clone(),
                (false, true) => format!("{}\u{00B0}", format_angle(shown[k])),
                (false, false) => format!("{} {}", format_length(shown[k], tool.unit), tool.unit.suffix()),
            };
            if active && typed {
                text.push('|');
            }
            let colour = match (wrong, typed) {
                (true, _) => token::DANGER,
                (_, true) => token::TEXT_HI,
                _ => token::ACCENT,
            };
            let label = painter.layout_no_wrap(size.label.to_string(), small.clone(), token::TEXT_LO);
            let value = painter.layout_no_wrap(text, figures.clone(), colour);
            let frame = match (wrong, active) {
                (true, _) => token::DANGER,
                (_, true) => token::ACCENT,
                _ => token::TEXT_LO.gamma_multiply(0.4),
            };
            (label, value, frame)
        })
        .collect();
    let size = |label: &egui::Galley, value: &egui::Galley| {
        egui::vec2(label.size().x + 5.0 + value.size().x, label.size().y.max(value.size().y)) + PAD * 2.0
    };
    let width: f32 = boxes.iter().map(|(l, v, _)| size(l, v).x + BETWEEN).sum::<f32>() - BETWEEN;
    let height = boxes.iter().map(|(l, v, _)| size(l, v).y).fold(0.0, f32::max);
    // Kept inside the viewport, so what is typed near its edge can still be read.
    let room = painter.clip_rect().shrink(4.0);
    let mut corner = cursor + FROM_POINTER;
    corner.x = corner.x.min(room.right() - width).max(room.left());
    corner.y = corner.y.min(room.bottom() - height).max(room.top());
    for (label, value, frame) in boxes {
        let rect = egui::Rect::from_min_size(corner, egui::vec2(size(&label, &value).x, height));
        painter.rect_filled(rect, 3.0, token::SURFACE_1.gamma_multiply(0.92));
        painter.rect_stroke(rect, 3.0, egui::Stroke::new(1.0_f32, frame), egui::StrokeKind::Inside);
        let middle = |galley: &egui::Galley| rect.center().y - galley.size().y / 2.0;
        let (left, right) = (rect.left() + PAD.x, rect.left() + PAD.x + label.size().x + 5.0);
        painter.galley(egui::pos2(left, middle(&label)), label.clone(), token::TEXT_LO);
        painter.galley(egui::pos2(right, middle(&value)), value.clone(), token::ACCENT);
        corner.x = rect.right() + BETWEEN;
    }
}
