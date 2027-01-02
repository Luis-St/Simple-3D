//! `tests/files/import`.

use super::*;
use crate::worker::ImportJob;
use egui_kittest::Harness;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// A file of `name` with `bytes` in a fresh directory.
fn written(tag: &str, name: &str, bytes: &[u8]) -> PathBuf {
    let path = crate::app::tests::temp_config_dir(&format!("known-file-{tag}")).join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

/// Read `path` through the real job, waiting as the frame loop does.
fn import_file(app: &mut App, path: &Path) {
    app.import_job = Some(ImportJob::spawn(path.to_path_buf(), app.active, std::time::Duration::from_secs(120)));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while app.import_job.is_some() {
        app.poll_import();
        assert!(std::time::Instant::now() < until, "the import never finished");
        std::thread::yield_now();
    }
}

/// The eight corners and twelve triangles of a cube of `size` centred on `at`.
fn cube(size: f64, at: Vec3) -> (Vec<Vec3>, Vec<[usize; 3]>) {
    let h = size / 2.0;
    let corners = (0..8)
        .map(|i| {
            let sign = |bit: usize| if i & bit == 0 { -h } else { h };
            at + Vec3::new(sign(1), sign(2), sign(4))
        })
        .collect();
    let faces = vec![
        [0, 2, 1],
        [1, 2, 3],
        [4, 5, 6],
        [5, 7, 6],
        [0, 1, 4],
        [1, 5, 4],
        [2, 6, 3],
        [3, 6, 7],
        [0, 4, 2],
        [2, 4, 6],
        [1, 3, 5],
        [3, 7, 5],
    ];
    (corners, faces)
}

/// The two cubes of the run's files: 20 mm and 10 mm, 60 x 20 x 20 mm overall, standing on the ground.
fn two_cubes() -> [(&'static str, Vec<Vec3>, Vec<[usize; 3]>); 2] {
    let (big, big_faces) = cube(20.0, Vec3::new(-20.0, 0.0, 10.0));
    let (small, small_faces) = cube(10.0, Vec3::new(25.0, 0.0, 10.0));
    [("big", big, big_faces), ("small", small, small_faces)]
}

fn obj_with_two_bodies() -> String {
    let mut text = String::new();
    let mut base = 1;
    for (name, corners, faces) in two_cubes() {
        writeln!(text, "o {name}").unwrap();
        for c in &corners {
            writeln!(text, "v {} {} {}", c.x, c.y, c.z).unwrap();
        }
        for f in &faces {
            writeln!(text, "f {} {} {}", f[0] + base, f[1] + base, f[2] + base).unwrap();
        }
        base += corners.len();
    }
    text
}

fn ply_with_two_bodies() -> String {
    let cubes = two_cubes();
    let vertices: Vec<Vec3> = cubes.iter().flat_map(|(_, corners, _)| corners.clone()).collect();
    let faces: Vec<[usize; 3]> = cubes
        .iter()
        .enumerate()
        .flat_map(|(n, (_, _, faces))| faces.iter().map(move |f| f.map(|i| i + 8 * n)))
        .collect();
    let mut text = String::from("ply\nformat ascii 1.0\n");
    writeln!(text, "element vertex {}\nproperty float x\nproperty float y\nproperty float z", vertices.len()).unwrap();
    writeln!(text, "element face {}\nproperty list uchar int vertex_indices\nend_header", faces.len()).unwrap();
    for v in &vertices {
        writeln!(text, "{} {} {}", v.x, v.y, v.z).unwrap();
    }
    for f in &faces {
        writeln!(text, "3 {} {} {}", f[0], f[1], f[2]).unwrap();
    }
    text
}

/// What landed from a two-body file: a group named after the file holding both bodies, 60 x 20 x 20 mm.
fn assert_two_bodies_landed(app: &App, stem: &str) {
    let root = app.scene.root();
    let children = app.scene.node(root).children.clone();
    assert_eq!(children.len(), 1, "the file was not read: {} {}", app.status_text(), app.error_detail);
    let group = children[0];
    assert_eq!(app.scene.node(group).name, stem, "what landed is not named after the file");
    assert_eq!(app.scene.node(group).children.len(), 2, "the two bodies did not arrive as two bodies under a group");
    let (lo, hi) = bounds_of(app, group);
    let size = hi - lo;
    assert!((size - Vec3::new(60.0, 20.0, 20.0)).length() < 1e-3, "the size does not match the file: {size:?}");
}

#[test]
fn obj() {
    let mut app = empty_app("import-obj");
    let path = written("import-obj", "obj-bodies.stl", obj_with_two_bodies().as_bytes());
    import_file(&mut app, &path);
    app.reevaluate_for_test();
    assert_two_bodies_landed(&app, "obj-bodies");
}

#[test]
fn ply() {
    let mut app = empty_app("import-ply");
    let path = written("import-ply", "ply-bodies.obj", ply_with_two_bodies().as_bytes());
    import_file(&mut app, &path);
    app.reevaluate_for_test();
    assert_two_bodies_landed(&app, "ply-bodies");
}

#[test]
fn not_a_model() {
    // A PNG signature and header chunk, then binary pixel data, named as an OBJ.
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13, b'I', b'H', b'D', b'R'];
    png.extend((0..4096u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8));
    let mut app = empty_app("not-a-model");
    import_file(&mut app, &written("not-a-model", "model.obj", &png));

    let root = app.scene.root();
    assert!(app.scene.node(root).children.is_empty(), "something was added");
    let said = app.error_detail.to_lowercase();
    let empty = simple3d_import::ImportError::Empty.to_string().to_lowercase();
    assert!(!said.contains(&empty), "the PNG is refused as an empty model instead of as no model at all: {said}");
    assert!(said.contains("not") && said.contains("model"), "the message does not say it is not a model: {said}");
}

/// A binary STL of `triangles` separate small triangles.
fn big_stl(triangles: u32) -> Vec<u8> {
    let mut bytes = vec![0u8; 80];
    bytes.extend(triangles.to_le_bytes());
    for i in 0..triangles {
        let x = (i % 1000) as f32;
        let y = (i / 1000) as f32;
        bytes.extend([0f32; 3].iter().flat_map(|f| f.to_le_bytes()));
        for (dx, dy) in [(0.0, 0.0), (0.8, 0.0), (0.0, 0.8)] {
            bytes.extend([x + dx, y + dy, 0.0f32].iter().flat_map(|f| f.to_le_bytes()));
        }
        bytes.extend([0u8; 2]);
    }
    bytes
}

#[test]
fn huge_file() {
    // Only the Stop point: whether the footer's elapsed time keeps counting is a matter of real
    // frames, which a headless harness does not have.
    let path = written("huge-file", "huge.stl", &big_stl(1_000_000));
    let mut app = empty_app("huge-file");
    let tab = app.active;
    app.import_job = Some(ImportJob::spawn(path, tab, std::time::Duration::from_secs(120)));
    // The frame loop's own work around `App::ui`: landing the import, and evaluating in the background.
    let mut themed = false;
    // Holds evaluation results back once Stop is seen, so the evaluation cannot finish between seeing
    // the button and clicking it.
    let hold = std::rc::Rc::new(std::cell::Cell::new(false));
    let held = hold.clone();
    let mut harness =
        Harness::builder().with_accessibility_check(false).with_size(WINDOW).with_step_dt(0.25).build_ui_state(
            move |ui, app: &mut App| {
                let ctx = &ui.ctx().clone();
                if !themed {
                    crate::theme::apply(ctx);
                    themed = true;
                }
                if !held.get() {
                    if let Some((result, renderable)) = app.worker.poll() {
                        app.evaluated = result;
                        app.evaluation_generation += 1;
                        app.scene_renderable = renderable;
                    }
                }
                if app.dirty {
                    app.worker.submit(&app.scene);
                    app.dirty = false;
                }
                app.poll_import();
                app.handle_shortcuts(ctx);
                crate::gestures::whole_window(ui, |root| app.ui(root));
            },
            app,
        );

    let until = std::time::Instant::now() + std::time::Duration::from_secs(120);
    loop {
        harness.step();
        if harness.query_by_label("Stop").is_some() {
            hold.set(true);
            break;
        }
        assert!(
            harness.state().modal != crate::app::Modal::Error,
            "the file was refused: {}",
            harness.state().error_detail
        );
        assert!(std::time::Instant::now() < until, "the footer never offered Stop during the import");
    }
    harness.get_by_label("Stop").click();
    for _ in 0..4 {
        harness.step();
    }
    let app = harness.state();
    let root = app.scene.root();
    assert!(app.scene.node(root).children.is_empty(), "Stop left the imported mesh in the document");
}
