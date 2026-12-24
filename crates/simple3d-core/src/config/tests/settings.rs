//! The settings file: written, read back, and surviving damage.

use super::*;
use std::path::PathBuf;

#[test]
pub(crate) fn settings_round_trip_and_tolerate_a_partial_file() {
    let settings = AppSettings {
        display_mode: DisplayMode::Wireframe,
        render_engine: RenderEngine::Gpu,
        last_export_scale: 2.5,
        last_export_format: "stl".into(),
        recent_files: vec![PathBuf::from("/tmp/a.simple3d")],
        ..AppSettings::default()
    };
    let text = serde_json::to_string(&settings).unwrap();
    let back: AppSettings = serde_json::from_str(&text).unwrap();
    assert_eq!(back, settings);

    // A file from an older build missing some fields.
    let partial: AppSettings = serde_json::from_str("{\"display_mode\":\"wireframe\"}").unwrap();
    assert_eq!(partial.display_mode, DisplayMode::Wireframe);
    assert_eq!(partial.last_export_format, "3mf");
    assert_eq!(partial.rotate_snap_deg, 15.0);
    // Before engines existed, the build drew in software.
    assert_eq!(partial.render_engine, RenderEngine::Cpu);
    // Whoever has a settings file already keeps the window they know; only a new installation starts simple.
    assert_eq!(partial.interface, Interface::Advanced);
    assert_eq!(AppSettings::default().interface, Interface::Simple);
    // A missing compress switch defaults to on (issue 105).
    assert!(partial.last_export_compress, "an older settings file would keep writing uncompressed packages");
    // Turning it off is remembered.
    let off: AppSettings = serde_json::from_str("{\"last_export_compress\":false}").unwrap();
    assert!(!off.last_export_compress);
}

/// The engine a file names, defaulting to the CPU renderer, which is always available.
#[test]
pub(crate) fn the_render_engine_survives_the_settings_file() {
    assert_eq!(AppSettings::default().render_engine, RenderEngine::Cpu);
    for engine in RenderEngine::ALL {
        let settings = AppSettings { render_engine: engine, ..AppSettings::default() };
        let text = serde_json::to_string(&settings).unwrap();
        let back: AppSettings = serde_json::from_str(&text).unwrap();
        assert_eq!(back.render_engine, engine, "{}", engine.label());
    }
    let named: AppSettings = serde_json::from_str("{\"render_engine\":\"gpu\"}").unwrap();
    assert_eq!(named.render_engine, RenderEngine::Gpu);
    // An unknown engine is an error.
    assert!(serde_json::from_str::<AppSettings>("{\"render_engine\":\"quantum\"}").is_err());
}

#[test]
pub(crate) fn corrupt_settings_fall_back_to_defaults_rather_than_failing() {
    for text in ["", "{", "null", "[1,2,3]", "{\"display_mode\": \"holographic\"}"] {
        let parsed: Option<AppSettings> = serde_json::from_str(text).ok();
        let settings = parsed.unwrap_or_default();
        assert_eq!(settings.last_export_format, "3mf");
    }
}

/// Dialogs are real windows by default (issue 53); the embedding switch (the NVIDIA Wayland
/// workaround) survives the file, and older files read as off.
#[test]
pub(crate) fn dialogs_are_their_own_windows_unless_the_settings_say_otherwise() {
    assert!(!AppSettings::default().embed_dialogs, "a dialog is a real window by default");

    let older = r#"{"window_size": [1400.0, 880.0]}"#;
    let migrated: AppSettings = serde_json::from_str(older).expect("an older settings file still loads");
    assert!(!migrated.embed_dialogs, "a file written before the switch existed reads as off");

    let mut settings = AppSettings::default();
    settings.embed_dialogs = true;
    let text = serde_json::to_string(&settings).expect("settings serialise");
    let back: AppSettings = serde_json::from_str(&text).expect("and load again");
    assert!(back.embed_dialogs, "the switch did not survive the file");
}

#[test]
pub(crate) fn the_size_anchor_survives_the_file_and_an_older_per_axis_one_reads_as_the_default() {
    let older = r#"{"size_anchor": ["min", "centre", "max"], "show_grid": false}"#;
    let migrated: AppSettings = serde_json::from_str(older).expect("a per-axis anchor still loads");
    assert_eq!(migrated.size_anchor, SizeAnchor::Opposite);
    assert!(!migrated.show_grid, "the rest of the file was dropped with it");

    let settings = AppSettings { size_anchor: SizeAnchor::Centre, ..AppSettings::default() };
    let back: AppSettings = serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
    assert_eq!(back.size_anchor, SizeAnchor::Centre);
}

#[test]
pub(crate) fn a_screw_size_fits_every_head_and_is_recognised_again() {
    for size in &SCREW_SIZES {
        for head in HoleHead::ALL {
            let hole = HoleSettings { head, ..HoleSettings::default() }.for_screw(size);
            assert_eq!(hole.screw().map(|found| found.name), Some(size.name), "{} {head:?}", size.name);
            assert!(hole.width() >= hole.diameter);
        }
    }
    assert_eq!(HoleSettings::default().screw(), None, "a round 5 mm hole is no screw's");
}
