//! Picking what is under the pointer.

use crate::app::{App, Status};
use crate::pick;
use crate::view::View;
use simple3d_core::keymap::Command;

/// The measure tool's pointer: a click drops a snapped point, Escape clears or puts it away (issue 69).
pub(crate) fn measure_interact(app: &mut App, ui: &mut egui::Ui, response: &egui::Response, view: &View) {
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        if app.measure.points.is_empty() {
            app.run(Command::MeasureTool);
        } else {
            app.measure.clear();
            app.status = Status::Info("Measurement cleared".into());
        }
        return;
    }
    // A right-click (not a right drag, which orbits) removes the last placed end.
    if response.clicked_by(egui::PointerButton::Secondary) {
        app.measure_unplace();
        return;
    }
    if response.clicked_by(egui::PointerButton::Primary) {
        if let Some(cursor) = ui.input(|i| i.pointer.interact_pos()) {
            match app.pick_position(view, cursor, &[]) {
                Some((point, _)) => app.measure_click(point),
                // Empty space, with nothing to measure to: the span is cleared.
                None if !app.measure.points.is_empty() => {
                    app.measure.clear();
                    app.status = Status::Info("Measurement cleared".into());
                }
                None => {}
            }
        }
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
    }
}

pub(crate) fn select_under_cursor(app: &mut App, ui: &mut egui::Ui, view: &View) {
    // The shape being set up keeps the selection until its popup's Add or Cancel is pressed.
    if app.add_popup.is_some() {
        return;
    }
    let Some(cursor) = ui.input(|i| i.pointer.interact_pos()) else { return };
    let (origin, direction) = view.ray(cursor);
    let adding = ui.input(|i| i.modifiers.command || i.modifiers.shift);
    match pick::pick(&app.scene, &app.evaluated, origin, direction) {
        Some(hit) => {
            // A click on an unextracted piece selects its collection, since the piece has no row (issue 82).
            let id = app.scene.row_for(hit);
            // Unless the collection is already selected: then it ticks the piece, how pieces are found.
            if id != hit && app.listed_collection() == Some(id) {
                app.tick_piece(hit, adding);
                return;
            }
            if adding {
                app.toggle_selected(id);
            } else {
                app.select_only(id);
            }
        }
        None => {
            if !adding {
                app.clear_selection();
            }
        }
    }
}
