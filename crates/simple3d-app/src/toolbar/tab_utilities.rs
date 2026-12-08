//! The Utilities tab: files, the primitive palette, the settings, the window and the about window.

use super::*;
use crate::icon::Glyph;

pub(super) fn utilities(ribbon: &mut Ribbon<'_>, ui: &mut egui::Ui) {
    let app = ribbon.app;

    let file = [
        (Glyph::New, Command::New),
        (Glyph::Open, Command::Open),
        (Glyph::Save, Command::Save),
        (Glyph::SaveAs, Command::SaveAs),
        (Glyph::Import, Command::Import),
    ]
    .map(|(glyph, command)| ribbon.command(glyph, command));
    let mut file = Vec::from(file);
    file.insert(2, tab_window::recent(ribbon));
    file.push(ribbon.command(Glyph::Export, Command::Export).presets(preset_lists::export()));
    ribbon.group(ui, "FILE", file);

    let has_selection = !app.selection.is_empty();
    let has_content = !app.scene.node(app.scene.root()).children.is_empty();
    let library = vec![
        ribbon
            .action(Glyph::LibrarySelection, "Save selection as primitive", Action::SaveSelectionAsPrimitive)
            .caption("Selection")
            .hint("Keep the selection on the palette, to use in any project")
            .enabled(has_selection),
        ribbon
            .action(Glyph::LibraryProject, "Save project as primitive", Action::SaveProjectAsPrimitive)
            .caption("Project")
            .hint("Keep the whole document on the palette, to use in any project")
            .enabled(has_content),
    ];
    ribbon.group(ui, "LIBRARY", library);

    // The settings that were spread over the menus and the status bar, in one place.
    let snap_key = app.keymap.shortcut_text(Command::SnapToGeometry);
    let snap = SnapMode::ALL
        .into_iter()
        .map(|mode| {
            let held = if mode == SnapMode::WhileHeld { snap_key.as_str() } else { "" };
            Pick::new(mode.label(), Action::SetSnap(mode))
                .detail(held)
                .hint(mode.description())
                .chosen(app.settings.geometry_snap == mode)
                .into()
        })
        .collect();
    let open_in = OpenTarget::ALL
        .into_iter()
        .map(|target| {
            Pick::new(target.label(), Action::SetOpenTarget(target))
                .hint(target.description())
                .chosen(app.settings.open_target == target)
                .into()
        })
        .collect();
    let engine = RenderEngine::ALL
        .into_iter()
        .map(|option| {
            Pick::new(option.label(), Action::SetEngine(option))
                .hint(option.description())
                .chosen(app.settings.render_engine == option)
                .into()
        })
        .collect();
    let settings = vec![
        ribbon
            .action(Glyph::Keyboard, "Keyboard and mouse", Action::Open(Modal::Keymap))
            .caption("Keys")
            .hint("Rebind commands and pick a keymap preset"),
        ribbon
            .list(Glyph::Magnet, "Snap to geometry", snap)
            .caption("Snap")
            .hint("When a drag snaps onto other bodies"),
        ribbon
            .list(Glyph::OpenTarget, "Open a model in", open_in)
            .caption("Open in")
            .hint("Where a model opened from outside goes"),
        ribbon.list(Glyph::Engine, "Render engine", engine).caption("Engine").hint("What draws the viewport"),
        ribbon
            .action(Glyph::ReduceMotion, "Reduce motion", Action::ToggleReduceMotion)
            .caption("Motion")
            .hint("Turn the camera to a new view instantly, with no transition")
            .active(app.settings.reduce_motion),
    ];
    ribbon.group(ui, "SETTINGS", settings);

    tab_window::window(ribbon, ui);

    let help = vec![ribbon.action(Glyph::About, "About Simple 3D", Action::Open(Modal::About)).caption("About")];
    ribbon.group(ui, "HELP", help);
}
