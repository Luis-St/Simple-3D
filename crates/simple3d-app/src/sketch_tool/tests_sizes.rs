//! Typed sizes, through the same clicks the pointer and Enter make.

use super::size_entry::parse;
use super::sizes::Size;
use super::*;
use crate::app::tests::headless_app;
use simple3d_sketch::{ConstraintKind, Shape};

/// A tool drawing `draw` on the ground.
fn drawing(draw: Draw) -> SketchTool {
    let mut app = headless_app();
    app.toggle_sketch_tool();
    app.place_sketch(Xform::from_translation(Vec3::ZERO), None);
    let mut tool = app.sketch_tool.take().unwrap();
    tool.set_draw(draw);
    tool
}

/// A click at `at` with `sizes` typed; whether it was taken.
fn click(tool: &mut SketchTool, at: [f64; 2], sizes: [&str; 2]) -> bool {
    tool.entry.open = sizes != ["", ""];
    tool.entry.typed = sizes.map(String::from);
    let (click, inferred) = tool.sized(Click { at, point: None }, Vec::new());
    tool.take_click(click, inferred).is_none()
}

fn points(tool: &SketchTool) -> Vec<[f64; 2]> {
    tool.sketch.points.iter().map(|p| p.at).collect()
}

fn has(tool: &SketchTool, at: [f64; 2]) -> bool {
    points(tool).iter().any(|p| (p[0] - at[0]).hypot(p[1] - at[1]) < 1e-6)
}

fn values(tool: &SketchTool) -> Vec<f64> {
    tool.sketch.constraints.iter().filter_map(|c| c.kind.value()).collect()
}

#[test]
fn a_typed_length_follows_the_pointers_direction_and_a_typed_angle_turns_it() {
    let mut tool = drawing(Draw::Line);
    click(&mut tool, [0.0, 0.0], ["", ""]);
    assert!(click(&mut tool, [3.0, 4.0], ["25", ""]));
    assert!(has(&tool, [15.0, 20.0]), "{:?}", points(&tool));
    assert_eq!(values(&tool), [25.0], "the typed length is not held");
    assert!(click(&mut tool, [90.0, 3.0], ["10", "90"]));
    assert!(has(&tool, [15.0, 30.0]), "{:?}", points(&tool));
    assert!(tool.sketch.constraints.iter().any(|c| matches!(c.kind, ConstraintKind::Vertical { .. })));
    assert!(!tool.entry.open, "the sizes were left open for the next line");
    // The line and its dimension are one undo step.
    tool.undo_step();
    assert_eq!((tool.sketch.curves.len(), values(&tool).len()), (1, 1));
}

#[test]
fn rectangles_take_a_width_and_a_height_on_the_pointers_side() {
    let mut tool = drawing(Draw::Rectangle);
    click(&mut tool, [0.0, 0.0], ["", ""]);
    assert!(click(&mut tool, [-3.0, 4.0], ["40", "20"]));
    assert!(has(&tool, [-40.0, 20.0]), "{:?}", points(&tool));
    assert_eq!(values(&tool), [40.0, 20.0]);

    let mut tool = drawing(Draw::CenterRectangle);
    click(&mut tool, [0.0, 0.0], ["", ""]);
    assert!(click(&mut tool, [3.0, 7.0], ["", "20"]));
    assert!(has(&tool, [3.0, 10.0]) && has(&tool, [-3.0, -10.0]), "{:?}", points(&tool));
    assert_eq!(values(&tool), [20.0], "only the typed side is held");
}

#[test]
fn round_shapes_and_slots_take_their_sizes() {
    let radius = |tool: &SketchTool| {
        tool.sketch.curves.iter().find_map(|c| match c.shape {
            Shape::Circle { radius, .. } => Some(radius),
            _ => None,
        })
    };
    let mut tool = drawing(Draw::Circle);
    click(&mut tool, [5.0, 5.0], ["", ""]);
    assert!(click(&mut tool, [6.0, 5.0], ["12", ""]));
    assert!((radius(&tool).unwrap() - 12.0).abs() < 1e-6);
    assert_eq!(values(&tool), [12.0]);

    let mut tool = drawing(Draw::TwoPointCircle);
    click(&mut tool, [0.0, 0.0], ["", ""]);
    assert!(click(&mut tool, [1.0, 0.0], ["30", ""]));
    assert!((radius(&tool).unwrap() - 15.0).abs() < 1e-6);
    assert_eq!(values(&tool), [30.0]);

    let mut tool = drawing(Draw::Arc);
    click(&mut tool, [0.0, 0.0], ["", ""]);
    assert!(click(&mut tool, [1.0, 0.0], ["10", "0"]));
    assert!(click(&mut tool, [1.0, 1.0], ["180", ""]));
    assert!(has(&tool, [10.0, 0.0]) && has(&tool, [-10.0, 0.0]), "{:?}", points(&tool));
    assert_eq!(values(&tool), [10.0]);

    let mut tool = drawing(Draw::Slot);
    click(&mut tool, [0.0, 0.0], ["", ""]);
    assert!(click(&mut tool, [1.0, 0.0], ["50", "0"]));
    assert!(click(&mut tool, [20.0, 1.0], ["10", ""]));
    assert!(has(&tool, [50.0, 0.0]) && has(&tool, [0.0, 5.0]), "{:?}", points(&tool));
    assert_eq!(values(&tool), [50.0, 5.0]);
}

#[test]
fn every_planned_size_reads_back_as_it_was_typed() {
    let at = |x: f64, y: f64| Click { at: [x, y], point: None };
    let clicks = [at(1.0, 2.0), at(21.0, 7.0), at(4.0, 30.0)];
    let drawn = Draw::DRAWING.into_iter().flatten().copied();
    let plans: Vec<_> =
        drawn.flat_map(|draw| (1..=3).filter_map(move |n| super::sizes::plan(draw, &clicks[..n]))).collect();
    assert!(plans.len() > 20);
    for plan in plans {
        let count = plan.sizes().len();
        let typed = [Some(12.5), (count == 2).then_some(40.0)];
        let read = plan.measure(plan.place([-8.0, 13.0], typed));
        for k in 0..count {
            assert!((read[k] - typed[k].unwrap()).abs() < 1e-6, "{plan:?} reads {read:?}");
        }
    }
}

#[test]
fn sizes_that_cannot_be_drawn_are_refused_and_the_gesture_goes_on() {
    let mut tool = drawing(Draw::Line);
    click(&mut tool, [0.0, 0.0], ["", ""]);
    for wrong in ["abc", "0", "+5"] {
        assert!(!click(&mut tool, [3.0, 4.0], [wrong, ""]), "{wrong} was taken");
        assert_eq!((tool.clicks.len(), tool.sketch.curves.len()), (1, 0));
    }
    // A slot wider than it is long is no slot; its length is kept for another width.
    let mut tool = drawing(Draw::OverallSlot);
    click(&mut tool, [0.0, 0.0], ["", ""]);
    assert!(click(&mut tool, [1.0, 0.0], ["10", "0"]));
    assert!(!click(&mut tool, [5.0, 1.0], ["40", ""]));
    assert_eq!(tool.clicks.len(), 2, "the slot's ends were dropped");
    assert!(click(&mut tool, [5.0, 1.0], ["4", ""]));
    assert!(!tool.sketch.curves.is_empty());
}

#[test]
fn sizes_take_units_and_sums_as_every_field_does() {
    let length = Size { label: "Length", angle: false };
    let unit = simple3d_core::unit::Unit::default();
    assert_eq!(parse("2cm", length, unit), Some(20.0));
    assert_eq!(parse("10/4", length, unit), Some(2.5));
    assert_eq!(parse("45", Size { label: "Angle", angle: true }, unit), Some(45.0));
}
