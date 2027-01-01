//! The push/pull popup: a face picked with a click and its distance typed.

use super::push_pull::top_of_plate;
use super::*;
use egui_kittest::kittest::Queryable;
use simple3d_core::scene::{NodeId, Placing};

/// The tool held with the plate's top picked.
fn picked(name: &str) -> (Harness<'static, App>, NodeId) {
    let mut harness = harness(name);
    harness.state_mut().run(simple3d_core::keymap::Command::ModePushPull);
    harness.step();
    let plate = harness.state().scene.node(harness.state().scene.root()).children[0];
    let at = top_of_plate(&harness);
    press(&mut harness, at);
    release(&mut harness, at);
    harness.step();
    assert!(harness.state().push_pull.picked.is_some(), "the click did not pick the face");
    (harness, plate)
}

/// The edits on `plate`, as sizes and whether they add.
fn edits(harness: &Harness<'_, App>, plate: NodeId) -> Vec<(f64, bool)> {
    let edits = &harness.state().scene.node(plate).edits;
    edits.iter().map(|e| (e.size(), e.as_push().unwrap().placing == Placing::Add)).collect()
}

#[test]
pub(crate) fn a_distance_typed_for_a_picked_face_shows_live_and_enter_applies_it() {
    let (mut harness, plate) = picked("push-popup-enter");
    text(&mut harness, "12.5");
    harness.step();
    let shown = harness.state().push_pull.shown().unwrap();
    assert!(shown.distance == 12.5 && shown.prism.is_some(), "the solid does not follow the typing");
    assert!(edits(&harness, plate).is_empty(), "typing alone changed the model");
    key(&mut harness, egui::Key::Enter);
    assert_eq!(edits(&harness, plate), [(12.5, true)]);
    assert!(harness.state().push_pull.picked.is_none());
    assert_eq!(harness.state().history.undo_len(), 1);
}

#[test]
pub(crate) fn a_negative_distance_cuts_with_the_apply_button() {
    let (mut harness, plate) = picked("push-popup-apply");
    text(&mut harness, "-2");
    harness.step();
    harness.get_by_label("Apply").click();
    harness.step();
    harness.step();
    assert_eq!(edits(&harness, plate), [(2.0, false)]);
}

#[test]
pub(crate) fn a_picked_face_can_be_dragged_on_from_the_typed_distance() {
    let (mut harness, plate) = picked("push-popup-drag");
    text(&mut harness, "10");
    harness.step();
    let app = harness.state();
    let grab = app.push_pull.picked.as_ref().unwrap().grab;
    let at = app.current_view().project(grab + simple3d_geom::Vec3::new(0.0, 0.0, 10.0)).unwrap().0;
    drag(&mut harness, at, at - egui::vec2(0.0, 60.0), 6);
    let edits = edits(&harness, plate);
    assert!(edits.len() == 1 && edits[0].1 && edits[0].0 > 10.0, "the drag did not go on from 10: {edits:?}");
}

#[test]
pub(crate) fn escape_leaves_the_field_then_the_face_and_a_changed_model_drops_it() {
    let (mut harness, plate) = picked("push-popup-escape");
    text(&mut harness, "8");
    key(&mut harness, egui::Key::Escape);
    assert!(harness.state().push_pull.picked.is_some(), "escape in the field dropped the face");
    key(&mut harness, egui::Key::Escape);
    assert!(harness.state().push_pull.picked.is_none(), "escape kept the face");
    assert!(edits(&harness, plate).is_empty());

    let at = top_of_plate(&harness);
    press(&mut harness, at);
    release(&mut harness, at);
    assert!(harness.state().push_pull.picked.is_some());
    harness.state_mut().evaluated = Evaluator::new().evaluate(&harness.state().scene, &Cancel::new());
    harness.step();
    assert!(harness.state().push_pull.picked.is_none(), "a face of the old model stayed picked");
}
