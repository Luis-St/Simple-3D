mod axes;
mod axes_occlusion;
mod bands;
mod cache;
mod gpu;
mod gpu_edits;
mod grid;
mod parts;
mod preview;
mod sculpt_bench;
mod section;
mod selection_creases;
mod selection_outline;
mod shading;
mod smooth;
// The visual test failures about what is drawn; see `crate::known_failures`.
mod known_failures;

use super::*;
use crate::raster::{Image, Rgba};
use crate::view::View;
use simple3d_core::config::DisplayMode;
use simple3d_core::scene::AxisStyle;
// The tests use these modules' internals, not only the renderer's re-exports.
use super::frame::*;
use super::renderable::*;
use simple3d_core::scene::Camera;
use simple3d_geom::primitives;

fn view(width: usize, height: usize) -> View {
    View::new(
        Camera { yaw: -55.0, pitch: 28.0, distance: 120.0, ..Camera::default() },
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width as f32, height as f32)),
    )
}

fn request<'a>(items: Vec<Item<'a>>, mode: DisplayMode) -> Request<'a> {
    Request {
        view: view(160, 120),
        size: [160, 120],
        mode,
        palette: Palette::dark(),
        grid: Grid {
            visible: false,
            spacing: 10.0,
            axes: [true; 3],
            style: AxisStyle::Origin,
            plane_marks: false,
            plane: None,
        },
        items,
        preview: Vec::new(),
        templates: Vec::new(),
        live: Live::default(),
        section: Vec::new(),
    }
}

fn count_non_background(frame: &Image, palette: &Palette) -> usize {
    (0..frame.height * frame.width).filter(|&i| !is_background(frame, i, palette)).count()
}

/// Whether pixel `index` still holds the cleared gradient.
fn is_background(frame: &Image, index: usize, palette: &Palette) -> bool {
    let offset = index * 4;
    let pixel: Rgba = [frame.color[offset], frame.color[offset + 1], frame.color[offset + 2], frame.color[offset + 3]];
    pixel == palette.background_at(index / frame.width, frame.height)
}

/// Pixels carrying the colour; lines keep it exactly, only faces are shaded.
fn pixels_of(frame: &Image, colour: Rgba) -> usize {
    (0..frame.width * frame.height)
        .filter(|&i| {
            let o = i * 4;
            frame.color[o] == colour[0] && frame.color[o + 1] == colour[1] && frame.color[o + 2] == colour[2]
        })
        .count()
}

fn shifted_box(x: f64) -> simple3d_geom::Mesh {
    let mut mesh = primitives::box_mesh(20.0, 20.0, 20.0);
    for p in &mut mesh.positions {
        p.x += x;
    }
    mesh
}

/// The scene from straight in front, every side face edge-on.
fn straight_on(items: Vec<Item<'_>>) -> Image {
    let mut req = request(items, DisplayMode::Shaded);
    req.view = View::new(
        Camera { yaw: -90.0, pitch: 0.0, distance: 90.0, ..Camera::default() },
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(160.0, 120.0)),
    );
    render(&req)
}

fn column_has(frame: &Image, x: usize, colour: Rgba) -> bool {
    rows_of(frame, x, colour, 0..frame.height)
}

/// Whether a column carries the colour between two rows, away from an outline's top and bottom.
fn column_has_between(frame: &Image, x: usize, colour: Rgba, from: usize, to: usize) -> bool {
    rows_of(frame, x, colour, from..to)
}

fn rows_of(frame: &Image, x: usize, colour: Rgba, rows: std::ops::Range<usize>) -> bool {
    rows.into_iter().any(|y| {
        let o = (y * frame.width + x) * 4;
        frame.color[o] == colour[0] && frame.color[o + 1] == colour[1] && frame.color[o + 2] == colour[2]
    })
}

/// Separate stretches of `colour` crossed along `path`: lines met, not pixels.
fn runs(frame: &Image, colour: Rgba, path: impl Iterator<Item = (usize, usize)>) -> usize {
    let (mut count, mut on) = (0, false);
    for (x, y) in path {
        let here = rows_of(frame, x, colour, y..y + 1);
        if here && !on {
            count += 1;
        }
        on = here;
    }
    count
}

/// First and last column carrying the colour.
fn accent_span(frame: &Image, colour: Rgba) -> (usize, usize) {
    let columns: Vec<usize> = (0..frame.width).filter(|&x| column_has(frame, x, colour)).collect();
    (*columns.first().expect("nothing was outlined at all"), *columns.last().unwrap())
}

/// First and last row carrying it.
fn accent_rows(frame: &Image, colour: Rgba) -> (usize, usize) {
    let rows: Vec<usize> =
        (0..frame.height).filter(|&y| (0..frame.width).any(|x| rows_of(frame, x, colour, y..y + 1))).collect();
    (*rows.first().expect("nothing was outlined at all"), *rows.last().unwrap())
}
