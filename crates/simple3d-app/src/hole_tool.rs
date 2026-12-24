//! The hole tool: pick what to drill, then click a face for each hole.
//!
//! A hole is a screw hole shape marked as a negative part, so it stays a shape with dimensions of its
//! own. A negative part cuts everything beside it and does not follow any of it, so a hole goes into a
//! group with the object it is drilled in: the object's own group, or one made round it. The tool
//! stays out for the next hole. A non-modal [in-place popup](crate::popup).

mod drill;
mod overlay;
mod pointer;
pub(crate) use overlay::draw;
pub(crate) use pointer::{interact, wants_pointer};
mod window;
pub(crate) use window::show;
#[cfg(test)]
mod tests;

use crate::app::{App, Status};
use crate::place_tool::Spot;

/// The popup's key, which also remembers where it was dragged.
const KEY: &str = "hole-tool";

/// The window width: a labelled choice of three heads.
const WIDTH: f32 = 340.0;

/// How far a through hole runs past the object's far side, in millimetres, so rounding leaves no film
/// over its end. Nothing else is there to be cut, since the hole is grouped with the object alone.
const OVERRUN: f64 = 1.0;

/// The tool while its window is open; what it drills is kept in the settings.
#[derive(Clone, Debug, Default)]
pub struct HoleTool {
    /// Where a click would drill, followed every frame.
    pub(crate) spot: Option<Spot>,
}

impl App {
    /// Open the tool, or put it away if it is out.
    pub fn toggle_hole_tool(&mut self) {
        if self.hole_tool.is_some() {
            self.close_hole_tool();
        } else {
            self.open_hole_tool();
        }
    }

    pub(crate) fn open_hole_tool(&mut self) {
        // These take the viewport's clicks too, so only one is out.
        self.put_click_tools_away();
        self.hole_tool = Some(HoleTool::default());
        self.status = Status::Info("Hole: click a face to drill into it; Escape when done".into());
    }

    pub(crate) fn close_hole_tool(&mut self) {
        self.hole_tool = None;
        self.snap_indicator = None;
    }
}
