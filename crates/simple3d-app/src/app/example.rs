//! The model the start card opens: small, and made of the things a first model needs.

use super::*;
use simple3d_core::config::{HoleHead, HoleSettings, SCREW_SIZES};
use simple3d_core::primitive::ParamValue;
use simple3d_core::scene::{Anchor, GroupOp, NodeId};
use simple3d_geom::Vec3;

impl App {
    /// Put the example, an angle bracket with four M4 holes, into the document as one undo step.
    pub(crate) fn load_example(&mut self) {
        self.edit("Open the example", None);
        let root = self.scene.root();
        let index = self.scene.node(root).children.len();
        let bracket = self.scene.add_group(GroupOp::Union, root, index);
        if let Some(node) = self.scene.get_mut(bracket) {
            node.name = "Bracket".to_string();
        }
        self.example_box(bracket, "Base", [60.0, 40.0, 5.0], Vec3::ZERO);
        self.example_box(bracket, "Back", [60.0, 5.0, 40.0], Vec3::new(0.0, 17.5, 0.0));
        for x in [-18.0, 18.0] {
            // Down through the base, and from the front through the back.
            self.example_hole(bracket, "Base hole", Vec3::new(x, -5.0, 2.5), Vec3::ZERO);
            self.example_hole(bracket, "Back hole", Vec3::new(x, 17.5, 25.0), Vec3::new(90.0, 0.0, 0.0));
        }
        self.select_only(bracket);
        self.frame_when_evaluated = true;
        self.status = Status::Info("The example: click a part in the outliner and change its numbers".into());
    }

    fn example_box(&mut self, parent: NodeId, name: &str, [width, depth, height]: [f64; 3], at: Vec3) {
        let values = [("width", width), ("depth", depth), ("height", height)];
        self.example_part(parent, "box", name, &values.map(|(key, mm)| (key, ParamValue::Length(mm))), |node| {
            node.anchor = Anchor::Base;
            node.position = at;
        });
    }

    fn example_hole(&mut self, parent: NodeId, name: &str, at: Vec3, rotation: Vec3) {
        let hole = HoleSettings { head: HoleHead::Countersunk, ..HoleSettings::default() }.for_screw(&SCREW_SIZES[1]);
        self.example_part(parent, "screw_hole", name, &hole.params(5.0), |node| {
            node.anchor = Anchor::Centre;
            node.negative = true;
            (node.position, node.rotation) = (at, rotation);
        });
    }

    fn example_part(
        &mut self,
        parent: NodeId,
        type_id: &str,
        name: &str,
        values: &[(&'static str, ParamValue)],
        place: impl FnOnce(&mut simple3d_core::scene::Node),
    ) {
        let index = self.scene.node(parent).children.len();
        let Some(node) = self.scene.add_primitive(type_id, parent, index).and_then(|id| self.scene.get_mut(id)) else {
            return;
        };
        node.name = name.to_string();
        if let (Some(spec), Some(params)) = (node.spec(), node.params_mut()) {
            *params = spec.params_with(values);
        }
        place(node);
    }
}
