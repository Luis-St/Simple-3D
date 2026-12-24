//! Whether a command can run now and whether it is in force, the same rules the menus apply, so the
//! toolbar dims and lights its icons by the state of what they start.

use crate::app::App;
use crate::gizmo::Mode;
use crate::icon::Glyph;
use simple3d_core::config::DisplayMode;
use simple3d_core::keymap::Command;

/// A transform tool's glyph and command. Driven from `Mode::ALL`, so every tool needs one.
pub fn tool(mode: Mode) -> (Glyph, Command) {
    match mode {
        Mode::Move => (Glyph::Move, Command::ModeMove),
        Mode::Rotate => (Glyph::Rotate, Command::ModeRotate),
        Mode::Resize => (Glyph::Resize, Command::ModeResize),
        Mode::Scale => (Glyph::Scale, Command::ModeScale),
        Mode::PushPull => (Glyph::PushPull, Command::ModePushPull),
        Mode::Revolve => (Glyph::Revolve, Command::ModeRevolve),
        Mode::Brush => (Glyph::Brush, Command::ModeBrush),
    }
}

/// Why a boolean button is disabled now, or `None`; shown verbatim in the tooltip.
pub fn combine_blocked(selection_len: usize) -> Option<&'static str> {
    match selection_len {
        0 => Some("Select two or more shapes to combine them"),
        1 => Some("One shape on its own has nothing to combine with"),
        _ => None,
    }
}

/// Whether `command` can run now.
pub(super) fn enabled(app: &App, command: Command) -> bool {
    use Command::*;
    let has_selection = !app.selection.is_empty();
    let single_mesh = app.selection.len() == 1 && app.primary().is_some_and(|id| app.scene.node(id).is_mesh());
    match command {
        Undo => app.history.can_undo(),
        Redo => app.history.can_redo(),
        Paste => app.clipboard.is_some(),
        Copy | Cut | Duplicate | RepeatDuplicate | Delete | Group | Rename | ToggleVisibility | ConvertToMesh
        | OntoFace | FrameSelection => has_selection,
        AlignDistribute => has_selection || app.arrange_tool.is_some(),
        MakeComponent => app.primary_is_group(),
        SimplifyMesh | MeshFunction | Reassemble => single_mesh,
        SplitIntoPieces => app.selection.len() == 1,
        Rejoin => app.selection.len() == 1 && app.primary().is_some_and(|id| app.scene.node(id).is_split()),
        ToggleNegative => app.can_toggle_negative(),
        MoveUp => app.can_reorder(-1),
        MoveDown => app.can_reorder(1),
        NextTab | PreviousTab => app.tab_count() > 1,
        _ => true,
    }
}

/// Whether `command` names a tool, mode or toggle that is in force now, so its icon is lit.
pub(super) fn active(app: &App, command: Command) -> bool {
    use Command::*;
    let settings = &app.scene.settings;
    match command {
        ModeMove | ModeRotate | ModeResize | ModeScale | ModePushPull | ModeRevolve | ModeBrush => {
            Mode::ALL.iter().any(|&mode| mode == app.mode && tool(mode).1 == command)
        }
        ToggleSection => settings.section.enabled,
        MeasureTool => app.measure.active,
        AlignDistribute => app.arrange_tool.is_some(),
        Mirror => app.mirror_tool.is_some(),
        Sketch => app.sketch_tool.is_some(),
        RoundEdges => app.round_tool.is_some(),
        SplitIntoPieces => app.split_tool.is_some(),
        CutOnFace => app.cut_tool.is_some(),
        HoleTool => app.hole_tool.is_some(),
        AddWorkplane => app.workplane_tool.is_some(),
        SimplifyMesh => app.simplify_tool.is_some(),
        MeshFunction => app.shape_tool.is_some(),
        Reassemble => app.reassemble_tool.is_some(),
        Pattern => app.pattern_tool.is_some(),
        DisplayShaded => app.settings.display_mode == DisplayMode::Shaded,
        DisplayShadedEdges => app.settings.display_mode == DisplayMode::ShadedWithEdges,
        DisplayWireframe => app.settings.display_mode == DisplayMode::Wireframe,
        ToggleGrid => settings.grid_visible,
        ToggleAxisX => settings.axes_visible[0],
        ToggleAxisY => settings.axes_visible[1],
        ToggleAxisZ => settings.axes_visible[2],
        ToggleBoundingBox => app.settings.show_bounding_box,
        ToggleDocks => !app.settings.layout.docks_hidden,
        _ => false,
    }
}
