//! The Utilities tab's window group, which took over what only the menu bar held.

use super::*;
use simple3d_core::config::{Panel, Side};

fn utilities(app: App) -> egui_kittest::Harness<'static, App> {
    let mut harness = harness_of(app, WINDOW);
    harness.get_by_label(Tab::Utilities.label()).click();
    harness.run_steps(3);
    harness
}

#[test]
fn the_menu_bar_only_entries_are_on_the_utilities_tab() {
    let harness = utilities(empty_app("toolbar-window"));
    let labels = [
        "Open recent",
        Command::CloseTab.label(),
        Command::PreviousTab.label(),
        Command::NextTab.label(),
        "Panels",
        "WINDOW",
    ];
    for label in labels {
        assert!(harness.query_by_label(label).is_some(), "the Utilities tab has no {label:?}");
    }
    // The window manager closes the window and quits, so the toolbar spends no icons on it.
    for label in ["Close window", Command::Quit.label()] {
        assert!(harness.query_by_label(label).is_none(), "the Utilities tab still has {label:?}");
    }
}

#[test]
fn open_recent_lists_the_recent_files_and_clears_them() {
    let mut app = empty_app("toolbar-recent");
    app.settings.recent_files = vec![std::path::PathBuf::from("/nowhere/bracket.s3d")];
    let mut harness = utilities(app);
    harness.get_by_label("Open recent").click();
    harness.run_steps(3);
    assert!(harness.query_by_label("bracket.s3d").is_some(), "the recent file is not listed");
    harness.get_by_label("Clear the list").click();
    harness.run_steps(2);
    assert!(harness.state().settings.recent_files.is_empty(), "Clear the list kept the files");
}

#[test]
fn open_recent_is_dimmed_with_no_recent_files() {
    let mut app = empty_app("toolbar-recent-none");
    app.settings.recent_files.clear();
    let ribbon = Ribbon::new(&app);
    assert!(!tab_window::recent(&ribbon).enabled, "Open recent is live with nothing to open");
}

#[test]
fn the_panels_entries_move_and_roll_up_a_panel() {
    let mut app = empty_app("toolbar-panels");
    let panel = Panel::ALL[0];
    let other = Side::ALL.into_iter().find(|&side| side != app.settings.layout.side_of(panel)).unwrap();
    perform(&mut app, Action::PanelSide(panel, other), false);
    assert_eq!(app.settings.layout.side_of(panel), other, "the panel did not move");
    let rolled = app.settings.layout.is_collapsed(panel);
    perform(&mut app, Action::RollPanel(panel), false);
    assert_ne!(app.settings.layout.is_collapsed(panel), rolled, "the panel did not roll up");
}

#[test]
fn the_move_tooltip_names_the_keys_that_change_a_drag() {
    let text = tab_solid::drag_keys(&empty_app("toolbar-drag-keys"));
    for key in ["Alt", "Shift", "Ctrl"] {
        assert!(text.contains(key), "the move tooltip does not say what {key} does: {text}");
    }
}
