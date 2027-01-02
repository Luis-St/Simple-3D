//! What stays put while sizing (issue 120).

use super::*;
use crate::gizmo::CORNERS;
use simple3d_core::config::SizeAnchor;
use simple3d_core::scene::Anchor;

/// Pull `handle` by `by` with `anchor` holding on every axis.
fn pull(f: &mut Fixture, handle: Handle, by: Vec3, anchor: SizeAnchor) {
    let mut gizmo = f.gizmo(Mode::Size);
    gizmo.anchor = anchor;
    let from = f.view.project(gizmo.handle_point(handle, &f.view)).unwrap().0;
    let to = f.view.project(gizmo.handle_point(handle, &f.view) + by).unwrap().0;
    let mut drag = Drag::begin(&f.scene, &gizmo, f.node, handle, &f.view, from).unwrap();
    drag.update(&mut f.scene, &f.view, to, Mods::default(), 10.0, 15.0, Unit::Millimetre);
    f.reevaluate();
}

#[test]
pub(crate) fn the_opposite_side_stays_whichever_face_is_pulled() {
    for grouped in [false, true] {
        for positive in [true, false] {
            let mut f = Fixture::of("box", grouped);
            let (lo, hi) = f.world_bounds();
            let by = Vec3::new(if positive { 10.0 } else { -10.0 }, 0.0, 0.0);
            pull(&mut f, Handle::ResizeFace(0, positive), by, SizeAnchor::Opposite);
            let (lo_after, hi_after) = f.world_bounds();
            let (held, held_after) = if positive { (lo.x, lo_after.x) } else { (hi.x, hi_after.x) };
            assert!(
                (held_after - held).abs() < 1e-9,
                "grouped {grouped}: {positive}: the far side moved to {held_after}"
            );
            assert!(
                (hi_after.x - lo_after.x - 30.0).abs() < 1e-9,
                "grouped {grouped}: {positive}: width {}",
                hi_after.x - lo_after.x
            );
        }
    }
}

#[test]
pub(crate) fn a_centre_anchor_grows_both_sides_without_the_modifier() {
    let mut f = Fixture::new("box");
    pull(&mut f, Handle::ResizeFace(0, true), Vec3::new(10.0, 0.0, 0.0), SizeAnchor::Centre);
    let (lo, hi) = f.world_bounds();
    assert!((hi.x - lo.x - 40.0).abs() < 1e-9, "width {}", hi.x - lo.x);
    assert!(((lo.x + hi.x) / 2.0).abs() < 1e-9, "the centre moved: {lo:?} {hi:?}");
}

#[test]
pub(crate) fn the_opposite_side_stays_for_an_object_standing_on_its_base() {
    // The origin is at the bottom, so growing about it is not growing about the middle.
    let mut f = Fixture::of("box", true);
    f.scene.get_mut(f.node).unwrap().anchor = Anchor::Base;
    f.reevaluate();
    let (lo, hi) = f.world_bounds();
    pull(&mut f, Handle::ResizeFace(2, true), Vec3::new(0.0, 0.0, 10.0), SizeAnchor::Opposite);
    let (lo_after, hi_after) = f.world_bounds();
    assert!((lo_after.z - lo.z).abs() < 1e-9, "the base moved: {} -> {}", lo.z, lo_after.z);
    assert!((hi_after.z - hi.z - 10.0).abs() < 1e-9, "the top took {}", hi_after.z - hi.z);
}

#[test]
pub(crate) fn the_arrow_keys_hold_the_side_that_is_not_moving() {
    use simple3d_core::keymap::Command;
    for grouped in [false, true] {
        for (anchor, plus) in [(SizeAnchor::Opposite, true), (SizeAnchor::Opposite, false), (SizeAnchor::Centre, true)]
        {
            let mut f = Fixture::of("box", grouped);
            f.scene.get_mut(f.node).unwrap().anchor = Anchor::Base;
            // A step is in world millimetres on a scaled node too.
            f.scene.get_mut(f.node).unwrap().scale = Vec3::new(2.0, 2.0, 2.0);
            f.reevaluate();
            let (lo, hi) = f.world_bounds();
            let mut gizmo = f.gizmo(Mode::Size);
            gizmo.anchor = anchor;
            gizmo.moves_plus = [plus; 3];
            // Up is +Z in this view: the moving side goes up by the step.
            let step = nudge_step(&gizmo, &f.view, Command::NudgeUp, 5.0, 15.0).unwrap();
            step.apply(&gizmo, &mut f.scene, f.node);
            f.reevaluate();
            let (lo_after, hi_after) = f.world_bounds();
            let moved = (lo_after.z - lo.z, hi_after.z - hi.z);
            let expected = match (anchor, plus) {
                (SizeAnchor::Centre, _) => (-2.5, 2.5),
                (_, true) => (0.0, 5.0),
                (_, false) => (5.0, 0.0),
            };
            let off = (moved.0 - expected.0).abs().max((moved.1 - expected.1).abs());
            assert!(off < 1e-9, "grouped {grouped}: {anchor:?} {plus}: the sides moved by {moved:?}, not {expected:?}");
        }
    }
}

#[test]
pub(crate) fn the_held_side_stays_when_a_factor_reaches_its_limit() {
    let mut f = Fixture::of("box", true);
    // Tall enough that the smallest factor is reached before the smallest size.
    let height = simple3d_core::primitive::ParamValue::Length(2000.0);
    f.scene.get_mut(f.shape).unwrap().set_param("height", height);
    f.scene.get_mut(f.node).unwrap().scale = Vec3::new(1.0, 1.0, 0.001);
    f.reevaluate();
    let (lo, _) = f.world_bounds();
    pull(&mut f, Handle::ResizeFace(2, true), Vec3::new(0.0, 0.0, -10.0), SizeAnchor::Opposite);
    let (lo_after, _) = f.world_bounds();
    assert!((lo_after.z - lo.z).abs() < 1e-9, "the bottom moved: {} -> {}", lo.z, lo_after.z);
}

#[test]
pub(crate) fn a_thin_plate_is_taken_by_the_side_facing_the_eye() {
    // Regression: both handles of a 0.6 mm plate fall on one spot, and the hidden bottom one was taken.
    for grouped in [false, true] {
        let mut f = Fixture::of("box", grouped);
        f.scene.get_mut(f.node).unwrap().scale = Vec3::new(1.0, 1.0, 0.03);
        f.reevaluate();
        let gizmo = f.gizmo(Mode::Size);
        for positive in [true, false] {
            let at = f.view.project(gizmo.handle_point(Handle::ResizeFace(2, positive), &f.view)).unwrap().0;
            assert_eq!(gizmo.hit_test(&f.view, at), Some(Handle::ResizeFace(2, true)), "grouped {grouped}: {positive}");
        }
        for corner in CORNERS {
            let at = f.view.project(gizmo.handle_point(Handle::ResizeCorner(corner), &f.view)).unwrap().0;
            let top = Handle::ResizeCorner([corner[0], corner[1], true]);
            assert_eq!(gizmo.hit_test(&f.view, at), Some(top), "grouped {grouped}: {corner:?}");
        }
    }
    // On a tall box the two are apart, and each is its own.
    let f = Fixture::new("box");
    let gizmo = f.gizmo(Mode::Size);
    let bottom = Handle::ResizeFace(2, false);
    let at = f.view.project(gizmo.handle_point(bottom, &f.view)).unwrap().0;
    assert_eq!(gizmo.hit_test(&f.view, at), Some(bottom));
}
