//! `tests/sketch/editing`, `tests/sketch/planes` and `tests/tools/origin-planes`.

use super::*;

#[test]
#[ignore = "known failure: tests/sketch/editing/edit-copied-edges.md"]
fn edit_copied_edges() {
    let mut harness = sketching("edit-copied-edges");
    tool(&mut harness).change(|sketch| sketch.add_reference_line([0.0, 0.0], [20.0, 0.0], true));
    tool(&mut harness).set_draw(Draw::Select);
    harness.step();
    let from = on_screen(&harness, [10.0, 0.0]);
    let to = on_screen(&harness, [10.0, 8.0]);
    drag(&mut harness, from, to, 8);
    harness.step();

    let said = harness.state().status_text().to_lowercase();
    assert!(said.contains("copied"), "the status does not say copied model edges cannot be changed: {said:?}");
}

#[test]
#[ignore = "known failure: tests/sketch/planes/keep-and-leave.md"]
fn keep_and_leave() {
    let mut harness = sketching("keep-and-leave");
    line(harness.state_mut(), [0.0, 0.0], [10.0, 5.0]);
    harness.step();
    harness.get_by_label("Cancel").click();
    harness.step();
    harness.step();
    let app = harness.state();
    assert!(app.sketch_tool.is_none(), "Cancel did not close the editor");
    let said = app.status_text().to_lowercase();
    assert!(
        !said.starts_with("sketching") && said.contains("sketch"),
        "the status does not say the sketch was not kept: {said:?}"
    );
}

#[test]
#[ignore = "known failure: tests/sketch/planes/delete-sketch-face-owner.md"]
fn delete_sketch_face_owner() {
    let mut app = empty_app("delete-sketch-face-owner");
    let root = app.scene.root();
    let owner = crate::known_failures::add(&mut app, "box", root);
    app.reevaluate_for_test();
    app.toggle_sketch_tool();
    app.place_sketch(Xform::from_translation(Vec3::new(0.0, 0.0, 10.0)), Some(owner));
    line(&mut app, [0.0, 0.0], [5.0, 5.0]);
    app.finish_sketch_tool();
    let sketch = app.primary().expect("the sketch was kept and selected");
    assert!(app.scene.node(sketch).is_sketch());
    let owner_name = app.scene.node(owner).name.clone();

    let harness = harness_of(app, WINDOW);
    assert!(
        shows_all(&harness, &[&owner_name, "face"]),
        "the sketch's properties do not say its plane came from a face of {owner_name}"
    );
}

#[test]
#[ignore = "known failure: tests/tools/origin-planes/hover-each-plane.md"]
fn hover_each_plane() {
    let mut harness = harness_of(empty_app("hover-each-plane"), WINDOW);
    harness.state_mut().toggle_sketch_tool();
    harness.step();
    harness.step();
    let view: View = harness.state().current_view();
    let rect = harness.state().viewport_rect;
    for plane in super::origin::OriginPlane::ALL {
        // A point on the plane's square, found by sweeping the viewport.
        let mut over = None;
        'sweep: for y in (rect.top() as i32..rect.bottom() as i32).step_by(4) {
            for x in (rect.left() as i32..rect.right() as i32).step_by(4) {
                let at = egui::pos2(x as f32, y as f32);
                if super::origin::plane_at(&view, at) == Some(plane) {
                    over = Some(at);
                    break 'sweep;
                }
            }
        }
        let Some(at) = over else { continue };
        crate::gestures::move_to(&mut harness, at);
        harness.step();
        let name = format!("{plane:?}");
        let said = harness.state().status_text();
        assert!(
            said.contains(&name) || crate::known_failures::shows(&harness, &format!("{name} plane")),
            "hovering the {name} plane does not name it anywhere (status {said:?})"
        );
    }
}
