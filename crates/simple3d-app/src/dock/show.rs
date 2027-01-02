//! Drawing one dock and the panels in it.

use super::*;
use crate::app::App;
use crate::theme::{metric, token};
use simple3d_core::config::{Interface, Panel, Side};

/// Draw one dock; everything it changes is on `app`.
pub fn show(app: &mut App, root: &mut egui::Ui, side: Side) {
    if app.settings.layout.docks_hidden {
        return;
    }
    let panels = shown_panels(app, side);
    // While sketching the editor's panel takes the right dock's place, whatever it holds (issue 74).
    let sketching = side == Side::Right && crate::sketch_tool::in_dock(app);
    if panels.is_empty() && !sketching {
        // An empty dock is still a drop target, or panels could never return.
        if app.dock_drag.panel.is_none() {
            return;
        }
    }
    let width = match side {
        Side::Left => app.settings.outliner_width,
        Side::Right => app.settings.properties_width,
    };
    let frame = egui::Frame::NONE.fill(token::SURFACE_1);
    let builder = match side {
        Side::Left => egui::Panel::left("dock-left"),
        Side::Right => egui::Panel::right("dock-right"),
    };
    // The setting is the contents' width; the panel's own includes the line along its edge.
    const LINE: f32 = 1.0;
    let sizes = 200.0 + LINE..=620.0 + LINE;
    let mut new_width = width;
    let response = builder.frame(frame).resizable(true).default_size(width + LINE).size_range(sizes).show(root, |ui| {
        new_width = ui.available_width();
        // Claim the full width, since egui remembers a panel by its content rect and narrow contents
        // would keep shrinking the dock.
        ui.expand_to_include_rect(ui.max_rect());
        ui.set_min_width(new_width);
        // The contents get a room of their own: egui keeps the panel as wide as they came out, and a label
        // a fraction of a pixel over widened the dock a little more every frame.
        let room = egui::UiBuilder::new().max_rect(ui.max_rect());
        let ui = &mut ui.new_child(room);
        ui.spacing_mut().item_spacing = egui::vec2(metric::GAP, 2.0);
        if sketching {
            crate::sketch_tool::dock_panel(app, ui);
            app.dock_headers.push((side, Vec::new()));
            return;
        }
        // The panel taking the leftover height: the last one shown that is not rolled up.
        let filler = panels.iter().rev().copied().find(|panel| !app.settings.layout.is_collapsed(*panel));
        let mut centres: Vec<f32> = Vec::new();

        // Panels above the filler stack from the top, those below from the bottom, keeping layout order.
        // With everything rolled up there is no filler, just a stack of headers.
        let split = filler.and_then(|f| panels.iter().position(|p| *p == f));
        let above = split.unwrap_or(panels.len());
        for panel in &panels[..above] {
            centres.push(strip(app, ui, *panel, side, true));
        }
        if let Some(split) = split {
            for panel in panels[split + 1..].iter().rev() {
                centres.push(strip(app, ui, *panel, side, false));
            }
        }
        if let Some(panel) = filler {
            egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| {
                let centre = header(app, ui, panel, side);
                centres.push(centre);
                body(app, ui, panel);
            });
        }
        centres.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        app.dock_headers.push((side, centres));
    });

    match side {
        Side::Left => app.settings.outliner_width = new_width,
        Side::Right => app.settings.properties_width = new_width,
    }
    app.dock_rects.push((side, response.response.rect));
}

/// A dock's panels as the interface shows them. The simple one leaves out the primitives, which its
/// toolbar has, and the workplanes until there is one.
fn shown_panels(app: &App, side: Side) -> Vec<Panel> {
    let simple = app.settings.interface == Interface::Simple;
    let shown = |panel: &Panel| match panel {
        Panel::Primitives => !simple,
        Panel::Workplanes => !simple || !app.scene.settings.workplanes.is_empty(),
        Panel::Outliner | Panel::Properties => true,
    };
    app.settings.layout.panels(side).iter().copied().filter(shown).collect()
}

/// A panel that is not the filler: its own strip, resizable with a body, one header high when rolled
/// up. Returns its header's vertical centre.
pub(crate) fn strip(app: &mut App, ui: &mut egui::Ui, panel: Panel, side: Side, from_top: bool) -> f32 {
    let collapsed = app.settings.layout.is_collapsed(panel);
    let id = egui::Id::unique(("dock-strip", side, panel));
    let frame = egui::Frame::NONE.fill(token::SURFACE_1);
    let builder = if from_top { egui::Panel::top(id) } else { egui::Panel::bottom(id) };
    let mut centre = 0.0;
    if collapsed {
        builder.frame(frame).resizable(false).exact_size(metric::ROW).show(ui, |ui| {
            centre = header(app, ui, panel, side);
        });
    } else {
        // Half the dock to start, so the outliner above the primitives has room for a real tree.
        let start = (ui.available_height() * 0.5).max(200.0);
        builder.frame(frame).resizable(true).default_size(start).size_range(metric::ROW + 24.0..=680.0).show(
            ui,
            |ui| {
                centre = header(app, ui, panel, side);
                body(app, ui, panel);
            },
        );
    }
    centre
}

pub(crate) fn body(app: &mut App, ui: &mut egui::Ui, panel: Panel) {
    match panel {
        Panel::Outliner => crate::panel_outliner::show_inside(app, ui),
        Panel::Primitives => crate::panel_primitives::show_inside(app, ui),
        Panel::Properties => crate::panel_properties::show_inside(app, ui),
        Panel::Workplanes => crate::panel_workplanes::show_inside(app, ui),
    }
}
