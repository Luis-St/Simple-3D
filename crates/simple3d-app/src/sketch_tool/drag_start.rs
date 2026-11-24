//! Taking hold of the selection for a drag in the sketch, and why copied model edges stay put.

use super::*;
use crate::view::View;

/// Why nothing moved when only copied model edges were dragged.
pub(crate) const COPIED: &str = "Copied model edges follow the model, so they cannot be moved, changed or trimmed here";

/// Whether the selection is only copied model edges and their points.
pub(crate) fn copied(tool: &SketchTool) -> bool {
    !tool.selection.is_empty()
        && tool.selection.iter().all(|pick| match *pick {
            Pick::Curve(id) => tool.sketch.curve(id).is_some_and(|c| c.reference),
            Pick::Point(id) => tool.sketch.point(id).is_some_and(|p| p.fixed),
            Pick::Constraint(_) => false,
        })
}

/// Start dragging the selection's free points; `false` when none of them can move.
pub(crate) fn start_drag(tool: &mut SketchTool, view: &View, cursor: egui::Pos2) -> bool {
    let Some(start) = tool.under(view, cursor) else { return false };
    let mut ids: Vec<PointId> = Vec::new();
    for pick in &tool.selection {
        match *pick {
            Pick::Point(id) => ids.push(id),
            Pick::Curve(id) => ids.extend(tool.sketch.curve(id).map(|c| c.shape.points()).unwrap_or_default()),
            Pick::Constraint(_) => {}
        }
    }
    ids.sort_unstable();
    ids.dedup();
    let points = ids
        .into_iter()
        .filter_map(|id| tool.sketch.point(id).filter(|p| !p.fixed).map(|p| (id, p.at)))
        .collect::<Vec<_>>();
    if points.is_empty() {
        return false;
    }
    tool.drag = Some(Dragging { start, points, before: tool.sketch.clone() });
    true
}
