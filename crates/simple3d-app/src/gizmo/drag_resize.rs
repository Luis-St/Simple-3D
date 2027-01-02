//! Resizing: a face pulled to a place, written back as a dimension.

use super::*;
use simple3d_core::config::SizeAnchor;
use simple3d_core::primitive::{AxisDriver, ParamValue, ParamsExt};
use simple3d_core::scene::{Node, Scene};
use simple3d_geom::Vec3;

impl Drag {
    pub(super) fn drivable(&self, axis: usize) -> Option<AxisDriver> {
        self.gizmo.drivers[axis]
    }

    /// Whether the handle rewrites a dimension on any axis it pulls.
    pub(crate) fn rewrites_a_dimension(&self) -> bool {
        let sizes = matches!(self.handle, Handle::ResizeFace(..) | Handle::ResizeCorner(_));
        sizes && self.handle.axes().into_iter().any(|axis| self.drivable(axis).is_some())
    }

    /// The node's extent along an own axis in world millimetres at drag start. Converted back to a
    /// dimension or factor only in `size_axis`.
    pub(crate) fn start_extent(&self, axis: usize) -> f64 {
        let local = self.start_local_hi.get(axis) - self.start_local_lo.get(axis);
        local * self.gizmo.axis_scale[axis]
    }
}

/// The part of the box that holds still along one axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fixed {
    Lo,
    Hi,
    Centre,
}

impl Fixed {
    /// What the anchor holds while the side on `positive` is pulled; `symmetric` (Ctrl) holds the
    /// centre whatever the anchor says.
    pub(crate) fn of(anchor: SizeAnchor, positive: bool, symmetric: bool) -> Fixed {
        if symmetric {
            return Fixed::Centre;
        }
        match anchor {
            SizeAnchor::Opposite if positive => Fixed::Lo,
            SizeAnchor::Opposite => Fixed::Hi,
            SizeAnchor::Centre => Fixed::Centre,
        }
    }

    /// Where the held point is between `lo` and `hi`.
    pub(crate) fn held(self, lo: f64, hi: f64) -> f64 {
        match self {
            Fixed::Lo => lo,
            Fixed::Hi => hi,
            Fixed::Centre => (lo + hi) / 2.0,
        }
    }

    /// How much the extent grows per millimetre the pulled side travels: about the centre both
    /// sides go, so twice.
    pub(crate) fn growth(self) -> f64 {
        if self == Fixed::Centre {
            2.0
        } else {
            1.0
        }
    }
}

impl Drag {
    pub(super) fn fixed(&self, positive: bool, symmetric: bool) -> Fixed {
        Fixed::of(self.gizmo.anchor, positive, symmetric)
    }

    /// Resize so the pulled face lands on `target` (issue 68): the face moves out by the target's
    /// distance from its start. `None` for a corner, which moves three faces.
    pub fn resize_face_to(&mut self, scene: &mut Scene, target: Vec3, symmetric: bool) -> Option<f64> {
        let Handle::ResizeFace(axis, positive) = self.handle else { return None };
        let anchor = self.gizmo.own.point(self.gizmo.face_centre(axis, positive));
        let outward = (target - anchor).dot(self.gizmo.axes[axis]) * if positive { 1.0 } else { -1.0 };
        self.symmetric = symmetric;
        self.size_axis(scene, axis, outward, symmetric, positive)
    }

    /// Grow `axis` by `outward` world millimetres, the distance the pulled side travelled, and return
    /// the extent reached. A governed axis solves its driver for the value giving that extent; any other
    /// multiplies the own factor. Both then shift the node so the side the anchor holds stays put (issue 120).
    pub(crate) fn size_axis(
        &self,
        scene: &mut Scene,
        axis: usize,
        outward: f64,
        symmetric: bool,
        positive: bool,
    ) -> Option<f64> {
        let scaling = self.drivable(axis).is_none();
        let start_extent = self.start_extent(axis);
        let fixed = self.fixed(positive, symmetric);
        // Clamped so the generator never produces inverted geometry.
        let target_extent = (start_extent + outward * fixed.growth()).max(MIN_EXTENT);

        // What was really written, since a factor or a dimension can stop at a limit; shifting by what was
        // asked for instead moved the held side.
        let reached = if scaling {
            // An axis with no extent cannot be scaled into one.
            if start_extent <= MIN_EXTENT {
                return None;
            }
            let factor = target_extent / start_extent;
            // From the current factors, since a corner sizes the three axes one after another and each
            // must keep what the others just set.
            let mut scale = Node::sane_scale(scene.get(self.node)?.scale);
            let grown = Node::sane_factor(self.start_scale.get(axis) * factor);
            scale.set(axis, grown);
            scene.get_mut(self.node)?.scale = scale;
            start_extent * grown / self.start_scale.get(axis)
        } else {
            let driver = self.drivable(axis)?;
            if driver.factor.abs() < 1e-12 {
                return None;
            }
            let local_extent = target_extent / self.gizmo.axis_scale[axis];
            // The parameters no handle drives are held from where the drag began, so shrinking past a
            // corner radius and growing back gives the radius back (issue 131).
            let driven: Vec<&str> = self.gizmo.drivers.iter().flatten().map(|d| d.param).collect();
            let node = scene.get_mut(self.node)?;
            let params = node.params_mut()?;
            for (key, value) in self.start_params.iter().filter(|(key, _)| !driven.contains(&key.as_str())) {
                params.insert(key.clone(), *value);
            }
            node.set_param(driver.param, ParamValue::Length(local_extent / driver.factor));
            node.params()?.num(driver.param) * driver.factor * self.gizmo.axis_scale[axis]
        };

        // The box grows about the node's origin, so the held point drifts from `held` to `held * k`
        // along the axis; the node is shifted back by that much. Covers off-centre origins too.
        let (lo, hi) = (self.start_local_lo.get(axis), self.start_local_hi.get(axis));
        let held = fixed.held(lo, hi);
        let k = if start_extent > MIN_EXTENT { reached / start_extent } else { 1.0 };
        let world_shift = self.gizmo.own.axis_vector(axis) * (held * (1.0 - k));
        // Only this axis's share of the shift is replaced, so a corner keeps the other axes' shares.
        let parent = self.gizmo.parent;
        let node = scene.get_mut(self.node)?;
        let shifted = parent.vector(node.position - self.start_position);
        let along = self.gizmo.own.axis_vector(axis).normalized();
        let others = shifted - along * along.dot(shifted);
        node.position = self.start_position + parent.inverse().vector(others + world_shift);
        Some(reached)
    }

    /// Write a world-space movement back to `Node::position`, which lives in the parent's frame.
    pub(super) fn write_position(&self, scene: &mut Scene, world_delta: Vec3) {
        let parent = self.gizmo.parent;
        let target = parent.point(self.start_position) + world_delta;
        if let Some(node) = scene.get_mut(self.node) {
            node.position = parent.inverse().point(target);
        }
    }

    /// Escape during a drag restores the pre-drag values exactly (spec section 6.2).
    pub fn cancel(&self, scene: &mut Scene) {
        for other in &self.others {
            other.cancel(scene);
        }
        if let Some(node) = scene.get_mut(self.node) {
            node.position = self.start_position;
            node.rotation = self.start_rotation;
            node.scale = self.start_scale;
            if let Some(params) = node.params_mut() {
                *params = self.start_params.clone();
            }
        }
    }
}
