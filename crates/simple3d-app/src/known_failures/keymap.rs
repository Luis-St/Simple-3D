//! `tests/keymap`.

use super::*;
use crate::app::Modal;
use simple3d_core::keymap::{Chord, Command, Keymap, Preset};

#[test]
#[ignore = "known failure: tests/keymap/broken-keymap-file.md"]
fn broken_keymap_file() {
    let dir = crate::app::tests::temp_config_dir("known-broken-keymap");
    std::fs::write(dir.join("keymap.json"), "{ this is not a keymap").unwrap();
    let app = App::with_config_dir(&egui::Context::default(), None, dir);

    assert_eq!(app.keymap, Keymap::default(), "it did not start with the default keymap");
    let said = app.status_text().to_lowercase();
    assert!(said.contains("keymap"), "no message says the keymap could not be read: {said:?}");
}

#[test]
#[ignore = "known failure: tests/keymap/switch-preset-keeps-custom.md"]
fn switch_preset_keeps_custom() {
    let mut app = empty_app("switch-preset-keeps-custom");
    let custom = Chord::combo(["Ctrl", "Alt", "E"]);
    app.keymap.set(Command::Export, custom.clone(), true).unwrap();
    app.modal = Modal::Keymap;
    let mut harness = harness_of(app, WINDOW);

    combo_beside(&harness, "Preset").click();
    harness.step();
    harness.get_by_label(Preset::Cad.label()).click();
    harness.step();
    harness.step();

    let app = harness.state();
    let kept = app.keymap.binding(Command::Export) == Some(&custom);
    let asked_first = app.keymap.preset == Preset::Default && shows(&harness, "custom");
    assert!(
        kept || asked_first,
        "the custom binding was replaced without a word: Export is now {:?}, status {:?}",
        app.keymap.binding(Command::Export),
        app.status_text()
    );
}
