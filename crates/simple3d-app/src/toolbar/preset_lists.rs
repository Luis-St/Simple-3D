//! The presets each tool offers, its default first. A tool that remembers its last settings opens on
//! those from its icon, so there "Default" is also the way back to the stock ones.

use super::preset::Preset;
use super::*;
use crate::arrange_tool::Side;
use crate::mirror_tool::MirrorBy;
use simple3d_core::config::{HoleHead, HoleSettings, SCREW_SIZES};
use simple3d_core::pattern;
use simple3d_core::scene::RoundKind;
use simple3d_core::unit::format_length;
use simple3d_export::Format;
use simple3d_geom::brush::{Brush, Mode};
use simple3d_geom::reassemble::Reassemble;
use simple3d_geom::shaping::{Function, Shaping};
use simple3d_geom::simplify::Simplify;
use simple3d_geom::tiling::{CellKind, Tiling};

/// What "Default" says on a tool whose icon reopens its last settings.
const STOCK: &str = "The stock settings; the icon itself opens on the ones used last";

fn pick(label: &str, preset: Preset) -> Pick {
    Pick::new(label, Action::Preset(preset))
}

fn length(app: &App, mm: f64) -> String {
    format!("{} {}", format_length(mm, app.unit()), app.unit().suffix())
}

pub(super) fn round(app: &App) -> Vec<Pick> {
    [
        ("Default", RoundKind::Round, 2.0),
        ("Fine round", RoundKind::Round, 0.5),
        ("Small round", RoundKind::Round, 1.0),
        ("Large round", RoundKind::Round, 5.0),
        ("Small chamfer", RoundKind::Chamfer, 0.5),
        ("Chamfer", RoundKind::Chamfer, 1.0),
        ("Large chamfer", RoundKind::Chamfer, 3.0),
    ]
    .map(|(label, kind, size)| pick(label, Preset::Round(kind, size)).detail(length(app, size)))
    .into()
}

pub(super) fn revolve() -> Vec<Pick> {
    [("Default", 360.0), ("Three quarters", 270.0), ("Half turn", 180.0), ("Quarter turn", 90.0)]
        .map(|(label, angle)| pick(label, Preset::Revolve(angle)).detail(format!("{angle} deg")))
        .into()
}

pub(super) fn split(app: &App) -> Vec<Pick> {
    let stock = Tiling::default();
    let of = |kind, size| Tiling { kind, size, ..stock };
    [
        ("Default", stock),
        ("Small squares", of(CellKind::Squares, 5.0)),
        ("Large squares", of(CellKind::Squares, 25.0)),
        ("Cubes", Tiling { layer: 10.0, ..stock }),
        ("Planks", Tiling { depth: 50.0, ..of(CellKind::Rectangles, 10.0) }),
        ("Triangles", of(CellKind::Triangles, 10.0)),
        ("Hexagons", of(CellKind::Hexagons, 10.0)),
    ]
    .map(|(label, tiling)| pick(label, Preset::Split(tiling)).detail(length(app, tiling.size)))
    .into_iter()
    .enumerate()
    .map(|(index, pick)| if index == 0 { pick.hint(STOCK) } else { pick })
    .collect()
}

pub(super) fn cut(app: &App) -> Vec<Pick> {
    let area = |label, side: f64| pick(label, Preset::Cut(Some([side, side]))).detail(length(app, side));
    vec![
        pick("Default", Preset::Cut(None)).detail("endless"),
        area("Small area", 20.0),
        area("Medium area", 50.0),
        area("Large area", 100.0),
    ]
}

pub(super) fn hole(app: &App) -> Vec<Pick> {
    let stock = HoleSettings::default();
    let of = |label: String, hole: HoleSettings| {
        pick(&label, Preset::Hole(hole)).detail(length(app, hole.diameter)).hint("Through the whole object")
    };
    let screws = SCREW_SIZES[..4].iter().flat_map(|size| {
        [HoleHead::Countersunk, HoleHead::Counterbored].map(|head| {
            of(format!("{} {}", size.name, head.label().to_lowercase()), HoleSettings { head, ..stock }.for_screw(size))
        })
    });
    std::iter::once(of("Default".to_string(), stock).hint(STOCK)).chain(screws).collect()
}

pub(super) fn arrange() -> Vec<Pick> {
    let centre = Some(Side::Centre);
    vec![
        pick("Default", Preset::Align([None; 3])).hint("Align, with no side chosen yet"),
        pick("Centre on each other", Preset::Align([centre; 3])),
        pick("Stack centred", Preset::Align([centre, centre, None])).hint("Centre in X and Y, keeping the heights"),
        pick("Level the bottoms", Preset::Align([None, None, Some(Side::Min)])),
        pick("Distribute along X", Preset::Distribute(0)),
        pick("Distribute along Y", Preset::Distribute(1)),
        pick("Distribute along Z", Preset::Distribute(2)),
        pick("Spread along a path", Preset::AlongPath),
    ]
}

pub(super) fn mirror() -> Vec<Pick> {
    vec![
        pick("Default", Preset::Mirror(MirrorBy::Axis, 0)).detail("axis X"),
        pick("Across Y", Preset::Mirror(MirrorBy::Axis, 1)).detail("axis Y"),
        pick("Across Z", Preset::Mirror(MirrorBy::Axis, 2)).detail("axis Z"),
        pick("Across an edge", Preset::Mirror(MirrorBy::Edge, 0)),
        pick("Across a drawn line", Preset::Mirror(MirrorBy::Line, 0)),
    ]
}

pub(super) fn workplane(app: &App) -> Vec<Pick> {
    let grid = |label, mm: f64| pick(label, Preset::Workplane(Some(mm))).detail(length(app, mm));
    vec![
        pick("Default", Preset::Workplane(None))
            .detail(length(app, app.scene.settings.grid_spacing))
            .hint("A grid as wide as the document's"),
        grid("Fine grid", 1.0),
        grid("Medium grid", 5.0),
        grid("Coarse grid", 20.0),
    ]
}

pub(super) fn section() -> Vec<Pick> {
    ["Default", "Across Y", "Across Z"]
        .into_iter()
        .enumerate()
        .map(|(axis, label)| {
            pick(label, Preset::Section(axis))
                .detail(["axis X", "axis Y", "axis Z"][axis])
                .hint("Straight through the middle of the model")
        })
        .collect()
}

pub(super) fn simplify() -> Vec<Pick> {
    let stock = Simplify::default();
    let keep = |label, detail| pick(label, Preset::Simplify(Simplify { detail, ..stock })).detail(format!("{detail}%"));
    let exact = Simplify { detail: 1, limit_deviation: true, max_deviation: 0.05, ..stock };
    vec![
        keep("Default", stock.detail).hint(STOCK),
        keep("Light", 75),
        keep("Strong", 25),
        keep("Very strong", 10),
        pick("As far as it looks the same", Preset::Simplify(exact))
            .hint("Drop everything that moves the surface by no more than 0.05 mm"),
    ]
}

pub(super) fn shape() -> Vec<Pick> {
    let stock = Shaping::default();
    let of = |function| Shaping { function, ..stock };
    vec![
        pick("Default", Preset::Shape(stock)).detail("noise").hint(STOCK),
        pick("Fine grain", Preset::Shape(Shaping { amount: 0.3, scale: 2.0, edge: 0.5, ..stock })).detail("noise"),
        pick("Ridges", Preset::Shape(of(Function::Ridges))),
        pick("Cells", Preset::Shape(of(Function::Cells))),
        pick("Smooth", Preset::Shape(of(Function::Smooth))),
        pick("Inflate", Preset::Shape(of(Function::Inflate))),
    ]
}

pub(super) fn reassemble() -> Vec<Pick> {
    let stock = Reassemble::default();
    vec![
        pick("Default", Preset::Reassemble(stock)).hint(STOCK),
        pick("Without groups", Preset::Reassemble(Reassemble { group_touching: false, ..stock }))
            .hint("Leave touching objects beside each other rather than grouping them"),
        pick("Meshes only", Preset::Reassemble(Reassemble { recognise: false, ..stock }))
            .hint("Take the bodies apart without turning them into shapes"),
        pick("Rough scan", Preset::Reassemble(Reassemble { tolerance: 0.5, ..stock }))
            .hint("Recognise shapes whose surface is off by up to 0.5 mm"),
    ]
}

pub(super) fn brush(app: &App) -> Vec<Item> {
    let stock = Brush::default();
    let of = |label, brush: Brush| pick(label, Preset::Brush(brush)).detail(length(app, brush.radius));
    let presets = [
        of("Default", stock).hint("Raise, with the stock settings; the icon itself keeps the ones used last"),
        of("Lower", Brush { mode: Mode::Lower, ..stock }),
        of("Smooth", Brush { mode: Mode::Smooth, ..stock }),
        of("Flatten", Brush { mode: Mode::Flatten, ..stock }),
        of("Noise", Brush { mode: Mode::Noise, ..stock }),
        of("Fine detail", Brush { radius: 1.0, detail: true, edge: 0.2, ..stock }),
        of("Broad", Brush { radius: 20.0, ..stock }),
    ];
    // The brush's size and strength steps, which only have a key otherwise.
    let steps =
        [Command::BrushSmaller, Command::BrushLarger, Command::BrushWeaker, Command::BrushStronger].map(|command| {
            Pick::new(command.label(), Action::Run(command)).detail(app.keymap.shortcut_text(command)).into()
        });
    presets.map(Item::from).into_iter().chain([Item::Separator]).chain(steps).collect()
}

pub(super) fn pattern() -> Vec<Item> {
    let custom = pattern::CUSTOM;
    let kinds = pattern::KINDS.iter().enumerate().filter(|(kind, _)| *kind as u32 != custom).map(|(kind, name)| {
        let pick = if kind == 0 {
            pick("Default", Preset::Pattern(0)).detail(name.to_lowercase())
        } else {
            pick(name, Preset::Pattern(kind as u32))
        };
        pick.into()
    });
    let layouts = pattern::PRESETS.iter().enumerate().map(|(index, name)| pick(name, Preset::Layout(index)).into());
    let others = [
        Pick::new("Custom...", Action::CustomPattern)
            .hint("Build a repetition rule out of stages, and keep it for other projects")
            .into(),
        Pick::new("Empty pattern", Action::AddPattern)
            .hint("An empty pattern, for shapes to be put into it and repeated")
            .into(),
    ];
    kinds.chain([Item::Separator]).chain(layouts).chain([Item::Separator]).chain(others).collect()
}

pub(super) fn export() -> Vec<Pick> {
    Format::ALL
        .into_iter()
        .enumerate()
        .map(|(index, format)| {
            let label = if index == 0 { "Default" } else { format.label() };
            let detail = if index == 0 { format.label().to_string() } else { format!(".{}", format.extension()) };
            pick(label, Preset::Export(format)).detail(detail)
        })
        .collect()
}
