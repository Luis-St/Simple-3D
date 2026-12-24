//! The toolbar's tabs, and the two controls at the toolbar's right end: the switch between the
//! interfaces, and the command search. They look the same and stand in the same place in both.

use super::*;

/// The advanced interface's tab names along the top.
pub(super) fn tab_row(ui: &mut egui::Ui, tab: &mut Tab) {
    for option in Tab::ALL {
        if tab_name(ui, option.label(), *tab == option).clicked() {
            *tab = option;
        }
    }
}

/// One tab's name, underlined in the accent when it is the chosen one.
pub(super) fn tab_name(ui: &mut egui::Ui, name: &str, chosen: bool) -> egui::Response {
    let font = egui::FontId::proportional(theme::font::SMALL);
    let galley = ui.painter().layout_no_wrap(name.to_string(), font, token::TEXT_HI);
    let size = egui::vec2(galley.size().x + 20.0, metric::TOOLBAR_TABS);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, chosen, name));
    let colour = if chosen || response.hovered() { token::TEXT_HI } else { token::TEXT_LO };
    if response.hovered() && !chosen {
        ui.painter().rect_filled(rect.shrink2(egui::vec2(0.0, 3.0)), 3.0, token::SURFACE_3);
    }
    ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, colour);
    if chosen {
        let line = egui::Rect::from_min_max(egui::pos2(rect.left() + 6.0, rect.bottom() - 2.0), rect.right_bottom());
        ui.painter().rect_filled(line.with_max_x(rect.right() - 6.0), 1.0, token::ACCENT);
    }
    response
}

/// How wide each control is.
pub(super) const WIDTH: f32 = 220.0;
/// The room between the controls, and between them and the tools.
pub(super) const GAP: f32 = 8.0;

const CONTROL: egui::Vec2 = egui::vec2(WIDTH, metric::TOOLBAR_CONTROL);

/// Both controls stacked in `area`.
pub(super) fn show(ribbon: &mut Ribbon<'_>, ui: &mut egui::Ui, area: egui::Rect) {
    let offset = egui::vec2(0.0, (metric::TOOLBAR_CONTROL + GAP) / 2.0);
    switch(ribbon, ui, egui::Rect::from_center_size(area.center() - offset, CONTROL));
    search(ribbon, ui, egui::Rect::from_center_size(area.center() + offset, CONTROL));
}

/// A tooltip naming the command's key, if it has one.
fn with_key(ribbon: &Ribbon<'_>, text: &str, command: Command) -> String {
    match ribbon.app.keymap.shortcut_text(command) {
        key if key.is_empty() => text.to_string(),
        key => format!("{text} ({key})"),
    }
}

/// The two interfaces as halves of one control, the one in use filled.
fn switch(ribbon: &mut Ribbon<'_>, ui: &mut egui::Ui, rect: egui::Rect) {
    ui.painter().rect(
        rect,
        4.0,
        token::SURFACE_1,
        egui::Stroke::new(1.0_f32, token::SURFACE_3),
        egui::StrokeKind::Inside,
    );
    let (left, right) = rect.split_left_right_at_fraction(0.5);
    for (interface, half) in Interface::ALL.into_iter().zip([left, right]) {
        let chosen = ribbon.app.settings.interface == interface;
        let hint = with_key(ribbon, interface.description(), Command::ToggleInterface);
        let button = egui::Button::selectable(chosen, interface.label()).min_size(half.size());
        if ui.put(half, button).on_hover_text(hint).clicked() && !chosen {
            ribbon.actions.push(Action::SetInterface(interface));
        }
    }
}

/// The command search, drawn as the field it opens: what to type on the left, its key on the right.
fn search(ribbon: &mut Ribbon<'_>, ui: &mut egui::Ui, rect: egui::Rect) {
    const TEXT: &str = "Search commands";
    let response = ui.allocate_rect(rect, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, TEXT));
    let edge = if response.hovered() { token::ACCENT } else { token::SURFACE_3 };
    ui.painter().rect(rect, 4.0, token::SURFACE_1, egui::Stroke::new(1.0_f32, edge), egui::StrokeKind::Inside);
    // A magnifier, painted since the font has none.
    let lens = rect.left_center() + egui::vec2(15.0, -1.0);
    let stroke = egui::Stroke::new(1.5_f32, token::TEXT_LO);
    ui.painter().circle_stroke(lens, 4.5, stroke);
    ui.painter().line_segment([lens + egui::vec2(3.2, 3.2), lens + egui::vec2(7.0, 7.0)], stroke);
    let text = |at: egui::Pos2, align, text: &str, size| {
        ui.painter().text(at, align, text, egui::FontId::proportional(size), token::TEXT_LO);
    };
    text(rect.left_center() + egui::vec2(30.0, 0.0), egui::Align2::LEFT_CENTER, TEXT, theme::font::VALUE);
    let key = ribbon.app.keymap.shortcut_text(Command::CommandSearch);
    text(rect.right_center() - egui::vec2(10.0, 0.0), egui::Align2::RIGHT_CENTER, &key, theme::font::SMALL);
    if response.on_hover_text("Find a tool or a shape by typing what it does").clicked() {
        ribbon.actions.push(Action::Run(Command::CommandSearch));
    }
}
