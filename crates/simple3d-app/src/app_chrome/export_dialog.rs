//! The export dialog: format, scale and what is written.

use super::*;
use crate::app::{App, Modal};
use crate::ui;
use simple3d_core::unit::format_number;
use simple3d_export::{BodyMode, Format};

impl App {
    pub(super) fn export_window(&mut self, ctx: &egui::Context) {
        // Taller for the body picker, the one list here; a fixed short height drew the note over the summary.
        let picking = self.export_body_mode() == BodyMode::Selected;
        let size = if picking { egui::vec2(600.0, 560.0) } else { egui::vec2(560.0, 320.0) };
        self.dialog(
            ctx,
            DialogSpec {
                key: "dialog-export",
                title: "Export",
                size,
                // Always resizable: changing it recreates the window, and egui panics when the immediate viewport
                // vanishes mid-build.
                resizable: true,
                fit_height: !picking,
                min_size: None,
            },
            Self::export_body,
            Self::export_actions,
        );
    }

    pub(super) fn export_body(&mut self, ui: &mut egui::Ui) {
        // A content-height window has no room to fill: the summary just follows the rows.
        if self.export_body_mode() != BodyMode::Selected {
            self.export_controls(ui);
            ui.separator();
            self.export_summary_line(ui);
            return;
        }
        // Bottom-up, so the summary is laid out first and sits just above the buttons.
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            self.export_summary_line(ui);
            ui.separator();
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| self.export_controls(ui));
        });
    }

    pub(super) fn export_actions(&mut self, ui: &mut egui::Ui) {
        let something = self.export_summary().is_none_or(|summary| summary.triangles > 0);
        if ui::dialog_button(ui, "Export...", something).clicked() {
            self.start_export();
        }
        if ui::dialog_button(ui, "Cancel", true).clicked() {
            self.modal = Modal::None;
        }
    }

    pub(super) fn export_controls(&mut self, ui: &mut egui::Ui) {
        egui::Grid::new("export-grid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
            ui.label("Format");
            egui::ComboBox::from_id_salt("export-format").selected_text(self.export_format.label()).show_ui(ui, |ui| {
                for format in Format::ALL {
                    ui.selectable_value(&mut self.export_format, format, format.label());
                }
            });
            ui.end_row();

            ui.label("Units");
            if self.export_format.carries_units() {
                ui.label("Millimetres, recorded in the file");
            } else {
                // For formats without units, state the assumption (spec section 9).
                ui.label(
                    egui::RichText::new("This format does not record units. Numbers are written in millimetres.")
                        .weak(),
                );
            }
            ui.end_row();

            ui.label("Scale");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.export_scale).desired_width(70.0));
                ui.label(match simple3d_core::unit::parse_number(&self.export_scale) {
                    Some(v) if v > 0.0 => format!("x{}", format_number(v, 4)),
                    _ => "must be a positive number".to_string(),
                });
            });
            ui.end_row();

            ui.label("Contents");
            ui.vertical(|ui| {
                ui.radio_value(&mut self.export_selection_only, false, "The whole scene");
                ui.add_enabled_ui(!self.selection.is_empty(), |ui| {
                    ui.radio_value(&mut self.export_selection_only, true, "The current selection");
                });
            });
            ui.end_row();

            // Only where the format keeps objects apart; otherwise disabled rather than ignored.
            ui.label("Bodies");
            ui.vertical(|ui| {
                let separates = self.export_format.keeps_objects_separate();
                ui.add_enabled_ui(separates, |ui| {
                    egui::ComboBox::from_id_salt("export-bodies")
                        .selected_text(self.export_body_mode().label())
                        .show_ui(ui, |ui| {
                            for mode in BodyMode::ALL {
                                ui.selectable_value(&mut self.export_bodies, mode, mode.label());
                            }
                        });
                });
                ui.label(
                    egui::RichText::new(match self.export_body_mode() {
                        _ if !separates => {
                            format!("{} holds one body; everything is merged into it.", self.export_format.label())
                        }
                        BodyMode::One => "Everything is merged into a single solid.".to_string(),
                        BodyMode::TopLevel => {
                            "One component per top-level shape or group, each named and verified on its own."
                                .to_string()
                        }
                        BodyMode::Selected => {
                            "One component per body below. What is grouped is saved with the project.".to_string()
                        }
                    })
                    .weak(),
                );
            });
            ui.end_row();

            // Only 3MF is a package with parts to compress; the row says so for other formats.
            ui.label("Compression");
            ui.vertical(|ui| {
                let packaged = self.export_format == Format::ThreeMf;
                ui.add_enabled_ui(packaged, |ui| {
                    ui.checkbox(&mut self.export_compress, "Compress the package");
                });
                ui.label(
                    egui::RichText::new(if !packaged {
                        format!("{} is a single file and is written as it is.", self.export_format.label())
                    } else if self.export_compress {
                        "About a quarter of the size, and what every program that reads 3MF writes.".to_string()
                    } else {
                        "Stored uncompressed, so the XML inside can be read with anything.".to_string()
                    })
                    .weak(),
                );
            });
            ui.end_row();
        });

        if self.export_body_mode() == BodyMode::Selected {
            ui.add_space(4.0);
            self.body_picker(ui);
        }
    }
}
