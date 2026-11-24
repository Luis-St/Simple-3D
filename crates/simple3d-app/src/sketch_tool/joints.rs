//! Ends a new curve was put on, shared with the curve already there.

use super::*;

impl SketchTool {
    /// After `click`: a curve put on an existing point shares it. The joint is marked, and with Ctrl
    /// held, which otherwise infers nothing, the status says the end still joined.
    pub(crate) fn note_joint(&mut self, click: Click, newest_curve: CurveId) {
        let Some(point) = click.point else { return };
        let made = self.sketch.curves.iter().any(|c| c.id > newest_curve && c.shape.points().contains(&point));
        let pending = self.clicks.iter().any(|c| c.point == Some(point));
        if !(made || pending) {
            return;
        }
        if !self.joined.contains(&point) {
            self.joined.push(point);
        }
        if self.free {
            self.note = Some("Drawing freely with Ctrl, but the curve still joined the end it met".into());
        }
    }
}
