//! Starting the application up, and the scene it opens on.

use super::*;
use crate::gizmo::Mode;
use crate::render::Renderable;
use crate::ui::{self, FieldBuffers};
use crate::worker::EvalWorker;
use simple3d_core::config::{self};
use simple3d_core::scene::Scene;
use simple3d_core::undo::History;
use simple3d_export::Format;
use std::collections::BTreeMap;
use std::path::PathBuf;

impl App {
    pub fn new(ctx: &egui::Context, gl: Option<std::sync::Arc<eframe::glow::Context>>, open: Option<PathBuf>) -> App {
        let mut app = App::with_config_dir(ctx, open, config::config_dir());
        app.gl = gl;
        app
    }

    /// `new` with settings and keymap in `config_dir`, so tests neither depend on nor write the real config.
    pub fn with_config_dir(ctx: &egui::Context, open: Option<PathBuf>, config_dir: PathBuf) -> App {
        crate::theme::apply(ctx);
        let settings = config::load_settings_from(&config_dir);
        let (keymap, keymap_error) = match config::read_keymap_from(&config_dir) {
            Ok(keymap) => (keymap, None),
            Err(why) => (Default::default(), Some(why)),
        };
        let mut app = App {
            scene: Scene::new(),
            history: History::new(),
            tabs: vec![crate::tabs::Document::empty()],
            active: 0,
            project: crate::components::Project::new(),
            component_ask: None,
            window_id: 0,
            root_window: true,
            window_request: None,
            other_windows: Vec::new(),
            unsaved_elsewhere: false,
            window_rect: None,
            strip_rect: egui::Rect::NOTHING,
            tab_drag: None,
            pointer_on_strip: false,
            persisted_settings: settings.clone(),
            settings_written: None,
            settings,
            picker_colour: None,
            keymap,
            selection: Vec::new(),
            piece_ticks: std::collections::BTreeSet::new(),
            selection_anchor: None,
            outliner_last_click: None,
            clipboard: SharedClip::default(),
            clipboard_text: None,
            file_prompt: None,
            worker: EvalWorker::spawn(),
            evaluated: crate::tabs::empty_evaluation(),
            evaluation_generation: 0,
            frame_when_evaluated: false,
            dirty: true,
            scene_renderable: Renderable::empty(),
            node_renderables: BTreeMap::new(),
            renderable_key: u64::MAX,
            mode: Mode::Move,
            size_tool_hidden: false,
            size_run: None,
            drag: None,
            settling: None,
            placing: None,
            hover_handle: None,
            grabbed: None,
            viewport_rect: egui::Rect::NOTHING,
            texture: None,
            image_key: u64::MAX,
            gl: None,
            gpu: None,
            gpu_error: None,
            gpu_texture: None,
            path: None,
            saved_revision: 0,
            status: Status::Idle,
            status_at: std::time::Instant::now(),
            fields: FieldBuffers::default(),
            scrub: crate::ui::Scrub::default(),
            rename: None,
            collapsed: std::collections::HashSet::new(),
            outliner_drag: None,
            drop_target: None,
            cursor: None,
            measure: Measure::default(),
            push_pull: Default::default(),
            sketch_regions: Default::default(),
            revolve: Default::default(),
            snap_requested: false,
            snap_sources: None,
            snap_indicator: None,
            section_grab: None,
            section_hover: None,
            section_tab: 0,
            section_crossing: Vec::new(),
            csg_leaves: std::cell::RefCell::new(std::collections::HashMap::new()),
            csg_hulls: std::cell::RefCell::new(std::collections::HashMap::new()),
            snap_features: std::cell::RefCell::new(std::collections::HashMap::new()),
            model_edges: std::cell::RefCell::new(None),
            body_meshes: std::cell::RefCell::new(std::collections::HashMap::new()),
            snap_warming: None,
            pending_delete: None,
            camera_move: None,
            cube_spin: None,
            dock_drag: crate::dock::DockDrag::default(),
            dock_headers: Vec::new(),
            dock_rects: Vec::new(),
            export_job: None,
            import_job: None,
            import_landing: None,
            split_tool: None,
            arrange_tool: None,
            mirror_tool: None,
            cut_tool: None,
            hole_tool: None,
            start_card_dismissed: false,
            command_search: None,
            cut_job: None,
            workplane_tool: None,
            sketch_tool: None,
            last_duplicate: Vec::new(),
            repeat_hold: false,
            simplify_tool: None,
            shape_tool: None,
            sculpt: None,
            brush: Default::default(),
            preview_committed: None,
            reassemble_tool: None,
            round_tool: None,
            split_job: None,
            confirm_extract: None,
            popups: std::collections::HashMap::new(),
            export_format: Format::ThreeMf,
            export_scale: "1".to_string(),
            export_selection_only: false,
            export_bodies: simple3d_export::BodyMode::One,
            export_compress: true,
            export_preview: Default::default(),
            modal: Modal::None,
            dialog_placed: None,
            pending_close: None,
            error_title: String::new(),
            error_detail: String::new(),
            primitive_clip: None,
            primitive_name: String::new(),
            library: Vec::new(),
            pattern_tool: None,
            pattern_tool_name: String::new(),
            pattern_tool_started: false,
            pattern_kinds: Vec::new(),
            noise_popup: None,
            add_popup: None,
            unlocked: std::collections::HashSet::new(),
            pattern_tool_folded: [false; simple3d_core::pattern::MAX_STAGES],
            noise_parts_open: (None, [false; crate::noise_popup::Part::COUNT]),
            pattern_tool_hover: None,
            pattern_tool_keep_noise: true,
            pattern_tool_resumable: false,
            confirm_delete_kind: None,
            keymap_search: String::new(),
            recording: None,
            shortcut_mods: ui::ChordHold::default(),
            record_mods: ui::ChordHold::default(),
            keymap_conflict: None,
            config_dir,
            last_status: Status::Idle,
            last_title: String::new(),
            nudging: false,
            quit_now: false,
            close_now: false,
            leaving: false,
            closing_window: false,
        };
        app.export_format = Format::from_id(&app.settings.last_export_format).unwrap_or(Format::ThreeMf);
        app.export_scale = simple3d_core::unit::format_number(app.settings.last_export_scale, 4);
        app.export_bodies = simple3d_export::BodyMode::from_id(&app.settings.last_export_bodies).unwrap_or_default();
        app.export_compress = app.settings.last_export_compress;
        app.refresh_library();
        // The property panel offers saved kinds on any custom pattern, without opening the pattern tool.
        app.refresh_pattern_kinds();
        match open {
            // A path on the command line, for file associations (spec section 10).
            Some(path) => app.open_path(&path),
            None => app.starter_scene(),
        }
        // A broken keymap file must not stop startup, but it must not pass in silence either.
        if let Some(why) = keymap_error {
            app.status =
                Status::Warning(format!("The keymap file could not be read, so the default keymap is used: {why}"));
        }
        app
    }

    /// An empty document; an unrequested shape would only need deleting.
    pub(crate) fn starter_scene(&mut self) {
        self.history.clear();
        self.saved_revision = self.history.revision();
        self.frame_all();
        self.frame_when_evaluated = true;
        self.dirty = true;
    }
}
