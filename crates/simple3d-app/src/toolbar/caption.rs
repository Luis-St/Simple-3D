//! The short names written under the icons. The full name stays in the tooltip, but under a 48 px
//! icon only a word or two fits, so each command gets one here.

use simple3d_core::keymap::Command;

/// The name under a command's icon.
pub(super) fn of(command: Command) -> Option<&'static str> {
    use Command::*;
    Some(match command {
        New => "New",
        Open => "Open",
        Import => "Import",
        CloseTab => "Close tab",
        NextTab => "Next tab",
        PreviousTab => "Prev. tab",
        RepeatDuplicate => "Repeat",
        AlignDistribute => "Align",
        OntoFace => "Onto face",
        Group => "Group",
        MakeComponent => "Component",
        NewComponent => "New comp.",
        AddWorkplane => "Workplane",
        ToggleSection => "Section",
        ConvertToMesh => "To mesh",
        Reassemble => "Reassemble",
        Pattern => "Pattern",
        DisplayShaded => "Shaded",
        DisplayShadedEdges => "Edges",
        DisplayWireframe => "Wireframe",
        MeasureTool => "Measure",
        ToggleDocks => "Docks",
        ResetLayout => "Reset",
        MeshFunction => "Function",
        CutOnFace => "Cut face",
        HoleTool => "Hole",
        Rejoin => "Rejoin",
        RoundEdges => "Round",
        SimplifyMesh => "Simplify",
        SplitIntoPieces => "Split",
        ToggleNegative => "Negative",
        ToggleVisibility => "Visibility",
        MoveUp => "Up",
        MoveDown => "Down",
        FrameSelection => "Frame sel.",
        ToggleBoundingBox => "Bounds",
        ToggleGrid => "Grid",
        ToggleAxisX => "X axis",
        ToggleAxisY => "Y axis",
        ToggleAxisZ => "Z axis",
        ViewTop => "Top",
        ViewBottom => "Bottom",
        ViewFront => "Front",
        ViewBack => "Back",
        ViewLeft => "Left",
        ViewRight => "Right",
        ViewIsometric => "Iso",
        _ => return None,
    })
}
