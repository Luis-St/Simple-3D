//! `tests/mesh`. The renderer comparisons of `mesh/smooth-shading/crease-split` are in
//! `render::tests::known_failures`, since they need the GPU test context.

use super::*;
use crate::gizmo::Mode;
use crate::render::Renderable;
use simple3d_core::keymap::Command;
use simple3d_core::mesh_data::MeshData;
use simple3d_geom::reassemble::Reassemble;
use std::time::{Duration, Instant};

/// A shape of `type_id` converted to a mesh, selected.
fn converted(app: &mut App, type_id: &str) -> NodeId {
    let root = app.scene.root();
    let id = add(app, type_id, root);
    app.reevaluate_for_test();
    app.select_only(id);
    app.convert_selection_to_mesh();
    app.reevaluate_for_test();
    assert!(app.scene.node(id).is_mesh(), "the {type_id} did not become a mesh");
    id
}

#[test]
#[ignore = "known failure: tests/mesh/brush/size-limits.md"]
fn size_limits() {
    let mut app = empty_app("brush-size-limits");
    let id = converted(&mut app, "sphere");
    app.mode = Mode::Brush;
    let (lo, hi) = bounds_of(&app, id);
    let reach = (hi - lo).length();

    for _ in 0..30 {
        app.run(Command::BrushSmaller);
    }
    let smallest = app.settings.last_brush.radius;
    assert!(smallest > 0.0, "the circle shrank to nothing");
    for _ in 0..30 {
        app.run(Command::BrushLarger);
    }
    for _ in 0..30 {
        app.run(Command::BrushLarger);
    }
    let largest = app.settings.last_brush.radius;
    assert!(largest <= reach, "the circle kept growing to a radius of {largest} mm over a mesh {reach:.1} mm across");
}

/// Open the reassemble tool on the selection with `plan`, and wait for its answer as the frame loop would.
fn reassemble_with(app: &mut App, plan: Reassemble) {
    if app.reassemble_tool.is_none() {
        app.run(Command::Reassemble);
    }
    app.reassemble_tool.as_mut().expect("the tool opened on the selection").plan = plan;
    wait_for_answer(app);
}

fn wait_for_answer(app: &mut App) {
    let deadline = Instant::now() + Duration::from_secs(300);
    loop {
        app.refresh_reassemble_tool();
        let tool = app.reassemble_tool.as_ref().expect("the tool is open");
        if tool.found.as_ref().is_some_and(|found| found.plan == tool.plan) && tool.job.is_none() {
            return;
        }
        assert!(Instant::now() < deadline, "the reassembly never finished");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// `count` separate 2 mm cubes in one mesh node, selected.
fn many_cubes(app: &mut App, count: usize) -> NodeId {
    let mut mesh = Mesh::new();
    for i in 0..count {
        let at = Vec3::new((i % 30) as f64 * 4.0, (i / 30) as f64 * 4.0, 1.0);
        mesh.append(&simple3d_geom::primitives::box_mesh(2.0, 2.0, 2.0).translated(at));
    }
    let root = app.scene.root();
    let id = app.scene.add_mesh("many600", MeshData::new(mesh), root, 0);
    app.select_only(id);
    app.reevaluate_for_test();
    id
}

#[test]
#[ignore = "known failure: tests/mesh/reassemble/many-bodies.md"]
fn many_bodies() {
    let mut app = empty_app("many-bodies");
    let id = many_cubes(&mut app, 600);
    reassemble_with(&mut app, Reassemble { max_objects: 50, ..Reassemble::default() });
    app.apply_reassemble();

    let made = app.scene.node(id).children.len();
    assert!(made <= 50, "{made} objects were made, more than the 50 asked for");
}

#[test]
#[ignore = "known failure: tests/mesh/reassemble/reassemble-objects.md"]
fn reassemble_objects() {
    // Two stacked touching boxes, a separate box and a separate cylinder.
    use simple3d_geom::primitives as gen;
    let mut app = empty_app("reassemble-objects");
    let mut mesh = gen::box_mesh(20.0, 20.0, 10.0).translated(Vec3::new(0.0, 0.0, 5.0));
    mesh.append(&gen::box_mesh(20.0, 20.0, 10.0).translated(Vec3::new(0.0, 0.0, 15.0)));
    mesh.append(&gen::box_mesh(10.0, 10.0, 10.0).translated(Vec3::new(40.0, 0.0, 5.0)));
    mesh.append(&gen::cylinder_mesh(10.0, 10.0, 20.0, 32).translated(Vec3::new(-40.0, 0.0, 10.0)));
    let root = app.scene.root();
    let id = app.scene.add_mesh("parts", MeshData::new(mesh), root, 0);
    app.select_only(id);
    app.reevaluate_for_test();
    reassemble_with(&mut app, Reassemble::default());

    // The viewport redraws when its image key changes: a settings change must redraw again once
    // its answer lands, or the outline shows the answer to the change before.
    let key = |app: &App| crate::panel_viewport::image_key(app, [900, 700], true);
    let plan = Reassemble { recognise: false, ..Reassemble::default() };
    app.reassemble_tool.as_mut().unwrap().plan = plan;
    let asked = key(&app);
    wait_for_answer(&mut app);
    let answered = key(&app);
    assert_ne!(
        asked, answered,
        "the viewport is not redrawn when the answer lands, so the outline lags one change behind"
    );
}

#[test]
#[ignore = "known failure: tests/mesh/smooth-shading/threshold-edge.md"]
fn threshold_edge() {
    let mut app = empty_app("threshold-edge");
    let root = app.scene.root();
    let id = add(&mut app, "cylinder", root);
    app.scene.get_mut(id).unwrap().segments = Some(12);
    app.reevaluate_for_test();
    app.select_only(id);
    app.convert_selection_to_mesh();
    app.reevaluate_for_test();
    assert_eq!(app.scene.node(id).mesh().unwrap().triangle_count(), 48, "this is not the 12 sided prism of the run");

    let drawn = Renderable::prepare_scene(&app.evaluated.mesh, &app.evaluated.ranges, &app.evaluated.smooth);
    let vertical = drawn
        .edges
        .iter()
        .filter(|[a, b]| {
            let (p, q) = (drawn.mesh.positions[*a as usize], drawn.mesh.positions[*b as usize]);
            (p.z - q.z).abs() > 19.0 && (p.x - q.x).abs() < 1e-6 && (p.y - q.y).abs() < 1e-6
        })
        .count();
    assert!(
        vertical == 0 || vertical == 12,
        "{vertical} of the 12 side corners are drawn as edges, so they are not all alike"
    );
}
