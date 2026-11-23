//! `tests/tools`: round and bevel, the section view and workplanes.

use super::*;
use crate::gestures::{press, release};
use crate::round_tool::pick::Pick;
use simple3d_core::keymap::Command;
use simple3d_core::scene::SectionKeep;

/// A harness on one shape of `type_id` with the round tool open on it.
fn rounding(tag: &str, type_id: &str) -> (Harness<'static, App>, NodeId) {
    let mut app = empty_app(tag);
    let root = app.scene.root();
    let id = add(&mut app, type_id, root);
    app.select_only(id);
    let mut harness = harness_of(app, WINDOW);
    harness.state_mut().run(Command::RoundEdges);
    harness.step();
    (harness, id)
}

/// The leftmost of `candidates` on screen where the round tool would pick what `wanted` accepts,
/// leftmost since the tool's popup covers the viewport's top right.
fn pick_point(harness: &Harness<'_, App>, candidates: &[Vec3], wanted: impl Fn(&Pick) -> bool) -> egui::Pos2 {
    let app = harness.state();
    let view = app.current_view();
    candidates
        .iter()
        .filter_map(|&p| view.project(p).map(|(s, _)| s))
        .filter(|&s| app.round_pick_at(&view, s).is_some_and(|pick| wanted(&pick)))
        .min_by(|a, b| a.x.total_cmp(&b.x))
        .expect("nothing of the kind is in sight")
}

fn click(harness: &mut Harness<'_, App>, at: egui::Pos2) {
    press(harness, at);
    release(harness, at);
    harness.step();
}

#[test]
#[ignore = "known failure: tests/tools/round-bevel/round-corner.md"]
fn round_corner() {
    let (mut harness, _) = rounding("round-corner", "box");
    let before = harness.state().evaluated.mesh.signed_volume();
    let (lo, hi) = harness.state().evaluated.bounds.unwrap();
    let corners: Vec<Vec3> = (0..8)
        .map(|i| Vec3::new([lo.x, hi.x][i & 1], [lo.y, hi.y][(i >> 1) & 1], [lo.z, hi.z][(i >> 2) & 1]))
        .collect();
    let at = pick_point(&harness, &corners, |pick| matches!(pick, Pick::Corner(_)));
    click(&mut harness, at);
    let app = harness.state_mut();
    let tool = app.round_tool.as_mut().expect("the tool is open");
    tool.blend_corners = true;
    let radius = tool.radius;
    app.apply_round_tool();
    app.reevaluate_for_test();

    // Three 20 mm edges rounded to r 2 take (1 - pi/4) r^2 each per millimetre: about 51 mm3.
    let removed = before - harness.state().evaluated.mesh.signed_volume();
    let three_edges = 3.0 * 20.0 * (1.0 - std::f64::consts::FRAC_PI_4) * radius * radius;
    assert!(
        removed > 0.6 * three_edges,
        "only {removed:.1} mm3 came off, so the three edges at the corner were not rounded (about {three_edges:.0} mm3)"
    );
}

#[test]
#[ignore = "known failure: tests/tools/round-bevel/round-curved-edge.md"]
fn round_curved_edge() {
    let (mut harness, _) = rounding("round-curved-edge", "cylinder");
    let (lo, hi) = harness.state().evaluated.bounds.unwrap();
    let (centre, r) = ((lo + hi) * 0.5, (hi.x - lo.x) / 2.0);
    let rim: Vec<Vec3> = (0..64)
        .map(|k| {
            let a = k as f64 / 64.0 * std::f64::consts::TAU;
            Vec3::new(centre.x + r * a.cos(), centre.y + r * a.sin(), hi.z)
        })
        .collect();
    let at = pick_point(&harness, &rim, |pick| matches!(pick, Pick::Edge(_)));
    click(&mut harness, at);

    let tool = harness.state().round_tool.as_ref().expect("the tool is open");
    let picked: f64 = tool.edges.iter().map(|edge| (edge.b - edge.a).length()).sum();
    let around = std::f64::consts::TAU * r;
    assert!(
        picked > 0.95 * around,
        "a click on the rim picked {picked:.1} mm of its {around:.1} mm, not the whole rim"
    );
}

#[test]
#[ignore = "known failure: tests/tools/section-view/plane-outside-model.md"]
fn plane_outside_model() {
    let mut app = empty_app("plane-outside-model");
    let root = app.scene.root();
    add(&mut app, "box", root);
    app.reevaluate_for_test();
    app.scene_renderable =
        crate::render::Renderable::prepare_scene(&app.evaluated.mesh, &app.evaluated.ranges, &app.evaluated.smooth);
    let section = app.section_mut();
    section.enabled = true;
    section.axis = 2;
    section.offset = 100.0;
    let forward = app.current_view().forward();
    let middle = centre_of(&app, app.scene.node(root).children[0]);

    app.section_mut().keep = SectionKeep::Below;
    let below = crate::section_tool::cut(&mut app, forward);
    assert!(below.iter().all(|plane| plane.keeps(middle)), "Below does not keep the whole box");

    app.section_mut().keep = SectionKeep::Above;
    let above = crate::section_tool::cut(&mut app, forward);
    assert!(
        above.iter().any(|plane| !plane.keeps(middle)),
        "Above keeps the whole box with the plane far above it, instead of removing it"
    );
}

/// A workplane made with the tool's defaults, the active one.
fn active_workplane(app: &mut App) -> u64 {
    let id = app.scene.settings.add_workplane(crate::workplane_tool::WorkplaneTool::new("Workplane".into(), 5.0).plane);
    app.scene.settings.active_workplane = Some(id);
    id
}

#[test]
#[ignore = "known failure: tests/tools/workplanes/back-to-ground.md"]
fn back_to_ground() {
    let mut app = empty_app("back-to-ground");
    let id = active_workplane(&mut app);
    app.delete_workplane(id);
    assert!(app.workplane().is_none(), "the workplane is still active");
    let said = app.status_text().to_lowercase();
    assert!(said.contains("ground"), "the status does not say work is on the scene's ground now: {said:?}");
}

#[test]
#[ignore = "known failure: tests/tools/workplanes/workplane-on-curved-face.md"]
fn workplane_on_curved_face() {
    let mut app = empty_app("workplane-on-curved-face");
    let root = app.scene.root();
    add(&mut app, "sphere", root);
    let mut harness = harness_of(app, WINDOW);
    harness.state_mut().run(Command::AddWorkplane);
    harness.step();
    let app = harness.state();
    let (lo, hi) = app.evaluated.bounds.unwrap();
    let at = app.current_view().project((lo + hi) * 0.5).unwrap().0;
    click(&mut harness, at);
    harness.step();

    let app = harness.state();
    let placed = app.workplane_tool.as_ref().is_some_and(|tool| tool.preview().is_some());
    let said = app.status_text().to_lowercase();
    let hinted =
        said.contains("curved") || said.contains("tangent") || shows(&harness, "tangent") || shows(&harness, "curved");
    assert!(!placed || hinted, "a workplane was put on the curved sphere without a hint (status {said:?})");
}
