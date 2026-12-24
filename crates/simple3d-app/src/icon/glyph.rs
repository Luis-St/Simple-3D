//! Which icon is which.

/// Every glyph the interface draws: tools, then outliner marks, then primitive silhouettes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    // Tools.
    Move,
    Rotate,
    Resize,
    Scale,
    Measure,
    /// A face pulled out of a slab: the push/pull tool (issue 73).
    PushPull,
    /// The revolve tool (issue 74).
    Revolve,
    /// A bump in a surface under a dashed brush circle: the brush (issue 127).
    Brush,
    /// A square with one corner rounded off: the edge rounding tool (issue 88).
    Round,
    /// Squares spread along a curve: the align and distribute tool (issue 70).
    Arrange,
    /// A shape and its mirror image across a dashed line: the mirror tool (issue 122).
    Mirror,
    Pattern,
    /// A square, a circle and a triangle beside a plus: the shapes without an icon of their own.
    MoreShapes,
    /// An outline of a line, an arc and corner points on a grid: the sketch tool (issue 74).
    Sketch,
    /// A pencil: change what a list entry holds, such as a workplane (issue 125).
    Edit,
    // Sketch tools (issue 74), drawn as what each puts down, with its clicked points as dots.
    SketchLine,
    SketchRectangle,
    SketchCentreRectangle,
    SketchCircle,
    SketchThreePointCircle,
    SketchArc,
    SketchThreePointArc,
    SketchPolygon,
    SketchSpline,
    SketchControlSpline,
    SketchPoint,
    SketchCentreLine,
    SketchThreePointRectangle,
    SketchRoundedRectangle,
    SketchTwoPointCircle,
    SketchTangentArc,
    SketchOuterPolygon,
    SketchSlot,
    SketchOverallSlot,
    SketchArcSlot,
    SketchEllipse,
    SketchEllipseArc,
    /// The pointer: select and drag what is drawn.
    SketchSelect,
    SketchTrim,
    SketchFillet,
    SketchDimension,
    SketchExtend,
    SketchSplit,
    SketchChamfer,
    SketchOffset,
    SketchMirror,
    SketchLinearPattern,
    SketchCircularPattern,
    SketchMove,
    SketchRotate,
    SketchScale,
    /// A closed area filled in: pick the regions a solid is made from.
    SketchCopyEdges,
    // Sketch constraints (issue 74): the tool tiles and the marks drawn beside what they hold.
    ConstrainCoincident,
    ConstrainOnCurve,
    ConstrainMidpoint,
    ConstrainHorizontal,
    ConstrainVertical,
    ConstrainParallel,
    ConstrainPerpendicular,
    ConstrainTangent,
    ConstrainEqual,
    ConstrainSymmetric,
    ConstrainFix,
    // Ribbon actions (issue 78): the commands that only had a menu entry before the toolbar.
    New,
    Open,
    Save,
    SaveAs,
    Import,
    Export,
    Undo,
    Redo,
    Copy,
    /// Scissors: cut to the clipboard, not the cut-on-a-face tool.
    Scissors,
    Paste,
    Duplicate,
    RepeatDuplicate,
    MoveUp,
    MoveDown,
    /// A box resting on a face under an arrow: the onto-face mode (issue 118).
    OntoFace,
    /// A box sliced in two along a dashed line: cut on a face (issue 130).
    CutOnFace,
    /// A slab with a round opening under a drill's arrow: the hole tool.
    Hole,
    /// Three dots: the tools not shown.
    More,
    /// Two halves pushed back together: rejoin a split.
    Rejoin,
    /// A coarse polygon of few facets: simplify a mesh (issue 106).
    Simplify,
    /// A wave over a baseline: a function over a mesh's surface (issue 81).
    MeshFunction,
    /// A mesh turned back into a box: reassemble (issue 108).
    Reassemble,
    /// The component mark with a plus: a new, empty component (issue 113).
    NewComponent,
    /// A tilted plane with a grid: a workplane (issue 125).
    Workplane,
    FrameAll,
    FrameSelection,
    ViewTop,
    ViewBottom,
    ViewFront,
    ViewBack,
    ViewLeft,
    ViewRight,
    ViewIsometric,
    AxisX,
    AxisY,
    AxisZ,
    BoundingBox,
    /// A window with its side docks: show or hide them.
    Docks,
    ResetLayout,
    /// A box with a plus: keep the selection on the palette.
    LibrarySelection,
    /// Stacked boxes with a plus: keep the whole project on the palette.
    LibraryProject,
    Keyboard,
    /// A magnet: the geometry snap mode (issue 68).
    Magnet,
    /// A window with a tab: where an opened model goes (issue 107).
    OpenTarget,
    /// A chip: the render engine (issue 66).
    Engine,
    ReduceMotion,
    About,
    /// A page with a clock: open one of the files opened last.
    OpenRecent,
    /// A tab with a cross: close the document.
    CloseTab,
    /// Two tabs with an arrow to the left or right: go to the neighbouring document.
    PreviousTab,
    NextTab,
    /// A window split into panes: where each side panel sits.
    Panels,
    // Object actions.
    Group,
    Delete,
    // Booleans.
    Union,
    Difference,
    Intersection,
    // View.
    Shaded,
    ShadedEdges,
    Wireframe,
    Grid,
    /// The section plane cutting the model (issue 71).
    Section,
    // Outliner marks.
    Eye,
    EyeOff,
    /// A hole: the negative part toggle (issue 119).
    Negative,
    Bracket,
    Warning,
    /// Geometry a node owns outright, not a primitive (issue 80).
    Mesh,
    /// A shape cut into smaller pieces (issue 82).
    Split,
    /// A component placed in the tree (issue 113).
    Component,
    /// An outline swept into a solid by push/pull (issue 73).
    Extrusion,
    /// A sketch and the solid made from it (issue 74).
    SketchSolid,
    // Primitive silhouettes.
    Box,
    RoundedBox,
    ChamferedBox,
    Wedge,
    Prism,
    Sphere,
    Cap,
    Cylinder,
    Tube,
    Capsule,
    Torus,
    Cone,
    Pyramid,
    Polyhedron,
    Plate,
    Disc,
    Ring,
    Slot,
    HexNut,
    HexStandoff,
    ScrewHole,
    ThreadedRod,
    Gear,
    /// A ring with teeth on its inside.
    InternalGear,
    /// A straight bar of teeth.
    Rack,
    /// A cone of teeth seen from the side.
    BevelGear,
    /// A screw with deep, broad threads.
    Worm,
    /// A wheel with round seats between its teeth.
    Sprocket,
    Spring,
}

impl Glyph {
    /// A primitive's silhouette by registry id; unknown ids fall back to the box so the tile is clickable.
    pub fn for_primitive(type_id: &str) -> Glyph {
        match type_id {
            "box" => Glyph::Box,
            "rounded_box" => Glyph::RoundedBox,
            "chamfered_box" => Glyph::ChamferedBox,
            "wedge" => Glyph::Wedge,
            "prism" => Glyph::Prism,
            "sphere" => Glyph::Sphere,
            "spherical_cap" => Glyph::Cap,
            "cylinder" => Glyph::Cylinder,
            "tube" => Glyph::Tube,
            "capsule" => Glyph::Capsule,
            "torus" => Glyph::Torus,
            "cone" => Glyph::Cone,
            "pyramid" | "regular_pyramid" => Glyph::Pyramid,
            "tetrahedron" | "octahedron" | "dodecahedron" | "icosahedron" => Glyph::Polyhedron,
            "plate" => Glyph::Plate,
            "disc" => Glyph::Disc,
            "ring" => Glyph::Ring,
            "slot" => Glyph::Slot,
            "hex_nut" => Glyph::HexNut,
            "hex_standoff" => Glyph::HexStandoff,
            "screw_hole" => Glyph::ScrewHole,
            "threaded_rod" => Glyph::ThreadedRod,
            "spur_gear" => Glyph::Gear,
            "internal_gear" => Glyph::InternalGear,
            "gear_rack" => Glyph::Rack,
            "bevel_gear" => Glyph::BevelGear,
            "worm" => Glyph::Worm,
            "sprocket" => Glyph::Sprocket,
            "spring" => Glyph::Spring,
            _ => Glyph::Box,
        }
    }
}
