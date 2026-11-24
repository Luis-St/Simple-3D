//! The gears that mesh with the spur gear (issue 123) are solids of the size they are given.

use super::*;
use crate::primitives::*;
use std::f64::consts::PI;

#[test]
pub(crate) fn an_internal_gear_has_its_teeth_inside_a_rim_of_its_diameter() {
    for profile in [ToothProfile::Involute, ToothProfile::Cycloidal, ToothProfile::CircularArc] {
        let mut spec = GearSpec::new(30, 1.0, 20.0, 5.0, 0.0);
        spec.profile = profile;
        let ring = internal_gear_mesh(&spec, 40.0);
        assert_manifold("internal gear", &ring);
        assert_bounds("internal gear", &ring, Vec3::new(40.0, 40.0, 5.0), 1e-9);
        // The teeth end a module inside the pitch circle.
        let nearest = ring.positions.iter().map(|p| p.x.hypot(p.y)).fold(f64::MAX, f64::min);
        assert!((nearest - 14.0).abs() < 1e-9 && ring.signed_volume() > 0.0, "{profile:?}: teeth reach {nearest}");
    }
}

#[test]
pub(crate) fn a_rack_is_as_long_as_its_teeth_and_as_high_as_it_is_given() {
    for profile in [ToothProfile::Involute, ToothProfile::Cycloidal, ToothProfile::CircularArc] {
        let mut spec =
            RackSpec { teeth: 10, module: 1.0, profile, thickness: 5.0, height: 8.0, helix: 0.0, herringbone: false };
        let rack = rack_mesh(&spec);
        assert_manifold("rack", &rack);
        assert_bounds("rack", &rack, Vec3::new(10.0 * PI, 8.0, 5.0), 1e-9);
        assert!(rack.signed_volume() > 0.0, "{profile:?} is inside out");
        spec.helix = 20.0;
        assert_manifold("helical rack", &rack_mesh(&spec));
        spec.herringbone = true;
        assert_manifold("herringbone rack", &rack_mesh(&spec));
    }
}

#[test]
pub(crate) fn a_bevel_gear_is_as_wide_as_its_tips_at_the_back() {
    for profile in [ToothProfile::Involute, ToothProfile::Cycloidal, ToothProfile::CircularArc] {
        for mate_teeth in [20, 40] {
            let spec = BevelSpec { teeth: 20, mate_teeth, module: 1.0, profile, face_width: 4.0, bore: 4.0 };
            let gear = bevel_gear_mesh(&spec);
            assert_manifold("bevel gear", &gear);
            let (lo, hi) = gear.bounds().unwrap();
            let wide = 2.0 * spec.tip_radius();
            assert!(
                (hi.x - lo.x - wide).abs() < 1e-9 && (hi.y - lo.y - wide).abs() < 1e-9,
                "{profile:?}: {lo:?} to {hi:?}"
            );
            assert!(
                (hi.z + lo.z).abs() < 1e-9 && gear.signed_volume() > 0.0,
                "{profile:?} is off centre or inside out"
            );
        }
    }
}

#[test]
pub(crate) fn a_worm_reaches_a_module_past_its_pitch_diameter() {
    for starts in [1, 3] {
        let worm = worm_mesh(1.0, starts, 10.0, 20.0, false, 48);
        assert_manifold("worm", &worm);
        let (lo, hi) = worm.bounds().unwrap();
        assert!((hi.z - lo.z - 20.0).abs() < 1e-9 && worm.signed_volume() > 0.0);
        // Off the axis, where the end caps are fanned from.
        let radii: Vec<f64> = worm.positions.iter().map(|p| p.x.hypot(p.y)).filter(|&r| r > 1e-9).collect();
        let (inner, outer) = radii.iter().fold((f64::MAX, 0.0f64), |(a, b), &r| (a.min(r), b.max(r)));
        assert!((outer - 6.0).abs() < 1e-9 && (inner - 3.75).abs() < 1e-9, "{starts} starts: {inner} to {outer}");
    }
}

/// The triangles of `mesh` as sorted, rounded corner triples, `flip` mirroring them in Y.
fn triangle_set(mesh: &Mesh, flip: bool) -> Vec<[[i64; 3]; 3]> {
    let key = |p: Vec3| [p.x, if flip { -p.y } else { p.y }, p.z].map(|v| (v * 1e6).round() as i64);
    let mut set: Vec<[[i64; 3]; 3]> = mesh
        .indices
        .iter()
        .map(|&tri| {
            let mut corners = mesh.corners(tri).map(key);
            corners.sort();
            corners
        })
        .collect();
    set.sort();
    set
}

#[test]
pub(crate) fn a_left_handed_worm_is_the_mirror_of_a_right_handed_one() {
    // Triangle for triangle, so its flanks shade as smoothly as the right-handed ones.
    let right = worm_mesh(1.0, 1, 10.0, 20.0, false, 48);
    let left = worm_mesh(1.0, 1, 10.0, 20.0, true, 48);
    assert_manifold("left-handed worm", &left);
    assert!(triangle_set(&left, false) == triangle_set(&right, true), "the left-handed worm is split differently");
}

#[test]
pub(crate) fn a_sprocket_seats_its_rollers_on_the_pitch_circle() {
    for teeth in [6, 18, 40] {
        let spec = SprocketSpec { teeth, pitch: 8.0, roller: 5.0, body: Body::new(2.8, 5.0) };
        let wheel = sprocket_mesh(&spec);
        assert_manifold("sprocket", &wheel);
        // A tooth points both ways along X with an even count.
        let (lo, hi) = wheel.bounds().unwrap();
        let wide = 2.0 * spec.tip_radius();
        assert!(
            (hi.x - lo.x - wide).abs() < 1e-9 && (hi.z - lo.z - 2.8).abs() < 1e-9,
            "{teeth} teeth: {lo:?} to {hi:?}"
        );
        // A roller's centre is half a pitch from the next, its seat a little wider than it.
        let pitch = 8.0 / (2.0 * (PI / teeth as f64).sin());
        let seat = (spec.root_radius() - pitch).abs();
        assert!(seat > 2.5 && seat < 2.8 && wheel.signed_volume() > 0.0, "{teeth} teeth: seat {seat}");
    }
}

#[test]
pub(crate) fn a_hub_stands_on_the_side_it_is_put() {
    for (side, low, high) in [(HubSide::Top, -4.0, 1.0), (HubSide::Bottom, -1.0, 4.0), (HubSide::Both, -2.5, 2.5)] {
        let mut spec = GearSpec::new(20, 1.0, 20.0, 5.0, 5.0);
        spec.helix = 20.0;
        spec.hub = (10.0, 3.0);
        spec.hub_side = side;
        let gear = gear_mesh(&spec);
        assert_manifold("gear with a hub", &gear);
        // The teeth's faces, the hub taking up the rest of the height.
        let teeth: Vec<f64> = gear.positions.iter().filter(|p| p.x.hypot(p.y) > 10.5).map(|p| p.z).collect();
        let (lo, hi) = teeth.iter().fold((f64::MAX, f64::MIN), |(a, b), &z| (a.min(z), b.max(z)));
        let height = if side == HubSide::Both { 11.0 } else { 8.0 };
        assert_bounds("gear with a hub", &gear, Vec3::new(22.0, 22.0, height), 1e-9);
        assert!((lo - low).abs() < 1e-9 && (hi - high).abs() < 1e-9, "{side:?}: teeth from {lo} to {hi}");
    }
}
