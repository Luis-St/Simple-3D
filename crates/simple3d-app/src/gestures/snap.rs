//! Holding the snap key through a drag.

use super::*;
use simple3d_core::eval::Evaluator;
use simple3d_geom::Vec3;

/// Issues 76 and 68 through the window: holding Ctrl alone during a move drag snaps to another
/// body's geometry. Other tests cover each half; this drives the actual gesture.
#[test]
pub(crate) fn holding_the_snap_key_through_a_drag_snaps_to_another_body() {
    let mut harness = harness_configured("snap-while-held", two_boxes_apart);
    let carried = harness.state().primary().unwrap();
    in_mode_and_framed(&mut harness, crate::gizmo::Mode::Move);

    let view = harness.state().current_view();
    let gizmo = harness.state().gizmo_for(carried).expect("a gizmo for the selected box");
    let handle = crate::gizmo::Handle::MoveAxis(0);
    let (at, _) = view.project(gizmo.handle_point(handle, &view)).expect("the X arrow is off screen");

    modifiers(&mut harness, egui::Modifiers::COMMAND);
    press(&mut harness, at);
    move_to(&mut harness, at + egui::vec2(12.0, 0.0));
    // Dragged across the other box step by step, so the pointer passes one of its corners.
    let mut snapped = false;
    let mut landed = Vec3::ZERO;
    for step in 1..=16 {
        let to = view.project(gizmo.handle_point(handle, &view) + gizmo.axes[0] * (step as f64 * 6.0)).unwrap().0;
        move_to(&mut harness, to);
        if harness.state().snap_indicator.is_some() {
            snapped = true;
            landed = harness.state().scene.node(carried).position;
        }
    }
    assert!(harness.state().snap_requested, "Ctrl held through the drag did not ask for a geometry snap");
    release(&mut harness, at + egui::vec2(300.0, 0.0));
    modifiers(&mut harness, egui::Modifiers::NONE);
    harness.step();

    assert!(snapped, "the drag never met a feature of the other body to snap to");
    // The grid step is 10 mm, so an off-grid landing must be the geometry's.
    assert!(
        (landed.x / 10.0).fract().abs() > 1e-6,
        "the drag landed on the grid step at {landed:?}, so nothing snapped to the body"
    );
}

/// Issue 68: two bodies brought face to face. Pointer-based targets could never offer the touching
/// landing, since the handle is grabbed far out from the body. With the carried box at the origin
/// and the target at 75, the faces meet at 55, which this drag must reach.
#[test]
pub(crate) fn a_snapped_drag_can_put_two_boxes_face_to_face() {
    let mut harness = harness_configured("snap-face-to-face", two_boxes_apart);
    let carried = harness.state().primary().unwrap();
    in_mode_and_framed(&mut harness, crate::gizmo::Mode::Move);

    let view = harness.state().current_view();
    let gizmo = harness.state().gizmo_for(carried).expect("a gizmo for the selected box");
    let handle = crate::gizmo::Handle::MoveAxis(0);
    let start = gizmo.handle_point(handle, &view);
    let (at, _) = view.project(start).expect("the X arrow is off screen");

    modifiers(&mut harness, egui::Modifiers::COMMAND);
    press(&mut harness, at);
    // Cross the gap a millimetre at a time, collecting every landing offered.
    let mut landings: Vec<f64> = Vec::new();
    for step in 1..=90 {
        let to = view.project(start + gizmo.axes[0] * step as f64).expect("the drag ran off screen").0;
        move_to(&mut harness, to);
        if harness.state().snap_indicator.is_some() {
            landings.push(harness.state().scene.node(carried).position.x);
        }
    }
    release(&mut harness, at);
    modifiers(&mut harness, egui::Modifiers::NONE);
    harness.step();

    assert!(
        landings.iter().any(|x| (x - 55.0).abs() < 1e-6),
        "the drag never offered the landing where the two boxes touch; it snapped to {landings:?}"
    );
}

/// Ctrl is both the default snap key (issue 77) and the symmetric-resize modifier; on a face pull
/// it holds the centre, as the resize popup says, and does not snap as well.
#[test]
pub(crate) fn a_face_pulled_with_ctrl_held_resizes_about_the_centre() {
    let mut harness = harness_configured("snap-resize-ctrl", |app| {
        app.settings.geometry_snap = simple3d_core::config::SnapMode::WhileHeld;
        let root = app.scene.root();
        for id in app.scene.node(root).children.clone() {
            app.scene.remove(id);
        }
        // Alone in the scene, so the drag is a plain grid resize and only Ctrl's effect is tested.
        let block = app.scene.add_primitive("box", root, 0).expect("the box is in the registry");
        app.select_only(block);
    });
    let block = harness.state().primary().unwrap();
    in_mode_and_framed(&mut harness, crate::gizmo::Mode::Resize);

    let view = harness.state().current_view();
    let gizmo = harness.state().gizmo_for(block).expect("a gizmo for the selected box");
    let handle = crate::gizmo::Handle::ResizeFace(0, true);
    let start = gizmo.handle_point(handle, &view);
    let (at, _) = view.project(start).expect("the +X face handle is off screen");

    modifiers(&mut harness, egui::Modifiers::COMMAND);
    press(&mut harness, at);
    for step in 1..=10 {
        let to = view.project(start + gizmo.axes[0] * step as f64).expect("the drag ran off screen").0;
        move_to(&mut harness, to);
    }
    assert!(harness.state().snap_requested, "Ctrl held through the drag did not ask for a geometry snap");
    release(&mut harness, view.project(start + gizmo.axes[0] * 10.0).unwrap().0);
    modifiers(&mut harness, egui::Modifiers::NONE);
    harness.step();

    let evaluated = Evaluator::new().evaluate(&harness.state().scene, &simple3d_core::eval::Cancel::new());
    let (lo, hi) = evaluated.node_world_bounds[&block];
    assert!(hi.x > 12.0, "the drag did not pull the +X face out: {lo:?}..{hi:?}");
    assert!((lo.x + hi.x).abs() < 1e-6, "the -X face stayed at {}: Ctrl did not resize about the centre", lo.x);
}

/// Two boxes, the carried one selected at the origin and the target 75 mm along X, so the target is
/// unambiguous, with Ctrl as the snap key. A 10 mm grid step cannot land where the geometry does.
fn two_boxes_apart(app: &mut App) {
    app.settings.geometry_snap = simple3d_core::config::SnapMode::WhileHeld;
    let root = app.scene.root();
    for id in app.scene.node(root).children.clone() {
        app.scene.remove(id);
    }
    let carried = app.scene.add_primitive("box", root, 0).expect("the box is in the registry");
    let target = app.scene.add_primitive("box", root, 1).expect("the box is in the registry");
    app.scene.get_mut(target).unwrap().position = Vec3::new(75.0, 0.0, 0.0);
    app.scene.settings.snap_step = 10.0;
    app.select_only(carried);
}

/// Put the gizmo in `mode` and frame the evaluated scene, so its handles are on screen.
fn in_mode_and_framed(harness: &mut Harness<'static, App>, mode: crate::gizmo::Mode) {
    harness.state_mut().mode = mode;
    harness.step();
    harness.state_mut().evaluated =
        Evaluator::new().evaluate(&harness.state().scene, &simple3d_core::eval::Cancel::new());
    harness.state_mut().frame_all();
    harness.step();
}
