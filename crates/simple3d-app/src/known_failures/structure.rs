//! `tests/structure`: colour, components, converting, groups and the split tool. The outliner
//! cases are in `structure_outliner`.

use super::booleans::drilled_plate;
use super::*;
use crate::render::Renderable;
use simple3d_core::keymap::Command;
use simple3d_core::scene::GroupOp;

const GREEN: Colour = Colour([0x30, 0xA0, 0x40]);

#[test]
#[ignore = "known failure: tests/structure/colour/colour-group.md"]
fn colour_group() {
    let mut app = empty_app("colour-group");
    let root = app.scene.root();
    let group = app.scene.add_group(GroupOp::Union, root, 0);
    let plain = add(&mut app, "box", group);
    let red = add(&mut app, "box", group);
    app.scene.get_mut(red).unwrap().position = Vec3::new(30.0, 0.0, 0.0);
    app.paint(&[red], Some(RED), None);

    app.paint(&[group], Some(GREEN), None);
    assert_eq!(app.scene.effective_colour(plain), Some(GREEN), "the uncoloured child is not drawn green");
    assert_eq!(
        app.scene.effective_colour(red),
        Some(RED),
        "the red child lost its own colour to the group's, so nothing can show which colour it keeps"
    );
}

#[test]
#[ignore = "known failure: tests/structure/colour/colour-survives-convert.md"]
fn colour_survives_convert() {
    let mut app = empty_app("colour-survives-convert");
    let group = drilled_plate(&mut app);
    app.select_only(group);
    app.run(Command::ConvertToMesh);
    app.reevaluate_for_test();
    assert!(app.scene.node(group).is_mesh(), "the group did not become a mesh");
    let counts = colours(&app.evaluated.mesh);
    assert!(counts.contains_key(&Some(BLUE.0)), "the plate is not blue: {counts:?}");
    assert!(counts.contains_key(&Some(RED.0)), "the hole wall is not red: {counts:?}");
}

/// How many triangles of the drawn scene shade smoothly across, and how many flat.
fn shading(app: &App) -> (usize, usize) {
    let drawn = Renderable::prepare_scene(&app.evaluated.mesh, &app.evaluated.ranges, &app.evaluated.smooth);
    // Smooth where a corner's normal leans away from its face's, so the shade varies across it.
    let smooth = drawn
        .corner_normals
        .iter()
        .zip(&drawn.normals)
        .filter(|(corners, face)| corners.iter().any(|c| *c != Vec3::ZERO && c.dot(**face) < 0.9999))
        .count();
    (smooth, drawn.mesh.triangle_count() - smooth)
}

#[test]
#[ignore = "known failure: tests/structure/convert-to-mesh/convert-shape.md"]
fn convert_shape() {
    let mut app = empty_app("convert-shape");
    let root = app.scene.root();
    let post = add(&mut app, "cylinder", root);
    app.scene.get_mut(post).unwrap().name = "Post".into();
    app.scene.get_mut(post).unwrap().position = Vec3::new(10.0, 0.0, 0.0);
    app.paint(&[post], Some(GREEN), None);
    app.reevaluate_for_test();
    let before = shading(&app);

    app.select_only(post);
    app.run(Command::ConvertToMesh);
    app.reevaluate_for_test();
    let node = app.scene.node(post);
    assert!(node.is_mesh() && node.name == "Post" && node.position == Vec3::new(10.0, 0.0, 0.0));
    assert_eq!(shading(&app), before, "the converted shape is shaded differently (smooth, flat triangles)");
}

#[test]
#[ignore = "known failure: tests/structure/components/group-to-component.md"]
fn group_to_component() {
    let mut app = empty_app("group-to-component");
    let root = app.scene.root();
    let group = app.scene.add_group(GroupOp::Union, root, 0);
    plate(&mut app, group, 40.0, 40.0, 4.0);
    cylinder(&mut app, group, 10.0, 20.0);
    app.reevaluate_for_test();
    app.select_only(group);
    app.run(Command::MakeComponent);

    let component = app.scene.component_of(group).expect("the group did not become a component");
    assert_eq!(app.project.active, component, "the component's tab was not opened");
    assert_eq!(
        app.component_label(component).as_deref(),
        Some("Component 1"),
        "the component is not named like Component 1"
    );
}

#[test]
#[ignore = "known failure: tests/structure/components/new-component.md"]
fn new_component() {
    let mut app = empty_app("new-component");
    app.run(Command::NewComponent);
    let component = app.project.active;
    assert_ne!(component, simple3d_core::scene::ROOT_COMPONENT, "no component tab opened");
    assert_eq!(
        app.component_label(component).as_deref(),
        Some("Component 1"),
        "the component tab is not named Component 1"
    );
}

#[test]
#[ignore = "known failure: tests/structure/groups/group-across-levels.md"]
fn group_across_levels() {
    let mut app = empty_app("group-across-levels");
    let root = app.scene.root();
    let top = add(&mut app, "box", root);
    app.scene.get_mut(top).unwrap().position = Vec3::new(-30.0, 0.0, 0.0);
    let group = app.scene.add_group(GroupOp::Union, root, 1);
    let inner = add(&mut app, "box", group);
    let node = app.scene.get_mut(group).unwrap();
    node.position = Vec3::new(30.0, 20.0, 0.0);
    node.rotation = Vec3::new(0.0, 0.0, 30.0);
    app.reevaluate_for_test();
    let (top_at, inner_at) = (bounds_of(&app, top), bounds_of(&app, inner));

    app.selection = vec![inner, top];
    app.run(Command::Group);
    app.reevaluate_for_test();
    let made = app.primary().expect("nothing was grouped");
    let parent = |id: NodeId| app.scene.node(id).parent;
    assert!(
        parent(top) == Some(made) && parent(inner) == Some(made),
        "the new group does not hold both boxes: they are under {:?} and {:?}",
        parent(top),
        parent(inner)
    );
    for (id, before) in [(top, top_at), (inner, inner_at)] {
        let after = bounds_of(&app, id);
        assert!(
            (after.0 - before.0).length() < 1e-6 && (after.1 - before.1).length() < 1e-6,
            "a box moved in the world"
        );
    }
}

#[test]
#[ignore = "known failure: tests/structure/split-pieces/split-layers-and-turn.md"]
fn split_layers_and_turn() {
    let mut app = empty_app("split-layers-and-turn");
    let root = app.scene.root();
    let id = add(&mut app, "box", root);
    for key in ["width", "depth", "height"] {
        set_length(&mut app, id, key, 40.0);
    }
    app.select_only(id);
    let mut harness = harness_of(app, WINDOW);
    harness.state_mut().run(Command::SplitIntoPieces);
    for _ in 0..6 {
        harness.step();
    }
    let start = harness.state().split_tool.as_ref().expect("the tool did not open").plan.clone();

    harness.get_by_label("Add another cut").click();
    harness.step();
    harness.step();
    assert_eq!(harness.state().split_tool.as_ref().unwrap().plan.passes.len(), 2);
    harness.get_all_by_label("Reset").next().expect("there is no Reset").click();
    harness.step();
    harness.step();

    let plan = harness.state().split_tool.as_ref().expect("the tool closed").plan.clone();
    assert_eq!(plan, start, "Reset did not return the tool to its starting values ({} cuts)", plan.passes.len());
}
