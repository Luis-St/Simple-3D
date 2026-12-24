//! The command search: type what you want to do, and pick the tool or shape that does it. It lists
//! what the toolbar offers on every tab, every shape, and the commands that only have a key, so
//! nothing has to be found by knowing which tab it is on.

mod entries;
pub(crate) use entries::{entries, matching, Entry};
#[cfg(test)]
mod tests;

use crate::app::App;
use crate::theme::{self, metric, token};
use crate::toolbar::{perform, Action};

const WIDTH: f32 = 560.0;

/// How many results show at once; the rest are found by typing more.
const SHOWN: usize = 12;

/// The search while it is open.
#[derive(Clone, Debug, Default)]
pub(crate) struct CommandSearch {
    pub(crate) text: String,
    /// The result Enter runs.
    pub(crate) chosen: usize,
    /// Set by Enter, and carried out where the results are known.
    run: bool,
    /// Drawn once already: the click that opened it is over, so one beside it closes it.
    shown: bool,
}

/// Take the keys the search is steered by before anything else in the window reads them.
pub(crate) fn keys(app: &mut App, ctx: &egui::Context) {
    let Some(search) = app.command_search.as_mut() else { return };
    let pressed = |key| ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, key));
    if pressed(egui::Key::Escape) {
        app.command_search = None;
        return;
    }
    if pressed(egui::Key::ArrowDown) {
        search.chosen += 1;
    }
    if pressed(egui::Key::ArrowUp) {
        search.chosen = search.chosen.saturating_sub(1);
    }
    search.run |= pressed(egui::Key::Enter);
}

pub(crate) fn show(app: &mut App, ctx: &egui::Context) {
    let Some(mut search) = app.command_search.take() else { return };
    let all = entries(app);
    let mut picked = None;
    let area = egui::Area::new(egui::Id::new(("command-search", app.window_id)))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, metric::TOOLBAR + 24.0))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(10.0).show(ui, |ui| {
                ui.set_width(WIDTH);
                let field = egui::TextEdit::singleline(&mut search.text)
                    .hint_text("Type what you want to do, such as hole, round or gear")
                    .font(egui::FontId::proportional(theme::font::TITLE))
                    .margin(egui::Margin::symmetric(10, 8))
                    .desired_width(f32::INFINITY);
                let field = ui.add(field);
                field.request_focus();
                if field.changed() {
                    search.chosen = 0;
                }
                ui.add_space(4.0);
                let found: Vec<&Entry> = matching(&all, &search.text).into_iter().take(SHOWN).collect();
                search.chosen = search.chosen.min(found.len().saturating_sub(1));
                if found.is_empty() {
                    ui.add(egui::Label::new(theme::hint("Nothing is called that.")).selectable(false));
                }
                for (index, entry) in found.iter().enumerate() {
                    if row(ui, entry, index == search.chosen) || (search.run && index == search.chosen) {
                        picked = Some((entry.action, entry.enabled));
                    }
                }
            });
        });
    search.run = false;
    let beside = ctx.input(|input| {
        input.pointer.any_pressed() && input.pointer.interact_pos().is_some_and(|at| !area.response.rect.contains(at))
    });
    let close = search.shown && beside;
    search.shown = true;
    match picked {
        // One that cannot run now leaves the search open, since its row says so.
        Some((action, true)) => {
            let settings = app.settings_held(ctx);
            perform(app, action, settings && !matches!(action, Action::Run(_)));
        }
        _ if !close => app.command_search = Some(search),
        _ => {}
    }
}

/// One result: its name, then its key, or that it cannot run now. Whether it was clicked.
fn row(ui: &mut egui::Ui, entry: &Entry, chosen: bool) -> bool {
    let size = egui::vec2(ui.available_width(), metric::TOOLBAR_CONTROL);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, entry.enabled, chosen, &entry.label)
    });
    if chosen || response.hovered() {
        let fill = if chosen { token::SCROLL_HANDLE } else { token::SURFACE_3 };
        ui.painter().rect_filled(rect, 3.0, fill);
    }
    let (name, detail) = if entry.enabled {
        (token::TEXT_HI, entry.key.as_str())
    } else {
        (token::TEXT_LO.gamma_multiply(0.7), "not with this selection")
    };
    let font = |size| egui::FontId::proportional(size);
    let at = rect.left_center() + egui::vec2(8.0, 0.0);
    ui.painter().text(at, egui::Align2::LEFT_CENTER, &entry.label, font(theme::font::VALUE), name);
    let at = rect.right_center() - egui::vec2(8.0, 0.0);
    ui.painter().text(at, egui::Align2::RIGHT_CENTER, detail, font(theme::font::SMALL), token::TEXT_LO);
    response.clicked()
}
