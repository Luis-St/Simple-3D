//! The Solid and Mesh tabs: making, changing, combining and placing bodies.

use super::*;
use crate::gizmo::Mode;
use crate::icon::Glyph;
use simple3d_core::primitive;

/// The primitives with an icon of their own in the Create group; the rest are under More shapes.
const QUICK_PRIMITIVES: [&str; 3] = ["box", "cylinder", "sphere"];

/// A transform mode's tool, named as the menu names it.
pub(super) fn mode_tool(ribbon: &Ribbon<'_>, mode: Mode) -> Tool {
    let (glyph, command) = tool(mode);
    let mut tool = ribbon.command(glyph, command);
    tool.label = mode.label().to_string();
    tool.caption = mode.label().to_string();
    tool
}

/// A primitive's tool, named after its registry entry, with its presets.
fn primitive_tool(ribbon: &Ribbon<'_>, spec: &'static primitive::PrimitiveSpec) -> Tool {
    ribbon
        .action(Glyph::for_primitive(spec.type_id), spec.label, Action::AddPrimitive(spec.type_id, None))
        .hint("Hold the settings key while clicking to choose its size first")
        .items([Item::Forms(spec)])
}

/// Every primitive without an icon of its own, by category.
fn more_shapes() -> Vec<Item> {
    let rest = |category| {
        let of_it = primitive::REGISTRY.iter().filter(move |s| s.category == category);
        of_it.filter(|s| !QUICK_PRIMITIVES.contains(&s.type_id)).collect()
    };
    primitive::categories().into_iter().map(|category| Item::Shapes(category, rest(category))).collect()
}

/// The group tool: around the selection, or empty, for shapes to be put into it.
fn group_tool(ribbon: &Ribbon<'_>) -> Tool {
    let tool = ribbon.command(Glyph::Group, Command::Group);
    let default = Pick::new("Default", Action::Run(Command::Group)).detail("the selection").enabled(tool.enabled);
    let empty = GroupOp::ALL
        .into_iter()
        .map(|op| Pick::new(format!("Empty {} group", op.label().to_lowercase()), Action::AddGroup(op)).into());
    tool.items([default.into(), Item::Separator].into_iter().chain(empty))
}

/// The keys that change a drag, for the move tool's tooltip.
pub(super) fn drag_keys(app: &App) -> String {
    let mut text =
        "Hold Alt to drag freely, Shift to snap coarsely,\nCtrl to resize about the centre or keep proportions."
            .to_string();
    let snap_key = app.keymap.shortcut_text(Command::SnapToGeometry);
    if app.settings.geometry_snap == SnapMode::WhileHeld && !snap_key.is_empty() {
        text += &format!("\nHold {snap_key} to snap a drag onto another body.");
        if app.snap_holds_ctrl() {
            text += "\nA face pulled with it held snaps rather than resizing about the centre.";
        }
    }
    text
}

/// The move tool, shown on every tab.
pub(super) fn pinned(ribbon: &mut Ribbon<'_>, ui: &mut egui::Ui) {
    let tools = vec![mode_tool(ribbon, Mode::Move).hint(drag_keys(ribbon.app))];
    // No group name: the icon's own name already says Move.
    ribbon.group(ui, "", tools);
}

/// The sketch and the shapes, which both interfaces start with.
pub(super) fn shapes(ribbon: &Ribbon<'_>) -> Vec<Tool> {
    let mut tools = vec![ribbon.command(Glyph::Sketch, Command::Sketch)];
    let quick = QUICK_PRIMITIVES.into_iter().filter_map(primitive::lookup);
    tools.extend(quick.map(|spec| primitive_tool(ribbon, spec)));
    let mut more = more_shapes();
    // The saved shapes too, since the simple interface has no palette to find them on.
    let saved = ribbon.app.library.iter().enumerate();
    let saved: Vec<Item> =
        saved.map(|(index, entry)| Pick::new(entry.name.clone(), Action::AddSaved(index)).into()).collect();
    if !saved.is_empty() {
        more.extend([Item::Separator, Item::Menu("Saved".to_string(), saved)]);
    }
    tools.push(ribbon.list(Glyph::MoreShapes, "More shapes", more).caption("More").hint("Every other shape, by kind"));
    tools
}

/// The booleans, as actions rather than modes: dimmed with the reason when the selection cannot be
/// combined.
pub(super) fn booleans(ribbon: &Ribbon<'_>) -> Vec<Tool> {
    let blocked = combine_blocked(ribbon.app.selection.len());
    let mut combine: Vec<Tool> = [
        (GroupOp::Union, Glyph::Union),
        (GroupOp::Difference, Glyph::Difference),
        (GroupOp::Intersection, Glyph::Intersection),
    ]
    .into_iter()
    .map(|(op, glyph)| {
        ribbon
            .action(glyph, op.label(), Action::Combine(op))
            .enabled(blocked.is_none())
            .hint(blocked.map(str::to_string).unwrap_or_else(|| format!("{} of the selection", op.label())))
    })
    .collect();
    combine.push(group_tool(ribbon));
    combine
}

pub(super) fn solid(ribbon: &Ribbon<'_>) -> Vec<Group> {
    let mut groups = Vec::new();
    let app = ribbon.app;

    let mut create = shapes(ribbon);
    let pattern = ribbon.command(Glyph::Pattern, Command::Pattern).items(preset_lists::pattern());
    create.push(if app.selection.is_empty() { pattern.hint(crate::app_chrome::EMPTY_PATTERN) } else { pattern });
    create.push(mode_tool(ribbon, Mode::Revolve).presets(preset_lists::revolve()));
    groups.push(Group::new("CREATE", create));

    let modify = vec![
        mode_tool(ribbon, Mode::PushPull),
        ribbon.command(Glyph::Round, Command::RoundEdges).presets(preset_lists::round(app)),
        ribbon.command(Glyph::Split, Command::SplitIntoPieces).presets(preset_lists::split(app)),
        ribbon.command(Glyph::CutOnFace, Command::CutOnFace).presets(preset_lists::cut(app)),
        ribbon.command(Glyph::Hole, Command::HoleTool).presets(preset_lists::hole(app)),
        ribbon.command(Glyph::Rejoin, Command::Rejoin),
    ];
    groups.push(Group::new("MODIFY", modify));

    groups.push(Group::new("COMBINE", booleans(ribbon)));

    let transform = [Mode::Rotate, Mode::Resize, Mode::Scale].map(|mode| mode_tool(ribbon, mode));
    groups.push(Group::new("TRANSFORM", transform.into()));

    let arrange = vec![
        ribbon.command(Glyph::Arrange, Command::AlignDistribute).presets(preset_lists::arrange()),
        ribbon.command(Glyph::OntoFace, Command::OntoFace),
        ribbon.command(Glyph::Mirror, Command::Mirror).presets(preset_lists::mirror()),
        ribbon.command(Glyph::Duplicate, Command::Duplicate),
        ribbon.command(Glyph::RepeatDuplicate, Command::RepeatDuplicate),
    ];
    groups.push(Group::new("ARRANGE", arrange));

    let construct = vec![
        ribbon.command(Glyph::Workplane, Command::AddWorkplane).presets(preset_lists::workplane(app)),
        ribbon
            .command(Glyph::Section, Command::ToggleSection)
            .hint("Drag the grip in the plane to slide it")
            .presets(preset_lists::section()),
    ];
    groups.push(Group::new("CONSTRUCT", construct));

    let inspect = vec![ribbon.command(Glyph::Measure, Command::MeasureTool).hint("Measure between two features")];
    groups.push(Group::new("INSPECT", inspect));

    let component = vec![
        ribbon.command(Glyph::Component, Command::MakeComponent),
        ribbon.command(Glyph::NewComponent, Command::NewComponent),
    ];
    groups.push(Group::new("COMPONENT", component));
    groups
}

pub(super) fn mesh(ribbon: &Ribbon<'_>) -> Vec<Group> {
    let mut groups = Vec::new();
    let convert = vec![
        ribbon.command(Glyph::Mesh, Command::ConvertToMesh),
        ribbon.command(Glyph::Reassemble, Command::Reassemble).presets(preset_lists::reassemble()),
    ];
    groups.push(Group::new("CONVERT", convert));

    let modify = vec![
        mode_tool(ribbon, Mode::Brush).items(preset_lists::brush(ribbon.app)),
        ribbon.command(Glyph::Simplify, Command::SimplifyMesh).presets(preset_lists::simplify()),
        ribbon.command(Glyph::MeshFunction, Command::MeshFunction).presets(preset_lists::shape()),
    ];
    groups.push(Group::new("MODIFY", modify));
    groups
}
