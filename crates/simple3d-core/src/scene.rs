//! The node tree (spec section 3) and every structural edit. An arena keyed by stable ids that survive
//! save/load, reparenting and undo; `BTreeMap` for deterministic evaluation (section 5.2).

mod naming;
pub use naming::{copy_name, free_name, is_default_name};
mod colour;
pub use colour::{colour_tag, Colour};
mod group_op;
pub use group_op::{Anchor, GroupOp};
mod body;
pub use body::{Body, ExportBody};
mod node;
pub use node::{Node, Visibility};
mod mirror;
mod node_read;
pub use mirror::{rebased_placement, Mirrored};
mod view_settings;
pub use view_settings::{AxisStyle, PreviewViewport, SectionKeep, SectionView};
mod settings;
pub use settings::SceneSettings;
mod camera;
pub use camera::Camera;
mod workplane;
pub use workplane::{Workplane, WorkplaneId};
mod component;
pub use component::{link, reaches, ComponentId, Components, ROOT_COMPONENT};
mod access;
mod add;
mod arrange;
mod collection;
mod edit;
mod export_body;
mod extrusion;
pub use extrusion::{extrusion_params, CapturedFace, Placing, EXTRUSION_PARAMS};
mod face_edit;
pub use face_edit::FaceEdit;
mod object_edit;
pub use object_edit::ObjectEdit;
mod round_edit;
mod round_extract;
mod round_holders;
mod round_join;
pub use round_edit::{RoundEdit, RoundKind};
pub use round_join::RoundJoin;
mod feature;
mod node_data;
mod paint;
mod rebuild;
pub use feature::{
    feature_mesh, feature_param_shown, feature_params, feature_specs, profile_outlines, Feature, Profile, RevolveAxis,
    EXTENTS, EXTRUDE_PARAMS, REVOLVE_PARAMS,
};
mod sketch;
pub use sketch::{new_link, sketch_frame};
mod split;
mod subtree;
pub use node_data::NodeData;
#[cfg(test)]
mod tests;

use simple3d_geom::Vec3;
use std::collections::BTreeMap;

pub type NodeId = u64;

fn is_off(section: &SectionView) -> bool {
    *section == SectionView::default()
}

fn is_no_change(mode: &PreviewViewport) -> bool {
    *mode == PreviewViewport::NoChange
}

fn default_snap_step() -> f64 {
    1.0
}

fn all_axes() -> [bool; 3] {
    [true; 3]
}

#[derive(Clone, Debug)]
pub struct Scene {
    nodes: BTreeMap<NodeId, Node>,
    root: NodeId,
    next_id: NodeId,
    pub settings: SceneSettings,
    pub camera: Camera,
    /// Integrated components, recursively (issue 113; see [`component`]). Filled from the project, kept by
    /// undo, never saved with the scene.
    pub components: std::sync::Arc<Components>,
}

impl Default for Scene {
    fn default() -> Self {
        Scene::new()
    }
}

fn default_true() -> bool {
    true
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[allow(non_snake_case)]
fn Vec3_zero() -> Vec3 {
    Vec3::ZERO
}

#[allow(non_snake_case)]
fn Vec3_one() -> Vec3 {
    Vec3::ONE
}

fn is_unit_scale(scale: &Vec3) -> bool {
    *scale == Vec3::ONE
}
