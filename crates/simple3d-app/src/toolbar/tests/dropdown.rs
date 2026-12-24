//! The dropdowns under the icons, and the presets in them.

use super::*;
use crate::arrange_tool::Arrange;
use crate::mirror_tool::MirrorBy;
use simple3d_core::primitive::ParamsExt;
use simple3d_core::scene::RoundKind;

/// The lists of every tool with presets, by name.
fn lists(app: &App) -> Vec<(&'static str, Vec<Pick>)> {
    use crate::toolbar::preset_lists as lists;
    let picks = |items: Vec<Item>| {
        items.into_iter().filter_map(|item| if let Item::Pick(pick) = item { Some(pick) } else { None }).collect()
    };
    vec![
        ("round", lists::round(app)),
        ("revolve", lists::revolve()),
        ("split", lists::split(app)),
        ("cut", lists::cut(app)),
        ("hole", lists::hole(app)),
        ("arrange", lists::arrange()),
        ("mirror", lists::mirror()),
        ("workplane", lists::workplane(app)),
        ("section", lists::section()),
        ("simplify", lists::simplify()),
        ("shape", lists::shape()),
        ("reassemble", lists::reassemble()),
        ("export", lists::export()),
        ("brush", picks(lists::brush(app))),
        ("pattern", picks(lists::pattern())),
    ]
}

#[test]
fn every_list_starts_with_its_default_and_repeats_nothing() {
    for (tool, picks) in lists(&empty_app("toolbar-lists")) {
        assert_eq!(picks[0].label, "Default", "{tool} does not start with its default");
        for (i, a) in picks.iter().enumerate() {
            for b in &picks[i + 1..] {
                assert_ne!(a.label, b.label, "{tool} names two entries alike");
                assert_ne!(a.action, b.action, "{tool}: {} and {} do the same", a.label, b.label);
            }
        }
    }
}

#[test]
fn the_chevron_lists_a_shapes_presets_and_adds_the_one_picked() {
    let mut harness = harness_of(empty_app("toolbar-shape-preset"), WINDOW);
    assert!(harness.query_by_label_contains("Large cube").is_none(), "the dropdown is open unasked");
    harness.get_by_label("Box options").click();
    harness.run_steps(3);
    let default = harness.get_by_label_contains("Default").rect();
    let large = harness.get_by_label_contains("Large cube").rect();
    assert!(default.top() < large.top(), "the default is not above the presets");
    let icon = harness.get_by_label("Box").rect();
    assert!(default.top() >= icon.bottom() && default.left() < icon.right(), "it does not open under its icon");
    harness.get_by_label_contains("Large cube").click();
    harness.run_steps(3);
    let app = harness.state();
    let root = app.scene.node(app.scene.root());
    assert_eq!(root.children.len(), 1, "not exactly one box was added");
    assert_eq!(app.scene.node(root.children[0]).params().unwrap().num("width"), 50.0);
    assert!(harness.query_by_label_contains("Large cube").is_none(), "the dropdown stayed open");
}

#[test]
fn the_icon_itself_adds_the_default_without_opening_the_dropdown() {
    let mut harness = harness_of(empty_app("toolbar-shape-icon"), WINDOW);
    harness.get_by_label("Box").click();
    harness.run_steps(3);
    let app = harness.state();
    let root = app.scene.node(app.scene.root());
    assert_eq!(app.scene.node(root.children[0]).params().unwrap().num("width"), 20.0);
    assert!(harness.query_by_label_contains("Large cube").is_none(), "the icon opened the dropdown");
}

#[test]
fn a_shape_preset_is_one_undo_step() {
    let mut app = empty_app("toolbar-preset-undo");
    perform(&mut app, Action::AddPrimitive("hex_nut", Some(0)), false);
    let root = app.scene.root();
    let nut = app.scene.node(root).children[0];
    assert_eq!(app.scene.node(nut).params().unwrap().num("across_flats"), 7.0, "not the M4 nut");
    app.undo();
    assert!(app.scene.node(root).children.is_empty(), "one undo did not take the shape out");
}

#[test]
fn a_preset_takes_its_tool_out_set_up_and_changes_one_already_out() {
    let mut app = two_boxes("toolbar-tool-presets");
    app.reevaluate_for_test();
    let start = |app: &mut App, preset| perform(app, Action::Preset(preset), false);

    start(&mut app, Preset::Round(RoundKind::Chamfer, 3.0));
    let tool = app.round_tool.as_ref().expect("the round tool is out");
    assert_eq!((tool.kind, tool.size()), (RoundKind::Chamfer, 3.0));
    start(&mut app, Preset::Round(RoundKind::Round, 5.0));
    assert_eq!(app.round_tool.as_ref().expect("a second preset put the tool away").size(), 5.0);

    start(&mut app, Preset::Distribute(2));
    let tool = app.arrange_tool.as_ref().expect("the arrange tool is out");
    assert_eq!((tool.mode, tool.axis), (Arrange::Distribute, 2));
    assert!(app.round_tool.is_none(), "two click tools are out");

    start(&mut app, Preset::Mirror(MirrorBy::Axis, 1));
    assert_eq!(app.mirror_tool.as_ref().expect("the mirror tool is out").axis, 1);

    start(&mut app, Preset::Revolve(90.0));
    assert_eq!((app.mode, app.revolve.angle), (Mode::Revolve, 90.0));

    start(&mut app, Preset::Section(2));
    let section = app.scene.settings.section;
    assert!(section.enabled && section.axis() == 2, "the section does not stand across Z");
}

#[test]
fn a_pattern_preset_wraps_the_selection_in_one_undo_step() {
    for preset in [Preset::Pattern(2), Preset::Layout(1)] {
        let mut app = two_boxes("toolbar-pattern-preset");
        perform(&mut app, Action::Preset(preset), false);
        let root = app.scene.root();
        let made = app.scene.node(root).children.clone();
        assert_eq!(made.len(), 1, "{preset:?} did not wrap both boxes");
        let kind = app.scene.node(made[0]).params().expect("a pattern has parameters").int("kind");
        let wanted = if let Preset::Pattern(kind) = preset { kind } else { simple3d_core::pattern::CUSTOM };
        assert_eq!(kind, wanted);
        app.undo();
        assert_eq!(app.scene.node(root).children.len(), 2, "one undo did not take {preset:?} back");
    }
}

#[test]
fn an_empty_group_can_be_added_while_the_group_icon_is_dimmed() {
    let mut harness = harness_of(empty_app("toolbar-empty-group"), WINDOW);
    harness.get_by_label("Group selection options").click();
    harness.run_steps(3);
    harness.get_by_label("Empty union group").click();
    harness.run_steps(3);
    let app = harness.state();
    assert_eq!(app.scene.node(app.scene.root()).children.len(), 1, "no group was added");
}

#[test]
fn a_window_too_narrow_for_the_groups_has_arrows_to_the_rest() {
    let mut harness = harness_of(empty_app("toolbar-scroll"), egui::vec2(1000.0, 700.0));
    assert!(harness.query_by_label("Scroll left").is_none(), "there is nothing to the left yet");
    let before = harness.get_by_label("CREATE").rect().left();
    harness.get_by_label("Scroll right").click();
    harness.run_steps(8);
    assert!(harness.get_by_label("CREATE").rect().left() < before - 100.0, "the arrow did not scroll the groups");
    harness.get_by_label("Scroll left").click();
    harness.run_steps(8);
    assert!((harness.get_by_label("CREATE").rect().left() - before).abs() < 1.0, "it did not scroll back");
}
