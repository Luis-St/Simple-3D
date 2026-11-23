//! `tests/booleans`.

use super::*;
use simple3d_core::scene::GroupOp;

/// A blue 40 x 40 x 4 mm plate drilled by a red 10 mm cylinder, as the colour cases set it up.
pub(crate) fn drilled_plate(app: &mut App) -> NodeId {
    let root = app.scene.root();
    let group = app.scene.add_group(GroupOp::Difference, root, 0);
    let base = plate(app, group, 40.0, 40.0, 4.0);
    let hole = cylinder(app, group, 10.0, 20.0);
    app.paint(&[base], Some(BLUE), None);
    app.paint(&[hole], Some(RED), None);
    app.reevaluate_for_test();
    group
}

#[test]
#[ignore = "known failure: tests/booleans/colour-through-boolean.md"]
fn colour_through_boolean() {
    let mut app = empty_app("colour-through-boolean");
    drilled_plate(&mut app);
    let counts = colours(&app.evaluated.mesh);
    assert!(counts.contains_key(&Some(BLUE.0)), "the plate's surfaces are not blue: {counts:?}");
    assert!(counts.contains_key(&Some(RED.0)), "the wall of the hole is not red, the cutter's colour: {counts:?}");
}

#[test]
#[ignore = "known failure: tests/booleans/negative-parts/all-children-negative.md"]
fn all_children_negative() {
    let mut app = empty_app("all-children-negative");
    let root = app.scene.root();
    let group = app.scene.add_group(GroupOp::Union, root, 0);
    let a = add(&mut app, "box", group);
    let b = add(&mut app, "box", group);
    app.scene.get_mut(b).unwrap().position = Vec3::new(30.0, 0.0, 0.0);
    app.set_negative(&[a, b], true);
    app.select_only(group);
    let mut harness = harness_of(app, WINDOW);
    harness.state_mut().reevaluate_for_test();
    harness.step();

    assert!(shows(&harness, "1. Box"), "the group's properties are not shown");
    assert!(harness.state().body_mesh(group).is_none_or(|mesh| mesh.triangle_count() == 0), "the group has a solid");
    assert!(
        shows(&harness, "no visible child"),
        "the group's properties do not say there is no visible child to use as the base"
    );
}
