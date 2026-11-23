//! `tests/editing/clipboard/paste-between-windows`, here because windows are the shell's.

use super::*;
use simple3d_core::keymap::Command;
use simple3d_core::scene::{Colour, GroupOp};

#[test]
#[ignore = "known failure: tests/editing/clipboard/paste-between-windows.md"]
fn paste_between_windows() {
    let dir = temp_config_dir("known-paste-between-windows");
    let ctx = egui::Context::default();
    let mut shell = Shell::in_config_dir(&ctx, dir);
    shell.windows[0].new_project();
    shell.windows[0].window_request = Some(WindowRequest::Detach(1));
    shell.resolve_requests(&ctx);
    assert_eq!(shell.windows.len(), 2, "the second tab did not get a window of its own");

    // A blue plate minus a red cylinder in the first window, copied.
    let first = &mut shell.windows[0];
    let root = first.scene.root();
    let group = first.scene.add_group(GroupOp::Difference, root, 0);
    let plate = first.scene.add_primitive("plate", group, 0).unwrap();
    let hole = first.scene.add_primitive("cylinder", group, 1).unwrap();
    first.scene.paint_subtree(plate, Some(Colour([0x2E, 0x7D, 0xD2])));
    first.scene.paint_subtree(hole, Some(Colour([0xD0, 0x20, 0x20])));
    first.select_only(group);
    first.run(Command::Copy);

    let second = &mut shell.windows[1];
    second.run(Command::Paste);
    let root = second.scene.root();
    let children = second.scene.node(root).children.clone();
    assert_eq!(children.len(), 1, "nothing arrived in the second window: {}", second.status_text());
    let pasted = children[0];
    assert_eq!(second.scene.node(pasted).group_op(), Some(GroupOp::Difference), "the boolean did not arrive");
    let inside = second.scene.node(pasted).children.clone();
    assert_eq!(inside.len(), 2);
    assert_eq!(second.scene.node(inside[0]).colour, Some(Colour([0x2E, 0x7D, 0xD2])), "the colours did not arrive");
    assert_eq!(second.scene.node(inside[1]).colour, Some(Colour([0xD0, 0x20, 0x20])), "the colours did not arrive");
}
