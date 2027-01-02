//! Which handle the pointer is over.

use super::*;
use crate::view::View;
use simple3d_geom::Vec3;

impl Gizmo {
    /// Points along a rotate ring, for drawing and hit-testing.
    pub fn ring_points(&self, axis: usize, view: &View, count: usize) -> Vec<Vec3> {
        let radius = self.arm(view) * 0.86;
        let (u, v) = other_axes(axis);
        (0..count)
            .map(|i| {
                let t = std::f64::consts::TAU * i as f64 / count as f64;
                self.origin + self.axes[u] * (radius * t.cos()) + self.axes[v] * (radius * t.sin())
            })
            .collect()
    }

    /// A plane handle's screen corners, or `None` when seen nearly edge-on: egui draws a zero-area
    /// outline with huge mitre spikes, and a drag there moves in a plane the eye cannot see.
    pub fn plane_quad(&self, axis: usize, view: &View) -> Option<[egui::Pos2; 4]> {
        let (u, v) = other_axes(axis);
        let side = self.arm(view) * PLANE_FRACTION;
        let corners = [
            self.origin,
            self.origin + self.axes[u] * side,
            self.origin + (self.axes[u] + self.axes[v]) * side,
            self.origin + self.axes[v] * side,
        ];
        let mut quad = [egui::Pos2::ZERO; 4];
        for (screen, world) in quad.iter_mut().zip(corners) {
            *screen = view.project(world)?.0;
        }
        let twice_area: f32 = (0..4)
            .map(|i| {
                let (a, b) = (quad[i], quad[(i + 1) % 4]);
                a.x * b.y - b.x * a.y
            })
            .sum();
        let facing = (ARM_PIXELS * PLANE_FRACTION).powi(2) as f32;
        (twice_area.abs() * 0.5 >= facing * PLANE_MIN_FACING).then_some(quad)
    }

    pub fn hit_test(&self, view: &View, cursor: egui::Pos2, is_group: bool) -> Option<Handle> {
        let mut best: Option<(f32, Handle)> = None;
        for handle in self.handles(is_group) {
            let distance = match handle {
                Handle::RotateRing(axis) => {
                    let points = self.ring_points(axis, view, 72);
                    let mut nearest = f32::MAX;
                    for pair in
                        points.windows(2).chain(std::iter::once([*points.last().unwrap(), points[0]].as_slice()))
                    {
                        let (Some((a, _)), Some((b, _))) = (view.project(pair[0]), view.project(pair[1])) else {
                            continue;
                        };
                        nearest = nearest.min(distance_to_segment(cursor, a, b));
                    }
                    nearest
                }
                Handle::MovePlane(axis) if self.plane_quad(axis, view).is_none() => continue,
                other => match view.project(self.handle_point(other, view)) {
                    Some((screen, _)) => (screen - cursor).length(),
                    None => continue,
                },
            };
            if distance <= GRAB_PIXELS && best.is_none_or(|(d, _)| distance < d) {
                best = Some((distance, handle));
            }
        }
        best.map(|(_, handle)| self.facing_twin(view, handle))
    }

    /// `handle`, or the one on the near side when the two sides of an axis fall on the same spot on
    /// screen, as on a thin plate: the one behind the body was taken as often as the one in front, and
    /// the underside moved where the top was pulled.
    pub(crate) fn facing_twin(&self, view: &View, handle: Handle) -> Handle {
        let screen = |handle| view.project(self.handle_point(handle, view)).map(|(at, _)| at);
        let nearer = |axis: usize, positive: bool, twin: Handle| {
            let away = self.axes[axis].dot(view.forward()) * if positive { 1.0 } else { -1.0 };
            let close = screen(handle).zip(screen(twin)).is_some_and(|(a, b)| (a - b).length() <= GRAB_PIXELS);
            away > 1e-9 && close
        };
        match handle {
            Handle::ResizeFace(axis, positive) => {
                let twin = Handle::ResizeFace(axis, !positive);
                if nearer(axis, positive, twin) {
                    twin
                } else {
                    handle
                }
            }
            Handle::ResizeCorner(sides) => {
                let mut facing = sides;
                for axis in 0..3 {
                    let mut flipped = sides;
                    flipped[axis] = !sides[axis];
                    if nearer(axis, sides[axis], Handle::ResizeCorner(flipped)) {
                        facing[axis] = !sides[axis];
                    }
                }
                Handle::ResizeCorner(facing)
            }
            other => other,
        }
    }
}

pub const CORNERS: [[bool; 3]; 8] = [
    [false, false, false],
    [true, false, false],
    [false, true, false],
    [true, true, false],
    [false, false, true],
    [true, false, true],
    [false, true, true],
    [true, true, true],
];

pub(crate) fn other_axes(axis: usize) -> (usize, usize) {
    match axis {
        0 => (1, 2),
        1 => (2, 0),
        _ => (0, 1),
    }
}

pub(crate) fn distance_to_segment(p: egui::Pos2, a: egui::Pos2, b: egui::Pos2) -> f32 {
    let ab = b - a;
    let len2 = ab.length_sq();
    if len2 < 1e-9 {
        return (p - a).length();
    }
    let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}
