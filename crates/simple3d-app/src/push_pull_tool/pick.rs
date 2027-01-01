//! The face picked with a click: kept for the popup to take its distance, and dragged on from there.

use super::*;
use crate::app::{App, Status};
use crate::view::View;
use simple3d_geom::Vec3;
use std::sync::Arc;

impl PushPull {
    /// The sweep to show: the one being dragged, else the picked face's.
    pub(crate) fn shown(&self) -> Option<&PushDrag> {
        self.drag.as_ref().or(self.picked.as_ref())
    }
}

impl App {
    fn push_mesh(&self) -> usize {
        Arc::as_ptr(&self.evaluated.mesh) as usize
    }

    /// Pick `target` for the popup, its distance field ready to be typed into.
    pub(crate) fn pick_push_target(&mut self, target: Target, grab: Vec3) {
        let pick = PushDrag { target, grab, press: egui::Pos2::ZERO, from: 0.0, distance: 0.0, prism: None };
        self.push_pull.picked = Some(pick);
        self.push_pull.picked_on = self.push_mesh();
        // A number half typed for the last face is not this one's.
        self.fields.forget(window::distance_id());
        self.fields.open_typing(window::distance_id());
        self.status = Status::Info("Push / pull: type how far and press Enter, or drag the face".into());
    }

    /// Let go of a picked face once the model has changed, since it may have gone with the change.
    pub(crate) fn drop_stale_pick(&mut self) {
        if self.push_pull.picked.is_some() && self.push_pull.picked_on != self.push_mesh() {
            self.push_pull.picked = None;
        }
    }

    /// A drag of the picked face going on from its distance, when `press` is on the solid it sweeps or
    /// on the face itself.
    pub(super) fn drag_of_pick(&mut self, view: &View, press: egui::Pos2) -> Option<PushDrag> {
        let picked = self.push_pull.picked.as_ref()?;
        let (origin, direction) = view.ray(press);
        let model = crate::pick::ray_mesh_triangle(&self.evaluated.mesh, origin, direction).map(|(t, _)| t);
        let solid = picked
            .swept()
            .and_then(|mesh| crate::pick::ray_mesh_triangle(&Arc::new(mesh), origin, direction))
            .map(|(t, _)| t)
            .filter(|t| model.is_none_or(|m| *t <= m + 1e-6));
        let grab = match solid {
            Some(t) => origin + direction * t,
            None => {
                let (target, at) = self.push_target_under(view, press)?;
                target.ok().filter(|target| target.same(&picked.target))?;
                at
            }
        };
        let drag = PushDrag { grab, press, from: picked.distance, ..picked.clone() };
        // A field still open would write its number over the drag's.
        self.fields.forget(window::distance_id());
        Some(drag)
    }

    /// Push or pull the picked face by the popup's distance.
    pub(crate) fn apply_push_pick(&mut self) {
        match self.push_pull.picked.take_if(|picked| picked.distance.abs() >= 1e-9) {
            Some(picked) => interact::commit(self, picked),
            None => self.status = Status::Info("Push / pull: type how far, out is positive and in is negative".into()),
        }
    }
}
