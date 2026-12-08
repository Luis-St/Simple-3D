//! Geometric line icons, drawn as strokes in a unit square: no icon font or SVG loader in a single
//! binary, and crisp at fractional DPI. House style: 16 px, a stroke of 1.5/16 of the side rounded down
//! to whole pixels, straight edges laid on the pixel grid, filled only for outliner object-type glyphs.

mod glyph;
pub use glyph::Glyph;
mod pen;
pub use pen::draw;
pub(crate) use pen::*;
mod paint;
mod paint_constraints;
mod paint_display;
mod paint_gears;
mod paint_printing;
mod paint_sketch;
mod paint_sketch_more;
mod paint_toolbar;
mod paint_toolbar_view;
mod paint_tools;
mod paint_window;
pub(crate) use paint::*;
mod button;
pub use button::{button, button_sensing, shared_icon};
mod app_icon;
pub use app_icon::app_icon;
#[cfg(test)]
mod tests;

const TAU: f32 = std::f32::consts::TAU;
