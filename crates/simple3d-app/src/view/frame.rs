//! Framing the camera on a bounding box.

use simple3d_core::scene::Camera;
use simple3d_geom::Vec3;

/// Fit `bounds` in the viewport with a little margin (frame selection and frame all).
pub fn frame_bounds(camera: &mut Camera, lo: Vec3, hi: Vec3, aspect: f64) {
    let centre = (lo + hi) * 0.5;
    // A floor only for a point, so a tenth of a millimetre still fills the view; the zoom's own
    // nearest distance (0.05) stays reachable at it.
    let radius = ((hi - lo).length() / 2.0).max(0.02);
    camera.target = centre;
    let half_fov = (camera.fov_deg.to_radians() / 2.0).tan().max(1e-6);
    // Fit the bounding sphere to the narrower screen axis.
    let shrink = if aspect < 1.0 { aspect } else { 1.0 };
    camera.distance = (radius / (half_fov * shrink)) * 1.25;
}
