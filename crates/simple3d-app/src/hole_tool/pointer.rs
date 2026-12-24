//! The viewport's clicks while the tool is out: each one drills.

use super::*;
use crate::view::View;

/// Whether the tool takes the viewport's clicks: always while it is out.
pub(crate) fn wants_pointer(app: &App) -> bool {
    app.hole_tool.is_some()
}

/// Follow the pointer over the model, and drill where it clicks. Orbiting and panning go on as usual.
pub(crate) fn interact(app: &mut App, ui: &mut egui::Ui, response: &egui::Response, view: &View) {
    let free = ui.input(|i| i.modifiers.alt);
    let cursor = ui.input(|i| i.pointer.hover_pos()).filter(|_| response.hovered());
    let spot = cursor.and_then(|cursor| app.surface_spot(view, cursor, free));
    if cursor.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
    }
    app.snap_indicator = spot.as_ref().and_then(|spot| spot.mark.clone());
    if response.clicked_by(egui::PointerButton::Primary) {
        match &spot {
            Some(spot) => {
                app.drill(spot);
            }
            None => app.status = Status::Info("Click a face of the model to drill into it".into()),
        }
    }
    if let Some(tool) = app.hole_tool.as_mut() {
        tool.spot = spot;
    }
}
