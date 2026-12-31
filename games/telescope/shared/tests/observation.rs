//! Observations from tests/{sky,game,light}.test.ts at the slice's epoch.
use das_math::{Vec3, asin, tan};
use std::f32::consts::TAU;
use telescope_shared::{Aim, sky::*};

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
        for (optic, expected) in
            [(Optic::Eye, 1.0), (Optic::Finder, 8.0), (Optic::Plossl, 37.5), (Optic::Plossl9, 1200.0 / 9.0)]
        {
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
    assert!((Optic::Plossl9.field() / DEG - 0.45).abs() < 1e-5);
    assert!((Optic::Finder.field() / DEG - 7.0).abs() < 1e-5);
    assert!((asin(pointing(0.0, -1.0).forward().y) / DEG + 4.0).abs() < 1e-4);
}

#[test]
fn every_eyepiece_frames_its_full_stop_with_and_without_the_barlow() {
    use telescope_shared::items::*;

    for (tube_kind, focal, aperture) in [
        (PART_BIG_TUB_8, 1200., 203.),
        (PART_LARKSPUR_80, 600., 80.),
        (PART_BURROW_127, 1500., 127.),
        (PART_MERIDIAN_8, 2032., 203.2),
    ] {
        for (eyepiece_kind, mm, apparent) in [
            (PART_EYEPIECE_40, 40., 46.),
            (PART_EYEPIECE_32, 32., 50.),
            (PART_EYEPIECE_20, 20., 52.),
            (PART_EYEPIECE_13, 13., 82.),
            (PART_EYEPIECE_9, 9., 60.),
            (PART_EYEPIECE_6, 6., 58.),
        ] {
            for barlow in [false, true] {
                let optic = Optic::Custom { tube_kind, eyepiece_kind, barlow, diagonal: false };
                let power = focal * if barlow { 2. } else { 1. } / mm;
                assert!((optic.power() - power).abs() < 1e-5, "{optic:?}");
                assert!((optic.aperture_mm() / optic.power() - aperture / power).abs() < 1e-5);
                assert!((optic.field() / DEG - apparent / power).abs() < 1e-5, "{optic:?}");

                // Same projection as the circular mask in the client. The
                // widest apparent field just fits, all others retain scale.
                let slope = tan(optic.fov() / 2.);
                let diameter = tan(optic.field() / 2.) / slope;
                assert!(diameter <= 1., "{optic:?} stop clipped at {diameter} screen heights");
                if eyepiece_kind == PART_EYEPIECE_13 {
                    assert!((diameter - 1.).abs() < 1e-5);
                } else {
                    assert!((slope * power - tan(31. * DEG)).abs() < 1e-5);
                }
            }
        }
    }
}

#[test]
fn barlow_doubles_projected_separations_in_live_32_and_9_mm_views() {
    use telescope_shared::items::{PART_EYEPIECE_9, PART_EYEPIECE_32};
    use telescope_shared::{AIM_BARLOW, AIM_BURROW, AIM_DIAGONAL, AIM_LARKSPUR, AIM_MERIDIAN};

    for tube in [0, AIM_LARKSPUR, AIM_BURROW, AIM_MERIDIAN] {
        for diagonal in [0, AIM_DIAGONAL] {
            for eyepiece in [PART_EYEPIECE_32, PART_EYEPIECE_9] {
                let aim = Aim { view: 2, eyepiece, flags: tube | diagonal, ..Aim::default() };
                let plain = aim.optic();
                let doubled = Aim { flags: aim.flags | AIM_BARLOW, ..aim }.optic();
                assert_eq!(doubled.power(), 2. * plain.power());
                assert_eq!(doubled.field(), 0.5 * plain.field());
                assert_eq!(doubled.aperture_mm(), plain.aperture_mm());
                // A pair 4 arcminutes apart, inside even the narrowest field.
                let offset = aim.tube().right() * tan(2. / 60. * DEG);
                let separation = |optic: Optic| {
                    let project = |dir| {
                        let p = optic.turn(aim.tube()).inverse().turn(dir);
                        p.x / (-p.z * tan(optic.fov() / 2.))
                    };
                    (project(aim.tube().forward() + offset) - project(aim.tube().forward() - offset)).abs()
                };
                assert!((separation(doubled) / separation(plain) - 2.).abs() < 1e-5);
            }
        }
    }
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

#[test]
fn equatorial_axes_are_a_right_handed_orthonormal_basis_before_refraction() {
    let [x, y, z] = AXES;
    for axis in AXES {
        assert!((axis.length_squared() - 1.0).abs() < 1e-6);
    }
    for pair in [x.dot(y), y.dot(z), z.dot(x)] {
        assert!(pair.abs() < 1e-6);
    }
    assert!((x.cross(y).dot(z) - 1.0).abs() < 1e-6);
}

#[test]
fn limiting_magnitudes_at_the_yard() {
    let sky = observation();
    for (optic, expected) in [(Optic::Eye, 6.008346), (Optic::Finder, 10.018825), (Optic::Plossl, 13.230524)]
    {
        let limit = optic.limit(&sky);
        assert!((limit - expected).abs() < 1e-5, "{optic:?} limit {limit}");
    }
}

#[test]
fn nudges_follow_the_image_and_compensate_for_altitude_up_to_the_zenith() {
    for (view, gain) in [(0, 1.0), (1, -1.0 / 8.0), (2, -1.0 / 37.5)] {
        for (alt, factor) in [(0.0, 1.0), (60.0, 2.0), (89.0, 10.0)] {
            let mut aim = Aim { view, az: 1.0, alt: alt * DEG, ..Aim::default() };
            aim.nudge(0.02, 0.01);
            assert!((aim.az - (1.0 + 0.02 * gain * factor)).abs() < 1e-6);
            assert!((aim.alt - (alt * DEG + 0.01 * gain)).abs() < 1e-6);
        }
    }
}

#[test]
fn nudges_wrap_at_north_and_stop_at_the_mount_limits() {
    let mut aim = Aim { az: TAU - DEG, ..Aim::default() };
    aim.nudge(2.0 * DEG, 0.0);
    assert!((aim.az - DEG).abs() < 1e-6);
    aim.nudge(-2.0 * DEG, -10.0 * DEG);
    assert!((aim.az - (TAU - DEG)).abs() < 1e-6);
    assert_eq!(aim.alt, -4.0 * DEG);
    aim.nudge(0.0, 100.0 * DEG);
    assert_eq!(aim.alt, 90.0 * DEG);
}

#[test]
fn sidereal_motion_is_westward_and_leaves_the_pole_fixed() {
    let start = SkyState::epoch();
    assert_eq!(start.axes, AXES);
    assert_eq!(start.body(0).0, to_world(BODIES[0].0));
    let pole = Vec3::new(0., das_math::sin(40.015 * DEG), -das_math::cos(40.015 * DEG));
    let meridian = pole.cross(Vec3::X).direction_or(Vec3::Y);
    let east = start.to_equatorial(Vec3::X);
    for hours in [1., 6.] {
        let sky = SkyState::at(hours * 3600., 0., 1.);
        let [x, y, z] = sky.axes;
        assert!((x.cross(y).dot(z) - 1.).abs() < 1e-6);
        assert!(sky.to_equatorial(pole).distance(start.to_equatorial(pole)) < 1e-6);
        assert!(sky.to_world(equatorial(37.95 * DEG, 89.264 * DEG)).distance(pole) < DEG);
        let way = x * east.x + y * east.y + z * east.z;
        let west = das_math::atan2(-way.dot(meridian), way.x);
        assert!((west / DEG - hours as f32 * 15.041069).abs() < 0.0001);
    }
}

#[test]
fn motion_from_dusk_to_dawn_includes_lunar_parallax() {
    // Independent topocentric Astronomy Engine samples at 40.015 N, 105.2705 W.
    for (hours, xyz, phase) in [
        (-2., [0.16648287, -0.8864062, -0.4321515], 0.33831936),
        (1., [0.18746972, -0.8831012, -0.43032077], 0.35138115),
        (11., [0.29598925, -0.857903, -0.42022276], 0.39524275),
    ] {
        let sky = SkyState::at(hours * 3600., 0., 1.);
        let [x, y, z] = xyz;
        let reference = sky.to_world(Vec3::new(x, y, z).direction().unwrap());
        assert!(sky.moon.distance(reference) < 5.0 * DEG / 3600., "{hours} hours");
        assert!((sky.phase - phase).abs() < 0.00001);
    }
    let midnight = SkyState::at(4. * 3600., 0., 1.);
    assert!(midnight.sun.y < -0.5 && midnight.moon.y < 0.);
    for hours in [-2., 11.] {
        let twilight = SkyState::at(hours * 3600., 0., 1.);
        assert!(twilight.night.sqm < midnight.night.sqm - 2.);
    }
}

#[test]
fn white_light_brightens_the_sky_and_recovery_restores_fainter_stars() {
    let at = |lamps, adapt| SkyState::at(4. * 3600., lamps, adapt).night;
    let dark = at(0., 1.);
    for optic in [Optic::Eye, Optic::Finder, Optic::Plossl] {
        let mut last = at(1., 0.);
        for i in 1..=60 {
            let t = i as f32 / 60.;
            let next = at(1. - t, t);
            assert!(next.sqm > last.sqm);
            assert!((0.01..0.15).contains(&(optic.limit(&next) - optic.limit(&last))));
            assert_eq!(at(0., t).sqm, dark.sqm);
            last = next;
        }
        assert!(optic.limit(&dark) > optic.limit(&at(1., 1.)));
        assert_eq!(optic.limit(&at(0., 2.)), optic.limit(&dark));
    }
}

#[test]
fn galilean_orbits_follow_light_time_corrected_j2000_samples() {
    // Direct Astronomy Engine Equator + JupiterMoons samples at the Boulder site.
    for (hours, coordinates) in [
        (
            0.,
            [
                (291.133764, -22.463936),
                (291.105500, -22.468604),
                (291.160254, -22.461117),
                (291.009615, -22.483115),
            ],
        ),
        (
            2.,
            [
                (291.152060, -22.461372),
                (291.118563, -22.466891),
                (291.176641, -22.458731),
                (291.020832, -22.481648),
            ],
        ),
    ] {
        let sky = SkyState::at(hours * 3600., 0., 1.);
        for (i, (dir, mag)) in sky.galilean().into_iter().enumerate() {
            let (ra, dec): (f64, f64) = coordinates[i];
            let expected = sky.to_world(equatorial(ra.to_radians() as f32, dec.to_radians() as f32));
            let error = dir.distance(expected) * 3600. / DEG;
            assert!(error < 0.15, "satellite {i} off by {error} arcsec at +{hours}h");
            assert_eq!(mag, [5., 5.3, 4.6, 5.7][i]);
        }
    }
}
