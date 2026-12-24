//! What each command is called on screen.

use super::*;

impl Command {
    pub fn label(self) -> &'static str {
        use Command::*;
        match self {
            New => "New project",
            Open => "Open project",
            CloseTab => "Close the open document",
            NextTab => "Next document",
            PreviousTab => "Previous document",
            Save => "Save",
            SaveAs => "Save as",
            Import => "Import a model",
            Export => "Export",
            Quit => "Quit",
            Undo => "Undo",
            Redo => "Redo",
            Copy => "Copy",
            Cut => "Cut",
            Paste => "Paste",
            Duplicate => "Duplicate",
            RepeatDuplicate => "Duplicate, repeating the last move",
            Delete => "Delete",
            Group => "Group selection",
            Pattern => "Make a pattern of the selection",
            MakeComponent => "Make a component of the group",
            NewComponent => "New component",
            ConvertToMesh => "Convert to a mesh",
            SimplifyMesh => "Simplify the mesh",
            MeshFunction => "Apply a function to the mesh",
            RoundEdges => "Round or bevel edges",
            Reassemble => "Reassemble into objects",
            SplitIntoPieces => "Split into smaller pieces",
            CutOnFace => "Cut on a face",
            HoleTool => "Drill a hole",
            Sketch => "Sketch",
            AddWorkplane => "Add a workplane",
            Rejoin => "Join the pieces back together",
            Rename => "Rename",
            ToggleVisibility => "Toggle visibility",
            ToggleNegative => "Toggle negative part",
            MoveUp => "Move up among siblings",
            MoveDown => "Move down among siblings",
            FrameSelection => "Frame selection",
            FrameAll => "Frame all",
            ZoomToPointer => "Zoom towards the pointer (hold)",
            ViewTop => "View: top",
            ViewBottom => "View: bottom",
            ViewFront => "View: front",
            ViewBack => "View: back",
            ViewLeft => "View: left",
            ViewRight => "View: right",
            ViewIsometric => "View: isometric",
            ToggleGrid => "Show grid",
            ToggleAxisX => "Show the X axis",
            ToggleAxisY => "Show the Y axis",
            ToggleAxisZ => "Show the Z axis",
            ToggleSection => "Section view",
            DisplayShaded => "Display: shaded",
            DisplayShadedEdges => "Display: shaded with edges",
            DisplayWireframe => "Display: wireframe",
            ToggleBoundingBox => "Show bounding box",
            ToggleDocks => "Hide / show the side docks",
            ResetLayout => "Reset panel layout",
            ToggleInterface => "Switch between simple and advanced",
            CommandSearch => "Search commands",
            ModeMove => "Manipulator: move",
            ModeRotate => "Manipulator: rotate",
            ModeResize => "Manipulator: resize",
            ModeScale => "Manipulator: scale",
            ModePushPull => "Push / pull a face",
            ModeRevolve => "Revolve a face or sketch region",
            ModeBrush => "Brush a mesh",
            BrushSmaller => "Brush: smaller",
            BrushLarger => "Brush: larger",
            BrushWeaker => "Brush: weaker",
            BrushStronger => "Brush: stronger",
            MeasureTool => "Measure tool",
            AlignDistribute => "Align and distribute",
            OntoFace => "Put onto a face",
            Mirror => "Mirror",
            SnapToGeometry => "Snap to geometry (hold)",
            AddWithSettings => "Add a primitive with settings (hold)",
            NudgeLeft => "Nudge left",
            NudgeRight => "Nudge right",
            NudgeUp => "Nudge up",
            NudgeDown => "Nudge down",
            NudgeAway => "Nudge along third axis (+)",
            NudgeToward => "Nudge along third axis (-)",
        }
    }

    pub fn area(self) -> Area {
        use Command::*;
        match self {
            New | Open | CloseTab | NextTab | PreviousTab | Save | SaveAs | Import | Export | Quit => Area::File,
            Undo | Redo | Copy | Cut | Paste | Duplicate | RepeatDuplicate | Delete | Group | Pattern
            | MakeComponent | NewComponent | ConvertToMesh | SimplifyMesh | MeshFunction | RoundEdges | Reassemble
            | SplitIntoPieces | CutOnFace | HoleTool | Sketch | Rejoin | Rename | ToggleVisibility | ToggleNegative
            | MoveUp | MoveDown => Area::Edit,
            FrameSelection | FrameAll | ZoomToPointer | ViewTop | ViewBottom | ViewFront | ViewBack | ViewLeft
            | ViewRight | ViewIsometric | ToggleGrid | ToggleAxisX | ToggleAxisY | ToggleAxisZ | ToggleSection
            | AddWorkplane | DisplayShaded | DisplayShadedEdges | DisplayWireframe | ToggleBoundingBox
            | ToggleDocks | ResetLayout | ToggleInterface | CommandSearch => Area::View,
            ModeMove | ModeRotate | ModeResize | ModeScale | ModePushPull | ModeRevolve | ModeBrush | BrushSmaller
            | BrushLarger | BrushWeaker | BrushStronger | MeasureTool | AlignDistribute | OntoFace | Mirror
            | SnapToGeometry | AddWithSettings | NudgeLeft | NudgeRight | NudgeUp | NudgeDown | NudgeAway
            | NudgeToward => Area::Manipulate,
        }
    }
}
