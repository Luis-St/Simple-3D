//! Drilling: where a hole goes, what it cuts, and that it stays with its object.

use super::*;
use crate::known_failures::{add, bounds_of, empty_app, harness_of, set_length, WINDOW};
use egui_kittest::kittest::Queryable;
use simple3d_core::config::{HoleHead, HoleSettings, SCREW_SIZES};
use simple3d_core::keymap::Command;
use simple3d_core::scene::{GroupOp, NodeId};
use simple3d_geom::Vec3;

fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A 20 mm box round the origin.
fn boxed(tag: &str) -> (App, NodeId) {
    let mut app = empty_app(tag);
    let root = app.scene.root();
    let id = add(&mut app, "box", root);
    app.reevaluate_for_test();
    app.frame_all();
    (app, id)
}

/// Drill where the pointer over `at` would.
fn drill_at(app: &mut App, at: Vec3) -> Option<NodeId> {
    let view = app.current_view();
    let (cursor, _) = view.project(at).expect("the point is on the screen");
    let spot = app.surface_spot(&view, cursor, false).expect("there is a surface there");
    assert!((spot.at - at).length() < 0.6, "drilled at {:?} instead of {at:?}", spot.at);
    let id = app.drill(&spot);
    app.reevaluate_for_test();
    id
}

fn volume(app: &App) -> f64 {
    app.evaluated.mesh.signed_volume()
}

/// The area of the scene's many-sided circle of `diameter`, somewhere between the inscribed and the
/// circumscribed one, so tests compare against the range.
fn disc(diameter: f64) -> std::ops::Range<f64> {
    let area = std::f64::consts::PI * diameter * diameter / 4.0;
    area * 0.97..area * 1.03
}

#[test]
fn a_through_hole_goes_all_the_way_and_is_one_undo_step() {
    let (mut app, id) = boxed("hole-through");
    app.history.clear();
    let hole = drill_at(&mut app, v(0.0, 0.0, 10.0)).expect("it drilled");
    assert!(app.scene.node(hole).negative);
    let cut = 8000.0 - volume(&app);
    assert!(disc(5.0).contains(&(cut / 20.0)), "it cut {cut} mm3");
    assert!(app.evaluated.errors.is_empty(), "{:?}", app.evaluated.errors);
    app.undo();
    app.reevaluate_for_test();
    let root = app.scene.root();
    assert_eq!(app.scene.node(root).children, vec![id], "one undo did not take the hole and its group back");
    assert!((volume(&app) - 8000.0).abs() < 1e-6);
}

#[test]
fn a_hole_moves_with_its_object_and_leaves_what_stands_under_it_alone() {
    let (mut app, id) = boxed("hole-group");
    let root = app.scene.root();
    let under = add(&mut app, "box", root);
    app.scene.get_mut(under).unwrap().position = v(0.0, 0.0, -20.0);
    app.reevaluate_for_test();
    let hole = drill_at(&mut app, v(0.0, 0.0, 10.0)).unwrap();
    let group = app.scene.node(hole).parent.unwrap();
    assert_eq!(app.scene.node(id).parent, Some(group), "the hole is not grouped with the box");
    assert_eq!(app.scene.node(under).parent, Some(root), "the box under it was taken in too");
    let cut = 16000.0 - volume(&app);
    assert!(disc(5.0).contains(&(cut / 20.0)), "it cut {cut} mm3, so into the box under it");

    app.scene.get_mut(group).unwrap().position = v(50.0, 0.0, 0.0);
    app.reevaluate_for_test();
    assert!((16000.0 - volume(&app) - cut).abs() < 1e-3, "moved, the box lost its hole");
}

#[test]
fn a_second_hole_joins_the_first_ones_group() {
    let (mut app, _) = boxed("hole-second");
    let first = drill_at(&mut app, v(5.0, 5.0, 10.0)).unwrap();
    let second = drill_at(&mut app, v(-5.0, -5.0, 10.0)).unwrap();
    assert_eq!(app.scene.node(first).parent, app.scene.node(second).parent);
    let root = app.scene.root();
    assert_eq!(app.scene.node(root).children.len(), 1);
}

#[test]
fn a_hole_to_a_depth_stops_there_and_a_side_face_is_drilled_sideways() {
    let (mut app, _) = boxed("hole-depth");
    app.settings.last_hole = HoleSettings { through: false, depth: 8.0, ..HoleSettings::default() };
    let hole = drill_at(&mut app, v(10.0, 0.0, 0.0)).unwrap();
    let cut = 8000.0 - volume(&app);
    assert!(disc(5.0).contains(&(cut / 8.0)), "it cut {cut} mm3");
    let (lo, hi) = bounds_of(&app, hole);
    assert!((lo.x - 2.0).abs() < 1e-6 && (hi.x - 10.0).abs() < 1e-6, "it runs from {} to {}", lo.x, hi.x);
}

#[test]
fn a_turned_object_is_drilled_square_to_its_face_without_a_film_over_the_hole() {
    let (mut app, id) = boxed("hole-turned");
    app.scene.get_mut(id).unwrap().rotation = v(20.0, 10.0, 30.0);
    app.reevaluate_for_test();
    let frame = app.child_frame(id);
    let size = SCREW_SIZES[0];
    app.settings.last_hole = HoleSettings { head: HoleHead::Counterbored, ..HoleSettings::default() }.for_screw(&size);
    drill_at(&mut app, frame.point(v(0.0, 0.0, 10.0))).unwrap();
    let step = std::f64::consts::PI / 4.0
        * (size.counterbore.powi(2) * size.counterbore_depth
            + size.clearance.powi(2) * (20.0 - size.counterbore_depth));
    let cut = 8000.0 - volume(&app);
    assert!((cut / step - 1.0).abs() < 0.03, "it cut {cut} mm3 rather than about {step}");
    assert!(app.evaluated.errors.is_empty(), "{:?}", app.evaluated.errors);
}

#[test]
fn a_hole_goes_through_everything_the_object_is_made_of() {
    let mut app = empty_app("hole-union");
    let root = app.scene.root();
    let group = app.scene.add_group(GroupOp::Union, root, 0);
    let low = add(&mut app, "box", group);
    let high = add(&mut app, "box", group);
    app.scene.get_mut(high).unwrap().position = v(0.0, 0.0, 15.0);
    set_length(&mut app, low, "width", 40.0);
    app.reevaluate_for_test();
    app.frame_all();
    let before = volume(&app);
    let hole = drill_at(&mut app, v(0.0, 0.0, 25.0)).unwrap();
    assert_eq!(app.scene.node(hole).parent, Some(group), "a group was wrapped in another one");
    let cut = before - volume(&app);
    assert!(disc(5.0).contains(&(cut / 35.0)), "it cut {cut} mm3");
}

#[test]
fn a_scaled_group_does_not_stretch_the_hole() {
    let mut app = empty_app("hole-scaled");
    let root = app.scene.root();
    let group = app.scene.add_group(GroupOp::Union, root, 0);
    add(&mut app, "box", group);
    app.scene.get_mut(group).unwrap().scale = v(2.0, 1.0, 1.0);
    app.reevaluate_for_test();
    app.frame_all();
    let hole = drill_at(&mut app, v(0.0, 0.0, 10.0)).unwrap();
    let (lo, hi) = bounds_of(&app, hole);
    assert!((hi.x - lo.x - 5.0).abs() < 0.1, "the hole is {} mm wide", hi.x - lo.x);
}

#[test]
fn a_negative_part_is_not_drilled() {
    let (mut app, id) = boxed("hole-negative");
    let view = app.current_view();
    let (cursor, _) = view.project(v(0.0, 0.0, 10.0)).unwrap();
    let spot = app.surface_spot(&view, cursor, false).unwrap();
    app.scene.get_mut(id).unwrap().negative = true;
    assert!(app.drill(&spot).is_none());
    assert!(!app.history.can_undo() || app.scene.depth_first().len() == 2, "something was added");
}

#[test]
fn clicks_in_the_viewport_drill_until_escape() {
    let (app, _) = boxed("hole-clicks");
    let mut harness = harness_of(app, WINDOW);
    harness.state_mut().run(Command::HoleTool);
    harness.run_steps(2);
    assert!(harness.query_by_label("Drill a hole").is_some() || harness.query_by_label("Done").is_some());
    let view = harness.state().current_view();
    let (at, _) = view.project(v(0.0, 0.0, 10.0)).unwrap();
    harness.input_mut().events.push(egui::Event::PointerMoved(at));
    harness.step();
    assert!(harness.state().hole_tool.as_ref().unwrap().spot.is_some(), "no hole is shown under the pointer");
    for pressed in [true, false] {
        let button = egui::PointerButton::Primary;
        harness.input_mut().events.push(egui::Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Default::default(),
        });
        harness.step();
    }
    let app = harness.state();
    let root = app.scene.root();
    let group = app.scene.node(root).children[0];
    assert_eq!(app.scene.node(group).children.len(), 2, "the click did not drill");
    assert!(app.hole_tool.is_some(), "the tool went away after one hole");
    harness.key_press(egui::Key::Escape);
    harness.step();
    assert!(harness.state().hole_tool.is_none(), "Escape did not put it away");
}
