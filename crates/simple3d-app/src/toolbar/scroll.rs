//! The row of groups when the window is too narrow for it: it scrolls sideways with the wheel, and an
//! arrow at either end says there is more that way. A scroll bar would cover the groups' names.

use super::*;

/// Width of an end arrow.
const ARROW: f32 = 18.0;
/// The share of the visible row one click moves by, so the last group seen stays in sight.
const PAGE: f32 = 0.6;

/// Show `groups` in a row that scrolls sideways.
pub(super) fn show(ui: &mut egui::Ui, groups: impl FnOnce(&mut egui::Ui)) {
    let kept = ui.scope_id().with("toolbar-scroll-by");
    // A click's move is carried out on the next frame, when the row is laid out again.
    let by: f32 = ui.data_mut(|data| data.remove_temp(kept)).unwrap_or(0.0);
    ui.style_mut().always_scroll_the_only_direction = true;
    let output = egui::ScrollArea::horizontal()
        .id_salt("toolbar-groups")
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            if by != 0.0 {
                ui.scroll_with_delta(egui::vec2(-by, 0.0));
            }
            groups(ui);
        });
    let (row, offset) = (output.inner_rect, output.state.clamped_offset().x);
    let most = output.content_size.x - row.width();
    let left = row.with_max_x(row.left() + ARROW);
    let right = row.with_min_x(row.right() - ARROW);
    for (there, rect, sign, name) in
        [(offset > 0.5, left, -1.0, "Scroll left"), (offset < most - 0.5, right, 1.0, "Scroll right")]
    {
        if there && arrow(ui, rect, sign, name) {
            ui.data_mut(|data| data.insert_temp(kept, sign * row.width() * PAGE));
            ui.ctx().request_repaint();
        }
    }
}

/// One end's arrow over the row, pointing left or right by `sign`; whether it was clicked.
fn arrow(ui: &egui::Ui, rect: egui::Rect, sign: f32, name: &str) -> bool {
    let response = ui.interact(rect, ui.scope_id().with(name), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let (fill, colour) =
        if response.hovered() { (token::SURFACE_3, token::TEXT_HI) } else { (token::SURFACE_2, token::TEXT_LO) };
    ui.painter().rect_filled(rect, 0.0, fill);
    let inner = if sign > 0.0 { rect.left() } else { rect.right() };
    ui.painter().vline(inner, rect.y_range(), egui::Stroke::new(1.0_f32, token::SURFACE_3));
    let points = [(-2.5, -5.0), (2.5, 0.0), (-2.5, 5.0)].map(|(x, y)| rect.center() + egui::vec2(x * sign, y));
    ui.painter().add(egui::Shape::line(points.to_vec(), egui::Stroke::new(1.5_f32, colour)));
    response.clicked()
}
