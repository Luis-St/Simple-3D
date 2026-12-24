//! The point of the model's surface under the pointer that a tool puts something at, found by the
//! same rules as a shape being put down: turned along the face's edges, on the grid, and with the
//! snap key on the face's centre, corners and edges.

use super::*;

/// A point on the model's surface.
#[derive(Clone, Debug)]
pub(crate) struct Spot {
    pub(crate) at: Vec3,
    /// The turn whose Z axis points out of the surface.
    pub(crate) turn: Xform,
    /// The node the surface belongs to.
    pub(crate) owner: NodeId,
    pub(crate) mark: Option<SnapMark>,
}

impl App {
    /// The spot under `cursor`, `None` off the model. `free` (Alt) keeps to neither grid nor snaps.
    pub(crate) fn surface_spot(&self, view: &View, cursor: egui::Pos2, free: bool) -> Option<Spot> {
        let (at, triangle, normal) = self.surface_hit_under(view, cursor, &[])?;
        let owner = NodeId::from(self.evaluated.mesh.source(triangle));
        let face = if free { None } else { self.face_at(at, triangle, normal, &[]) };
        let caught = face.as_ref().filter(|_| self.snap_requested).and_then(|face| {
            let (at, how) = face.catch(view, cursor, DRAG_CATCH_PIXELS)?;
            Some(Spot { at, turn: face.aligned(Some(&how)), owner, mark: Some(face.mark(at)) })
        });
        Some(caught.unwrap_or_else(|| Spot {
            at: on_grid(at, Some(normal), if free { 0.0 } else { self.move_snap() }),
            turn: face.map_or_else(|| Xform::turn_z_to(normal), |face| face.aligned(None)),
            owner,
            mark: None,
        }))
    }
}
