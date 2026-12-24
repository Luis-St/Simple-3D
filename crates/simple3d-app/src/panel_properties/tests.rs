mod fields;
mod panels;

use super::edit::*;
use super::point::*;
use super::primitive::*;
use super::scrub::*;
use super::selection::*;
use crate::app::App;
use simple3d_core::primitive;
use simple3d_core::primitive::ParamValue;
use simple3d_core::primitive::ParamsExt;
use simple3d_core::scene::NodeId;
use simple3d_core::scene::Scene;

/// An `App` on a headless context with a throwaway config directory.
fn headless_app() -> App {
    let dir = crate::app::tests::temp_config_dir("props");
    let mut app = App::with_config_dir(&egui::Context::default(), None, dir);
    app.settings.interface = simple3d_core::config::Interface::Advanced;
    app
}

fn two_plates(app: &mut App) -> (NodeId, NodeId) {
    let root = app.scene.root();
    let a = app.scene.add_primitive("plate", root, 0).unwrap();
    let b = app.scene.add_primitive("plate", root, 1).unwrap();
    set_param(app, a, "width", ParamValue::Length(40.0));
    set_param(app, b, "width", ParamValue::Length(60.0));
    app.selection = vec![a, b];
    (a, b)
}

fn width_of(app: &App, id: NodeId) -> f64 {
    app.scene.node(id).params().unwrap().num("width")
}

fn width_spec() -> &'static primitive::ParamSpec {
    primitive::lookup("plate").unwrap().params.iter().find(|p| p.key == "width").unwrap()
}

/// `is_locked`'s rule on a bare scene, testable without an `App`.
fn locked_in(scene: &Scene, id: NodeId, group: u8) -> bool {
    let spec = scene.node(id).spec().unwrap();
    let params = scene.node(id).params().unwrap();
    let keys: Vec<&str> = spec.params.iter().filter(|p| p.lock_group == group).map(|p| p.key).collect();
    let (first, rest) = keys.split_first().unwrap();
    let reference = params.num(first);
    rest.iter().all(|k| (params.num(k) - reference).abs() < 1e-9)
}
