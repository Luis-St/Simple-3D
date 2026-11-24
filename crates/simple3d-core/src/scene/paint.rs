//! The colour a node ends up with, and painting a subtree.

use super::*;
impl Scene {
    /// A node's paint: its own, else its nearest painted ancestor's, else none. Painting a group
    /// paints everything in it that has no colour of its own.
    pub fn effective_colour(&self, id: NodeId) -> Option<Colour> {
        let mut at = Some(id);
        while let Some(node) = at.and_then(|id| self.nodes.get(&id)) {
            if node.colour.is_some() {
                return node.colour;
            }
            at = node.parent;
        }
        None
    }

    /// Whether this node, or anything under it, carries a colour of its own --
    /// which is exactly when clearing has anything to do. A node that merely
    /// inherits its colour from a group above it has nothing of its own to
    /// clear, and offering to clear it would be a control that does nothing.
    pub fn subtree_is_painted(&self, id: NodeId) -> bool {
        let mut stack = vec![id];
        while let Some(at) = stack.pop() {
            let Some(node) = self.nodes.get(&at) else { continue };
            if node.colour.is_some() {
                return true;
            }
            stack.extend(node.children.iter().copied());
        }
        false
    }

    /// Paint a node, and with it everything under it that has no colour of its own: a shape
    /// painted on its own keeps its colour, so the outliner and properties can show which colour
    /// each child shows. Passing `None` strips the colour from the subtree entirely.
    pub fn paint_subtree(&mut self, id: NodeId, colour: Option<Colour>) {
        if colour.is_some() {
            if let Some(node) = self.nodes.get_mut(&id) {
                node.colour = colour;
            }
            return;
        }
        let mut stack = vec![id];
        while let Some(at) = stack.pop() {
            let Some(node) = self.nodes.get_mut(&at) else { continue };
            node.colour = None;
            stack.extend(node.children.iter().copied());
        }
    }

    /// The effective segment count for a node: its own override, else the
    /// scene default.
    pub fn segments_for(&self, id: NodeId) -> u32 {
        self.nodes.get(&id).and_then(|n| n.segments).unwrap_or(self.settings.default_segments).clamp(3, 512)
    }
}
