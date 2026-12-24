//! The simple interface's one row: the file, the shapes, what can be done on a face, and what can be
//! done with what is selected. The groups that never change stand first, so the shapes stay where
//! they were; only the selection's own group comes and goes. Everything else is under More, by the
//! tab the advanced interface has it on.

use super::*;
use crate::gizmo::Mode;
use crate::icon::Glyph;

pub(super) fn groups(ribbon: &Ribbon<'_>) -> Vec<Group> {
    let app = ribbon.app;
    let mut groups = vec![Group::new("PROJECT", project(ribbon)), Group::new("CREATE", tab_solid::shapes(ribbon))];
    let sketched = app.scene.has_sketch();
    // These work on one object, so with several selected their room goes to combining them.
    if app.selection.len() < 2 && (app.evaluated.bounds.is_some() || sketched) {
        groups.push(Group::new("ON A FACE", on_a_face(ribbon, sketched)));
    }
    match app.selection.len() {
        0 => {}
        1 => groups.push(Group::new("SELECTED OBJECT", one(ribbon))),
        _ => groups.push(Group::new("SELECTED OBJECTS", several(ribbon))),
    }
    groups.push(Group::new("", vec![more(ribbon)]));
    groups
}

fn project(ribbon: &Ribbon<'_>) -> Vec<Tool> {
    let file = tab_utilities::file(ribbon).into_iter().map(Tool::into_item).collect();
    vec![
        ribbon.list(Glyph::Open, "File", file).hint("New, open, save, import and export"),
        ribbon.command(Glyph::Undo, Command::Undo),
        ribbon.command(Glyph::Redo, Command::Redo),
    ]
}

fn on_a_face(ribbon: &Ribbon<'_>, sketched: bool) -> Vec<Tool> {
    let mut tools = vec![
        ribbon.command(Glyph::Hole, Command::HoleTool).presets(preset_lists::hole(ribbon.app)),
        tab_solid::mode_tool(ribbon, Mode::PushPull).hint("Pull a face out to add material, or push it in to cut"),
        ribbon.command(Glyph::Round, Command::RoundEdges).presets(preset_lists::round(ribbon.app)),
    ];
    if sketched {
        tools.push(tab_solid::mode_tool(ribbon, Mode::Revolve).presets(preset_lists::revolve()));
    }
    tools
}

/// What a single object takes, with what only its kind does in front of the general tools.
fn one(ribbon: &Ribbon<'_>) -> Vec<Tool> {
    let app = ribbon.app;
    let mut tools = Vec::new();
    if let Some(node) = app.primary().and_then(|id| app.scene.get(id)) {
        if node.is_mesh() {
            tools.push(tab_solid::mode_tool(ribbon, Mode::Brush).items(preset_lists::brush(app)));
            tools.push(ribbon.command(Glyph::Simplify, Command::SimplifyMesh).presets(preset_lists::simplify()));
        }
        if node.is_split() {
            tools.push(ribbon.command(Glyph::Rejoin, Command::Rejoin));
        }
    }
    tools.extend(turn_and_size(ribbon));
    tools.push(ribbon.command(Glyph::Mirror, Command::Mirror).presets(preset_lists::mirror()));
    tools.push(ribbon.command(Glyph::Pattern, Command::Pattern).items(preset_lists::pattern()));
    tools.push(
        ribbon.command(Glyph::Negative, Command::ToggleNegative).hint("Cut this object out of what it stands in"),
    );
    tools.extend(copy_and_delete(ribbon));
    tools
}

fn several(ribbon: &Ribbon<'_>) -> Vec<Tool> {
    let mut tools = tab_solid::booleans(ribbon);
    tools.push(ribbon.command(Glyph::Arrange, Command::AlignDistribute).presets(preset_lists::arrange()));
    tools.extend(turn_and_size(ribbon));
    tools.extend(copy_and_delete(ribbon));
    tools
}

fn turn_and_size(ribbon: &Ribbon<'_>) -> [Tool; 2] {
    [Mode::Rotate, Mode::Resize].map(|mode| tab_solid::mode_tool(ribbon, mode))
}

fn copy_and_delete(ribbon: &Ribbon<'_>) -> [Tool; 2] {
    [ribbon.command(Glyph::Duplicate, Command::Duplicate), ribbon.command(Glyph::Delete, Command::Delete)]
}

/// Every tool there is, by tab and group.
fn more(ribbon: &Ribbon<'_>) -> Tool {
    let tabs = Tab::ALL.into_iter().map(|tab| {
        let mut items = Vec::new();
        for group in groups_of(ribbon, tab) {
            if !items.is_empty() {
                items.push(Item::Separator);
            }
            items.extend(group.tools.into_iter().map(Tool::into_item));
        }
        let name = tab.label();
        Item::Menu(format!("{}{}", &name[..1], name[1..].to_lowercase()), items)
    });
    ribbon.list(Glyph::More, "All tools", tabs.collect()).hint("Every tool, by kind")
}
