//! `tests/files`: export and project files. Import is in `files_import`.

use super::booleans::drilled_plate;
use super::*;
use simple3d_core::keymap::Command;

#[test]
fn three_mf_colours() {
    let mut app = empty_app("3mf-colours");
    drilled_plate(&mut app);
    let path = crate::app::tests::temp_config_dir("known-3mf-colours").join("drilled.3mf");
    let options = simple3d_export::Options { format: simple3d_export::Format::ThreeMf, ..Default::default() };
    simple3d_export::write(&path, &app.export_mesh(), &options, &mut |_| true).expect("the plate is exportable");

    let bytes = std::fs::read(&path).unwrap();
    let archive = simple3d_import::unzip::Archive::open(&bytes).expect("the 3MF is a package");
    let model = archive.read_by(|name| name.ends_with(".model")).expect("the package holds a model").unwrap();
    let text = String::from_utf8(model).unwrap().to_uppercase();
    assert!(
        text.contains(&format!("#{}", BLUE.to_hex().trim_start_matches('#').to_uppercase())),
        "the plate is not blue"
    );
    assert!(
        text.contains(&format!("#{}", RED.to_hex().trim_start_matches('#').to_uppercase())),
        "the hole wall is not red: the file has no red in it"
    );
}

#[test]
fn export_empty_scene() {
    let mut harness = harness_of(empty_app("export-empty-scene"), WINDOW);
    harness.state_mut().run(Command::Export);
    // The summary is counted on a thread, so a slow machine needs more than a frame or two.
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !shows(&harness, "watertight") && std::time::Instant::now() < until {
        harness.step();
    }
    assert!(shows(&harness, "watertight"), "the export dialog did not open");
    assert!(
        shows(&harness, "nothing to export"),
        "the export dialog, as Ctrl+E opens it, does not say there is nothing to export"
    );
}

/// Removes the portable marker again, also when the test fails.
struct Marker(std::path::PathBuf);

impl Drop for Marker {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn portable_mode() {
    let exe_dir = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let marker = Marker(exe_dir.join("portable"));
    std::fs::write(&marker.0, "").unwrap();
    assert!(simple3d_core::config::portable_mode());

    let dir = simple3d_core::config::config_dir();
    drop(marker);
    assert_ne!(dir, exe_dir, "the settings are written loose into the executable's own folder");
    assert_eq!(dir.parent(), Some(exe_dir.as_path()), "the settings folder {dir:?} is not beside the executable");
}
