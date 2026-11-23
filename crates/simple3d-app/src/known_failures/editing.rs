//! `tests/editing`. The clipboard between windows is in `shell::tests::known_failures`, since
//! windows are the shell's.

use super::*;
use simple3d_core::keymap::Command;
use simple3d_core::scene::GroupOp;

#[test]
#[ignore = "known failure: tests/editing/clipboard/paste-into-group.md"]
fn paste_into_group() {
    let mut app = empty_app("paste-into-group");
    let root = app.scene.root();
    let source = add(&mut app, "box", root);
    app.scene.get_mut(source).unwrap().position = Vec3::new(10.0, 0.0, 0.0);
    let group = app.scene.add_group(GroupOp::Union, root, 1);
    add(&mut app, "sphere", group);
    app.scene.get_mut(group).unwrap().position = Vec3::new(0.0, 50.0, 0.0);
    app.reevaluate_for_test();
    let copied_at = centre_of(&app, source);

    app.select_only(source);
    app.run(Command::Copy);
    app.select_only(group);
    app.run(Command::Paste);
    app.reevaluate_for_test();

    let pasted = app.primary().expect("the paste left nothing selected");
    assert_ne!(pasted, source);
    let at = centre_of(&app, pasted);
    assert!(
        (at - copied_at).length() < 1e-6,
        "the pasted box did not keep its world position: copied at {copied_at:?}, pasted at {at:?}"
    );
}

#[test]
#[ignore = "known failure: tests/editing/undo-redo/long-chain.md"]
fn long_chain() {
    // The end of the chain: a coloured box, then the section view turned on.
    let mut app = empty_app("long-chain");
    app.add_node(Some("box"), GroupOp::Union);
    let id = app.primary().expect("the box was added");
    app.reevaluate_for_test();
    app.paint(&[id], Some(BLUE), None);
    app.history.close();
    app.run(Command::ToggleSection);
    app.history.close();
    assert!(app.scene.settings.section.enabled);

    app.run(Command::Undo);
    let colour_undone = app.scene.node(id).colour.is_none();
    let section_undone = !app.scene.settings.section.enabled;
    assert!(
        colour_undone != section_undone,
        "one undo did not take back exactly one step: colour undone {colour_undone}, section undone {section_undone}"
    );
}
