//! Moving a drag onto what it snapped to.

use super::*;
use crate::gizmo::{Gizmo, Handle};
use simple3d_core::scene::NodeId;
use simple3d_geom::Vec3;

impl App {
    /// Snap the dragged node so one of its features lands on another body's feature under the pointer
    /// (issue 68). Returns the mark of what it caught, or `None` to keep the grid drag. The snap stays within
    /// what `handle` allows, so an axis drag never moves off its axis.
    pub(super) fn apply_geometry_snap(
        &mut self,
        id: NodeId,
        gizmo: &Gizmo,
        handle: Handle,
        view: &crate::view::View,
        cursor: egui::Pos2,
    ) -> Option<crate::snap::SnapMark> {
        let frame = *self.evaluated.node_frames.get(&id)?;
        let world_origin = frame.point(self.scene.node(id).position);
        let exclude = self.drag_subtree(id);
        // Keep only the components the handle governs, in the handle's frame so rotated axes are respected.
        let constrain = |wanted: Vec3| {
            let mut correction = Vec3::ZERO;
            for axis in handle.axes() {
                let dir = gizmo.axes[axis];
                correction = correction + dir * wanted.dot(dir);
            }
            correction
        };
        // Where every feature of the carried body currently is.
        let sources: Vec<Vec3> = std::iter::once(Vec3::ZERO)
            .chain(self.drag_feature_offsets().iter().copied())
            .map(|o| world_origin + o)
            .collect();
        // Alongside first; only when the body is near nothing does the feature under the pointer count.
        let (correction, target, node) = self
            .snap_alongside(view, &sources, &exclude, &constrain)
            .or_else(|| self.snap_at_pointer(view, cursor, &sources, &exclude, &constrain))?;
        let new_origin = world_origin + correction;
        let new_position = frame.inverse().point(new_origin);
        if let Some(node) = self.scene.get_mut(id) {
            node.position = new_position;
        }
        // The origin is no feature of the body, so it cannot touch anything.
        let moved: Vec<Vec3> = sources[1..].iter().map(|&p| p + correction).collect();
        // The status bar names what was caught, which the mark alone does not.
        if let Some(caught) = self.scene.get(node) {
            self.status = Status::Info(format!("Snapped to the {} of {}", target.kind.label(), caught.name));
        }
        Some(self.snap_mark(node, &target, &moved))
    }

    /// The mark for a snap onto `target` of body `node`: what was caught, plus every vertex, edge and
    /// face of that body the `moved` features of the carried body now sit on, so two faces brought
    /// together show the whole face met rather than one corner of it (issue 87).
    pub(super) fn snap_mark(
        &self,
        node: NodeId,
        target: &crate::snap::Feature,
        moved: &[Vec3],
    ) -> crate::snap::SnapMark {
        use crate::snap::FeatureKind;
        let Some(mesh) = self.body_mesh(node) else {
            return crate::snap::SnapMark::at(target.point);
        };
        let snaps = self.snaps_of(node, &mesh);
        // Coincidence to a micrometre, looked up in the neighbouring cells too so rounding at a cell
        // border cannot split two equal points.
        let placed: std::collections::HashSet<(i64, i64, i64)> =
            moved.iter().map(|&p| crate::snap::point_key(p)).collect();
        let touches = |p: Vec3| {
            let (x, y, z) = crate::snap::point_key(p);
            (-1..=1).any(|dx| (-1..=1).any(|dy| (-1..=1).any(|dz| placed.contains(&(x + dx, y + dy, z + dz)))))
        };
        let faces = snaps.faces.as_slice();
        // A face is met only where its corners are too: a smaller face whose centre happens to sit on
        // the carried body's would otherwise be outlined as if the two faces lay together.
        let face_met = |face: Option<u32>| {
            face.and_then(|f| faces.get(f as usize))
                .is_some_and(|outline| outline.iter().all(|&(a, b)| touches(a) && touches(b)))
        };
        let met = snaps.features.iter().filter(|feature| match (feature.kind, feature.span) {
            (FeatureKind::Vertex, _) => touches(feature.point),
            (FeatureKind::FaceCentre, _) => touches(feature.point) && face_met(feature.face),
            (FeatureKind::EdgeMidpoint, Some((a, b))) => touches(a) && touches(b),
            _ => false,
        });
        crate::snap::SnapMark::of(target.point, std::iter::once(target).chain(met).map(|feature| (feature, faces)))
    }

    /// The snap caught by bringing the body alongside another (issue 68): the least constrained move
    /// putting one of its features on another body's feature.
    ///
    /// Needed because the handle sits far out from the body, so pointer-based targets would overlap
    /// the bodies. Nearness is judged on screen, zoom-independently, with candidates bucketed by cell.
    pub(super) fn snap_alongside(
        &self,
        view: &crate::view::View,
        sources: &[Vec3],
        exclude: &[NodeId],
        constrain: &impl Fn(Vec3) -> Vec3,
    ) -> Option<(Vec3, crate::snap::Feature, NodeId)> {
        let cell = crate::snap::DRAG_CATCH_PIXELS;
        let mut buckets: std::collections::HashMap<(i32, i32), Vec<usize>> = std::collections::HashMap::new();
        let mut screens: Vec<Option<egui::Pos2>> = Vec::with_capacity(sources.len());
        for (index, point) in sources.iter().enumerate() {
            let screen = view.project(*point).map(|(at, _)| at);
            if let Some(at) = screen {
                buckets.entry(((at.x / cell).floor() as i32, (at.y / cell).floor() as i32)).or_default().push(index);
            }
            screens.push(screen);
        }
        // All near pairs, cheapest first, since the winner must also be visible, which costs a ray cast.
        let mut pairs: Vec<(f64, Vec3, crate::snap::Feature, usize)> = Vec::new();
        let bodies = self.snap_bodies(exclude);
        for (body, (node, mesh)) in bodies.iter().enumerate() {
            for feature in self.snaps_of(*node, mesh).features.iter() {
                let Some((at, _)) = view.project(feature.point) else { continue };
                let (cx, cy) = ((at.x / cell).floor() as i32, (at.y / cell).floor() as i32);
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        let Some(near) = buckets.get(&(cx + dx, cy + dy)) else { continue };
                        for &index in near {
                            let Some(source_at) = screens[index] else { continue };
                            if (source_at - at).length() > cell {
                                continue;
                            }
                            let correction = constrain(feature.point - sources[index]);
                            pairs.push((correction.length(), correction, *feature, body));
                        }
                    }
                }
            }
        }
        pairs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        pairs
            .into_iter()
            .find(|(_, _, feature, body)| self.faces_the_camera(view, feature, &bodies[*body].1))
            .map(|(_, correction, feature, body)| (correction, feature, bodies[body].0))
    }

    /// The snap caught by aiming: the feature under the pointer and whichever carried feature the
    /// handle lets reach it. The fallback to [`App::snap_alongside`], able to cross gaps; an empty
    /// group snaps its origin.
    pub(super) fn snap_at_pointer(
        &self,
        view: &crate::view::View,
        cursor: egui::Pos2,
        sources: &[Vec3],
        exclude: &[NodeId],
        constrain: &impl Fn(Vec3) -> Vec3,
    ) -> Option<(Vec3, crate::snap::Feature, NodeId)> {
        let (target, _, node) = self.nearest_feature_excluding(view, cursor, exclude)?;
        let mut best: Option<(Vec3, f64, f64)> = None;
        for source in sources {
            let correction = constrain(target.point - *source);
            // The remaining miss after the constrained move: zero when reachable.
            let miss = (*source + correction - target.point).length();
            // Among equally good features, prefer the least travel, not flying the body past the target.
            let travel = correction.length();
            const TIE: f64 = 1e-6;
            let better = match best {
                None => true,
                Some((_, best_miss, best_travel)) => {
                    miss < best_miss - TIE || ((miss - best_miss).abs() <= TIE && travel < best_travel)
                }
            };
            if better {
                best = Some((correction, miss, travel));
            }
        }
        best.map(|(correction, _, _)| (correction, target, node))
    }

    /// Put the dragged node's origin on the nearest grid line along each world axis the handle moves
    /// it on, with the snap key held and nothing else in reach. Only on the ground's grid; a workplane's
    /// grid is turned, and an axis the handle runs across at an angle is left alone.
    pub(super) fn apply_grid_snap(
        &mut self,
        id: NodeId,
        gizmo: &Gizmo,
        handle: Handle,
    ) -> Option<crate::snap::SnapMark> {
        if self.workplane().is_some() || !self.scene.settings.grid_visible {
            return None;
        }
        let spacing = self.scene.settings.grid_spacing;
        if spacing <= 0.0 {
            return None;
        }
        let frame = *self.evaluated.node_frames.get(&id)?;
        let mut world = frame.point(self.scene.node(id).position);
        let mut snapped = false;
        for axis in handle.axes() {
            let dir = gizmo.axes[axis];
            let Some(along) = (0..3).find(|&k| dir.get(k).abs() > 1.0 - 1e-9) else { continue };
            world.set(along, (world.get(along) / spacing).round() * spacing);
            snapped = true;
        }
        if !snapped {
            return None;
        }
        let position = frame.inverse().point(world);
        if let Some(node) = self.scene.get_mut(id) {
            node.position = position;
        }
        Some(crate::snap::SnapMark::at(world))
    }
}
