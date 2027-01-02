//! Every bindable command, and its interface area.

use serde::{Deserialize, Serialize};

/// Everything bindable; adding one here puts it in the keymap editor under its area.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Command {
    New,
    Open,
    CloseTab,
    NextTab,
    PreviousTab,
    Save,
    SaveAs,
    Import,
    Export,
    Quit,

    Undo,
    Redo,
    Copy,
    Cut,
    Paste,
    Duplicate,
    RepeatDuplicate,
    Delete,
    Group,
    Pattern,
    MakeComponent,
    NewComponent,
    ConvertToMesh,
    SimplifyMesh,
    MeshFunction,
    RoundEdges,
    Reassemble,
    SplitIntoPieces,
    CutOnFace,
    HoleTool,
    Sketch,
    Rejoin,
    Rename,
    ToggleVisibility,
    ToggleNegative,
    MoveUp,
    MoveDown,

    FrameSelection,
    FrameAll,
    ZoomToPointer,
    ViewTop,
    ViewBottom,
    ViewFront,
    ViewBack,
    ViewLeft,
    ViewRight,
    ViewIsometric,
    ToggleGrid,
    ToggleAxisX,
    ToggleAxisY,
    ToggleAxisZ,
    ToggleSection,
    AddWorkplane,
    DisplayShaded,
    DisplayShadedEdges,
    DisplayWireframe,
    ToggleBoundingBox,
    ToggleDocks,
    ResetLayout,
    ToggleInterface,
    CommandSearch,

    ModeMove,
    ModeRotate,
    /// Resize and scale were two tools; keymap files keep the first one's name.
    #[serde(rename = "mode_resize")]
    ModeSize,
    ModePushPull,
    ModeRevolve,
    ModeBrush,
    BrushSmaller,
    BrushLarger,
    BrushWeaker,
    BrushStronger,
    MeasureTool,
    AlignDistribute,
    OntoFace,
    Mirror,
    SnapToGeometry,
    AddWithSettings,
    NudgeLeft,
    NudgeRight,
    NudgeUp,
    NudgeDown,
    NudgeAway,
    NudgeToward,
}

/// The keymap editor's command groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Area {
    File,
    Edit,
    View,
    Manipulate,
}

impl Area {
    pub const ALL: [Area; 4] = [Area::File, Area::Edit, Area::View, Area::Manipulate];

    pub fn label(self) -> &'static str {
        match self {
            Area::File => "File",
            Area::Edit => "Edit",
            Area::View => "View",
            Area::Manipulate => "Manipulate",
        }
    }
}
