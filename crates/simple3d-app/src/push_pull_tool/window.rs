//! The tool's popup: the face or region picked in the viewport and how far it goes, typed or
//! scrubbed, with the solid shown live.

use super::*;
use crate::app::App;
use crate::popup::{self, PopupEvent, PopupSpec};
use crate::{theme, ui};
use simple3d_core::keymap::Command;
use simple3d_core::primitive::ParamKind;

/// The popup's key, which also remembers where it was dragged.
const KEY: &str = "push-pull-tool";

/// The window width: a label and its field.
const WIDTH: f32 = 280.0;

/// The distance field, by scope and name.
const DISTANCE: (&str, &str) = ("push-pull-field", "push-distance");

/// The distance field's width: enough for a length with its sign.
const FIELD_WIDTH: f32 = 100.0;

/// Any length, out of the face or into it.
const KIND: ParamKind = ParamKind::Length { min: f64::NEG_INFINITY };

pub(crate) fn distance_id() -> egui::Id {
    egui::Id::unique(DISTANCE)
}

/// Whether a tool opened over this one has the viewport's clicks.
fn covered(app: &App) -> bool {
    app.placing.is_some()
        || app.sketch_tool.is_some()
        || app.measure.active
        || app.round_tool.is_some()
        || app.arrange_tool.is_some()
        || app.cut_tool.is_some()
        || app.hole_tool.is_some()
        || app.workplane_tool.is_some()
        || app.mirror_tool.is_some()
}

/// The tool's window over the viewport, while the tool is held.
pub(crate) fn show(app: &mut App, ctx: &egui::Context) {
    if app.mode != crate::gizmo::Mode::PushPull {
        return;
    }
    if covered(app) {
        app.push_pull.picked = None;
        return;
    }
    app.drop_stale_pick();
    let spec = PopupSpec { key: KEY, title: "Push / pull", width: WIDTH };
    if app.tool_popup(ctx, spec, body, actions) == PopupEvent::Closed {
        app.run(Command::ModeMove);
    }
}

fn body(app: &mut App, ui: &mut egui::Ui) {
    let mut enter = false;
    egui::Grid::new("push-pull-grid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
        popup::label(ui, "Surface", "Click a flat face or a closed region of a sketch in the viewport.");
        ui.horizontal(|ui| {
            ui.add(egui::Label::new(theme::value(surface(app))).selectable(false).truncate());
            if ui.add_enabled(app.push_pull.picked.is_some(), egui::Button::new("Clear")).clicked() {
                app.push_pull.picked = None;
            }
        });
        ui.end_row();

        let unit = app.unit();
        popup::label(
            ui,
            &format!("Distance ({})", unit.suffix()),
            "How far the surface goes: out of it is positive and adds, into it is negative and cuts away.",
        );
        ui.add_enabled_ui(app.push_pull.picked.is_some(), |ui| enter = distance(app, ui));
        ui.end_row();

        popup::label(ui, "Result", "Out of the surface adds material; into the object it lies on cuts it away.");
        let result = match app.push_pull.shown() {
            Some(shown) if shown.distance == 0.0 => "-",
            Some(shown) if shown.target.cuts(shown.distance) => "Cut",
            Some(_) => "Add",
            None => "-",
        };
        ui.add(egui::Label::new(theme::value(result)).selectable(false));
        ui.end_row();
    });
    ui.add_space(4.0);
    let note = match app.push_pull.picked {
        Some(_) => "Type how far and press Enter, or drag the surface.",
        None => "Click a flat face or a sketch region, or drag one straight away.",
    };
    ui.add(egui::Label::new(theme::hint(note)).selectable(false));
    if enter {
        app.apply_push_pick();
    }
}

/// What is picked, by name.
fn surface(app: &App) -> String {
    let name = |id| app.scene.get(id).map_or(String::new(), |node| node.name.clone());
    match app.push_pull.shown().map(|shown| &shown.target) {
        Some(Target::Face(hit)) => format!("Face of {}", name(hit.owner)),
        Some(Target::Region(hit, _)) => format!("Region of {}", name(hit.node)),
        None => "None".into(),
    }
}

/// The distance field, the solid following it while it is typed. Whether Enter took its number, which
/// applies it as well.
fn distance(app: &mut App, ui: &mut egui::Ui) -> bool {
    let id = distance_id();
    let was = app.push_pull.shown().map_or(0.0, |shown| shown.distance);
    let mut value = was;
    let typing = app.fields.is_open(id);
    popup::number(app, ui, DISTANCE, FIELD_WIDTH, KIND, &mut value);
    let entered = typing && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !app.fields.is_rejected(id);
    if let Some(typed) = app.fields.typing_text(id).and_then(|t| simple3d_core::unit::parse_length(t, app.unit())) {
        value = typed;
    }
    if app.push_pull.drag.is_some() {
        return false;
    }
    if let Some(picked) = app.push_pull.picked.as_mut() {
        picked.distance = value;
        picked.sweep();
    }
    entered
}

fn actions(app: &mut App, ui: &mut egui::Ui) {
    let ready = app.push_pull.picked.as_ref().is_some_and(|picked| picked.distance.abs() >= 1e-9);
    if ui::dialog_button(ui, "Apply", ready).clicked() {
        app.apply_push_pick();
    }
    crate::app_chrome::cancel_at_left(ui, |ui| {
        if ui::dialog_button(ui, "Cancel", true).clicked() && app.push_pull.picked.take().is_none() {
            app.run(Command::ModeMove);
        }
    });
}
