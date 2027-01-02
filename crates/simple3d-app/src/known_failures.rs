//! The visual test cases that failed in the run recorded in `tests/RESULTS.md`, as code.
//!
//! Each test is named after its case in `tests/` and asserts that case's expected result. They
//! were `#[ignore]`d while the failures stood, since the release workflow runs `cargo test
//! --workspace`; all of them pass now and run with the rest. A new confirmed failure gets an
//! ignored test here again, run with `cargo test -p simple3d-app known_failures -- --ignored`.
//!
//! A case that needs private state of another module has its test there, in a module also named
//! `known_failures`, so the filter above still finds every one of them: the sketch cases and the
//! origin planes in `sketch_tool::known_failures`, the clipboard between windows in
//! `shell::tests::known_failures`, and what the renderer draws in `render::tests::known_failures`.

mod booleans;
mod editing;
mod files;
mod files_import;
mod keymap;
mod manipulation;
mod mesh;
mod primitives;
mod structure;
mod structure_outliner;
mod tools;
mod tools_more;
mod viewport;
mod window;

use crate::app::App;
use egui_kittest::kittest::{By, Queryable};
use egui_kittest::Harness;
use simple3d_core::primitive::{ParamValue, ParamsExt};
use simple3d_core::scene::{Colour, NodeId};
use simple3d_geom::{Mesh, Vec3};
use std::collections::BTreeMap;

/// A blue and a red no preset can be confused with, for the colour cases.
pub(crate) const BLUE: Colour = Colour([0x2E, 0x7D, 0xD2]);
pub(crate) const RED: Colour = Colour([0xD0, 0x20, 0x20]);

/// An empty application on its own config directory, as a new, empty project starts.
pub(crate) fn empty_app(tag: &str) -> App {
    let dir = crate::app::tests::temp_config_dir(&format!("known-{tag}"));
    let mut app = App::with_config_dir(&egui::Context::default(), None, dir);
    // The cases were written for the whole window; the simple one has tests of its own.
    app.settings.interface = simple3d_core::config::Interface::Advanced;
    app.viewport_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0));
    app.reevaluate_for_test();
    app
}

/// `app` in a harness drawing one real frame per step at the run's window size, with shortcuts
/// read before the panels as in the running window.
pub(crate) fn harness_of(mut app: App, size: egui::Vec2) -> Harness<'static, App> {
    app.reevaluate_for_test();
    app.frame_all();
    app.history.clear();
    let mut themed = false;
    let mut harness =
        Harness::builder().with_accessibility_check(false).with_size(size).with_step_dt(0.25).build_ui_state(
            move |ui, app: &mut App| {
                let ctx = &ui.ctx().clone();
                if !themed {
                    crate::theme::apply(ctx);
                    themed = true;
                }
                app.handle_shortcuts(ctx);
                crate::gestures::whole_window(ui, |root| app.ui(root));
            },
            app,
        );
    harness.step();
    harness.step();
    harness
}

/// The window size of the visual run.
pub(crate) const WINDOW: egui::Vec2 = egui::vec2(1400.0, 880.0);

/// Add a primitive of `type_id` as the last child of `parent`.
pub(crate) fn add(app: &mut App, type_id: &str, parent: NodeId) -> NodeId {
    let index = app.scene.node(parent).children.len();
    app.scene.add_primitive(type_id, parent, index).expect("the primitive is in the registry")
}

/// Set a length parameter of a primitive.
pub(crate) fn set_length(app: &mut App, id: NodeId, key: &str, value: f64) {
    app.scene.get_mut(id).unwrap().set_param(key, ParamValue::Length(value));
}

/// A plate of `width` x `depth` x `thickness` mm.
pub(crate) fn plate(app: &mut App, parent: NodeId, width: f64, depth: f64, thickness: f64) -> NodeId {
    let id = add(app, "plate", parent);
    set_length(app, id, "width", width);
    set_length(app, id, "depth", depth);
    set_length(app, id, "thickness", thickness);
    id
}

/// A cylinder of `diameter` and `height` mm.
pub(crate) fn cylinder(app: &mut App, parent: NodeId, diameter: f64, height: f64) -> NodeId {
    let id = add(app, "cylinder", parent);
    set_length(app, id, "diameter_x", diameter);
    set_length(app, id, "diameter_y", diameter);
    set_length(app, id, "height", height);
    id
}

/// How many triangles of `mesh` carry each colour, `None` for unpainted.
pub(crate) fn colours(mesh: &Mesh) -> BTreeMap<Option<[u8; 3]>, usize> {
    let mut counts = BTreeMap::new();
    for triangle in 0..mesh.triangle_count() {
        *counts.entry(Colour::from_tag(mesh.tag(triangle)).map(|c| c.0)).or_insert(0) += 1;
    }
    counts
}

/// The world bounds of a node's evaluated solid.
pub(crate) fn bounds_of(app: &App, id: NodeId) -> (Vec3, Vec3) {
    app.body_mesh(id).and_then(|mesh| mesh.bounds()).expect("the node has a solid")
}

/// The centre of a node's evaluated solid.
pub(crate) fn centre_of(app: &App, id: NodeId) -> Vec3 {
    let (lo, hi) = bounds_of(app, id);
    (lo + hi) * 0.5
}

/// Whether any widget drawn in the last frame shows a text containing `text`, ignoring case.
pub(crate) fn shows(harness: &Harness<'_, App>, text: &str) -> bool {
    let wanted = text.to_lowercase();
    let by = By::new().include_labels().predicate(move |node| {
        // Buttons carry their text as the label, plain labels as the value.
        [node.label(), node.value()].into_iter().flatten().any(|text| text.to_lowercase().contains(&wanted))
    });
    harness.query_all(by).next().is_some()
}

/// Whether one widget drawn in the last frame shows a text containing every one of `texts`.
pub(crate) fn shows_all(harness: &Harness<'_, App>, texts: &[&str]) -> bool {
    let wanted: Vec<String> = texts.iter().map(|text| text.to_lowercase()).collect();
    let by = By::new().include_labels().predicate(move |node| {
        [node.label(), node.value()]
            .into_iter()
            .flatten()
            .any(|text| wanted.iter().all(|w| text.to_lowercase().contains(w)))
    });
    harness.query_all(by).next().is_some()
}

/// The combo box drawn on the row of the label `row`, which egui leaves without a label of its own.
pub(crate) fn combo_beside<'h>(harness: &'h Harness<'_, App>, row: &str) -> egui_kittest::Node<'h> {
    let y = harness.get_by_value(row).rect().center().y;
    harness
        .get_all_by_role(egui::accesskit::Role::ComboBox)
        .min_by(|a, b| (a.rect().center().y - y).abs().total_cmp(&(b.rect().center().y - y).abs()))
        .unwrap_or_else(|| panic!("there is no combo box beside {row:?}"))
}

/// A length parameter of a primitive.
pub(crate) fn length_of(app: &App, id: NodeId, key: &str) -> f64 {
    app.scene.node(id).params().expect("the node is a primitive").num(key)
}

/// Every text the last frame showed in widgets, buttons and labels alike.
pub(crate) fn texts(harness: &Harness<'_, App>) -> Vec<String> {
    let found = std::cell::RefCell::new(Vec::new());
    let by = By::new().include_labels().predicate(|node| {
        found.borrow_mut().extend([node.label(), node.value()].into_iter().flatten());
        false
    });
    let _ = harness.query_all(by).count();
    found.into_inner()
}

/// Every text the last frame painted straight into a layer, as the viewport's overlays do.
pub(crate) fn painted_texts(harness: &Harness<'_, App>) -> Vec<String> {
    fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => out.push(text.galley.text().to_string()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &harness.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// Where the in-place popup of the tool with `key` was drawn in the last frame.
pub(crate) fn popup_rect(harness: &Harness<'_, App>, key: &str) -> Option<egui::Rect> {
    harness.ctx.memory(|memory| memory.area_rect(egui::Id::unique(("in-place-popup", key))))
}
