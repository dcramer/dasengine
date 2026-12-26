//! Observations from tests/{sky,game,light}.test.ts at the slice's epoch.
use das_math::{Vec3, asin, tan};
use telescope_shared::sky::*;

#[test]
fn jpl_horizons_for_the_yard() {
    // Index 1 of horizons.json, degrees in J2000. Mercury has no fixture.
    let want: [(usize, f64, f64, f32); 7] = [
        (0, 281.506736, -25.543259, 5.0),
        (2, 173.639247, 4.178299, 20.0),
        (3, 17.847191, 4.920896, 20.0),
        (4, 291.156406, -22.460390, 5.0),
        (5, 297.516835, -21.366249, 20.0),
        (6, 36.556193, 13.978613, 20.0),
        (7, 349.641185, -5.665662, 20.0),
    ];
    for (i, ra, dec, tolerance) in want {
        let delta = BODIES[i].0 - equatorial(ra.to_radians() as f32, dec.to_radians() as f32);
        let arcsec = delta.length() / DEG * 3600.0;
        assert!(arcsec < tolerance, "body {i} off by {arcsec} arcsec");
    }
    let (az, alt) = angles(to_world(BODIES[0].0));
    assert!((az / DEG - 214.97).abs() < 0.02 && (alt / DEG - 15.71).abs() < 0.02);
    assert!((moon_radius() * 2.0 / DEG - 0.53045).abs() < 0.0001);
    let pole = Vec3::new(0.0, das_math::sin(40.0 * DEG), -das_math::cos(40.0 * DEG));
    assert!((to_world(equatorial(37.95 * DEG, 89.264 * DEG)) - pole).length() < DEG);
}

#[test]
fn refraction_lifts_the_horizon_but_leaves_the_zenith_alone() {
    assert!((refraction(0.0, 0.0) / DEG - 0.48).abs() < 0.01);
    assert!(refraction(90.0 * DEG, 0.0) < 1e-6);
    assert!((refraction(45.0 * DEG, 0.0) / DEG * 3600.0 - 61.0).abs() < 1.0);
    assert!(refraction(0.0, 1600.0) < refraction(0.0, 0.0));
}

#[test]
fn true_power_and_the_same_axis_even_near_the_zenith_and_north_wrap() {
    for (az, alt) in [(359.98, 89.95), (180.0, -4.0), (215.0, 15.71), (0.0, 0.0)] {
        let tube = pointing(az * DEG, alt * DEG);
        let offset = (tube.forward() + tube.right() * 0.004).direction_or(Vec3::Z);
        for (optic, expected) in [(Optic::Eye, 1.0), (Optic::Finder, 8.0), (Optic::Plossl, 37.5)] {
            let camera = optic.turn(tube);
            assert!((camera.forward() - tube.forward()).length() < 1e-6);
            let v = camera.inverse().turn(offset);
            let screen = v.x / -v.z / tan(optic.fov() / 2.0);
            assert!((screen.abs() * tan(31.0 * DEG) / 0.004 - expected).abs() < 0.005);
            assert_eq!(screen > 0.0, optic == Optic::Eye);
            assert!(v.y.abs() < 1e-6);
        }
    }
    assert!((Optic::Plossl.field() / DEG - 50.0 / 37.5).abs() < 1e-5);
    assert!((Optic::Finder.field() / DEG - 7.0).abs() < 1e-5);
    assert!((asin(pointing(0.0, -1.0).forward().y) / DEG + 4.0).abs() < 1e-4);
}

#[test]
fn suburban_sky_and_moon_washout() {
    let night = |alt, phase, lights| night_light(-30.0 * DEG, alt * DEG, phase, lights);
    let dark = night(-20.0, 0.5, 0.0);
    let half = night(60.0, 0.5, 0.0);
    let full = night(60.0, 1.0, 0.0);
    assert!((20.8..21.4).contains(&dark.sqm) && dark.faintest > 5.9 && dark.moonlight == 0.0);
    assert!((17.4..18.8).contains(&full.sqm) && full.faintest < 4.6);
    assert!(half.moonlight < full.moonlight * 0.2 && half.faintest > full.faintest + 0.8);
    assert!(night(-20.0, 0.0, 1.0).faintest < dark.faintest - 0.7);
    let mut last = f32::INFINITY;
    for sun in [-1., -4., -7., -10., -13., -16., -19.] {
        let now = night_light(sun * DEG, -20.0 * DEG, 0.0, 0.0).total;
        assert!(now < last);
        last = now;
    }
}

#[test]
fn both_axes_invert_and_the_field_stop_tracks_the_physical_angle() {
    let tube = pointing(217. * DEG, 15. * DEG);
    for optic in [Optic::Finder, Optic::Plossl] {
        for side in [tube.right(), tube.up()] {
            let ray = tube.forward() + side * tan(0.5 * optic.field());
            let local = optic.turn(tube).inverse().turn(ray);
            let limit = tan(0.5 * optic.field()) / tan(0.5 * optic.fov());
            let image_axis = if side == tube.right() { local.x } else { local.y };
            let projected = image_axis / (-local.z * tan(0.5 * optic.fov()));
            assert!((projected + limit).abs() < 0.00001, "{projected} vs {limit} {local:?}");
        }
    }
}
