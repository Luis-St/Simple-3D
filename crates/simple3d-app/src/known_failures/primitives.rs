//! `tests/primitives`: adding shapes, where they land and their sizes.

use super::*;
use crate::gestures::{key, modifiers, press, release, text};
use crate::panel_properties::grip_id;
use simple3d_core::config::Placement;
use simple3d_core::keymap::Chord;
use simple3d_core::scene::GroupOp;

/// Whether a shape stands on the ground plane: its bottom at Z 0.
fn assert_stands_on_ground(app: &App, id: NodeId) {
    let (lo, _) = bounds_of(app, id);
    assert!(lo.z.abs() < 1e-6, "the shape does not stand on the ground plane: its bottom is at Z {}", lo.z);
}

/// Click into the field with grip `grip`, type `what` over its value and press Enter.
fn type_into(harness: &mut Harness<'_, App>, grip: &str, what: &str, enter: bool) {
    let at = crate::gestures::rect_of(harness, grip_id(grip)).center();
    press(harness, at);
    release(harness, at);
    harness.step();
    text(harness, what);
    if enter {
        key(harness, egui::Key::Enter);
    }
    harness.step();
}

#[test]
#[ignore = "known failure: tests/primitives/adding/add-from-palette-tile.md"]
fn add_from_palette_tile() {
    let mut app = empty_app("add-from-palette-tile");
    app.settings.placement = Placement::Origin;
    app.add_primitive("box", false);
    let id = app.primary().expect("the box was added and selected");
    app.reevaluate_for_test();
    let centre = centre_of(&app, id);
    assert!(centre.x.abs() < 1e-6 && centre.y.abs() < 1e-6, "the box is not centred on the origin: {centre:?}");
    assert_stands_on_ground(&app, id);
}

#[test]
#[ignore = "known failure: tests/primitives/placement/add-at-origin.md"]
fn add_at_origin() {
    let mut app = empty_app("add-at-origin");
    app.settings.placement = Placement::Origin;
    assert!(crate::app::insertion_hint(&app).contains("origin"), "the palette does not say shapes land at the origin");
    app.add_node(Some("box"), GroupOp::Union);
    let id = app.primary().unwrap();
    app.reevaluate_for_test();
    assert_stands_on_ground(&app, id);
}

#[test]
#[ignore = "known failure: tests/primitives/basic-shapes/box-exact-dimensions.md"]
fn box_exact_dimensions() {
    let mut app = empty_app("box-exact-dimensions");
    app.add_node(Some("box"), GroupOp::Union);
    let id = app.primary().unwrap();
    let mut harness = harness_of(app, WINDOW);
    type_into(&mut harness, "Width (X)", "40", true);
    type_into(&mut harness, "Depth (Y)", "25", true);
    type_into(&mut harness, "Height (Z)", "10", true);
    harness.state_mut().reevaluate_for_test();

    let app = harness.state();
    let (lo, hi) = bounds_of(app, id);
    assert!((hi - lo - Vec3::new(40.0, 25.0, 10.0)).length() < 1e-6, "the box is {:?}, not 40 x 25 x 10", hi - lo);
    assert_stands_on_ground(app, id);
}

#[test]
#[ignore = "known failure: tests/primitives/basic-shapes/zero-and-negative-size.md"]
fn zero_and_negative_size() {
    // "Never flat": the smallest width is taken as a hundredth of a millimetre, a tenth of what
    // the finest printer can lay down; the run found 0.001 mm, drawn as a flat sheet.
    let mut app = empty_app("zero-and-negative-size");
    app.add_node(Some("box"), GroupOp::Union);
    let id = app.primary().unwrap();
    let mut harness = harness_of(app, WINDOW);
    for typed in ["0", "-5"] {
        type_into(&mut harness, "Width (X)", typed, true);
        let width = length_of(harness.state(), id, "width");
        assert!(width >= 0.01, "typing {typed} left a width of {width} mm, a flat box");
    }
}

#[test]
#[ignore = "known failure: tests/primitives/add-with-settings/open-from-tile-menu.md"]
fn open_from_tile_menu() {
    let mut harness = harness_of(empty_app("open-from-tile-menu"), WINDOW);
    harness.state_mut().open_add_popup("box");
    harness.step();
    harness.step();
    let id = harness.state().adding().expect("the popup did not open");
    let root = harness.state().scene.root();
    assert!(harness.ctx.read_response(crate::panel_outliner::row_id(root)).is_some(), "the outliner is not drawn");
    assert!(
        harness.ctx.read_response(crate::panel_outliner::row_id(id)).is_none(),
        "the outliner already shows a row for the box although nothing has been added yet"
    );
    assert!(!harness.state().unsaved(), "the document is marked as changed although nothing has been added yet");
}

#[test]
#[ignore = "known failure: tests/primitives/add-with-settings/cancel-by-deselect.md"]
fn cancel_by_deselect() {
    let mut app = empty_app("cancel-by-deselect");
    let root = app.scene.root();
    let existing = add(&mut app, "box", root);
    let mut harness = harness_of(app, WINDOW);
    harness.state_mut().open_add_popup("cylinder");
    harness.step();
    let template = harness.state().adding().expect("the popup did not open");

    // An empty spot of the outliner: well below its last row.
    let last = harness.ctx.read_response(crate::panel_outliner::row_id(existing)).expect("the box has a row").rect;
    let empty = last.left_bottom() + egui::vec2(20.0, 120.0);
    press(&mut harness, empty);
    release(&mut harness, empty);
    harness.step();

    let app = harness.state();
    assert!(app.add_popup.is_none(), "deselecting the template did not close the popup");
    assert!(!app.scene.contains(template), "the template was added to the document");
}

#[test]
#[ignore = "known failure: tests/primitives/add-with-settings/edit-and-add.md"]
fn edit_and_add() {
    let mut harness = harness_of(empty_app("edit-and-add"), WINDOW);
    harness.state_mut().open_add_popup("box");
    harness.step();
    let id = harness.state().adding().expect("the popup did not open");

    // Typed, not yet committed: the template follows at once.
    type_into(&mut harness, "add:Width (X)", "40", false);
    assert_eq!(
        length_of(harness.state(), id, "width"),
        40.0,
        "the template does not follow the value while it is typed"
    );
    key(&mut harness, egui::Key::Enter);
    type_into(&mut harness, "add:Height (Z)", "5", true);
    type_into(&mut harness, "add:Position (mm):2", "10", true);
    harness.state_mut().confirm_add_popup();
    harness.state_mut().reevaluate_for_test();

    let (lo, hi) = bounds_of(harness.state(), id);
    assert!((hi - lo - Vec3::new(40.0, 20.0, 5.0)).length() < 1e-6, "the box is {:?}", hi - lo);
    assert!((lo.z - 10.0).abs() < 1e-6, "the box does not float 10 mm above the ground: its bottom is at {}", lo.z);
}

#[test]
#[ignore = "known failure: tests/primitives/adding/primitive-shortcut.md"]
fn primitive_shortcut() {
    let mut app = empty_app("primitive-shortcut");
    app.keymap.set_primitive("cylinder", Chord::shift("Y"), true).unwrap();
    let mut harness = harness_of(app, WINDOW);
    let centre = harness.state().viewport_rect.center();
    crate::gestures::move_to(&mut harness, centre);
    modifiers(&mut harness, egui::Modifiers::SHIFT);
    crate::gestures::hold_key(&mut harness, egui::Key::Y, true);
    crate::gestures::hold_key(&mut harness, egui::Key::Y, false);
    modifiers(&mut harness, egui::Modifiers::NONE);
    harness.step();

    let app = harness.state();
    assert!(app.add_popup.is_none(), "Shift+Y opened the Add with settings popup instead of adding a cylinder");
    let cylinders = app
        .scene
        .depth_first()
        .into_iter()
        .filter(|&n| app.scene.node(n).spec().is_some_and(|s| s.type_id == "cylinder"))
        .count();
    assert_eq!(cylinders, 1, "the shortcut did not add a cylinder");
}

#[test]
#[ignore = "known failure: tests/primitives/placement/surface-snap-centre-corner.md"]
fn surface_snap_centre_corner() {
    let mut app = empty_app("surface-snap-centre-corner");
    let root = app.scene.root();
    let base = plate(&mut app, root, 60.0, 60.0, 4.0);
    app.reevaluate_for_test();
    let (plate_lo, plate_hi) = bounds_of(&app, base);
    app.settings.placement = Placement::OnSurface;
    app.add_node(Some("box"), GroupOp::Union);
    let new = app.primary().unwrap();
    assert_eq!(app.placing.as_ref().map(|p| p.id), Some(new), "the new box does not follow the pointer");

    // Straight down on the plate, Ctrl held, the pointer on its +X +Y corner.
    app.scene.camera.yaw = 0.0;
    app.scene.camera.pitch = 89.0;
    app.scene.camera.target = Vec3::ZERO;
    let view =
        crate::view::View::new(app.scene.camera, egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0)));
    app.snap_requested = true;
    let corner = view.project(Vec3::new(plate_hi.x, plate_hi.y, plate_hi.z)).unwrap().0;
    app.follow_pointer(&view, corner, false);
    assert!(app.snap_indicator.is_some(), "no snap mark is shown at the corner");
    app.finish_placing();
    app.reevaluate_for_test();

    let (lo, hi) = bounds_of(&app, new);
    assert!(
        (lo.z - plate_hi.z).abs() < 1e-6,
        "the box does not sit on the top face: bottom at {} for a top at {}",
        lo.z,
        plate_hi.z
    );
    assert!(
        (hi.x - plate_hi.x).abs() < 1e-6 && (hi.y - plate_hi.y).abs() < 1e-6,
        "the box is not flush with both edges of the corner: it spans {lo:?}..{hi:?} on a plate {plate_lo:?}..{plate_hi:?}"
    );
}
