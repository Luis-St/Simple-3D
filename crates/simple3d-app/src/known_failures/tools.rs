//! `tests/tools`: measure, mirror and push/pull. Round and bevel, the section view and workplanes
//! are in `tools_more`; the origin planes are in `sketch_tool::known_failures`.

use super::*;
use crate::app::MeasurePoint;
use crate::gestures::{drag, press, release};
use simple3d_core::keymap::Command;

/// Two default boxes standing `gap` mm apart along X.
fn two_boxes(app: &mut App, gap: f64) -> (NodeId, NodeId) {
    let root = app.scene.root();
    let a = add(app, "box", root);
    let b = add(app, "box", root);
    let half = (gap + 20.0) / 2.0;
    app.scene.get_mut(a).unwrap().position = Vec3::new(-half, 0.0, 0.0);
    app.scene.get_mut(b).unwrap().position = Vec3::new(half, 0.0, 0.0);
    app.reevaluate_for_test();
    (a, b)
}

#[test]
#[ignore = "known failure: tests/tools/measure/measure-two-features.md"]
fn measure_two_features() {
    let mut app = empty_app("measure-two-features");
    two_boxes(&mut app, 30.0);
    let mut harness = harness_of(app, WINDOW);
    harness.state_mut().run(Command::MeasureTool);
    let app = harness.state_mut();
    app.measure_click(MeasurePoint {
        at: Vec3::new(-15.0, 0.0, 0.0),
        kind: Some(crate::snap::FeatureKind::FaceCentre),
    });
    app.measure_click(MeasurePoint { at: Vec3::new(15.0, 0.0, 0.0), kind: Some(crate::snap::FeatureKind::FaceCentre) });
    assert!(app.measure.span().is_some());
    // Looking level from the front, as the run did, so above the ground there is nothing.
    app.camera_move = None;
    app.scene.camera.yaw = -90.0;
    app.scene.camera.pitch = 0.0;
    harness.step();
    harness.step();

    // Empty space: high in the viewport, above everything.
    let sky = harness.state().viewport_rect.center_top() + egui::vec2(0.0, 40.0);
    let view = harness.state().current_view();
    assert!(harness.state().pick_position(&view, sky, &[]).is_none(), "the click is not into empty space");
    press(&mut harness, sky);
    release(&mut harness, sky);
    harness.step();
    assert!(harness.state().measure.points.is_empty(), "clicking empty space did not clear the measurement");
}

#[test]
#[ignore = "known failure: tests/tools/measure/measure-window.md"]
fn measure_window() {
    let mut app = empty_app("measure-window");
    app.run(Command::MeasureTool);
    app.measure_click(MeasurePoint { at: Vec3::new(-10.0, -10.0, 10.0), kind: Some(crate::snap::FeatureKind::Vertex) });
    app.measure_click(MeasurePoint { at: Vec3::new(20.0, -10.0, 30.0), kind: Some(crate::snap::FeatureKind::Vertex) });
    let harness = harness_of(app, WINDOW);
    let shown = texts(&harness);
    assert!(shown.iter().any(|t| t.contains("36.0555")), "the window does not list the distance: {shown:?}");
    // The parts each on their own, which is where an axis colour can go; one line of three numbers has none.
    let one_line = shown.iter().any(|t| t.contains("30") && t.contains("20") && t.contains(','));
    assert!(!one_line, "the X, Y and Z parts share one plain line, so they carry no axis colours: {shown:?}");
}

#[test]
#[ignore = "known failure: tests/tools/mirror/mirror-axis-copy.md"]
fn mirror_axis_copy() {
    let mut app = empty_app("mirror-axis-copy");
    let root = app.scene.root();
    let wedge = add(&mut app, "wedge", root);
    app.scene.get_mut(wedge).unwrap().position = Vec3::new(20.0, 0.0, 0.0);
    app.reevaluate_for_test();
    app.select_only(wedge);
    app.run(Command::Mirror);
    let tool = app.mirror_tool.as_mut().expect("the mirror tool did not open");
    tool.by = crate::mirror_tool::MirrorBy::Axis;
    tool.axis = 0;
    tool.keep = true;
    tool.choosing = false;
    app.apply_mirror();
    app.reevaluate_for_test();

    let wedges: Vec<NodeId> = app.scene.node(root).children.clone();
    assert_eq!(wedges.len(), 2, "Apply did not leave two wedges");
    let copy = *wedges.iter().find(|&&id| id != wedge).unwrap();
    let at = centre_of(&app, copy);
    assert!((at.x + 20.0).abs() < 1e-6, "Axis X put the mirrored wedge at {at:?}, not at -20, 0, 0");
}

/// A box in push/pull with its top face dragged by `pixels` up the screen.
fn drag_top(tag: &str, pixels: f32) -> Harness<'static, App> {
    let mut app = empty_app(tag);
    let root = app.scene.root();
    add(&mut app, "box", root);
    let mut harness = harness_of(app, WINDOW);
    harness.state_mut().run(Command::ModePushPull);
    harness.step();
    let app = harness.state();
    let (lo, hi) = app.evaluated.bounds.unwrap();
    let top = Vec3::new((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0, hi.z);
    let at = app.current_view().project(top).unwrap().0;
    drag(&mut harness, at, at - egui::vec2(0.0, pixels), 6);
    harness.step();
    harness
}

#[test]
#[ignore = "known failure: tests/tools/push-pull/pull-face.md"]
fn pull_face() {
    let harness = drag_top("pull-face", 60.0);
    let said = harness.state().status_text();
    assert!(said.starts_with("Pulled"), "pulling the face up reads {said:?}, not Pulled");
    assert!(shows(&harness, "Pulled"), "the properties do not show the edit as Pulled");
}

#[test]
#[ignore = "known failure: tests/tools/push-pull/push-face-cut.md"]
fn push_face_cut() {
    let harness = drag_top("push-face-cut", -20.0);
    let said = harness.state().status_text();
    assert!(said.starts_with("Pushed"), "pushing the face down reads {said:?}, not Pushed");
    assert!(shows(&harness, "Pushed"), "the properties do not show the edit as Pushed");
}
