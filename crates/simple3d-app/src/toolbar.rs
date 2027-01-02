//! The toolbar (issue 78): a ribbon over the full width of the window, at the top of the window, over the
//! document tabs, in place of the old icon rail down the left. Features sit under tabs, and in a
//! tab in groups of related features, each group an icon row with its name below. A click on an icon
//! starts the feature; a chevron at its bottom opens the other ways to start it, its presets. The move
//! tool stands at the far left on every tab.

mod caption;
mod dropdown;
mod group;
mod mode_row;
mod preset;
mod preset_lists;
mod scroll;
mod simple;
mod state;
mod tab_edit_view;
mod tab_solid;
mod tab_utilities;
mod tab_window;
#[cfg(test)]
mod tests;
mod tool;

pub(crate) use group::Ribbon;
pub(crate) use preset::Preset;
pub(crate) use state::{combine_blocked, tool};
pub(crate) use tool::{Group, Item, Pick, Tool};

use crate::app::{App, Modal, Status};
use crate::theme::{self, metric, token};
use mode_row::tab_row;
use simple3d_core::config::{Interface, OpenTarget, RenderEngine, SnapMode};
use simple3d_core::keymap::Command;
use simple3d_core::scene::GroupOp;

/// The toolbar's tabs, in the order they are shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Solid,
    Mesh,
    Edit,
    View,
    Utilities,
}

impl Tab {
    pub const ALL: [Tab; 5] = [Tab::Solid, Tab::Mesh, Tab::Edit, Tab::View, Tab::Utilities];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Solid => "SOLID",
            Tab::Mesh => "MESH",
            Tab::Edit => "EDIT",
            Tab::View => "VIEW",
            Tab::Utilities => "UTILITIES",
        }
    }
}

/// What an entry does when clicked, carried out after the toolbar is drawn so drawing only reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Action {
    Run(Command),
    /// Group the selection under this operation in one step.
    Combine(GroupOp),
    /// An empty group of this operation.
    AddGroup(GroupOp),
    /// A shape, as one of its presets or as it comes.
    AddPrimitive(&'static str, Option<usize>),
    /// A tool on ready-made settings.
    Preset(Preset),
    /// One of the shapes saved on the palette, by its place in the list.
    AddSaved(usize),
    AddPattern,
    CustomPattern,
    SetInterface(Interface),
    Open(Modal),
    SaveSelectionAsPrimitive,
    SaveProjectAsPrimitive,
    SetSnap(SnapMode),
    SetOpenTarget(OpenTarget),
    SetEngine(RenderEngine),
    ToggleReduceMotion,
    /// One of the recent files, by its place in the list.
    OpenRecent(usize),
    ClearRecent,
    PanelSide(simple3d_core::config::Panel, simple3d_core::config::Side),
    RollPanel(simple3d_core::config::Panel),
}

/// The id the chosen tab is kept under, per window.
fn tab_id() -> egui::Id {
    egui::Id::unique("toolbar-tab")
}

/// The tab the toolbar shows.
pub fn current_tab(ctx: &egui::Context) -> Tab {
    ctx.data(|data| data.get_temp(tab_id())).unwrap_or_default()
}

pub fn set_tab(ctx: &egui::Context, tab: Tab) {
    ctx.data_mut(|data| data.insert_temp(tab_id(), tab));
}

/// A tab's groups, in order.
pub(crate) fn groups_of(ribbon: &Ribbon<'_>, tab: Tab) -> Vec<Group> {
    match tab {
        Tab::Solid => tab_solid::solid(ribbon),
        Tab::Mesh => tab_solid::mesh(ribbon),
        Tab::Edit => tab_edit_view::edit(ribbon),
        Tab::View => tab_edit_view::view(ribbon),
        Tab::Utilities => tab_utilities::utilities(ribbon),
    }
}

pub fn show(app: &mut App, root: &mut egui::Ui) {
    let ctx = &root.ctx().clone();
    let frame = egui::Frame::NONE.fill(token::SURFACE_2).inner_margin(egui::Margin::symmetric(6, 0));
    let mut tab = current_tab(ctx);
    let mut ribbon = Ribbon::new(app);
    let simple = ribbon.app.settings.interface == Interface::Simple;
    egui::Panel::top("toolbar").frame(frame).exact_size(metric::TOOLBAR).show(root, |ui| {
        // The switch and the search stand in the same place in both, so neither moves when switching.
        let mut area = ui.available_rect_before_wrap();
        let controls = egui::Rect::from_min_size(
            egui::pos2(area.right() - mode_row::WIDTH, area.top()),
            egui::vec2(mode_row::WIDTH, metric::TOOLBAR),
        );
        mode_row::show(&mut ribbon, ui, controls);
        area.max.x = controls.left() - mode_row::GAP;
        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
            ui.horizontal(|ui| {
                ui.set_height(metric::TOOLBAR_TABS);
                ui.spacing_mut().item_spacing.x = 2.0;
                if simple {
                    // Its one tab leads nowhere else, but keeps everything below at the same height.
                    mode_row::tab_name(ui, "SIMPLE", true);
                } else {
                    tab_row(ui, &mut tab);
                }
            });
            let groups = if simple { simple::groups(&ribbon) } else { groups_of(&ribbon, tab) };
            tools(&mut ribbon, ui, groups);
        });
    });
    set_tab(ctx, tab);
    let actions = ribbon.into_actions();
    let settings = app.settings_held(ctx);
    for action in actions {
        perform(app, action, settings);
    }
}

/// The row of tools: the pinned one, then the groups, which scroll when they do not fit.
fn tools(ribbon: &mut Ribbon<'_>, ui: &mut egui::Ui, groups: Vec<Group>) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        // Moving is needed whatever the tab, so it stands before the groups and never scrolls away.
        tab_solid::pinned(ribbon, ui);
        scroll::show(ui, |ui| {
            ui.horizontal_top(|ui| {
                for group in groups {
                    ribbon.group(ui, group.name, group.tools);
                }
            });
        });
    });
}

/// Carry out one clicked entry.
pub(crate) fn perform(app: &mut App, action: Action, settings_held: bool) {
    match action {
        Action::Run(command) => app.run(command),
        Action::Combine(op) => combine(app, op),
        Action::AddGroup(op) => app.add_node(None, op),
        Action::AddPrimitive(type_id, preset) => {
            if let Some(spec) = simple3d_core::primitive::lookup(type_id) {
                app.add_shape(type_id, spec.preset_values(preset), settings_held);
            }
        }
        Action::Preset(preset) => preset.start(app),
        Action::AddSaved(index) => {
            if let Some(entry) = app.library.get(index).cloned() {
                app.add_library_entry(&entry);
            }
        }
        Action::SetInterface(interface) => app.set_interface(interface),
        Action::AddPattern => app.add_pattern(),
        Action::CustomPattern => app.open_pattern_tool(),
        Action::Open(modal) => app.modal = modal,
        Action::SaveSelectionAsPrimitive => app.save_selection_as_primitive(),
        Action::SaveProjectAsPrimitive => app.save_project_as_primitive(),
        Action::SetSnap(mode) => {
            app.settings.geometry_snap = mode;
            app.persist();
            app.status = Status::Info(format!("Snap to geometry: {}", mode.label()));
        }
        Action::SetOpenTarget(target) => {
            app.settings.open_target = target;
            app.persist();
        }
        Action::SetEngine(engine) => app.set_render_engine(engine),
        Action::ToggleReduceMotion => {
            app.settings.reduce_motion = !app.settings.reduce_motion;
            app.persist();
        }
        Action::OpenRecent(_) | Action::ClearRecent | Action::PanelSide(..) | Action::RollPanel(_) => {
            tab_window::perform(app, action)
        }
    }
}

/// Group the selection with the operation the button names, in one gesture.
fn combine(app: &mut App, op: GroupOp) {
    if let Some(why) = combine_blocked(app.selection.len()) {
        app.status = Status::Info(why.into());
        return;
    }
    app.edit(op.label(), None);
    let selection = app.selection.clone();
    match app.group_keeping_world(&selection) {
        Some(group) => {
            if let Some(node) = app.scene.get_mut(group) {
                node.body = simple3d_core::scene::Body::Group { op };
            }
            app.select_only(group);
            app.status = Status::Info(format!("{} of {} shapes", op.label(), selection.len()));
        }
        None => app.status = Status::Warning("That selection cannot be combined".into()),
    }
}
