//! `tests/viewport`, `tests/snapping` and `tests/value-fields`: what the app draws over the model and
//! takes from the pointer and the keyboard. What the renderer draws is in `render::tests::known_failures`.

use super::*;
use crate::gestures::{key, modifiers, move_to, press, release, text};
use crate::gizmo::{Handle, Mode};
use simple3d_core::keymap::Command;
use simple3d_core::scene::GroupOp;

#[test]
#[ignore = "known failure: tests/viewport/bounding-box/bounding-box.md"]
fn bounding_box() {
    let mut app = empty_app("bounding-box");
    let root = app.scene.root();
    let group = app.scene.add_group(GroupOp::Difference, root, 0);
    plate(&mut app, group, 40.0, 20.0, 4.0);
    let cutter = cylinder(&mut app, group, 6.0, 20.0);
    app.scene.get_mut(cutter).unwrap().position = Vec3::new(0.0, 0.0, -6.0);
    app.clear_selection();
    let mut harness = harness_of(app, WINDOW);
    harness.state_mut().run(Command::ToggleBoundingBox);
    harness.step();
    harness.step();

    let painted = painted_texts(&harness);
    for size in ["40", "20", "4"] {
        assert!(
            painted.iter().any(|t| t.trim_end_matches(" mm").trim_end_matches("mm") == size),
            "with nothing selected the box around the plate shows no {size} mm size: {painted:?}"
        );
    }
}

#[test]
#[ignore = "known failure: tests/snapping/snap-grid.md"]
fn snap_grid() {
    let mut app = empty_app("snap-grid");
    let root = app.scene.root();
    let id = add(&mut app, "box", root);
    app.scene.settings.grid_spacing = 10.0;
    app.select_only(id);
    app.mode = Mode::Move;
    let mut harness = harness_of(app, WINDOW);
    assert!(texts(&harness).iter().any(|t| t.contains("Grid 10 mm")), "the status bar does not show the grid spacing");

    let view = harness.state().current_view();
    let gizmo = harness.state().gizmo_for(id).expect("a manipulator");
    let handle = Handle::MovePlane(2);
    let from = view.project(gizmo.handle_point(handle, &view)).unwrap().0;
    let to = view.project(gizmo.handle_point(handle, &view) + Vec3::new(23.0, 14.0, 0.0)).unwrap().0;
    modifiers(&mut harness, egui::Modifiers::COMMAND);
    press(&mut harness, from);
    for step in 1..=12 {
        move_to(&mut harness, from + (to - from) * (step as f32 / 12.0));
    }
    release(&mut harness, to);
    modifiers(&mut harness, egui::Modifiers::NONE);

    let at = harness.state().scene.node(id).position;
    assert!(at.x.abs() > 1.0 || at.y.abs() > 1.0, "the drag did not move the box");
    let on_line = |v: f64| (v / 10.0 - (v / 10.0).round()).abs() < 1e-6;
    assert!(on_line(at.x) && on_line(at.y), "the box did not step from grid line to grid line: it is at {at:?}");
}

#[test]
#[ignore = "known failure: tests/value-fields/units.md"]
fn units() {
    let mut app = empty_app("units");
    app.add_node(Some("box"), GroupOp::Union);
    let id = app.primary().unwrap();
    let mut harness = harness_of(app, WINDOW);
    for (grip, typed) in [("Width (X)", "4cm"), ("Depth (Y)", "1in")] {
        let at = crate::gestures::rect_of(&harness, crate::panel_properties::grip_id(grip)).center();
        press(&mut harness, at);
        release(&mut harness, at);
        harness.step();
        text(&mut harness, typed);
        key(&mut harness, egui::Key::Enter);
        harness.step();
    }
    let app = harness.state();
    assert_eq!(length_of(app, id, "width"), 40.0, "4cm does not read 40 mm");
    assert!((length_of(app, id, "depth") - 25.4).abs() < 1e-9, "1in does not read 25.4 mm: {}", app.status_text());
}
