//! `tests/structure/outliner`.

use super::*;
use crate::app::{Carried, DropTarget};
use crate::gestures::{key, modifiers, press, release, text};
use simple3d_core::scene::GroupOp;

#[test]
#[ignore = "known failure: tests/structure/outliner/drag-reparent.md"]
fn drag_reparent() {
    let mut app = empty_app("drag-reparent");
    let root = app.scene.root();
    let first = app.scene.add_group(GroupOp::Union, root, 0);
    let carried = add(&mut app, "box", first);
    app.scene.get_mut(first).unwrap().position = Vec3::new(-30.0, 0.0, 0.0);
    let second = app.scene.add_group(GroupOp::Union, root, 1);
    add(&mut app, "box", second);
    app.reevaluate_for_test();
    let before = centre_of(&app, carried);

    // Dropped onto the second group's row, as the orange outline marks it.
    app.select_only(carried);
    app.outliner_drag = Some(Carried::Rows(carried));
    app.drop_target = Some(DropTarget { parent: second, index: 0, into: Some(second) });
    crate::panel_outliner::finish_drag(&mut app);
    app.reevaluate_for_test();

    assert_eq!(app.scene.node(carried).parent, Some(second), "the box did not end up where the marker said");
    let after = centre_of(&app, carried);
    assert!((after - before).length() < 1e-6, "the box did not keep its place in the world: {before:?} -> {after:?}");
}

/// Type `name` over the selected node's name in the Properties Name field, and press Enter.
fn rename_in_properties(harness: &mut Harness<'_, App>, old: &str, name: &str) {
    let by = egui_kittest::kittest::By::new().role(egui::accesskit::Role::TextInput).value(old);
    let at = harness.get(by).rect().center();
    press(harness, at);
    release(harness, at);
    modifiers(harness, egui::Modifiers::COMMAND);
    key(harness, egui::Key::A);
    modifiers(harness, egui::Modifiers::NONE);
    key(harness, egui::Key::Backspace);
    if !name.is_empty() {
        text(harness, name);
    }
    key(harness, egui::Key::Enter);
    harness.step();
}

#[test]
#[ignore = "known failure: tests/structure/outliner/rename-empty-and-duplicate.md"]
fn rename_empty_and_duplicate() {
    let mut app = empty_app("rename-empty-and-duplicate");
    let root = app.scene.root();
    let first = add(&mut app, "box", root);
    let second = add(&mut app, "box", root);
    app.scene.get_mut(second).unwrap().position = Vec3::new(30.0, 0.0, 0.0);
    app.select_only(first);
    let mut harness = harness_of(app, WINDOW);
    let (old_first, old_second) = {
        let app = harness.state();
        (app.scene.node(first).name.clone(), app.scene.node(second).name.clone())
    };

    rename_in_properties(&mut harness, &old_first, "");
    harness.state_mut().select_only(second);
    harness.step();
    harness.state_mut().select_only(first);
    harness.step();
    assert_eq!(harness.state().scene.node(first).name, old_first, "the empty name was not refused");

    harness.state_mut().select_only(second);
    harness.step();
    harness.step();
    rename_in_properties(&mut harness, &old_second, &old_first);
    let app = harness.state();
    assert_ne!(app.scene.node(first).name, app.scene.node(second).name, "both rows read the same name");
}
