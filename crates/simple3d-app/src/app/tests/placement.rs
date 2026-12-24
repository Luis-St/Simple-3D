//! Where a new shape lands.

use super::*;
use simple3d_core::config::Placement;
use simple3d_core::keymap::Command;
use simple3d_core::scene::GroupOp;
use simple3d_geom::Vec3;

#[test]
pub(crate) fn a_new_shape_lands_where_the_placement_says_and_the_hint_agrees() {
    let mut app = headless_app();
    assert_eq!(app.settings.placement, Placement::Origin);
    assert!(insertion_hint(&app).contains("origin"), "{}", insertion_hint(&app));
    app.add_node(Some("sphere"), GroupOp::Union);
    assert_eq!(app.scene.node(app.primary().unwrap()).position, Vec3::ZERO);

    app.settings.placement = Placement::Cursor;
    app.cursor = Some(Vec3::new(30.0, -10.0, 5.0));
    let hint = insertion_hint(&app);
    assert!(hint.contains("cursor") && hint.contains("30"), "{hint}");
    app.add_node(Some("sphere"), GroupOp::Union);
    assert_eq!(app.scene.node(app.primary().unwrap()).position, Vec3::new(30.0, -10.0, 5.0));

    // What the camera looks at, rounded to the step.
    app.settings.placement = Placement::ViewCentre;
    app.scene.settings.snap_step = 5.0;
    app.scene.camera.target = Vec3::new(12.0, -3.0, 0.0);
    assert_eq!(app.insertion_point_world(0.0), Vec3::new(10.0, -5.0, 0.0));
    assert!(insertion_hint(&app).contains("camera"), "{}", insertion_hint(&app));

    // Beside the selection: clear of it.
    app.clear_selection();
    let plate = app.scene.depth_first().into_iter().find(|&id| id != app.scene.root()).unwrap();
    app.select_only(plate);
    app.reevaluate_for_test();
    app.settings.placement = Placement::BesideSelection;
    let (_, hi) = app.selection_bounds().expect("the plate has bounds");
    (app.scene.camera.yaw, app.scene.camera.pitch) = (0.0, 10.0);
    assert_eq!(app.beside_side(), (0, 1.0), "looking from +X, the face towards the camera is not +X");
    assert_eq!(app.insertion_point_world(0.0).x, hi.x);
}

/// "Beside the selection" means touching the face of it the camera looks at, measured on the added
/// shape rather than restating the formula.
#[test]
pub(crate) fn a_shape_added_beside_the_selection_touches_the_face_looked_at() {
    // Each view looks at a different face: from +X, +Y, -X, -Y, from above and from below.
    let views = [
        (0.0, 20.0, 0, 1.0),
        (90.0, 20.0, 1, 1.0),
        (180.0, 20.0, 0, -1.0),
        (-90.0, 20.0, 1, -1.0),
        (30.0, 70.0, 2, 1.0),
        (30.0, -70.0, 2, -1.0),
    ];
    for (yaw, pitch, axis, sign) in views {
        for type_id in ["box", "sphere", "tetrahedron", "cylinder"] {
            let mut app = headless_app();
            (app.scene.camera.yaw, app.scene.camera.pitch) = (yaw, pitch);
            app.settings.placement = Placement::Origin;
            app.add_node(Some(type_id), GroupOp::Union);
            app.reevaluate_for_test();
            let (lo, hi) = app.selection_bounds().expect("the first shape has bounds");

            app.settings.placement = Placement::BesideSelection;
            app.add_node(Some(type_id), GroupOp::Union);
            app.reevaluate_for_test();
            let (lo2, hi2) = app.selection_bounds().expect("the second shape has bounds");
            // No air between them, on the face looked at.
            let gap = if sign > 0.0 { lo2.get(axis) - hi.get(axis) } else { lo.get(axis) - hi2.get(axis) };
            assert!(gap.abs() < 1e-6, "yaw {yaw} pitch {pitch}: a {type_id} left {gap} between it and the selection");
        }
    }
}

#[test]
pub(crate) fn a_shape_added_into_a_rotated_group_still_lands_where_the_placement_says() {
    // `Node::position` is parent-relative; an unconverted world point misplaces it in a turned group.
    let mut app = headless_app();
    let plate = app.primary().unwrap();
    app.select_only(plate);
    app.run(Command::Group);
    let group = app.primary().unwrap();
    if let Some(node) = app.scene.get_mut(group) {
        node.position = Vec3::new(50.0, 0.0, 0.0);
        node.rotation = Vec3::new(0.0, 0.0, 90.0);
    }
    app.reevaluate_for_test();

    app.settings.placement = Placement::Cursor;
    app.cursor = Some(Vec3::new(10.0, 0.0, 0.0));
    app.select_only(group);
    app.add_node(Some("sphere"), GroupOp::Union);
    let added = app.primary().unwrap();
    assert_eq!(app.scene.node(added).parent, Some(group), "the sphere did not go into the group");

    app.reevaluate_for_test();
    let world = app.evaluated.node_meshes[&added].bounds().expect("the sphere has bounds");
    // A new shape stands on where it lands, so its bottom middle is at the cursor.
    let bottom = Vec3::new((world.0.x + world.1.x) * 0.5, (world.0.y + world.1.y) * 0.5, world.0.z);
    assert!((bottom - Vec3::new(10.0, 0.0, 0.0)).length() < 1e-6, "the sphere landed at {bottom:?}");
}

/// Regression: with a moved group selected, the hint named the origin in the group's own frame
/// ("18.3397, 0, 0" for a group at -18.34), while the shape still landed at the world origin.
#[test]
pub(crate) fn the_hint_names_world_coordinates_when_a_moved_group_is_selected() {
    let mut app = headless_app();
    let plate = app.primary().unwrap();
    app.run(Command::Group);
    let group = app.primary().unwrap();
    assert_ne!(group, plate, "grouping did not select the new group");
    app.scene.get_mut(group).unwrap().position = Vec3::new(-18.0, 0.0, -7.0);
    app.reevaluate_for_test();

    assert_eq!(app.insertion_point_world(0.0), Vec3::ZERO);
    let hint = insertion_hint(&app);
    assert!(hint.contains("0, 0, 0"), "the hint does not name the world origin: {hint}");

    app.add_node(Some("sphere"), GroupOp::Union);
    let sphere = app.primary().unwrap();
    assert_eq!(app.scene.node(sphere).parent, Some(group), "the sphere did not go into the selected group");
    app.reevaluate_for_test();
    let gizmo = app.gizmo_for(sphere).unwrap();
    assert!(gizmo.origin.length() < 1e-9, "the sphere did not land at the world origin: {:?}", gizmo.origin);
}

/// Regression: a shape added with a difference selected became one of its cuts, and the status said
/// only "Added Sphere".
#[test]
pub(crate) fn adding_into_a_boolean_group_says_what_the_shape_does_there() {
    let mut app = headless_app();
    let root = app.scene.root();
    let group = app.scene.add_group(GroupOp::Difference, root, 1);
    app.scene.get_mut(group).unwrap().name = "Group".into();
    app.scene.add_primitive("box", group, 0).unwrap();
    app.select_only(group);
    app.reevaluate_for_test();

    app.add_node(Some("sphere"), GroupOp::Union);
    let sphere = app.primary().unwrap();
    assert_eq!(app.scene.node(sphere).parent, Some(group));
    let name = app.scene.node(sphere).name.clone();
    assert_eq!(app.status, Status::Info(format!("Added {name} to Group: it cuts the base")));

    // Into a union nothing is worth saying.
    app.scene.get_mut(group).unwrap().body = simple3d_core::scene::Body::Group { op: GroupOp::Union };
    app.select_only(group);
    app.add_node(Some("sphere"), GroupOp::Union);
    let name = app.scene.node(app.primary().unwrap()).name.clone();
    assert_eq!(app.status, Status::Info(format!("Added {name}")));
}

#[test]
pub(crate) fn origin_then_surface_puts_only_the_first_shape_at_the_origin() {
    let mut app = app_in(temp_config_dir("origin-then-surface"));
    app.settings.placement = Placement::OriginThenSurface;
    assert!(crate::app::insertion_hint(&app).contains("origin"));
    app.add_primitive("box", false);
    assert!(app.placing.is_none(), "the first shape follows the pointer with nothing to rest on");
    assert_eq!(app.scene.node(app.primary().unwrap()).position, simple3d_geom::Vec3::ZERO);
    app.reevaluate_for_test();
    app.add_primitive("cylinder", false);
    assert!(app.placing.is_some(), "the second shape was left inside the first");
    app.cancel_placing();
    assert!(crate::app::insertion_hint(&app).contains("Follows the pointer"));
}
