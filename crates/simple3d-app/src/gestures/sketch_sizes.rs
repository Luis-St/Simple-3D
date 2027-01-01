//! Sizes typed while drawing in a sketch, through real key presses.

use super::*;
use crate::sketch_tool::Draw;
use simple3d_core::xform::Xform;
use simple3d_geom::Vec3;

/// The sketch on the ground, drawing lines with the first point clicked and the pointer up and right.
fn first_click(name: &str) -> (Harness<'static, App>, egui::Pos2) {
    let mut harness = harness(name);
    let app = harness.state_mut();
    app.settings.reduce_motion = true;
    app.selection.clear();
    app.toggle_sketch_tool();
    app.place_sketch(Xform::from_translation(Vec3::new(200.0, 0.0, 0.0)), None);
    app.sketch_tool.as_mut().unwrap().set_draw(Draw::Line);
    harness.step();
    let at = harness.state().viewport_rect.center();
    press(&mut harness, at);
    release(&mut harness, at);
    move_to(&mut harness, at + egui::vec2(60.0, -45.0));
    assert_eq!(harness.state().sketch_tool.as_ref().unwrap().clicks.len(), 1);
    (harness, at)
}

/// The one line drawn: how long it is and which way it goes, in degrees.
fn line(harness: &Harness<'_, App>) -> (f64, f64) {
    let sketch = &harness.state().sketch_tool.as_ref().unwrap().sketch;
    assert_eq!(sketch.curves.len(), 1);
    let ends = sketch.curves[0].shape.points();
    let (a, b) = (sketch.at(ends[0]), sketch.at(ends[1]));
    ((b[0] - a[0]).hypot(b[1] - a[1]), (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees())
}

#[test]
pub(crate) fn a_length_and_an_angle_typed_while_drawing_make_the_line_on_enter() {
    let (mut harness, _) = first_click("sketch-sizes");
    fields_tab::type_key(&mut harness, egui::Key::Num2, "2");
    fields_tab::type_key(&mut harness, egui::Key::Num5, "5");
    // A unit's letters go to the size rather than picking a tool.
    fields_tab::type_key(&mut harness, egui::Key::C, "c");
    fields_tab::type_key(&mut harness, egui::Key::M, "m");
    assert_eq!(harness.state().sketch_tool.as_ref().unwrap().draw, Draw::Line);
    key(&mut harness, egui::Key::Tab);
    text(&mut harness, "3");
    text(&mut harness, "0");
    key(&mut harness, egui::Key::Enter);
    let (length, angle) = line(&harness);
    assert!((length - 250.0).abs() < 1e-6 && (angle - 30.0).abs() < 1e-6, "{length} at {angle}");
}

#[test]
pub(crate) fn a_click_takes_the_typed_length_and_escape_only_drops_what_is_typed() {
    let (mut harness, at) = first_click("sketch-sizes-click");
    text(&mut harness, "40");
    key(&mut harness, egui::Key::Escape);
    let tool = harness.state().sketch_tool.as_ref().unwrap();
    assert!(!tool.entry.open && tool.clicks.len() == 1, "escape dropped more than the size");
    text(&mut harness, "70");
    key(&mut harness, egui::Key::Backspace);
    text(&mut harness, "5");
    let to = at + egui::vec2(60.0, -45.0);
    press(&mut harness, to);
    release(&mut harness, to);
    let (length, angle) = line(&harness);
    assert!((length - 75.0).abs() < 1e-6, "{length}");
    assert!((angle - 36.87).abs() < 1.0, "the line does not point at the pointer: {angle}");
}
