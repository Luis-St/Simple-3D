//! `tests/window`: docks, popups, the status bar and tabs.

use super::*;
use crate::gestures::{modifiers, move_to, press, release};
use crate::gizmo::{Handle, Mode};
use simple3d_core::keymap::Command;

/// The smallest window the app asks for.
const SMALLEST: egui::Vec2 = egui::vec2(900.0, 560.0);

/// A new project with one default box selected.
fn one_box(tag: &str) -> App {
    let mut app = empty_app(tag);
    let root = app.scene.root();
    let id = add(&mut app, "box", root);
    app.select_only(id);
    app
}

#[test]
#[ignore = "known failure: tests/window/docks/window-resize.md"]
fn window_resize() {
    let harness = harness_of(one_box("window-resize"), SMALLEST);
    // The status bar's top: where its grid readout is drawn.
    let status_top = harness.get_by_value("Grid 10 mm").rect().top();
    // The rail's icon buttons carry no accessible name, so they are found as clickable widgets in it.
    let rail_width = crate::theme::metric::RAIL;
    let rail: Vec<egui::Rect> = harness.ctx.viewport(|viewport| {
        viewport
            .prev_pass
            .widgets
            .layers()
            .flat_map(|(_, widgets)| widgets.iter())
            .filter(|w| w.sense.senses_click() && w.rect.right() <= rail_width + 1.0 && w.rect.top() > 30.0)
            .map(|w| w.rect)
            .collect()
    });
    assert!(rail.len() > 5, "no tool rail buttons found");
    let cut_off: Vec<&egui::Rect> = rail.iter().filter(|rect| rect.bottom() > status_top).collect();
    assert!(
        cut_off.is_empty(),
        "at 900 x 560, {} of the {} tool rail buttons are cut off by the status bar",
        cut_off.len(),
        rail.len()
    );
}

#[test]
#[ignore = "known failure: tests/window/popups/popup-and-resize.md"]
fn popup_and_resize() {
    let mut harness = harness_of(one_box("popup-and-resize"), WINDOW);
    harness.state_mut().run(Command::ToggleSection);
    harness.step();
    harness.step();
    assert!(popup_rect(&harness, "section-tool").is_some(), "the section popup did not open");
    harness.set_size(SMALLEST);
    for _ in 0..4 {
        harness.step();
    }
    let popup = popup_rect(&harness, "section-tool").expect("the section popup closed");
    let viewport = harness.state().viewport_rect;
    assert!(
        viewport.expand(1.0).contains_rect(popup),
        "after shrinking, the popup {popup:?} does not stay inside the viewport {viewport:?}"
    );
}

#[test]
#[ignore = "known failure: tests/window/popups/in-place-popups.md"]
fn in_place_popups() {
    let mut app = one_box("in-place-popups");
    app.run(Command::Pattern);
    app.reevaluate_for_test();
    app.open_pattern_tool();
    let mut harness = harness_of(app, SMALLEST);
    harness.step();
    let popup = popup_rect(&harness, "pattern-tool").expect("the pattern tool popup did not open");
    let viewport = harness.state().viewport_rect;
    assert!(
        (popup.right() - viewport.right()).abs() < 20.0 && (popup.top() - viewport.top()).abs() < 20.0,
        "the popup {popup:?} does not open in the top right corner of the viewport {viewport:?}"
    );
    assert!(viewport.expand(1.0).contains_rect(popup), "the popup {popup:?} spreads past the viewport {viewport:?}");
}

#[test]
#[ignore = "known failure: tests/window/popups/two-tools.md"]
fn two_tools() {
    let mut harness = harness_of(one_box("two-tools"), WINDOW);
    harness.state_mut().run(Command::RoundEdges);
    harness.step();
    assert!(harness.state().round_tool.is_some(), "round and bevel did not open");
    harness.state_mut().run(Command::Mirror);
    harness.step();
    harness.step();
    let app = harness.state();
    assert!(app.mirror_tool.is_some(), "mirror did not open");
    assert!(app.round_tool.is_none(), "round and bevel stayed open under mirror, so two tool popups are shown at once");
}

#[test]
#[ignore = "known failure: tests/window/status-bar/snap-name.md"]
fn snap_name() {
    let mut app = empty_app("snap-name");
    let root = app.scene.root();
    let moved = add(&mut app, "box", root);
    let target = add(&mut app, "box", root);
    app.scene.get_mut(target).unwrap().position = Vec3::new(40.0, 0.0, 0.0);
    app.scene.get_mut(target).unwrap().name = "Anvil".into();
    app.select_only(moved);
    app.mode = Mode::Move;
    let mut harness = harness_of(app, WINDOW);

    // The moved box's plane handle onto the near bottom corner of the other, Ctrl held.
    let view = harness.state().current_view();
    let gizmo = harness.state().gizmo_for(moved).expect("a manipulator");
    let from = view.project(gizmo.handle_point(Handle::MovePlane(2), &view)).unwrap().0;
    let to = view.project(Vec3::new(30.0, -10.0, 0.0)).unwrap().0;
    modifiers(&mut harness, egui::Modifiers::COMMAND);
    press(&mut harness, from);
    for step in 1..=12 {
        move_to(&mut harness, from + (to - from) * (step as f32 / 12.0));
    }
    assert!(harness.state().snap_indicator.is_some(), "the drag did not snap to the other box");
    let named = texts(&harness).into_iter().any(|t| t.contains("Anvil") && t != "Anvil");
    release(&mut harness, to);
    modifiers(&mut harness, egui::Modifiers::NONE);
    assert!(named, "the status bar does not name the snap target during the drag");
}

#[test]
#[ignore = "known failure: tests/window/tabs/many-tabs.md"]
fn many_tabs() {
    let mut harness = harness_of(empty_app("many-tabs"), WINDOW);
    for _ in 0..20 {
        harness.state_mut().run(Command::New);
        harness.step();
    }
    assert_eq!(harness.state().tab_count(), 21);
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, WINDOW);
    for _ in 0..21 {
        let active = harness.state().active;
        let rect = harness.ctx.read_response(crate::tabs::strip::tab_id(active)).map(|r| r.rect);
        assert!(
            rect.is_some_and(|rect| window.contains_rect(rect) && rect.width() > 20.0),
            "the active tab {active} cannot be seen in the tab row: {rect:?}"
        );
        harness.state_mut().run(Command::NextTab);
        harness.step();
    }
}
