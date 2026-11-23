//! The `tests/sketch` cases and `tests/tools/origin-planes`, here because they need the sketch
//! editor's private state; see `crate::known_failures`.

use super::constrain::Rule;
use super::*;
use crate::app::App;
use crate::gestures::{drag, key, press, release, text};
use crate::known_failures::{empty_app, harness_of, shows_all, WINDOW};
use crate::view::View;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use simple3d_sketch::{ConstraintKind, Shape};

mod planes;

/// A harness on a new project with the editor open on the ground.
fn sketching(tag: &str) -> Harness<'static, App> {
    let mut harness = harness_of(empty_app(tag), WINDOW);
    let app = harness.state_mut();
    app.toggle_sketch_tool();
    app.place_sketch(Xform::from_translation(Vec3::ZERO), None);
    harness.step();
    harness.step();
    harness
}

fn tool<'h>(harness: &'h mut Harness<'_, App>) -> &'h mut SketchTool {
    harness.state_mut().sketch_tool.as_mut().expect("the editor is open")
}

/// A drawing click at sketch point `at` as the pointer makes it, inferring what it would.
fn draw_click(app: &mut App, at: [f64; 2]) {
    let view = app.current_view();
    let tool = app.sketch_tool.as_mut().unwrap();
    let cursor = tool.screen(&view, at).unwrap();
    let (click, inferred) = tool.drawing_click(&view, cursor, None).unwrap();
    tool.click_inferred(click, inferred);
}

/// A line drawn from `from` to `to` by two drawing clicks; its id.
fn line(app: &mut App, from: [f64; 2], to: [f64; 2]) -> CurveId {
    app.sketch_tool.as_mut().unwrap().set_draw(Draw::Line);
    draw_click(app, from);
    draw_click(app, to);
    let tool = app.sketch_tool.as_mut().unwrap();
    tool.end_gesture();
    tool.sketch.curves.iter().map(|c| c.id).max().unwrap()
}

fn length_of(tool: &SketchTool, id: CurveId) -> f64 {
    let Some(Shape::Line { a, b }) = tool.sketch.curve(id).map(|c| c.shape.clone()) else { panic!("not a line") };
    let (p, q) = (tool.sketch.at(a), tool.sketch.at(b));
    (p[0] - q[0]).hypot(p[1] - q[1])
}

fn on_screen(harness: &Harness<'_, App>, at: [f64; 2]) -> egui::Pos2 {
    let app = harness.state();
    app.sketch_tool.as_ref().unwrap().screen(&app.current_view(), at).expect("the point is on screen")
}

/// The middle of a dimension's label as drawn.
fn label_on_screen(harness: &Harness<'_, App>, dimension: ConstraintId) -> egui::Pos2 {
    let app = harness.state();
    let tool = app.sketch_tool.as_ref().unwrap();
    let drawn = super::dimension_draw::all(tool, &app.current_view());
    drawn.into_iter().find(|(id, _)| *id == dimension).expect("the dimension's label is drawn").1.rect().center()
}

fn click_at(harness: &mut Harness<'_, App>, at: egui::Pos2) {
    press(harness, at);
    release(harness, at);
    harness.step();
}

#[test]
#[ignore = "known failure: tests/sketch/constraints/conflict-refused.md"]
fn conflict_refused() {
    let mut harness = sketching("conflict-refused");
    let id = line(harness.state_mut(), [0.0, 0.0], [30.0, 0.3]);
    assert!(
        tool(&mut harness).holds(|k| matches!(k, ConstraintKind::Horizontal { .. })).is_some(),
        "the line was not made horizontal"
    );
    let before = length_of(tool(&mut harness), id);

    let app = harness.state_mut();
    let view = app.current_view();
    let tool = app.sketch_tool.as_mut().unwrap();
    tool.choose(Draw::Constrain(Rule::Vertical));
    let at = tool.screen(&view, [15.0, 0.0]).unwrap();
    let said = super::constrain_pick::constrain_at(tool, &view, at, Rule::Vertical);
    assert!(
        !tool.holds(|k| matches!(k, ConstraintKind::Vertical { .. })).is_some(),
        "a vertical constraint went on the horizontal line: {said:?}"
    );
    assert!((length_of(tool, id) - before).abs() < 1e-6, "the line did not stay as it was");
}

#[test]
#[ignore = "known failure: tests/sketch/constraints/inferred-while-drawing.md"]
fn inferred_while_drawing() {
    let mut harness = sketching("inferred-while-drawing");
    let app = harness.state_mut();
    line(app, [0.0, 0.0], [30.0, 0.3]);
    line(app, [30.0, 0.0], [30.0, 20.0]);
    let tool = app.sketch_tool.as_ref().unwrap();
    let joined = tool.sketch.constraints.iter().any(|c| matches!(c.kind, ConstraintKind::Coincident { .. }));
    assert!(joined, "the shared end is not marked coincident");

    // Ctrl held: free drawing, but a start on an existing end still joins, and the status says so.
    app.sketch_tool.as_mut().unwrap().free = true;
    app.status = crate::app::Status::Info(String::new());
    line(app, [30.0, 20.0], [10.0, 25.0]);
    let said = app.status_text();
    assert!(!said.trim().is_empty(), "the status does not say that Ctrl still inferred the joined end");
}

/// A 40 mm line from the origin along X with a length dimension placed below it.
fn dimensioned(harness: &mut Harness<'_, App>) -> (CurveId, ConstraintId) {
    let app = harness.state_mut();
    let id = line(app, [0.0, 0.0], [40.0, 0.0]);
    let view = app.current_view();
    let tool = app.sketch_tool.as_mut().unwrap();
    tool.set_draw(Draw::Dimension);
    let on = tool.screen(&view, [20.0, 0.0]).unwrap();
    super::dimension::dimension_at(tool, &view, on);
    let aside = tool.screen(&view, [20.0, -10.0]).unwrap();
    let dimension = super::dimension::dimension_at(tool, &view, aside).1.expect("the dimension was not placed");
    (id, dimension)
}

#[test]
#[ignore = "known failure: tests/sketch/dimensions/place-dimension.md"]
fn place_dimension() {
    let mut harness = sketching("place-dimension");
    let id = line(harness.state_mut(), [0.0, 0.0], [40.0, 12.0]);
    tool(&mut harness).set_draw(Draw::Dimension);
    harness.step();
    let on = on_screen(&harness, [20.0, 6.0]);
    click_at(&mut harness, on);
    let aside = on_screen(&harness, [17.0, 16.0]);
    click_at(&mut harness, aside);
    harness.step();
    let placed = matches!(tool(&mut harness).selection.as_slice(), [Pick::Constraint(_)]);
    assert!(placed, "the click did not place a dimension");

    text(&mut harness, "25");
    key(&mut harness, egui::Key::Enter);
    harness.step();
    let length = length_of(tool(&mut harness), id);
    assert!((length - 25.0).abs() < 1e-6, "typing 25 right after placing left the line {length} mm long");
}

#[test]
#[ignore = "known failure: tests/sketch/dimensions/edit-dimension.md"]
fn edit_dimension() {
    let mut harness = sketching("edit-dimension");
    let (id, dimension) = dimensioned(&mut harness);
    assert!(tool(&mut harness).retype("value", dimension, 25.0).is_none());
    tool(&mut harness).set_draw(Draw::Select);
    harness.step();
    let at = label_on_screen(&harness, dimension);
    click_at(&mut harness, at);
    harness.step();
    assert_eq!(tool(&mut harness).selection, vec![Pick::Constraint(dimension)], "the click did not pick the dimension");

    text(&mut harness, "40");
    key(&mut harness, egui::Key::Enter);
    harness.step();
    let length = length_of(tool(&mut harness), id);
    assert!((length - 40.0).abs() < 1e-6, "clicking the dimension and typing 40 left the line {length} mm long");
}

#[test]
#[ignore = "known failure: tests/sketch/selection/select-through-dimension.md"]
fn select_through_dimension() {
    let mut harness = sketching("select-through-dimension");
    let (id, dimension) = dimensioned(&mut harness);
    // The dimension's label laid over its line, clear of the line's ends.
    tool(&mut harness).set_draw(Draw::Select);
    let mut over = None;
    for t in (4..36).map(f64::from) {
        let tool_now = tool(&mut harness);
        if let Some(constraint) = tool_now.sketch.constraints.iter_mut().find(|c| c.id == dimension) {
            constraint.label = Some([t, 0.0]);
        }
        harness.step();
        let at = label_on_screen(&harness, dimension);
        let view = harness.state().current_view();
        let tool_now = tool(&mut harness);
        if tool_now.curve_at(&view, at) == Some(id) && tool_now.point_at(&view, at, &[]).is_none() {
            over = Some(at);
            break;
        }
    }
    let at = over.expect("the label could not be laid over the line");

    let mut picked = Vec::new();
    for _ in 0..2 {
        click_at(&mut harness, at);
        harness.step();
        harness.step();
        picked.extend(tool(&mut harness).selection.clone());
    }
    assert!(picked.contains(&Pick::Constraint(dimension)), "the dimension was never picked: {picked:?}");
    assert!(picked.contains(&Pick::Curve(id)), "a second click did not reach the line under the dimension: {picked:?}");
}
