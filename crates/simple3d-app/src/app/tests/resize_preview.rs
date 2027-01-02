//! What a resize draws while the evaluation is still behind the pointer.

use super::*;
use crate::gizmo::{DragPhase, Handle, Mode, Mods};
use simple3d_core::scene::{GroupOp, NodeId};
use simple3d_core::xform::Xform;
use simple3d_geom::Vec3;

const RIGHT: Handle = Handle::ResizeFace(0, true);
const LEFT: Handle = Handle::ResizeFace(0, false);

/// A plate with a negative box in it, the box selected with the resize tool and its +X face taken.
fn resizing_a_cutter() -> (App, NodeId, egui::Pos2) {
    let mut app = headless_app();
    let root = app.scene.root();
    for id in app.scene.descendants(root) {
        app.scene.remove(id);
    }
    let group = app.scene.add_group(GroupOp::Union, root, 0);
    app.scene.add_primitive("plate", group, 0).unwrap();
    let cutter = app.scene.add_primitive("box", group, 1).unwrap();
    app.scene.get_mut(cutter).unwrap().negative = true;
    app.reevaluate_for_test();
    app.select_only(cutter);
    app.mode = Mode::Resize;
    let from = on_screen(&app, cutter, RIGHT, 0.0);
    step(&mut app, cutter, DragPhase::Begin, from);
    (app, cutter, from)
}

fn on_screen(app: &App, id: NodeId, handle: Handle, along: f64) -> egui::Pos2 {
    let view = app.current_view();
    let at = app.gizmo_for(id).unwrap().handle_point(handle, &view);
    view.project(at + Vec3::new(along, 0.0, 0.0)).unwrap().0
}

fn step(app: &mut App, id: NodeId, phase: DragPhase, cursor: egui::Pos2) {
    let (view, gizmo) = (app.current_view(), app.gizmo_for(id).unwrap());
    app.manipulate_step(&gizmo, &view, id, phase, Some(RIGHT), Some(cursor), Mods::default());
}

#[test]
fn the_held_side_stays_put_while_the_evaluation_is_behind() {
    // Regression: the handles were the old size at the new position, so the held side twitched by half
    // a step with every step.
    let (mut app, cutter, from) = resizing_a_cutter();
    let view = app.current_view();
    let held = app.gizmo_for(cutter).unwrap().handle_point(LEFT, &view).x;
    let pulled = app.gizmo_for(cutter).unwrap().handle_point(RIGHT, &view).x;
    let along = on_screen(&app, cutter, RIGHT, 10.0) - from;
    for (mm, evaluate) in [(1.0, false), (2.0, false), (3.0, true), (4.0, false), (0.0, false), (-5.0, false)] {
        step(&mut app, cutter, DragPhase::Continue, from + along * (mm / 10.0));
        if evaluate {
            app.reevaluate_for_test();
        }
        let gizmo = app.gizmo_for(cutter).unwrap();
        let (left, right) = (gizmo.handle_point(LEFT, &view).x, gizmo.handle_point(RIGHT, &view).x);
        assert!((left - held).abs() < 1e-9, "at {mm} mm the held side is at {left}, not {held}");
        assert!((right - pulled - mm as f64).abs() < 1e-9, "at {mm} mm the pulled side is at {right}");
    }
}

#[test]
fn a_resized_cutter_is_drawn_where_its_hole_is() {
    // Regression: its red shell, still the old size, was moved by the shift that holds a side, away
    // from the hole; and back at the size it began with, any body was.
    let (mut app, cutter, from) = resizing_a_cutter();
    let along = on_screen(&app, cutter, RIGHT, 10.0) - from;
    for mm in [4.0, 8.0] {
        step(&mut app, cutter, DragPhase::Continue, from + along * (mm / 10.0));
        assert_eq!(app.moving_cutters(), vec![(cutter, Xform::IDENTITY)], "the shell left its hole at {mm} mm");
    }
    app.reevaluate_for_test();
    // Back to the first size, which is not the one evaluated.
    step(&mut app, cutter, DragPhase::Continue, from);
    assert!(app.moved_by(cutter).is_none(), "the old shape is drawn moved instead of waiting for the new one");
    assert_eq!(app.moving_cutters(), vec![(cutter, Xform::IDENTITY)]);
}

#[test]
fn arrow_keys_faster_than_the_evaluation_all_count() {
    // Regression: each press measured the size last evaluated, so some were lost and the held side
    // wandered off.
    let (mut app, cutter, _) = resizing_a_cutter();
    app.drag = None;
    app.reevaluate_for_test();
    let (lo, hi) = app.evaluated.node_world_bounds[&cutter];
    for _ in 0..3 {
        app.run(simple3d_core::keymap::Command::NudgeUp);
    }
    app.reevaluate_for_test();
    let (lo_after, hi_after) = app.evaluated.node_world_bounds[&cutter];
    assert!((lo_after.z - lo.z).abs() < 1e-9, "the bottom moved to {}", lo_after.z);
    assert!((hi_after.z - hi.z - 3.0).abs() < 1e-9, "three presses gave {} mm", hi_after.z - hi.z);
}
