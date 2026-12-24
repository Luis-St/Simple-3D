//! What the search finds, and running it from the keyboard.

use super::*;
use crate::known_failures::{add, empty_app, harness_of, painted_texts, WINDOW};
use simple3d_core::keymap::Command;

fn first(app: &App, text: &str) -> String {
    let all = entries(app);
    matching(&all, text).first().map(|entry| entry.label.clone()).unwrap_or_default()
}

#[test]
fn everyday_words_find_the_tool_that_does_it() {
    let app = empty_app("search-words");
    for (text, wanted) in [
        ("fillet", Command::RoundEdges.label()),
        ("extrude", crate::gizmo::Mode::PushPull.label()),
        ("array", Command::Pattern.label()),
        ("drill", Command::HoleTool.label()),
        ("counterbore", Command::HoleTool.label()),
        ("subtract", "Difference"),
        ("cube", "Add: Box"),
        ("gear bevel", "Add: Bevel gear"),
        ("pipe", "Add: Tube"),
    ] {
        assert_eq!(first(&app, text), wanted, "searching for {text:?}");
    }
    assert!(matching(&entries(&app), "zzz").is_empty());
}

#[test]
fn everything_is_listed_once_and_nothing_that_is_only_held() {
    let app = empty_app("search-all");
    let all = entries(&app);
    for (i, entry) in all.iter().enumerate() {
        assert!(!all[i + 1..].iter().any(|other| other.action == entry.action), "{} is listed twice", entry.label);
    }
    let has = |command| all.iter().any(|entry| entry.action == Action::Run(command));
    assert!(has(Command::Quit) && has(Command::ToggleInterface), "a command without an icon is missing");
    assert!(!has(Command::SnapToGeometry) && !has(Command::CommandSearch));
}

#[test]
fn typing_and_enter_adds_the_shape() {
    let mut harness = harness_of(empty_app("search-enter"), WINDOW);
    harness.state_mut().run(Command::CommandSearch);
    harness.run_steps(2);
    harness.input_mut().events.push(egui::Event::Text("sphere".into()));
    harness.run_steps(2);
    assert_eq!(harness.state().command_search.as_ref().unwrap().text, "sphere", "the field has no focus");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    let app = harness.state();
    assert!(app.command_search.is_none(), "it stayed open");
    let shape = app.scene.node(app.scene.root()).children[0];
    assert_eq!(app.scene.node(shape).spec().map(|spec| spec.type_id), Some("sphere"));
}

#[test]
fn the_arrows_choose_and_escape_closes_only_the_search() {
    let mut app = empty_app("search-escape");
    let root = app.scene.root();
    add(&mut app, "box", root);
    let mut harness = harness_of(app, WINDOW);
    harness.state_mut().run(Command::HoleTool);
    harness.state_mut().run(Command::CommandSearch);
    harness.run_steps(2);
    harness.key_press(egui::Key::ArrowDown);
    harness.step();
    assert_eq!(harness.state().command_search.as_ref().unwrap().chosen, 1);
    harness.key_press(egui::Key::Escape);
    harness.step();
    assert!(harness.state().command_search.is_none(), "Escape did not close it");
    assert!(harness.state().hole_tool.is_some(), "Escape reached the tool under it");
}

#[test]
fn what_cannot_run_now_says_so_and_leaves_the_search_open() {
    let mut harness = harness_of(empty_app("search-disabled"), WINDOW);
    harness.state_mut().run(Command::CommandSearch);
    harness.run_steps(2);
    harness.input_mut().events.push(egui::Event::Text("duplicate".into()));
    harness.run_steps(2);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert!(harness.state().command_search.is_some());
    assert!(painted_texts(&harness).iter().any(|text| text == "not with this selection"));
}
