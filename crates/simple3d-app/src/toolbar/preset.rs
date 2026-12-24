//! Starting a tool on ready-made settings: what a preset sets, and setting it. A tool already out
//! takes the preset as it stands, keeping what was picked for it.

use super::*;
use crate::arrange_tool::{Arrange, Side};
use crate::gizmo::Mode;
use crate::mirror_tool::MirrorBy;
use simple3d_core::config::HoleSettings;
use simple3d_core::pattern;
use simple3d_core::primitive::ParamValue;
use simple3d_core::scene::RoundKind;
use simple3d_export::Format;
use simple3d_geom::brush::Brush;
use simple3d_geom::reassemble::Reassemble;
use simple3d_geom::shaping::Shaping;
use simple3d_geom::simplify::Simplify;
use simple3d_geom::tiling::{SplitPlan, Tiling};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Preset {
    /// The kind of treatment and its radius or distance.
    Round(RoundKind, f64),
    /// The turn in degrees.
    Revolve(f64),
    Split(Tiling),
    /// The sides of the area cut in, or endlessly.
    Cut(Option<[f64; 2]>),
    Hole(HoleSettings),
    Align([Option<Side>; 3]),
    /// Along this axis.
    Distribute(usize),
    AlongPath,
    /// What to mirror across, and which axis if it is one.
    Mirror(MirrorBy, usize),
    /// The distance between the grid lines, or the document's own.
    Workplane(Option<f64>),
    /// Across this axis.
    Section(usize),
    Simplify(Simplify),
    Shape(Shaping),
    Reassemble(Reassemble),
    Brush(Brush),
    /// One of [`pattern::KINDS`].
    Pattern(u32),
    /// One of [`pattern::PRESETS`].
    Layout(usize),
    Export(Format),
}

impl Preset {
    pub(super) fn start(self, app: &mut App) {
        match self {
            Preset::Round(kind, size) => {
                if app.round_tool.is_none() {
                    app.open_round_tool();
                }
                if let Some(tool) = app.round_tool.as_mut() {
                    tool.kind = kind;
                    tool.set_size(size);
                }
            }
            Preset::Revolve(angle) => {
                // Taking the tool up again would drop its picks.
                if app.mode != Mode::Revolve || app.measure.active {
                    app.run(Command::ModeRevolve);
                }
                app.revolve.angle = angle;
                app.revolve.flip = false;
                app.revolve.preview = None;
            }
            Preset::Split(tiling) => {
                app.open_split_tool();
                if let Some(tool) = app.split_tool.as_mut() {
                    tool.plan = SplitPlan::of(tiling);
                }
            }
            Preset::Cut(area) => {
                if app.cut_tool.is_none() {
                    app.toggle_cut_tool();
                }
                if let Some(tool) = app.cut_tool.as_mut() {
                    tool.limited = area.is_some();
                    tool.size = area.unwrap_or(tool.size);
                }
            }
            Preset::Hole(hole) => {
                app.settings.last_hole = hole;
                if app.hole_tool.is_none() {
                    app.open_hole_tool();
                }
            }
            Preset::Align(sides) => arrange(app, |tool| {
                tool.mode = Arrange::Align;
                tool.align = sides;
            }),
            Preset::Distribute(axis) => arrange(app, |tool| {
                tool.mode = Arrange::Distribute;
                tool.axis = axis;
            }),
            Preset::AlongPath => arrange(app, |tool| tool.mode = Arrange::Path),
            Preset::Mirror(by, axis) => {
                if app.mirror_tool.is_none() {
                    app.toggle_mirror_tool();
                }
                if let Some(tool) = app.mirror_tool.as_mut() {
                    if tool.by != by {
                        tool.ends = [None, None];
                    }
                    tool.by = by;
                    tool.axis = axis;
                }
            }
            Preset::Workplane(spacing) => {
                if app.workplane_tool.is_none() {
                    app.toggle_workplane_tool();
                }
                let spacing = spacing.unwrap_or(app.scene.settings.grid_spacing);
                if let Some(tool) = app.workplane_tool.as_mut() {
                    tool.plane.spacing = spacing;
                }
            }
            Preset::Section(axis) => app.show_section_across(axis),
            Preset::Simplify(plan) => {
                app.open_simplify_tool();
                if let Some(tool) = app.simplify_tool.as_mut() {
                    tool.plan = plan;
                }
            }
            Preset::Shape(plan) => {
                app.open_shape_tool();
                if let Some(tool) = app.shape_tool.as_mut() {
                    tool.plan = plan;
                }
            }
            Preset::Reassemble(plan) => {
                app.open_reassemble_tool();
                if let Some(tool) = app.reassemble_tool.as_mut() {
                    tool.plan = plan;
                }
            }
            Preset::Brush(brush) => {
                app.settings.last_brush = brush;
                app.persist();
                if app.mode != Mode::Brush || app.measure.active {
                    app.run(Command::ModeBrush);
                }
            }
            Preset::Pattern(kind) => {
                let made = app.make_pattern();
                if let Some(params) = made.and_then(|id| app.scene.get_mut(id)).and_then(|node| node.params_mut()) {
                    params.insert("kind".to_string(), ParamValue::Choice(kind));
                }
            }
            Preset::Layout(layout) => {
                let Some(id) = app.make_pattern() else { return };
                // Nothing in it yet leaves the layout at its stock size.
                let size = app.pattern_content_size(id).unwrap_or(simple3d_geom::Vec3::ZERO);
                if let Some(params) = app.scene.get_mut(id).and_then(|node| node.params_mut()) {
                    pattern::use_preset(params, layout, size);
                }
            }
            Preset::Export(format) => {
                app.export_format = format;
                app.run(Command::Export);
            }
        }
    }
}

/// Set the arrange tool up, taking it out first if need be.
fn arrange(app: &mut App, set: impl FnOnce(&mut crate::arrange_tool::ArrangeTool)) {
    if app.arrange_tool.is_none() {
        app.toggle_arrange_tool();
    }
    if let Some(tool) = app.arrange_tool.as_mut() {
        set(tool);
    }
}
