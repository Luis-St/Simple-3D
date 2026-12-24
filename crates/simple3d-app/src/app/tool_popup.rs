//! The frame every tool's in-place popup shares.

use super::*;
use crate::popup::{self, PopupEvent, PopupSpec};

impl App {
    /// Draw a tool's popup over the viewport where it was left: `body` scrolls on short viewports so
    /// the `actions` row stays reachable.
    pub(crate) fn tool_popup(
        &mut self,
        ctx: &egui::Context,
        spec: PopupSpec<'_>,
        body: impl FnOnce(&mut App, &mut egui::Ui),
        actions: impl FnOnce(&mut App, &mut egui::Ui),
    ) -> PopupEvent {
        let bounds = self.viewport_rect;
        let key = spec.key;
        // Taken out of the map so the popup can hold it mutably while the contents hold the app.
        let mut placement = self.popups.remove(key).unwrap_or_default();
        let event = popup::show(ctx, bounds, &mut placement, spec, |ui| {
            popup::scrolling_body(ui, bounds, |ui| body(self, ui));
            popup::action_row(ui, |ui| actions(self, ui));
        });
        self.popups.insert(key, placement);
        event
    }

    /// Put away every tool that takes the viewport's clicks, before another one opens: one tool popup
    /// is out at a time. Round and bevel's draft is taken back as its Cancel would.
    pub(crate) fn put_click_tools_away(&mut self) {
        if self.measure.active {
            self.toggle_measure();
        }
        if self.round_tool.is_some() {
            self.cancel_round_tool();
        }
        self.arrange_tool = None;
        self.mirror_tool = None;
        self.cut_tool = None;
        self.close_hole_tool();
        self.workplane_tool = None;
        self.sketch_tool = None;
    }
}
