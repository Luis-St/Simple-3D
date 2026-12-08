//! A tool's dropdown: the ways to start it, the default first, each with its size or key at the right.

use super::*;
use crate::ui;
use simple3d_core::primitive::PrimitiveSpec;
use simple3d_core::unit::{format_length, Unit};
use simple3d_geom::Vec3;
use std::cell::RefCell;
use std::collections::HashMap;

/// The least width of a dropdown, so the details stand clear of the names.
const WIDTH: f32 = 190.0;

impl Ribbon<'_> {
    pub(super) fn dropdown(&mut self, ui: &mut egui::Ui, items: &[Item]) {
        ui.set_min_width(WIDTH);
        for item in items {
            match item {
                Item::Pick(pick) => self.pick(ui, pick),
                Item::Separator => {
                    ui.separator();
                }
                Item::Shapes(category, specs) => {
                    ui.menu_button(*category, |ui| {
                        for spec in specs {
                            ui.menu_button(spec.label, |ui| self.forms(ui, spec));
                        }
                    });
                }
                Item::Forms(spec) => self.forms(ui, spec),
                Item::Menu(label, items) => {
                    ui.menu_button(label.as_str(), |ui| self.dropdown(ui, items));
                }
            }
        }
    }

    fn pick(&mut self, ui: &mut egui::Ui, pick: &Pick) {
        let text = match pick.chosen {
            Some(chosen) => ui::marked(ui, chosen, &pick.label),
            None => pick.label.as_str().into(),
        };
        let mut button = egui::Button::new(text);
        if !pick.detail.is_empty() {
            let detail = egui::RichText::new(&pick.detail).size(theme::font::SMALL).color(token::TEXT_LO);
            button = button.shortcut_text(detail);
        }
        let response = ui.add_enabled(pick.enabled, button);
        let response = if pick.hint.is_empty() { response } else { response.on_hover_text(&pick.hint) };
        if response.clicked() {
            self.actions.push(pick.action);
            ui.close();
        }
    }

    /// A shape as it comes, then its presets, each with the size it is built at.
    fn forms(&mut self, ui: &mut egui::Ui, spec: &'static PrimitiveSpec) {
        ui.set_min_width(WIDTH);
        let unit = self.app.unit();
        let default = std::iter::once(("Default", None));
        let presets = spec.presets().iter().enumerate().map(|(index, preset)| (preset.label, Some(index)));
        for (label, preset) in default.chain(presets) {
            let action = Action::AddPrimitive(spec.type_id, preset);
            self.pick(ui, &Pick::new(label, action).detail(size_text(built_size(spec, preset), unit)));
        }
    }
}

/// The size a form is built at. Kept once measured, since a menu asks every frame and gears and
/// threads take a while to build.
fn built_size(spec: &PrimitiveSpec, preset: Option<usize>) -> Vec3 {
    thread_local! {
        static SIZES: RefCell<HashMap<(&'static str, Option<usize>), Vec3>> = RefCell::default();
    }
    SIZES.with_borrow_mut(|sizes| {
        *sizes.entry((spec.type_id, preset)).or_insert_with(|| {
            let mesh = (spec.build)(&spec.params_with(spec.preset_values(preset)), 32);
            mesh.bounds().map_or(Vec3::ZERO, |(lo, hi)| hi - lo)
        })
    })
}

fn size_text(size: Vec3, unit: Unit) -> String {
    // A tenth of a millimetre is enough to tell presets apart.
    let side = |mm: f64| format_length((mm * 10.0).round() / 10.0, unit);
    format!("{} x {} x {} {}", side(size.x), side(size.y), side(size.z), unit.suffix())
}
