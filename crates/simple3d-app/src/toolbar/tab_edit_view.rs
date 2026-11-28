//! The Edit and View tabs: history, the clipboard and the tree, then the camera and what is drawn.

use super::*;
use crate::icon::Glyph;

pub(super) fn edit(ribbon: &mut Ribbon<'_>, ui: &mut egui::Ui) {
    // Undo and redo say what they would take back, as the Edit menu does.
    let mut undo = ribbon.command(Glyph::Undo, Command::Undo);
    if let Some(label) = ribbon.app.history.undo_label() {
        undo = undo.hint(format!("Undo {label}"));
    }
    let mut redo = ribbon.command(Glyph::Redo, Command::Redo);
    if let Some(label) = ribbon.app.history.redo_label() {
        redo = redo.hint(format!("Redo {label}"));
    }
    ribbon.group(ui, "HISTORY", vec![undo, redo]);

    let clipboard = vec![
        ribbon.command(Glyph::Copy, Command::Copy),
        ribbon.command(Glyph::Scissors, Command::Cut),
        ribbon.command(Glyph::Paste, Command::Paste),
        ribbon.command(Glyph::Duplicate, Command::Duplicate),
    ];
    ribbon.group(ui, "CLIPBOARD", clipboard);

    let object = vec![
        ribbon.command(Glyph::Edit, Command::Rename),
        ribbon.command(Glyph::Eye, Command::ToggleVisibility),
        ribbon.command(Glyph::Negative, Command::ToggleNegative),
        ribbon.command(Glyph::Delete, Command::Delete),
    ];
    ribbon.group(ui, "OBJECT", object);

    let order =
        vec![ribbon.command(Glyph::MoveUp, Command::MoveUp), ribbon.command(Glyph::MoveDown, Command::MoveDown)];
    ribbon.group(ui, "ORDER", order);
}

pub(super) fn view(ribbon: &mut Ribbon<'_>, ui: &mut egui::Ui) {
    let navigate = vec![
        ribbon.command(Glyph::FrameSelection, Command::FrameSelection),
        ribbon.command(Glyph::FrameAll, Command::FrameAll),
    ];
    ribbon.group(ui, "NAVIGATE", navigate);

    let views = [
        (Glyph::ViewTop, Command::ViewTop),
        (Glyph::ViewFront, Command::ViewFront),
        (Glyph::ViewRight, Command::ViewRight),
        (Glyph::ViewBottom, Command::ViewBottom),
        (Glyph::ViewBack, Command::ViewBack),
        (Glyph::ViewLeft, Command::ViewLeft),
        (Glyph::ViewIsometric, Command::ViewIsometric),
    ]
    .map(|(glyph, command)| ribbon.command(glyph, command));
    ribbon.group(ui, "VIEWS", views.into());

    let display = [
        (Glyph::Shaded, Command::DisplayShaded),
        (Glyph::ShadedEdges, Command::DisplayShadedEdges),
        (Glyph::Wireframe, Command::DisplayWireframe),
    ]
    .map(|(glyph, command)| ribbon.command(glyph, command));
    ribbon.group(ui, "DISPLAY", display.into());

    let show = [
        (Glyph::Grid, Command::ToggleGrid),
        (Glyph::AxisX, Command::ToggleAxisX),
        (Glyph::AxisY, Command::ToggleAxisY),
        (Glyph::AxisZ, Command::ToggleAxisZ),
        (Glyph::BoundingBox, Command::ToggleBoundingBox),
    ]
    .map(|(glyph, command)| ribbon.command(glyph, command));
    ribbon.group(ui, "SHOW", show.into());

    let layout = vec![
        ribbon.command(Glyph::Docks, Command::ToggleDocks),
        ribbon.command(Glyph::ResetLayout, Command::ResetLayout),
    ];
    ribbon.group(ui, "LAYOUT", layout);
}
