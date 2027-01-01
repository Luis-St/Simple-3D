//! Typing a gesture's sizes: a number typed while drawing goes into the boxes beside the pointer, Tab
//! goes to the next one and Enter puts the click down. What is typed stays put while the pointer sets
//! the rest, and a click takes it too. The typed lengths are held by dimensions, so they stay as
//! typed and can be changed later.

use super::infer::Infer;
use super::shapes::gap;
use super::sizes::{Hold, Plan, Size};
use super::*;
use crate::app::{App, Status};
use crate::view::View;
use simple3d_core::unit::{parse_entry_plain, parse_length, Unit};

/// Two places this close, in millimetres, are one.
const SAME: f64 = 1e-9;

/// The sizes being typed for the next click.
#[derive(Default)]
pub(crate) struct SizeEntry {
    /// Whether the keyboard goes to the boxes.
    pub(crate) open: bool,
    /// What is typed in each; empty for one the pointer sets.
    pub(crate) typed: [String; 2],
    /// The box being typed into.
    pub(crate) active: usize,
    /// Typed lengths waiting for the click that adds what they measure.
    holds: Vec<Hold>,
}

impl SizeEntry {
    /// Forget what is typed, keeping the sizes of earlier clicks.
    fn empty(&mut self) {
        *self = SizeEntry { holds: std::mem::take(&mut self.holds), ..SizeEntry::default() };
    }
}

/// The number `text` stands for, or `None` when it is none.
pub(crate) fn parse(text: &str, size: Size, unit: Unit) -> Option<f64> {
    let value = match size.angle {
        true => parse_entry_plain(text).filter(|entry| !entry.relative)?.value,
        false => parse_length(text, unit)?,
    };
    value.is_finite().then_some(value)
}

/// What a line from `from` to `to` typed at `angle` degrees infers: level or upright when it is.
fn level(from: [f64; 2], to: [f64; 2], angle: f64) -> Vec<Infer> {
    match angle.rem_euclid(180.0) {
        0.0 => vec![Infer::Horizontal { from, to }],
        90.0 => vec![Infer::Vertical { from, to }],
        _ => Vec::new(),
    }
}

impl SketchTool {
    /// What the next click of the gesture in progress sets, if that is a size.
    pub(crate) fn plan(&self) -> Option<Plan> {
        super::sizes::plan(self.draw, &self.clicks)
    }

    /// The readable sizes typed so far.
    fn typed_sizes(&self, plan: &Plan) -> [Option<f64>; 2] {
        let mut out = [None; 2];
        for (k, size) in plan.sizes().into_iter().enumerate() {
            out[k] = parse(&self.entry.typed[k], size, self.unit);
        }
        out
    }

    /// Where a drawing click lands and what it infers: where it is aimed, then where the sizes typed
    /// put it.
    pub(crate) fn drawing_click(
        &self,
        view: &View,
        cursor: egui::Pos2,
        spacing: Option<f64>,
    ) -> Option<(Click, Vec<Infer>)> {
        self.aimed_click(view, cursor, spacing).map(|(click, inferred)| self.sized(click, inferred))
    }

    /// `click` moved to where the typed sizes put it, with what it then still infers.
    pub(crate) fn sized(&self, click: Click, inferred: Vec<Infer>) -> (Click, Vec<Infer>) {
        let Some(plan) = self.plan().filter(|_| self.entry.open) else { return (click, inferred) };
        let typed = self.typed_sizes(&plan);
        if typed == [None; 2] {
            return (click, inferred);
        }
        let at = plan.place(click.at, typed);
        let point = self.sketch.points.iter().find(|p| gap(p.at, at) < SAME).map(|p| p.id);
        let inferred = match (self.draw, typed[1]) {
            // A typed angle along an axis holds the line there, as drawing it so would.
            (Draw::Line, Some(angle)) if !self.free => level(self.clicks[self.clicks.len() - 1].at, at, angle),
            (Draw::Line, None) => {
                inferred.into_iter().filter(|i| i.waits_at().is_none()).map(|i| i.ending(at)).collect()
            }
            _ => Vec::new(),
        };
        (Click { at, point }, inferred)
    }

    /// Take a drawing click, from the pointer or Enter, with its typed sizes; why not, when they
    /// cannot be drawn, leaving the gesture as it was.
    pub(crate) fn take_click(&mut self, click: Click, inferred: Vec<Infer>) -> Option<Status> {
        let Some(plan) = self.plan().filter(|_| self.entry.open) else {
            self.place_click(click, inferred);
            return None;
        };
        let typed = self.typed_sizes(&plan);
        for (k, size) in plan.sizes().into_iter().enumerate() {
            let text = self.entry.typed[k].trim();
            if !text.is_empty() && typed[k].is_none() {
                self.entry.active = k;
                return Some(Status::Warning(format!(
                    "\"{text}\" is not a number for the {}",
                    size.label.to_lowercase()
                )));
            }
            if typed[k].is_some_and(|v| v.abs() < SAME) && !matches!((plan, size.angle), (Plan::Polar { .. }, true)) {
                self.entry.active = k;
                return Some(Status::Warning(format!("The {} must be more than zero", size.label.to_lowercase())));
            }
        }
        let (clicks, newest, holds) = (self.clicks.clone(), self.newest_curve(), self.entry.holds.clone());
        self.entry.holds.extend(plan.holds(self.draw, click.at, typed));
        self.place_click(click, inferred);
        let stuck = self.clicks.is_empty() || self.clicks.len() == clicks.len();
        if stuck && self.newest_curve() == newest {
            // The click that should have added something did not: kept as it was, to type again.
            (self.clicks, self.entry.holds) = (clicks, holds);
            return Some(Status::Warning("Nothing can be drawn with those sizes".into()));
        }
        self.entry.empty();
        None
    }

    /// Put the click down, and once it adds curves, the dimensions of the sizes typed for them, as
    /// part of the same undo step.
    fn place_click(&mut self, click: Click, inferred: Vec<Infer>) {
        let newest = self.newest_curve();
        self.click_inferred(click, inferred);
        if self.newest_curve() == newest {
            return;
        }
        let mut added = false;
        for hold in std::mem::take(&mut self.entry.holds) {
            if let Some(kind) = hold.kind(&self.sketch, newest) {
                added |= self.sketch.constrain(kind).is_ok();
            }
        }
        if added {
            self.refresh();
        }
    }

    fn newest_curve(&self) -> CurveId {
        self.sketch.curves.iter().map(|c| c.id).max().unwrap_or(0)
    }

    /// Put the click down where the pointer and the typed sizes have it.
    fn enter_sizes(&mut self, view: &View, spacing: Option<f64>) -> Option<Status> {
        let aim = self.aim?;
        let (click, inferred) = self.drawing_click(view, aim, spacing)?;
        self.take_click(click, inferred)
    }
}

impl App {
    /// The keys typed into a gesture's sizes; `true` when they were taken. A digit opens the boxes, and
    /// every key goes to them from then on, so a unit's letters do not pick tools.
    pub(crate) fn size_keys(&mut self, ctx: &egui::Context) -> bool {
        let view = self.current_view();
        let spacing = super::grid_step(self, &view);
        let Some(tool) = self.sketch_tool.as_mut() else { return false };
        let Some(plan) = tool.plan() else { return false };
        let count = plan.sizes().len();
        let mut taken = tool.entry.open;
        for event in ctx.input(|i| i.events.clone()) {
            match event {
                egui::Event::Text(text) | egui::Event::Paste(text) => {
                    let starts = text.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '-' | '('));
                    if tool.entry.open || starts {
                        tool.entry.open = true;
                        tool.entry.typed[tool.entry.active].extend(text.chars().filter(|c| !c.is_control()));
                        taken = true;
                    }
                }
                egui::Event::Key { key, pressed: true, modifiers, .. } if !modifiers.command && !modifiers.alt => {
                    match key {
                        egui::Key::Tab => {
                            if tool.entry.open {
                                tool.entry.active = (tool.entry.active + 1) % count;
                            } else {
                                // The first Tab goes past the size a number would be typed into.
                                tool.entry.active = 1 % count;
                            }
                            tool.entry.open = true;
                            taken = true;
                        }
                        egui::Key::Backspace if tool.entry.open => {
                            tool.entry.typed[tool.entry.active].pop();
                        }
                        egui::Key::Delete if tool.entry.open => tool.entry.typed[tool.entry.active].clear(),
                        egui::Key::Escape if tool.entry.open => {
                            tool.entry.empty();
                            return true;
                        }
                        egui::Key::Enter if tool.entry.open => {
                            if let Some(status) = tool.enter_sizes(&view, spacing) {
                                self.status = status;
                            }
                            return true;
                        }
                        // A digit's own press, whose text comes as an event of its own.
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        // Undo and the other chords still reach the sketch.
        taken && !ctx.input(|i| i.modifiers.command)
    }
}
