//! `tests/manipulation`: the handles, driven through the viewport as a pointer would.

use super::*;
use crate::gestures::{modifiers, move_to, press, release};
use crate::gizmo::{Handle, Mode};
use simple3d_core::keymap::Command;
use simple3d_core::scene::GroupOp;

/// A harness on a new project holding one selected default box at the origin, in `mode`.
fn box_in(tag: &str, mode: Mode) -> (Harness<'static, App>, NodeId) {
    let mut app = empty_app(tag);
    let root = app.scene.root();
    let id = add(&mut app, "box", root);
    app.select_only(id);
    app.mode = mode;
    let harness = harness_of(app, WINDOW);
    (harness, id)
}

/// Where `handle` of `id`'s manipulator is on screen, and a point `mm` further along `direction`.
fn handle_on_screen(
    harness: &Harness<'_, App>,
    id: NodeId,
    handle: Handle,
    direction: Vec3,
    mm: f64,
) -> (egui::Pos2, egui::Pos2) {
    let view = harness.state().current_view();
    let gizmo = harness.state().gizmo_for(id).expect("the selection has a manipulator");
    let at = gizmo.handle_point(handle, &view);
    let from = view.project(at).expect("the handle is on screen").0;
    let to = view.project(at + direction * mm).expect("the target is on screen").0;
    (from, to)
}

/// Drag the X arrow of a fresh box from its tip to 30 mm along, in `steps` moves, the last of
/// which comes in the same frame as the release when `quick`.
fn drag_x_arrow(tag: &str, steps: usize, quick: bool) -> f64 {
    let (mut harness, id) = box_in(tag, Mode::Move);
    let (from, to) = handle_on_screen(&harness, id, Handle::MoveAxis(0), Vec3::new(1.0, 0.0, 0.0), 30.0);
    press(&mut harness, from);
    for step in 1..steps {
        move_to(&mut harness, from + (to - from) * (step as f32 / steps as f32));
    }
    if quick {
        let input = harness.input_mut();
        input.events.push(egui::Event::PointerMoved(to));
        let modifiers = input.modifiers;
        input.events.push(egui::Event::PointerButton {
            pos: to,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers,
        });
        harness.step();
        harness.step();
    } else {
        move_to(&mut harness, to);
        release(&mut harness, to);
    }
    harness.state().scene.node(id).position.x
}

#[test]
#[ignore = "known failure: tests/manipulation/move/drag-ends-at-release.md"]
fn drag_ends_at_release() {
    let slow = drag_x_arrow("drag-release-slow", 12, false);
    let quick = drag_x_arrow("drag-release-quick", 3, true);
    assert!(slow.abs() > 1.0, "the slow drag moved nothing, so the test is not set up right");
    assert!(
        (quick - slow).abs() < 0.5,
        "a quick drag stopped short of the pointer: X {quick} where a slow one reaches {slow}"
    );
}

#[test]
#[ignore = "known failure: tests/manipulation/multi-selection/mixed-kinds.md"]
fn mixed_kinds() {
    let mut app = empty_app("mixed-kinds");
    let root = app.scene.root();
    let shape = add(&mut app, "box", root);
    let group = app.scene.add_group(GroupOp::Union, root, 1);
    app.scene.get_mut(group).unwrap().name = "Holder".into();
    let inside = add(&mut app, "sphere", group);
    app.scene.get_mut(group).unwrap().position = Vec3::new(-40.0, 0.0, 0.0);
    let mesh = add(&mut app, "cylinder", root);
    app.scene.get_mut(mesh).unwrap().position = Vec3::new(40.0, 0.0, 0.0);
    app.reevaluate_for_test();
    app.select_only(mesh);
    app.convert_selection_to_mesh();
    app.scene.get_mut(mesh).unwrap().name = "Scan".into();
    let _ = inside;
    app.selection = vec![shape, group, mesh];
    let mut harness = harness_of(app, WINDOW);
    harness.state_mut().run(Command::ModeResize);
    harness.step();
    harness.step();

    assert!(shows(&harness, "every selected object"), "the resize popup did not open on the three");
    for name in ["Holder", "Scan"] {
        assert!(shows_all(&harness, &[name, "resiz"]), "resize does not explain that {name} cannot be resized");
    }
}

#[test]
#[ignore = "known failure: tests/manipulation/resize/resize-about-centre.md"]
fn resize_about_centre() {
    let (mut harness, id) = box_in("resize-about-centre", Mode::Resize);
    let (from, to) = handle_on_screen(&harness, id, Handle::ResizeFace(0, true), Vec3::new(1.0, 0.0, 0.0), 10.0);
    modifiers(&mut harness, egui::Modifiers::COMMAND);
    press(&mut harness, from);
    for step in 1..=10 {
        move_to(&mut harness, from + (to - from) * (step as f32 / 10.0));
    }
    release(&mut harness, to);
    modifiers(&mut harness, egui::Modifiers::NONE);
    harness.state_mut().reevaluate_for_test();

    let app = harness.state();
    let width = length_of(app, id, "width");
    assert!((width - 40.0).abs() < 0.5, "Width (X) grew to {width}, not by 20 mm to 40");
    let centre = centre_of(app, id);
    assert!(centre.x.abs() < 0.25, "the box did not stay centred on the origin: centre {centre:?}");
}

#[test]
#[ignore = "known failure: tests/manipulation/scale/scale-group.md"]
fn scale_group() {
    // On the manipulator itself: a headless pointer press never takes hold of a group's corner.
    let mut app = empty_app("scale-group");
    let root = app.scene.root();
    let group = app.scene.add_group(GroupOp::Union, root, 0);
    let plate_id = plate(&mut app, group, 40.0, 40.0, 4.0);
    cylinder(&mut app, group, 10.0, 20.0);
    app.select_only(group);
    app.reevaluate_for_test();
    app.frame_all();
    let view = app.current_view();
    let gizmo =
        crate::gizmo::Gizmo::build(&app.scene, &app.evaluated, group, Mode::Scale).expect("a scale manipulator");

    // Outwards from the centre through the top corner, with Ctrl held for even proportions.
    let corner = Handle::ResizeCorner([true, true, true]);
    let from = view.project(gizmo.handle_point(corner, &view)).expect("the corner is on screen").0;
    let centre = view.project(centre_of(&app, group)).unwrap().0;
    let to = from + (from - centre).normalized() * 80.0;
    let mut drag =
        crate::gizmo::Drag::begin(&app.scene, &gizmo, group, corner, &view, from).expect("the corner takes hold");
    let ctrl = crate::gizmo::Mods { symmetric: true, ..Default::default() };
    let unit = app.unit();
    for step in 1..=12 {
        let at = from + (to - from) * (step as f32 / 12.0);
        drag.update(&mut app.scene, &view, at, ctrl, 1.0, 15.0, unit);
    }

    let scale = app.scene.node(group).scale;
    assert!(
        (scale.x - scale.y).abs() < 1e-6 && (scale.y - scale.z).abs() < 1e-6 && scale.x > 1.2,
        "no handle scales the group evenly: the corner drag gave {scale:?}"
    );
    assert_eq!(length_of(&app, plate_id, "width"), 40.0, "the plate inside lost its own dimensions");
}
