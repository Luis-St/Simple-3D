//! Drilling: which object a hole goes into, how deep through is, and the node it becomes.

use super::*;
use simple3d_core::scene::{Anchor, NodeId};
use simple3d_core::xform::Xform;
use simple3d_geom::Vec3;

impl App {
    /// Drill at `spot` with the kept settings, as one undo step. The hole is selected, so its place and
    /// size can be typed in the properties panel.
    pub(crate) fn drill(&mut self, spot: &Spot) -> Option<NodeId> {
        let Some(object) = self.drilled_object(spot.owner) else {
            self.status = Status::Warning("That face belongs to a negative part; click the object it cuts".into());
            return None;
        };
        let hole = self.settings.last_hole;
        let into = spot.turn.axis(2) * -1.0;
        let length = if hole.through { self.depth_through(object, spot.at, into)? + OVERRUN } else { hole.depth };
        let name = self.scene.node(object).name.clone();

        self.edit("Drill a hole", None);
        let group = self.group_to_drill(object)?;
        let index = self.scene.node(group).children.len();
        let id = self.scene.add_primitive("screw_hole", group, index)?;
        let inverse = self.child_frame(group).inverse();
        let turn = inverse.compose(&spot.turn);
        // The shape stands on its middle, with its head at the top.
        let position = inverse.point(spot.at + into * (length / 2.0));
        if let Some(node) = self.scene.get_mut(id) {
            node.anchor = Anchor::Centre;
            node.negative = true;
            node.position = position;
            node.rotation = Xform::rotation_of_axes(turn.axis(0), turn.axis(1), turn.axis(2));
            if let (Some(spec), Some(params)) = (node.spec(), node.params_mut()) {
                *params = spec.params_with(&hole.params(length));
            }
        }
        self.collapsed.remove(&group);
        self.select_only(id);
        self.touch();
        self.status = Status::Info(format!("Drilled a hole into {name}; click for another, Escape when done"));
        Some(id)
    }

    /// The object `owner` is part of, as it stands at the top of the tree: a hole goes through all of
    /// it, or an overlapping part would fill it again. `None` if that is a negative part itself.
    fn drilled_object(&self, owner: NodeId) -> Option<NodeId> {
        let root = self.scene.root();
        let mut at = owner;
        loop {
            let parent = self.scene.get(at)?.parent?;
            if parent == root {
                return Some(at).filter(|&id| !self.scene.node(id).negative);
            }
            at = parent;
        }
    }

    /// How far the object reaches from `at` along `into`.
    fn depth_through(&self, object: NodeId, at: Vec3, into: Vec3) -> Option<f64> {
        let mesh = self.body_mesh(object)?;
        mesh.positions.iter().map(|&p| (p - at).dot(into)).reduce(f64::max).filter(|depth| *depth > 0.0)
    }

    /// The group the hole goes into: the object if it is one, unless its scale would stretch the hole,
    /// else a new one round it.
    fn group_to_drill(&mut self, object: NodeId) -> Option<NodeId> {
        let node = self.scene.node(object);
        if node.is_group() && node.scale == Vec3::new(1.0, 1.0, 1.0) {
            return Some(object);
        }
        let name = format!("{} with holes", node.name);
        let group = self.group_keeping_world(&[object])?;
        if let Some(node) = self.scene.get_mut(group) {
            node.name = name;
        }
        Some(group)
    }
}
