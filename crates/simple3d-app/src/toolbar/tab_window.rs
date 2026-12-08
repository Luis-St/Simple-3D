//! The Utilities tab's window group: what the old menu bar alone held, the recent files, the document
//! tabs and where the panels sit.

use super::*;
use crate::icon::Glyph;
use simple3d_core::config::{Panel, Side};

/// The files opened last, newest first, and a way to forget them.
pub(super) fn recent(ribbon: &Ribbon<'_>) -> Tool {
    let recent = &ribbon.app.settings.recent_files;
    let mut items: Vec<Item> = recent
        .iter()
        .enumerate()
        .map(|(index, path)| {
            let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            Pick::new(name, Action::OpenRecent(index)).hint(path.display().to_string()).into()
        })
        .collect();
    items.push(Item::Separator);
    items.push(Pick::new("Clear the list", Action::ClearRecent).into());
    ribbon
        .list(Glyph::OpenRecent, "Open recent", items)
        .caption("Recent")
        .hint("Open one of the files opened last")
        .enabled(!recent.is_empty())
}

pub(super) fn window(ribbon: &mut Ribbon<'_>, ui: &mut egui::Ui) {
    let layout = &ribbon.app.settings.layout;
    let panels = Panel::ALL
        .into_iter()
        .map(|panel| {
            let side = layout.side_of(panel);
            let mut entries: Vec<Item> = Side::ALL
                .into_iter()
                .map(|option| Pick::new(option.label(), Action::PanelSide(panel, option)).chosen(side == option).into())
                .collect();
            entries.push(Item::Separator);
            let rolled = Pick::new("Rolled up", Action::RollPanel(panel)).chosen(layout.is_collapsed(panel));
            entries.push(rolled.into());
            Item::Menu(panel.label().to_string(), entries)
        })
        .collect();
    let tools = vec![
        ribbon.command(Glyph::CloseTab, Command::CloseTab),
        ribbon.command(Glyph::PreviousTab, Command::PreviousTab),
        ribbon.command(Glyph::NextTab, Command::NextTab),
        ribbon.list(Glyph::Panels, "Panels", panels).hint("Which side each panel sits on, and which are rolled up"),
    ];
    ribbon.group(ui, "WINDOW", tools);
}

/// Carry out one of the group's entries.
pub(super) fn perform(app: &mut App, action: Action) {
    match action {
        Action::OpenRecent(index) => {
            if let Some(path) = app.settings.recent_files.get(index).cloned() {
                app.open_path(&path);
            }
        }
        Action::ClearRecent => {
            app.settings.recent_files.clear();
            app.persist();
        }
        Action::PanelSide(panel, side) => {
            let index = app.settings.layout.panels(side).len();
            app.settings.layout.move_to(panel, side, index);
        }
        Action::RollPanel(panel) => app.settings.layout.toggle_collapsed(panel),
        _ => {}
    }
}
