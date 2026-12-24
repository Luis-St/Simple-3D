//! The simple interface: its one row, what it leaves out, and the start card.

use super::*;
use crate::known_failures::painted_texts;
use egui_kittest::Harness;

fn simple(mut app: App) -> Harness<'static, App> {
    app.settings.interface = Interface::Simple;
    harness_of(app, WINDOW)
}

#[test]
fn the_row_follows_the_selection() {
    let mut harness = simple(two_boxes("simple-row"));
    assert!(harness.query_by_label("SELECTED OBJECTS").is_some());
    assert!(harness.query_by_label("Union").is_some());
    let shape = harness.get_by_label("Box").rect();

    let first = harness.state().selection[0];
    harness.state_mut().select_only(first);
    harness.run_steps(2);
    assert!(harness.query_by_label("SELECTED OBJECT").is_some());
    assert!(harness.query_by_label("Union").is_none(), "one object has nothing to combine with");
    assert!(harness.query_by_label(Command::Mirror.label()).is_some());

    harness.state_mut().clear_selection();
    harness.run_steps(2);
    assert!(harness.query_by_label("SELECTED OBJECT").is_none());
    assert!(harness.query_by_label(Command::HoleTool.label()).is_some(), "the model still has faces");
    assert_eq!(harness.get_by_label("Box").rect(), shape, "the shapes moved with the selection");
}

#[test]
fn the_row_fits_the_window_without_scrolling() {
    let mut harness = simple(two_boxes("simple-width"));
    for selected in [2, 1, 0] {
        harness.state_mut().selection.truncate(selected);
        harness.run_steps(2);
        assert!(harness.query_by_label("Scroll right").is_none(), "{selected} selected: the row is too long");
    }
}

#[test]
fn every_tool_is_still_under_more() {
    let app = two_boxes("simple-more");
    let ribbon = Ribbon::new(&app);
    fn actions(items: &[Item], out: &mut Vec<Action>) {
        for item in items {
            match item {
                Item::Pick(pick) => out.push(pick.action),
                Item::Menu(_, items) => actions(items, out),
                _ => {}
            }
        }
    }
    let mut found = Vec::new();
    let groups = crate::toolbar::simple::groups(&ribbon);
    actions(&groups.last().unwrap().tools[0].items, &mut found);
    for tab in Tab::ALL {
        for tool in groups_of(&ribbon, tab).into_iter().flat_map(|group| group.tools) {
            if let Some(action) = tool.action {
                assert!(found.contains(&action), "{} is out of reach", tool.label);
            }
        }
    }
}

#[test]
fn the_shapes_are_in_one_place_and_the_rare_settings_are_folded() {
    let mut harness = simple(empty_app("simple-panels"));
    let shown = painted_texts(&harness);
    assert!(
        !shown.iter().any(|text| text.replace('\u{2009}', "") == "PRIMITIVES" || text == "Axis style"),
        "{shown:?}"
    );
    assert!(shown.iter().any(|text| text == "Add at"), "where shapes land is hidden: {shown:?}");
    harness.state_mut().run(Command::ToggleInterface);
    harness.run_steps(2);
    assert_eq!(harness.state().settings.interface, Interface::Advanced);
    let shown = painted_texts(&harness);
    assert!(shown.iter().any(|text| text == "Axis style"), "{shown:?}");
    assert!(harness.query_by_label("MESH").is_some(), "the tabs did not come back");
}

#[test]
fn the_switch_is_a_click_away_in_both() {
    let mut harness = simple(empty_app("simple-switch"));
    let places = |harness: &Harness<'static, App>| {
        ["Simple", "Advanced", "Search commands"].map(|name| harness.get_by_label(name).rect())
    };
    let before = places(&harness);
    for interface in [Interface::Advanced, Interface::Simple] {
        harness.get_by_label(interface.label()).click();
        harness.run_steps(2);
        assert_eq!(harness.state().settings.interface, interface);
        assert_eq!(places(&harness), before, "the controls moved with the switch");
        for name in [interface.label(), "Search commands"] {
            let size = harness.get_by_label(name).rect().size();
            assert!(size.y >= 28.0 && size.x >= 100.0, "{name} is only {size:?}");
        }
    }
}

#[test]
fn switching_moves_neither_the_tools_nor_the_viewport() {
    let mut harness = simple(empty_app("simple-height"));
    assert!(harness.query_by_label("SIMPLE").is_some(), "its one tab is missing");
    let tools = harness.get_by_label("Move").rect();
    let viewport = harness.state().viewport_rect;
    harness.state_mut().run(Command::ToggleInterface);
    harness.run_steps(2);
    assert!(harness.query_by_label("SIMPLE").is_none());
    assert_eq!(harness.get_by_label("Move").rect(), tools);
    assert_eq!(harness.state().viewport_rect, viewport);
}

#[test]
fn the_start_card_begins_a_model_and_goes() {
    let mut harness = simple(empty_app("simple-start"));
    harness.get_by_label("Start with a box").click();
    harness.run_steps(2);
    let app = harness.state();
    assert_eq!(app.scene.node(app.scene.root()).children.len(), 1);
    assert!(harness.query_by_label("Start with a box").is_none(), "the card stayed over the model");
}

#[test]
fn the_example_is_a_sound_solid_and_one_undo_step() {
    let mut app = empty_app("simple-example");
    app.load_example();
    app.reevaluate_for_test();
    assert!(app.evaluated.errors.is_empty(), "{:?}", app.evaluated.errors);
    let solid = 60.0 * 40.0 * 5.0 + 60.0 * 5.0 * 35.0;
    let volume = app.evaluated.mesh.signed_volume();
    assert!(volume < solid - 300.0 && volume > solid * 0.9, "the holes do not cut: {volume} of {solid}");
    app.undo();
    assert!(app.scene.node(app.scene.root()).children.is_empty());
}

#[test]
fn an_empty_view_sends_the_start_card_away_until_the_next_document() {
    let mut harness = simple(empty_app("simple-empty-view"));
    harness.get_by_label("Start with an empty view").click();
    harness.run_steps(2);
    assert!(harness.query_by_label("Start with a box").is_none(), "the card stayed");
    let app = harness.state();
    assert!(app.scene.node(app.scene.root()).children.is_empty() && !app.unsaved(), "it changed the project");
    harness.state_mut().run(Command::New);
    harness.run_steps(2);
    assert!(harness.query_by_label("Start with a box").is_some(), "a new document does not offer it");
}
