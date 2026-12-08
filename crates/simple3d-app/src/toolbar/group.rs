//! One group of the ribbon: a row of icons, each with its short name under it, and the group's name
//! below. A tool that can be started
//! in more than one way has a chevron along the bottom of its icon, which opens its dropdown.

use super::*;
use crate::icon::{self, Glyph};

/// Side of one icon button.
pub(crate) const ICON: f32 = 48.0;
/// Height of the chevron strip, which is the icon's empty bottom margin, so the toolbar does not grow.
const STRIP: f32 = 12.0;
/// Height of the row of short names under the icons.
const CAPTION_ROW: f32 = 14.0;
/// Height of the name row under the icons.
const NAME_ROW: f32 = 16.0;
/// Gap between icons in a row, and the room either side of it.
const ICON_GAP: f32 = 2.0;
const GROUP_PAD: f32 = 6.0;

/// The toolbar being drawn: reads the app, and collects what was clicked.
pub(crate) struct Ribbon<'a> {
    pub app: &'a App,
    pub(super) actions: Vec<Action>,
}

impl<'a> Ribbon<'a> {
    pub fn new(app: &'a App) -> Self {
        Self { app, actions: Vec::new() }
    }

    pub fn into_actions(self) -> Vec<Action> {
        self.actions
    }

    /// A command's tool: its name, shortcut, and whether it can run or is in force now.
    pub fn command(&self, glyph: Glyph, command: Command) -> Tool {
        let tool = self.action(glyph, command.label(), Action::Run(command));
        Tool {
            caption: caption::of(command).map_or(tool.caption.clone(), str::to_string),
            shortcut: self.app.keymap.shortcut_text(command),
            active: state::active(self.app, command),
            enabled: state::enabled(self.app, command),
            ..tool
        }
    }

    /// A tool for something that is not a keymap command.
    pub fn action(&self, glyph: Glyph, label: &str, action: Action) -> Tool {
        Tool { action: Some(action), ..self.list(glyph, label, Vec::new()) }
    }

    /// A tool whose icon only opens its dropdown.
    pub fn list(&self, glyph: Glyph, label: &str, items: Vec<Item>) -> Tool {
        Tool {
            glyph,
            label: label.to_string(),
            caption: label.to_string(),
            hint: String::new(),
            shortcut: String::new(),
            action: None,
            items,
            active: false,
            enabled: true,
        }
    }

    /// Draw one group, and a divider after it.
    pub fn group(&mut self, ui: &mut egui::Ui, name: &str, tools: Vec<Tool>) {
        let id = egui::Id::new(("toolbar-group", name));
        // Smaller and dimmer than the short names over it, so the two rows do not read as one.
        let font = egui::FontId::proportional(theme::font::SMALL - 1.5);
        let galley = ui.painter().layout_no_wrap(name.to_string(), font, token::TEXT_LO.gamma_multiply(0.6));
        // Each tool's column is as wide as its icon or its short name, whichever is wider.
        let captions: Vec<_> = tools.iter().map(|tool| caption_galley(ui, tool)).collect();
        let columns: Vec<f32> = captions.iter().map(|galley| ICON.max(galley.size().x + 10.0)).collect();
        let gaps = (columns.len() as f32 - 1.0).max(0.0) * ICON_GAP;
        let icons = columns.iter().sum::<f32>() + gaps;
        let width = icons.max(galley.size().x) + 2.0 * GROUP_PAD;
        ui.vertical(|ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing = egui::vec2(ICON_GAP, 2.0);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space((width - icons) / 2.0 - ICON_GAP);
                for ((tool, caption), column) in tools.iter().zip(captions).zip(columns) {
                    let (cell, _) =
                        ui.allocate_exact_size(egui::vec2(column, ICON + CAPTION_ROW), egui::Sense::hover());
                    let square = egui::Rect::from_min_size(
                        egui::pos2(cell.center().x - ICON / 2.0, cell.top()),
                        egui::Vec2::splat(ICON),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(square), |ui| {
                        self.tool(ui, id.with(&tool.label), tool);
                    });
                    let at = egui::pos2(cell.center().x - caption.size().x / 2.0, square.bottom());
                    ui.painter().galley(at, caption, token::TEXT_LO);
                }
            });
            let (rect, response) = ui.allocate_exact_size(egui::vec2(width, NAME_ROW), egui::Sense::hover());
            // A group without a name still keeps the row, so its icons stand level with the others.
            if !name.is_empty() {
                response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, name));
                ui.painter().galley(rect.center() - galley.size() / 2.0, galley, token::TEXT_LO);
            }
        });
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(1.0, ICON + CAPTION_ROW + NAME_ROW + 6.0), egui::Sense::hover());
        ui.painter().vline(rect.center().x, rect.y_range().shrink(4.0), egui::Stroke::new(1.0_f32, token::SURFACE_3));
    }

    /// One tool: its icon, and the chevron strip over the icon's bottom edge if it has a dropdown.
    fn tool(&mut self, ui: &mut egui::Ui, id: egui::Id, tool: &Tool) {
        let icon = icon::button_sensing(ui, id, tool.glyph, ICON, tool.active, tool.enabled, egui::Sense::click());
        icon.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::Button, tool.enabled, tool.active, &tool.label)
        });
        let icon = icon.on_hover_text(tool.tooltip());
        if icon.clicked() {
            self.actions.extend(tool.action);
        }
        if tool.items.is_empty() {
            return;
        }
        // Over the icon, so it takes the clicks there; it stays live on a dimmed tool, whose entries
        // say for themselves which can run.
        let strip = icon.rect.with_min_y(icon.rect.bottom() - STRIP);
        let chevron = ui.interact(strip, id.with("chevron"), egui::Sense::click());
        let popup = id.with("dropdown");
        let open = egui::Popup::is_id_open(ui.ctx(), popup);
        paint_chevron(ui.painter(), strip, tool, icon.hovered() || chevron.hovered(), chevron.hovered() || open);
        let name = format!("{} options", tool.label);
        chevron.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
        // The icon of a tool without an action of its own opens the list too, and a right click on any.
        let asked = chevron.clicked() || icon.secondary_clicked() || (tool.action.is_none() && icon.clicked());
        let chevron = if open { chevron } else { chevron.on_hover_text(&name) };
        egui::Popup::menu(&chevron)
            .id(popup)
            .open_memory(asked.then_some(egui::SetOpenCommand::Toggle))
            .show(|ui| self.dropdown(ui, &tool.items));
    }
}

/// A tool's short name laid out in its colour: dimmed with the tool, bright while it is in force.
fn caption_galley(ui: &egui::Ui, tool: &Tool) -> std::sync::Arc<egui::Galley> {
    let colour = if !tool.enabled {
        token::TEXT_LO.gamma_multiply(0.45)
    } else if tool.active {
        token::TEXT_HI
    } else {
        token::TEXT_LO
    };
    let font = egui::FontId::proportional(theme::font::SMALL);
    ui.painter().layout_no_wrap(tool.caption.clone(), font, colour)
}

/// The chevron, quiet until pointed at and dimmed while nothing under it can run; `lit` fills its strip while it is pointed at or open.
fn paint_chevron(painter: &egui::Painter, strip: egui::Rect, tool: &Tool, hovered: bool, lit: bool) {
    let live = tool.items.iter().any(|item| !matches!(item, Item::Pick(pick) if !pick.enabled));
    let colour = if tool.active {
        token::SURFACE_0
    } else if !live {
        token::TEXT_LO.gamma_multiply(0.45)
    } else if hovered || lit {
        token::TEXT_HI
    } else {
        token::TEXT_LO
    };
    if lit {
        let fill = if tool.active { token::SURFACE_0.gamma_multiply(0.25) } else { token::SCROLL_HANDLE };
        painter.rect_filled(strip, egui::CornerRadius { nw: 0, ne: 0, sw: 3, se: 3 }, fill);
    }
    let (centre, r) = (strip.center(), 3.5);
    let points = [(-r, -r / 2.0), (0.0, r / 2.0), (r, -r / 2.0)].map(|(x, y)| centre + egui::vec2(x, y));
    painter.add(egui::Shape::line(points.to_vec(), egui::Stroke::new(1.5_f32, colour)));
}
