//! The tool's window: the screw or the sizes, the head, and how deep.

use super::*;
use crate::popup::{self, PopupEvent, PopupSpec};
use crate::{theme, ui};
use simple3d_core::config::{HoleHead, HoleSettings, SCREW_SIZES};
use simple3d_core::primitive::ParamKind;

/// A number field's width: enough for a length with its unit.
const FIELD_WIDTH: f32 = 90.0;

const SIZE: ParamKind = ParamKind::Length { min: 0.01 };

/// The tool's window over the viewport, while open.
pub(crate) fn show(app: &mut App, ctx: &egui::Context) {
    if app.hole_tool.is_none() {
        return;
    }
    let spec = PopupSpec { key: KEY, title: "Drill a hole", width: WIDTH };
    if app.tool_popup(ctx, spec, body, actions) == PopupEvent::Closed {
        app.close_hole_tool();
    }
}

fn body(app: &mut App, ui: &mut egui::Ui) {
    ui.add(
        egui::Label::new(theme::hint("Click a face for each hole. Changes here are for the next one."))
            .selectable(false),
    );
    ui.add_space(4.0);
    // Taken out while drawing, since the fields also borrow app state.
    let mut hole = app.settings.last_hole;
    egui::Grid::new("hole-tool").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| rows(app, ui, &mut hole));
    app.settings.last_hole = hole;
}

fn rows(app: &mut App, ui: &mut egui::Ui, hole: &mut HoleSettings) {
    let unit = app.unit().suffix();
    popup::label(ui, "For screw", "Sets every size to what this metric screw needs.");
    let shown = hole.screw().map_or("Own size", |size| size.name);
    egui::ComboBox::from_id_salt("hole-screw").selected_text(theme::value(shown)).show_ui(ui, |ui| {
        for size in &SCREW_SIZES {
            if ui.selectable_label(shown == size.name, size.name).clicked() {
                *hole = hole.for_screw(size);
            }
        }
    });
    ui.end_row();

    popup::label(ui, "Head", "What the hole widens to at the surface.");
    ui.horizontal(|ui| {
        for head in HoleHead::ALL {
            if theme::choice(ui, hole.head == head, head.label()).on_hover_text(head.description()).clicked() {
                hole.head = head;
            }
        }
    });
    ui.end_row();

    let mut size = |ui: &mut egui::Ui, name: &str, key: &'static str, hover: &str, value: &mut f64| {
        popup::label(ui, &format!("{name} ({unit})"), hover);
        popup::number(app, ui, ("hole-field", key), FIELD_WIDTH, SIZE, value);
        ui.end_row();
    };
    size(ui, "Diameter", "hole-diameter", "How wide the hole is below its head.", &mut hole.diameter);
    match hole.head {
        HoleHead::Plain => {}
        HoleHead::Countersunk => {
            size(ui, "Head width", "hole-countersink", "The cone's width at the surface.", &mut hole.countersink);
        }
        HoleHead::Counterbored => {
            size(ui, "Head width", "hole-counterbore", "The step's width.", &mut hole.counterbore);
            size(ui, "Head depth", "hole-bore-depth", "How deep the step goes.", &mut hole.counterbore_depth);
        }
    }

    popup::label(ui, "Goes", "All the way through the object, or to a depth.");
    ui.horizontal(|ui| {
        for (through, name) in [(true, "Through"), (false, "To a depth")] {
            if theme::choice(ui, hole.through == through, name).clicked() {
                hole.through = through;
            }
        }
    });
    ui.end_row();
    if !hole.through {
        popup::label(ui, &format!("Depth ({unit})"), "Measured from the face.");
        popup::number(app, ui, ("hole-field", "hole-depth"), FIELD_WIDTH, SIZE, &mut hole.depth);
        ui.end_row();
    }
}

fn actions(app: &mut App, ui: &mut egui::Ui) {
    if ui::dialog_button(ui, "Done", true).clicked() {
        app.close_hole_tool();
    }
}
