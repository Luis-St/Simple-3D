//! The ways to begin, over the viewport of an empty project in the simple interface. It goes as soon
//! as there is anything in the project or a tool is out, or when an empty view is asked for.

use crate::app::{App, Modal};
use crate::theme::{self, metric, token};
use simple3d_core::config::Interface;
use simple3d_core::keymap::Command;

const WIDTH: f32 = 300.0;

pub(crate) fn start_card(app: &mut App, ui: &egui::Ui, viewport: egui::Rect) {
    let empty = app.scene.node(app.scene.root()).children.is_empty();
    let busy = app.start_card_dismissed
        || app.sketch_tool.is_some()
        || app.workplane_tool.is_some()
        || app.measure.active
        || app.command_search.is_some()
        || app.import_job.is_some()
        || app.modal != Modal::None;
    if app.settings.interface != Interface::Simple || !empty || busy {
        return;
    }
    let frame = egui::Frame::NONE
        .fill(token::SURFACE_1.gamma_multiply(0.94))
        .stroke(egui::Stroke::new(1.0_f32, token::SURFACE_3))
        .corner_radius(6.0)
        .inner_margin(14.0);
    egui::Area::new(egui::Id::unique(("start-card", app.window_id)))
        .order(egui::Order::Middle)
        .pivot(egui::Align2::CENTER_CENTER)
        .fixed_pos(viewport.center())
        .show(ui.ctx(), |ui| {
            frame.show(ui, |ui| {
                ui.set_width(WIDTH);
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.add(
                    egui::Label::new(egui::RichText::new("Start a model").size(theme::font::TITLE)).selectable(false),
                );
                let button = |ui: &mut egui::Ui, name: &str| {
                    let size = egui::vec2(ui.available_width(), metric::DIALOG_BUTTON);
                    ui.add_sized(size, egui::Button::new(name)).clicked()
                };
                if button(ui, "Start with a box") {
                    app.add_primitive("box", false);
                }
                if button(ui, "Start with a sketch") {
                    app.run(Command::Sketch);
                }
                if button(ui, "Open the example, a bracket with screw holes") {
                    app.load_example();
                }
                if button(ui, "Open a project") {
                    app.run(Command::Open);
                }
                if button(ui, "Start with an empty view") {
                    app.start_card_dismissed = true;
                }
                let key = app.keymap.shortcut_text(Command::CommandSearch);
                if !key.is_empty() {
                    let text = format!("Or press {key} and type what you want to do.");
                    ui.add(egui::Label::new(theme::hint(text)).selectable(false));
                }
            });
        });
}
