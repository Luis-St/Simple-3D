//! The `tests/viewport` cases about what the software renderer draws; see `crate::known_failures`.
//!
//! `mesh/smooth-shading/crease-split`, `viewport/gpu-renderer/large-scene-gpu` and the plate colour
//! of `viewport/gpu-renderer/switch-renderer` have no test: the same software-against-GPU comparisons
//! pass on a hardware GPU (an RTX 4090), so what the run saw came from Mesa's software GL. So did the
//! closed holes of `viewport/gpu-renderer/drag-boolean-on-gpu`, whose test below runs only on a
//! hardware GPU and keeps them open there.

use super::*;

/// A smooth (source 7) ball of `diameter` at `x`, as a refined or converted mesh body is drawn.
fn smooth_ball(diameter: f64, segments: u32, x: f64) -> simple3d_geom::Mesh {
    let mut mesh = primitives::ellipsoid_mesh(diameter, diameter, diameter, segments);
    mesh.set_source(7);
    mesh.translated(simple3d_geom::Vec3::new(x, 0.0, 0.0))
}

/// A frame of `size` looking at the origin from the default angle.
fn framed<'a>(items: Vec<Item<'a>>, mode: DisplayMode, size: [usize; 2], distance: f64) -> Request<'a> {
    let mut req = request(items, mode);
    req.size = size;
    req.view = View::new(
        Camera { yaw: -55.0, pitch: 28.0, distance, ..Default::default() },
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size[0] as f32, size[1] as f32)),
    );
    req
}

/// How many pixels differ by more than a few levels between two RGBA frames.
fn apart(a: &[u8], b: &[u8]) -> usize {
    a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(p, q)| (0..3).any(|k| p[k].abs_diff(q[k]) > 6)).count()
}

#[test]
fn wireframe() {
    // A box and a smooth sphere side by side; in wireframe only edges are drawn.
    let mut mesh = primitives::box_mesh(20.0, 20.0, 20.0).translated(simple3d_geom::Vec3::new(-20.0, 0.0, 0.0));
    mesh.append(&smooth_ball(20.0, 24, 20.0));
    let prepared = Renderable::prepare_scene(&mesh, &Default::default(), &[7].into());
    let mut req =
        framed(vec![Item { renderable: &prepared, style: Style::Solid }], DisplayMode::Wireframe, [320, 240], 120.0);
    req.grid.axes = [false; 3];
    let frame = render(&req);
    let palette = Palette::dark();

    // The sphere's half of the frame.
    let (centre, _) = req.view.project(simple3d_geom::Vec3::new(20.0, 0.0, 0.0)).unwrap();
    let drawn = (0..frame.width * frame.height)
        .filter(|&i| {
            let (x, y) = ((i % frame.width) as f32, (i / frame.width) as f32);
            (x - centre.x).hypot(y - centre.y) < 40.0 && !is_background(&frame, i, &palette)
        })
        .count();
    assert!(drawn > 40, "the sphere disappears in wireframe: {drawn} pixels of it are drawn");
}

#[test]
fn hidden_edges_of_selection() {
    // A small box straight behind a large one, seen from the front.
    let large = primitives::box_mesh(40.0, 10.0, 40.0).translated(simple3d_geom::Vec3::new(0.0, -10.0, 0.0));
    let small = primitives::box_mesh(10.0, 10.0, 10.0).translated(simple3d_geom::Vec3::new(0.0, 20.0, 0.0));
    let mut scene = large.clone();
    scene.append(&small);
    let whole = Renderable::prepare(&scene);
    let selected = Renderable::prepare(&small);
    let front = |items| {
        let mut req = request(items, DisplayMode::ShadedWithEdges);
        req.size = [320, 240];
        req.view = View::new(
            Camera { yaw: -90.0, pitch: 0.0, distance: 150.0, ..Default::default() },
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320.0, 240.0)),
        );
        req.grid.axes = [false; 3];
        req
    };
    let plain = render(&front(vec![Item { renderable: &whole, style: Style::Solid }])).color;
    let outlined = render(&front(vec![
        Item { renderable: &whole, style: Style::Solid },
        Item { renderable: &selected, style: Style::Selected },
    ]))
    .color;
    let shown = apart(&plain, &outlined);
    assert!(shown > 0, "nothing of the selected box hidden behind the large one is shown through it");
}

/// `viewport/gpu-renderer/drag-boolean-on-gpu`: a plate drilled ten times, one hole's cutter being
/// dragged, drawn by the GPU's per-pixel boolean. Every hole stays open through the drag.
#[test]
fn drag_boolean_on_gpu() {
    let Some(headless) = super::gpu::headless() else { return };
    let mut plate = primitives::box_mesh(80.0, 40.0, 4.0);
    plate.set_source(1);
    let centres: Vec<simple3d_geom::Vec3> = (0..10)
        .map(|i| simple3d_geom::Vec3::new(-32.0 + 16.0 * (i % 5) as f64, if i < 5 { -10.0 } else { 10.0 }, 0.0))
        .collect();
    let holes: Vec<Renderable> = centres
        .iter()
        .enumerate()
        .map(|(i, &at)| {
            let mut hole = primitives::cylinder_mesh(8.0, 8.0, 20.0, 32).translated(at);
            hole.set_source(2 + i as u32);
            Renderable::prepare(&hole)
        })
        .collect();
    let plate = Renderable::prepare(&plate);
    // The first cutter carried 3 mm along X.
    let moved = simple3d_core::xform::Xform::from_translation(simple3d_geom::Vec3::new(3.0, 0.0, 0.0));
    let mut leaves = vec![(&plate, None)];
    let mut program = vec![0];
    for (i, hole) in holes.iter().enumerate() {
        leaves.push((hole, (i == 0).then_some(moved)));
        program.extend([i as i32 + 1, crate::app::CSG_DIFFERENCE]);
    }
    let mut req = request(Vec::new(), DisplayMode::ShadedWithEdges);
    req.size = [640, 480];
    req.view = View::new(
        Camera { yaw: -90.0, pitch: 85.0, distance: 160.0, ..Default::default() },
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0)),
    );
    req.grid.axes = [false; 3];
    req.live.csg = Some(CsgPreview { leaves, program, carried: vec![1], tag: 0, quiet: true });
    let (mut gpu, texture) = super::gpu::gpu_for(&headless);
    // Several frames, as a drag draws them: the layer count is planned from the frame before.
    let mut pixels = Vec::new();
    for _ in 0..4 {
        gpu.render(&req).expect("the frame is drawn");
        pixels = super::gpu::read_back(&headless, texture, req.size);
    }
    let palette = Palette::dark();
    let at = |p: simple3d_geom::Vec3| {
        let (screen, _) = req.view.project(p).unwrap();
        let (x, y) = (screen.x as usize, screen.y as usize);
        let offset = (y * req.size[0] + x) * 4;
        let pixel: crate::raster::Rgba = [pixels[offset], pixels[offset + 1], pixels[offset + 2], pixels[offset + 3]];
        pixel == palette.background_at(y, req.size[1])
    };
    assert!(!at(simple3d_geom::Vec3::new(0.0, 0.0, 2.0)), "the plate itself is not drawn");
    let through = |c: simple3d_geom::Vec3| at(c + simple3d_geom::Vec3::new(0.0, 0.0, 2.0));
    assert!(through(centres[0] + simple3d_geom::Vec3::new(3.0, 0.0, 0.0)), "the dragged hole is closed");
    let closed = centres[1..].iter().filter(|&&c| !through(c)).count();
    assert_eq!(closed, 0, "{closed} of the nine resting holes are closed during the drag");
}
