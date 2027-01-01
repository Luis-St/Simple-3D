//! The solid a drag would make, drawn in the picture where the bodies in front can hide it.

use super::*;
use crate::raster::Rgba;
use crate::render::{Palette, Renderable};
use simple3d_core::xform::Xform;
use simple3d_geom::push_pull::extrude_outline;
use simple3d_geom::Mesh;
use std::sync::Arc;

impl PushDrag {
    /// Remake the swept solid for the current distance, in world space; none at zero.
    pub(crate) fn sweep(&mut self) {
        if self.prism.as_ref().is_some_and(|(at, _)| *at == self.distance) {
            return;
        }
        self.prism = self.swept().map(|mesh| (self.distance, Arc::new(Renderable::surface_with_edges(&mesh))));
    }

    /// The solid swept for the current distance, in world space; none at zero.
    pub(crate) fn swept(&self) -> Option<Mesh> {
        let face = self.target.plane();
        let mut mesh = extrude_outline(self.target.outline(), self.distance.abs());
        if mesh.indices.is_empty() {
            return None;
        }
        // A pull sweeps into the model; mirroring the sweep turns the faces inside out, so they are
        // turned back.
        let sign = self.distance.signum();
        for p in mesh.positions.iter_mut() {
            *p = face.origin + face.u * p.x + face.v * p.y + face.normal * (p.z * sign);
        }
        if sign < 0.0 {
            mesh.flip_winding();
        }
        Some(mesh)
    }
}

/// The dragged or picked solid as a template for the renderer: green where it adds, red where it cuts.
/// Takes the tool alone, as the picture is drawn while the app's other fields are borrowed.
pub(crate) fn template<'a>(tool: &'a PushPull, palette: &Palette) -> Option<(&'a Renderable, Xform, Option<Rgba>)> {
    let drag = tool.shown()?;
    let (distance, prism) = drag.prism.as_ref()?;
    let colour = if drag.target.cuts(*distance) { palette.reduction } else { palette.extrusion };
    Some((&**prism, Xform::IDENTITY, Some(colour)))
}
