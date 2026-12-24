//! The toolbar (issue 78): its place in the window, its tabs, and that its entries act.

mod dropdown;
mod simple;
mod window;

use super::*;
use crate::gizmo::Mode;
use crate::icon::Glyph;
use crate::known_failures::{add, empty_app, harness_of, WINDOW};
use egui_kittest::kittest::Queryable;

/// A new project with two boxes, both selected.
fn two_boxes(tag: &str) -> App {
    let mut app = empty_app(tag);
    let root = app.scene.root();
    let a = add(&mut app, "box", root);
    let b = add(&mut app, "box", root);
    app.select_only(a);
    app.selection.push(b);
    app
}

#[test]
fn every_tool_has_its_own_glyph() {
    let glyphs: Vec<Glyph> = Mode::ALL.iter().map(|m| tool(*m).0).collect();
    for (i, a) in glyphs.iter().enumerate() {
        for b in &glyphs[i + 1..] {
            assert_ne!(a, b, "two tools share a glyph, so the toolbar cannot say which is active");
        }
    }
}

#[test]
fn a_boolean_button_says_why_it_is_dimmed() {
    assert!(combine_blocked(0).is_some());
    assert!(combine_blocked(1).is_some());
    assert_ne!(combine_blocked(0), combine_blocked(1), "both cases give the same unhelpful reason");
    assert_eq!(combine_blocked(2), None);
}

#[test]
fn the_toolbar_spans_the_window_over_the_document_tabs_with_no_menu_bar() {
    let harness = harness_of(two_boxes("toolbar-place"), WINDOW);
    let solid = harness.get_by_label(Tab::Solid.label()).rect();
    assert!(solid.top() < 4.0, "the toolbar {solid:?} does not start at the window's top");
    assert!(harness.query_by_label("File").is_none(), "the menu bar is still there");
    // Starts at the window's left edge, not right of a dock.
    assert!(solid.left() < 20.0, "the toolbar does not start at the window's edge: {solid:?}");
    let viewport = harness.state().viewport_rect;
    assert!(
        viewport.top() >= solid.bottom() + metric::TOOLBAR - metric::TOOLBAR_TABS - 1.0,
        "the viewport {viewport:?} reaches into the toolbar"
    );
}

#[test]
fn a_tab_shows_its_own_groups() {
    let mut harness = harness_of(two_boxes("toolbar-tabs"), WINDOW);
    assert!(harness.query_by_label("CREATE").is_some(), "the Solid tab does not open first");
    assert!(harness.query_by_label("View: top").is_none(), "the View tab's tools show on the Solid tab");
    harness.get_by_label(Tab::View.label()).click();
    harness.step();
    harness.step();
    assert!(harness.query_by_label("View: top").is_some(), "the View tab does not show its views");
    assert!(harness.query_by_label("CREATE").is_none(), "the Solid tab's groups stay on the View tab");
}

#[test]
fn a_mode_icon_switches_the_tool_and_lights_up() {
    let mut harness = harness_of(two_boxes("toolbar-mode"), WINDOW);
    harness.get_by_label(Mode::Rotate.label()).click();
    harness.step();
    harness.step();
    assert_eq!(harness.state().mode, Mode::Rotate, "the rotate icon did not switch the tool");
    assert!(state::active(harness.state(), Command::ModeRotate), "the rotate icon is not lit");
}

#[test]
fn the_union_icon_combines_the_selection() {
    let mut harness = harness_of(two_boxes("toolbar-union"), WINDOW);
    harness.get_by_label(GroupOp::Union.label()).click();
    harness.step();
    let app = harness.state();
    let root = app.scene.node(app.scene.root());
    assert_eq!(root.children.len(), 1, "the two boxes were not grouped");
    let group = app.scene.node(root.children[0]);
    assert!(matches!(group.body, simple3d_core::scene::Body::Group { op: GroupOp::Union }));
}

#[test]
fn commands_that_need_a_selection_are_dimmed_without_one() {
    let app = empty_app("toolbar-dimmed");
    for command in [Command::Delete, Command::Copy, Command::Group, Command::ConvertToMesh] {
        assert!(!state::enabled(&app, command), "{command:?} is live with nothing selected");
    }
    for command in [Command::Sketch, Command::MeasureTool, Command::FrameAll, Command::New] {
        assert!(state::enabled(&app, command), "{command:?} is dimmed though it needs no selection");
    }
}

#[test]
fn the_utilities_tab_opens_the_about_window() {
    let mut harness = harness_of(empty_app("toolbar-about"), WINDOW);
    harness.get_by_label(Tab::Utilities.label()).click();
    harness.step();
    harness.step();
    harness.get_by_label("About Simple 3D").click();
    harness.step();
    assert_eq!(harness.state().modal, Modal::About, "the about icon did not open the about window");
}

#[test]
fn the_move_icon_stands_at_the_far_left_on_every_tab() {
    // Narrow, so the groups scroll and the move icon must not go with them.
    let mut harness = harness_of(two_boxes("toolbar-move"), egui::vec2(1000.0, 700.0));
    for tab in Tab::ALL {
        harness.get_by_label(tab.label()).click();
        harness.run_steps(3);
        if harness.query_by_label("Scroll right").is_some() {
            harness.get_by_label("Scroll right").click();
            harness.run_steps(8);
        }
        // `get_by_label` also fails if a tab shows a second one.
        let icon = harness.get_by_label(Mode::Move.label()).rect();
        assert!(icon.left() < 20.0, "{tab:?}: the move icon is not at the left: {icon:?}");
        harness.state_mut().mode = Mode::Rotate;
        harness.get_by_label(Mode::Move.label()).click();
        harness.run_steps(2);
        assert_eq!(harness.state().mode, Mode::Move, "{tab:?}: the move icon does not take the tool");
    }
}

#[test]
fn the_groups_stand_level_with_the_move_icon() {
    let harness = harness_of(two_boxes("toolbar-level"), WINDOW);
    let top = |label: &str| harness.get_by_label(label).rect().top();
    assert_eq!(top("Box"), top(Mode::Move.label()), "the icons are not in one row");
    assert_eq!(top("CREATE"), top("MODIFY"), "the group names are not in one row");
    assert!(harness.query_by_label("MOVE").is_none(), "the move icon is named twice, by itself and its group");
}

#[test]
fn every_icon_gets_a_short_name_and_keeps_its_full_name_for_the_tooltip() {
    for &command in Command::ALL {
        if let Some(caption) = caption::of(command) {
            assert!(caption.len() <= 11, "{command:?}: {caption:?} is too long to sit under an icon");
        }
    }
    let app = empty_app("toolbar-captions");
    let ribbon = Ribbon::new(&app);
    let round = ribbon.command(Glyph::Round, Command::RoundEdges);
    assert_eq!(round.caption, "Round", "the round icon does not carry its short name");
    assert_eq!(round.label, Command::RoundEdges.label(), "the tooltip lost the full name");
    let save = ribbon.command(Glyph::Save, Command::Save);
    assert_eq!(save.caption, "Save", "a short command name is not used as it is");
}
