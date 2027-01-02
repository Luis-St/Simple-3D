//! Which handles a node is offered, and how they are hit.

use super::*;
use crate::view::View;
use simple3d_geom::Vec3;

#[test]
pub(crate) fn every_shape_and_group_is_offered_all_size_handles() {
    // A torus has a dimension along Z only, a polyhedron and a group none: what has none is stretched.
    for (type_id, grouped, governed) in
        [("box", false, 3), ("torus", false, 1), ("icosahedron", false, 0), ("box", true, 0)]
    {
        let f = Fixture::of(type_id, grouped);
        let gizmo = f.gizmo(Mode::Size);
        assert_eq!(gizmo.drivers.iter().flatten().count(), governed, "{type_id}");
        assert_eq!(gizmo.handles().len(), 14, "{type_id}, grouped {grouped}: not every face and corner");
        assert_eq!(f.gizmo(Mode::Move).handles().len(), 6);
        assert_eq!(f.gizmo(Mode::Rotate).handles().len(), 3);
    }
}

#[test]
pub(crate) fn an_empty_group_has_nothing_to_size() {
    let mut f = Fixture::of("box", true);
    f.scene.remove(f.shape);
    f.reevaluate();
    assert!(f.gizmo(Mode::Size).handles().is_empty());
}

#[test]
pub(crate) fn a_shape_is_sized_by_its_dimension_where_it_has_one_and_by_a_factor_elsewhere() {
    let mut f = Fixture::new("torus");
    let (lo, hi) = f.world_bounds();
    for axis in [2, 0] {
        let handle = Handle::ResizeFace(axis, true);
        let mut by = Vec3::ZERO;
        by.set(axis, 10.0);
        let target = f.gizmo(Mode::Size).handle_point(handle, &f.view) + by;
        drag_to(&mut f, handle, target, Mods::default(), 1.0);
        let scale = f.scene.node(f.node).scale;
        assert_eq!(scale.z, 1.0, "the axis with a dimension was scaled");
        assert_eq!(scale.x > 1.0, axis == 0, "after axis {axis} the scale is {scale:?}");
    }
    let (lo_after, hi_after) = f.world_bounds();
    assert!((hi_after.z - lo_after.z - (hi.z - lo.z) - 10.0).abs() < 0.2, "Z did not grow by 10 mm");
}

#[test]
pub(crate) fn handles_keep_a_constant_screen_size_as_the_camera_pulls_back() {
    let mut f = Fixture::new("box");
    let near_arm = {
        let gizmo = f.gizmo(Mode::Move);
        let point = gizmo.handle_point(Handle::MoveAxis(0), &f.view);
        (f.view.project(point).unwrap().0 - f.view.project(gizmo.origin).unwrap().0).length()
    };
    f.scene.camera.distance = 900.0;
    f.view = View::new(f.scene.camera, egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0)));
    f.reevaluate();
    let far_arm = {
        let gizmo = f.gizmo(Mode::Move);
        let point = gizmo.handle_point(Handle::MoveAxis(0), &f.view);
        (f.view.project(point).unwrap().0 - f.view.project(gizmo.origin).unwrap().0).length()
    };
    assert!((near_arm - far_arm).abs() < 2.0, "{near_arm} vs {far_arm} pixels");
}

#[test]
pub(crate) fn hit_testing_finds_the_handle_under_the_cursor_and_nothing_far_from_one() {
    let f = Fixture::new("box");
    let gizmo = f.gizmo(Mode::Move);
    for handle in [Handle::MoveAxis(0), Handle::MoveAxis(2), Handle::MovePlane(1)] {
        let screen = f.view.project(gizmo.handle_point(handle, &f.view)).unwrap().0;
        assert_eq!(gizmo.hit_test(&f.view, screen), Some(handle), "{handle:?}");
    }
    assert_eq!(gizmo.hit_test(&f.view, egui::pos2(5.0, 5.0)), None);
}

#[test]
pub(crate) fn a_corner_wins_over_the_face_it_sits_on() {
    let f = Fixture::new("box");
    let gizmo = f.gizmo(Mode::Size);
    let corner = Handle::ResizeCorner([true, true, true]);
    let screen = f.view.project(gizmo.handle_point(corner, &f.view)).unwrap().0;
    assert_eq!(gizmo.hit_test(&f.view, screen), Some(corner));
}

#[test]
pub(crate) fn a_rotate_ring_is_grabbable_along_its_whole_circumference() {
    let f = Fixture::new("box");
    let gizmo = f.gizmo(Mode::Rotate);
    let points = gizmo.ring_points(1, &f.view, 24);
    for (i, point) in points.iter().enumerate() {
        let screen = f.view.project(*point).unwrap().0;
        let hit = gizmo.hit_test(&f.view, screen);
        assert!(matches!(hit, Some(Handle::RotateRing(_))), "{point:?} grabbed {hit:?}");
        // Rings cross near the axes, where the nearest may win; elsewhere it must be this ring.
        let near_axis = i % 6 <= 1 || i % 6 >= 5;
        if !near_axis {
            assert_eq!(hit, Some(Handle::RotateRing(1)), "{point:?}");
        }
    }
}

#[test]
pub(crate) fn the_handle_frame_follows_the_nodes_own_rotation() {
    // One frame, the node's own; the world-axes switch is gone (issue 100).
    let mut f = Fixture::new("box");
    f.scene.get_mut(f.node).unwrap().rotation = Vec3::new(0.0, 0.0, 90.0);
    f.reevaluate();
    let gizmo = Gizmo::build(&f.scene, &f.evaluated, f.node, Mode::Move).unwrap();
    // The node's local X points along world +Y, and so does its handle.
    assert!((gizmo.axes[0] - Vec3::new(0.0, 1.0, 0.0)).length() < 1e-9, "{:?}", gizmo.axes[0]);
}

#[test]
pub(crate) fn the_gizmo_is_not_offered_for_the_scene_root() {
    let f = Fixture::new("box");
    assert!(Gizmo::build(&f.scene, &f.evaluated, f.scene.root(), Mode::Move).is_none());
}

/// Regression: an edge-on plane handle was drawn as a degenerate line with mitre spikes across the
/// viewport. Edge-on it is neither drawn nor grabbed.
#[test]
pub(crate) fn a_plane_handle_seen_edge_on_is_neither_drawn_nor_grabbed() {
    let mut f = Fixture::new("box");
    f.scene.camera.yaw = -90.0;
    f.scene.camera.pitch = 45.0;
    f.view = View::new(f.scene.camera, egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0)));
    let gizmo = f.gizmo(Mode::Move);
    assert!(gizmo.plane_quad(0, &f.view).is_none(), "the edge-on YZ handle is still drawn");
    assert!(gizmo.plane_quad(1, &f.view).is_some() && gizmo.plane_quad(2, &f.view).is_some());
    for step in 0..=20 {
        let t = step as f64 / 20.0;
        let (u, v) = (gizmo.axes[1], gizmo.axes[2]);
        let arm = gizmo.arm(&f.view) * crate::gizmo::PLANE_FRACTION;
        let at = f.view.project(gizmo.origin + (u + v) * (arm * t)).unwrap().0;
        assert_ne!(gizmo.hit_test(&f.view, at), Some(Handle::MovePlane(0)), "the edge-on handle was grabbed");
    }

    f.scene.camera.yaw = -70.0;
    f.view = View::new(f.scene.camera, egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0)));
    assert!((0..3).all(|axis| f.gizmo(Mode::Move).plane_quad(axis, &f.view).is_some()), "a turned handle is gone");
}
