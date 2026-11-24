//! Cut, copy, paste, duplicate, delete and group.

use super::*;
use simple3d_core::clipboard::{self};
use simple3d_core::scene::NodeId;

impl App {
    pub(crate) fn after_history(&mut self, message: &str) {
        // An undone copy's id may come back as another node, so no move is repeated across history.
        self.last_duplicate.clear();
        self.selection.retain(|id| self.scene.contains(*id));
        self.fields.clear();
        self.rename = None;
        self.dirty = true;
        self.status = Status::Info(message.into());
    }

    pub(super) fn copy_selection(&mut self, cut: bool) {
        let Some(mut clip) = clipboard::copy(&self.scene, &self.selection) else {
            self.status = Status::Info("Nothing to copy".into());
            return;
        };
        clip.origin = Some(self.project.origin);
        // Held in world terms, so a paste into a moved group keeps where the copy stood.
        let tops = clipboard::copied_tops(&self.scene, &self.selection);
        for (data, id) in clip.nodes.iter_mut().zip(tops) {
            let parent = self.scene.node(id).parent.unwrap_or(self.scene.root());
            let world = simple3d_core::scene::rebased_placement(
                data.position,
                data.rotation,
                data.scale,
                self.child_frame(parent),
                simple3d_core::xform::Xform::IDENTITY,
            );
            (data.position, data.rotation, data.scale) = (world.position, world.rotation, world.scale);
        }
        let count = clip.nodes.len();
        let what = match clip.nodes.as_slice() {
            [only] => only.name.clone(),
            nodes => format!("{} nodes", nodes.len()),
        };
        self.clipboard_text = Some(format!("Simple 3D: {what}"));
        self.clipboard.set(clip);
        if cut {
            // Cut is its own undoable step, so nothing is lost without a paste (spec section 8.1).
            self.edit("Cut", None);
            let doomed: Vec<NodeId> = self.top_level_selection();
            for id in doomed {
                self.scene.remove(id);
            }
            self.clear_selection();
            self.status = Status::Info(format!("Cut {count} node{}", crate::ui::plural(count)));
        } else {
            self.status = Status::Info(format!("Copied {count} node{}", crate::ui::plural(count)));
        }
    }

    pub(super) fn paste(&mut self) {
        let Some(clip) = self.clipboard.get() else {
            self.status = Status::Info("The clipboard is empty".into());
            return;
        };
        // A component cannot be pasted into itself or one it holds (issue 113).
        if let Err(why) = self.clip_fits_here(&clip) {
            self.status = Status::Warning(why);
            return;
        }
        let (clip, made) = self.bring_in_components(&clip);
        self.edit("Paste", None);
        // Components brought in by a paste from elsewhere go again on undo.
        if !made.is_empty() {
            self.history.mark_created(&made);
        }
        let target = self.primary();
        let created = clipboard::paste(&mut self.scene, &clip, target);
        if created.is_empty() {
            self.status = Status::Warning("Nothing could be pasted".into());
            return;
        }
        // The clip is in world terms: each copy keeps its world place under its new parent.
        for &id in &created {
            let parent = self.scene.node(id).parent.unwrap_or(self.scene.root());
            let frame = self.child_frame(parent);
            if let Some(node) = self.scene.get_mut(id) {
                node.rebase(simple3d_core::xform::Xform::IDENTITY, frame);
            }
        }
        // A pattern pasted into can now be sized (issue 67).
        self.size_fresh_patterns();
        // Left selected, so a nudge or drag can follow.
        self.selection = created;
        self.on_selection_changed();
        self.status = Status::Info("Pasted".into());
    }

    /// Copy the top of the selection in place; with `repeat`, a copy moved since the last duplicate is
    /// copied on as far again (issue 121).
    pub(super) fn duplicate(&mut self, repeat: bool) {
        self.repeat_hold = false;
        let targets = self.top_level_selection();
        if targets.is_empty() {
            self.status = Status::Info("Nothing to duplicate".into());
            return;
        }
        // Read before the copies exist: a copy moved since the last duplicate goes on as far again (issue 121).
        let steps: Vec<_> = targets.iter().map(|&id| self.repeated_step(id).filter(|_| repeat)).collect();
        // Duplicate leaves the clipboard alone (spec section 8.1).
        self.edit("Duplicate", None);
        let mut created = Vec::new();
        let mut made = Vec::new();
        for (id, step) in targets.into_iter().zip(&steps) {
            if let Some(copy) = self.scene.duplicate(id) {
                if let (Some((position, rotation)), Some(node)) = (step, self.scene.get_mut(copy)) {
                    node.position = *position;
                    node.rotation = *rotation;
                }
                created.push(copy);
                made.push((id, copy));
            }
        }
        self.last_duplicate = made;
        self.size_fresh_patterns();
        if !created.is_empty() {
            self.selection = created;
            self.on_selection_changed();
        }
        let repeated = steps.iter().flatten().count();
        self.status = Status::Info(match (repeat, repeated) {
            (false, _) => "Duplicated".into(),
            (true, 0) => "Duplicated in place: move a fresh copy first, and the next copy repeats that move".into(),
            (true, _) => "Duplicated, moved on as far as the last copy was".into(),
        });
    }

    pub(super) fn delete_selection(&mut self) {
        let targets: Vec<NodeId> =
            self.top_level_selection().into_iter().filter(|id| *id != self.scene.root()).collect();
        if targets.is_empty() {
            self.status = Status::Info("Nothing to delete".into());
            return;
        }
        // Deleting a group may or may not take its children, so the outliner asks in place.
        let holds_children = |id: &NodeId| {
            (self.scene.node(*id).is_group() || self.scene.node(*id).is_split())
                && !self.scene.node(*id).children.is_empty()
        };
        if targets.iter().any(holds_children) {
            self.pending_delete = Some(targets);
            return;
        }
        self.delete_now(&targets, false);
    }

    /// How many nodes the pending deletion would remove if the children go too.
    pub fn pending_delete_count(&self) -> usize {
        let Some(targets) = &self.pending_delete else { return 0 };
        targets.iter().map(|id| 1 + self.scene.descendants(*id).len()).sum()
    }

    /// Carry out the pending deletion; `promote` keeps the children by moving them into the group's place.
    pub fn confirm_delete(&mut self, promote: bool) {
        let Some(targets) = self.pending_delete.take() else { return };
        self.delete_now(&targets, promote);
    }

    pub fn cancel_delete(&mut self) {
        if self.pending_delete.take().is_some() {
            self.status = Status::Info("Nothing deleted".into());
        }
    }

    pub(super) fn delete_now(&mut self, targets: &[NodeId], promote: bool) {
        self.edit("Delete", None);
        let mut promoted = 0;
        for id in targets {
            if promote {
                // Into the group's slot in order, so the tree reads the same minus one level.
                let node = self.scene.node(*id);
                let children = node.children.clone();
                if let Some(parent) = node.parent {
                    let at = self.scene.node(parent).children.iter().position(|c| c == id).unwrap_or(0);
                    // The group's own transform goes with it, so each child takes it on to stay put.
                    let (from, to) = (self.child_frame(*id), self.child_frame(parent));
                    for (offset, child) in children.iter().enumerate() {
                        if self.scene.reparent(*child, parent, at + offset).is_ok() {
                            if let Some(node) = self.scene.get_mut(*child) {
                                node.rebase(from, to);
                            }
                            promoted += 1;
                        }
                    }
                }
            }
            self.scene.remove(*id);
        }
        self.clear_selection();
        let removed = targets.len();
        self.status = Status::Info(if promote {
            format!("Deleted {removed} group{}, kept {promoted} child{}", plural(removed), children_plural(promoted))
        } else {
            format!("Deleted {removed} node{}", plural(removed))
        });
    }

    pub(super) fn group_selection(&mut self) {
        if self.selection.is_empty() {
            self.status = Status::Info("Select something to group".into());
            return;
        }
        self.edit("Group", None);
        match self.group_keeping_world(&self.selection.clone()) {
            Some(group) => {
                self.select_only(group);
                self.status = Status::Info("Grouped".into());
            }
            None => self.status = Status::Warning("That selection cannot be grouped".into()),
        }
    }

    /// [`Scene::group_selection`], with every node moved from another level rebased so it stays
    /// where it stands in the world.
    ///
    /// [`Scene::group_selection`]: simple3d_core::scene::Scene::group_selection
    pub(crate) fn group_keeping_world(&mut self, selection: &[NodeId]) -> Option<NodeId> {
        let frames: Vec<(NodeId, simple3d_core::xform::Xform)> =
            selection.iter().filter_map(|&id| Some((id, self.child_frame(self.scene.get(id)?.parent?)))).collect();
        let group = self.scene.group_selection(selection)?;
        // The new group stands at its parent's origin, and has not been evaluated yet.
        let parent = self.scene.node(group).parent.unwrap_or(self.scene.root());
        let inside = self.child_frame(parent);
        for (id, from) in frames {
            if self.scene.get(id).and_then(|node| node.parent) == Some(group) {
                if let Some(node) = self.scene.get_mut(id) {
                    node.rebase(from, inside);
                }
            }
        }
        Some(group)
    }
}
