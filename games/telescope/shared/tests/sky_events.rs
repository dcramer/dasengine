//! Deterministic verification for the living night sky and realistic sky Easter eggs.

use das_math::Vec3;
use telescope_shared::sky;
use telescope_shared::sky::{DEG, SkyState, angles, equatorial};

#[path = "../src/sky_events.rs"]
mod sky_events;

use sky_events::{
    ISS_ORBITAL_PERIOD_S, ISS_PASS_1_END_S, ISS_PASS_1_PEAK_S, ISS_PASS_1_START_S, ISS_PASS_2_END_S,
    ISS_PASS_2_PEAK_S, ISS_PASS_2_START_S, IssCountdown, ORIONID_RADIANT_DEC_DEG, ORIONID_RADIANT_RA_DEG,
    active_aircraft, active_meteors, active_satellites, angular_separation, comet_state, iss_pass,
    next_iss_countdown, next_pass_in_s, orionid_radiant,
};

fn assert_unit(v: Vec3, label: &str) {
    assert!(v.is_finite(), "{label} is not finite: {v:?}");
    let len = v.length();
    assert!((len - 1.0).abs() < 1e-4, "{label} not unit length ({len}): {v:?}");
}

#[test]
fn iss_pass_1_peaks_high_bright_and_fades_into_earths_shadow() {
    assert!((ISS_ORBITAL_PERIOD_S - 5562.0).abs() < 1.0);
    let epoch_sky = SkyState::epoch();
    assert!(iss_pass(0.0, &epoch_sky).is_none());
    assert!(iss_pass(ISS_PASS_1_START_S - 1.0, &epoch_sky).is_none());
    assert!(iss_pass(ISS_PASS_1_END_S + 1.0, &epoch_sky).is_none());
    assert!(iss_pass(f64::NAN, &epoch_sky).is_none());

    assert_eq!(next_pass_in_s(0.0), Some((ISS_PASS_1_START_S, false)));
    assert_eq!(next_pass_in_s(600.0), Some((ISS_PASS_2_PEAK_S - 600.0, true)));
    assert_eq!(next_pass_in_s(2510.0), Some((160.0, true)));
    assert_eq!(next_pass_in_s(2660.0), Some((10.0, true)));
    assert_eq!(next_pass_in_s(ISS_PASS_2_PEAK_S), None);
    assert_eq!(next_pass_in_s(3000.0), None);
    assert_eq!(next_pass_in_s(f64::NAN), None);

    assert_eq!(next_iss_countdown(0.0), IssCountdown::BeforePass1(240.0));
    assert_eq!(next_iss_countdown(390.0), IssCountdown::Pass1Overhead);
    assert_eq!(next_iss_countdown(2510.0), IssCountdown::BeforeLunarTransitRise(160.0));
    assert_eq!(next_iss_countdown(2520.0), IssCountdown::LunarTransitApproaching(150.0));
    assert_eq!(next_iss_countdown(2660.0), IssCountdown::LunarTransitApproaching(10.0));
    assert_eq!(next_iss_countdown(2669.0), IssCountdown::LunarTransitNow);
    assert_eq!(next_iss_countdown(ISS_PASS_2_PEAK_S), IssCountdown::LunarTransitNow);
    assert_eq!(next_iss_countdown(2671.5), IssCountdown::LunarTransitNow);
    assert_eq!(next_iss_countdown(2680.0), IssCountdown::LunarTransitDescending);
    assert_eq!(next_iss_countdown(2821.0), IssCountdown::Done);
    assert_eq!(next_iss_countdown(f64::NAN), IssCountdown::Done);

    let peak_sky = SkyState::at(ISS_PASS_1_PEAK_S, 0.0, 1.0);
    let peak = iss_pass(ISS_PASS_1_PEAK_S, &peak_sky).expect("ISS Pass 1 must be active at peak");
    assert_unit(peak.dir, "ISS Pass 1 peak dir");
    assert_unit(peak.vel_dir, "ISS Pass 1 peak vel_dir");
    assert!(peak.dir.dot(peak.vel_dir).abs() < 1e-4, "vel_dir must be tangent to sky dome");

    let (_, peak_alt_rad) = angles(peak.dir);
    let peak_alt_deg = peak_alt_rad / DEG;
    assert!(peak_alt_deg > 50.0 && peak_alt_deg <= 65.0, "expected peak alt > 50°, got {peak_alt_deg}°");
    assert!(peak.mag < -2.5, "expected bright peak mag < -2.5, got {}", peak.mag);
    assert!(
        (45.0..=63.0).contains(&peak.angular_size_arcsec),
        "expected peak angular size 45–63\", got {}\"",
        peak.angular_size_arcsec
    );
    assert_eq!(peak.sunlit, 1.0);
    assert!(!peak.in_lunar_transit);

    // Check WSW -> ENE progression and smooth monotonic entry into Earth's umbra shadow.
    let start_s = iss_pass(ISS_PASS_1_START_S, &SkyState::at(ISS_PASS_1_START_S, 0.0, 1.0)).unwrap();
    let end_s = iss_pass(ISS_PASS_1_END_S, &SkyState::at(ISS_PASS_1_END_S, 0.0, 1.0)).unwrap();
    let start_az_deg = angles(start_s.dir).0 / DEG;
    let end_az_deg = angles(end_s.dir).0 / DEG;
    assert!((210.0..=265.0).contains(&start_az_deg), "Pass 1 should start in WSW, got az {start_az_deg}°");
    assert!((45.0..=95.0).contains(&end_az_deg), "Pass 1 should end in ENE, got az {end_az_deg}°");

    let mut prev_sunlit = 1.0_f32;
    let mut saw_partial_eclipse = false;
    for step in 0..=60 {
        let t = ISS_PASS_1_START_S + f64::from(step) * 5.0;
        let sky = SkyState::at(t, 0.0, 1.0);
        let s = iss_pass(t, &sky).expect("Pass 1 continuous across window");
        assert_unit(s.dir, "ISS Pass 1 dir");
        assert!(s.dir.y > 0.0, "ISS Pass 1 must remain above horizon at t={t}");
        assert!(s.sunlit <= prev_sunlit + 1e-6, "sunlit must fade monotonically into shadow");
        assert!((0.0..=1.0).contains(&s.sunlit));
        if s.sunlit > 0.05 && s.sunlit < 0.95 {
            saw_partial_eclipse = true;
        }
        assert!(!s.in_lunar_transit);
        prev_sunlit = s.sunlit;
    }
    assert!(saw_partial_eclipse, "Pass 1 must smoothly transition through penumbra");
    assert_eq!(end_s.sunlit, 0.0, "Pass 1 must reach full umbra eclipse (sunlit = 0.0)");
    assert!(end_s.mag >= 5.9, "Eclipsed ISS should dim to ~ +6.0 mag, got {}", end_s.mag);
}

#[test]
fn iss_pass_2_executes_high_power_lunar_transit() {
    let peak_sky = SkyState::at(ISS_PASS_2_PEAK_S, 0.0, 1.0);
    let moon_dir = peak_sky.body(0).0;
    let transit = iss_pass(ISS_PASS_2_PEAK_S, &peak_sky).expect("ISS Pass 2 must be active at transit peak");

    assert_unit(transit.dir, "ISS Pass 2 dir");
    assert_unit(transit.vel_dir, "ISS Pass 2 vel_dir");
    assert!(transit.dir.dot(transit.vel_dir).abs() < 1e-4);

    let sep_rad = angular_separation(transit.dir, moon_dir);
    let sep_deg = sep_rad / DEG;
    assert!(sep_rad < 0.002, "expected lunar transit sep < 0.002 rad, got {sep_rad} rad");
    assert!(sep_deg < 0.15, "expected lunar transit sep < 0.15°, got {sep_deg}°");
    assert!(transit.in_lunar_transit, "in_lunar_transit must be true at peak crossing");
    assert!(
        transit.angular_size_arcsec >= 35.0,
        "expected angular_size_arcsec >= 35.0\", got {}\"",
        transit.angular_size_arcsec
    );
    assert!(transit.sunlit > 0.9, "ISS should still be sunlit across the lunar disc");

    // Measure limb-to-limb lunar transit duration (~0.75 s real time across the 0.53° Moon).
    let mut transit_samples = 0u32;
    for i in -30..=30 {
        let t = ISS_PASS_2_PEAK_S + f64::from(i) * 0.05;
        let sky = SkyState::at(t, 0.0, 1.0);
        let s = iss_pass(t, &sky).expect("active around transit");
        if s.in_lunar_transit {
            transit_samples += 1;
        }
    }
    let transit_duration_s = f32::from(transit_samples as u16) * 0.05;
    assert!(
        (0.55..=1.05).contains(&transit_duration_s),
        "expected ~0.75 s lunar crossing duration, measured {transit_duration_s:.2} s"
    );

    // Outside the lunar disc, in_lunar_transit must clear, and pass stays above horizon.
    let early = iss_pass(ISS_PASS_2_START_S, &SkyState::at(ISS_PASS_2_START_S, 0.0, 1.0)).unwrap();
    let late = iss_pass(ISS_PASS_2_END_S, &SkyState::at(ISS_PASS_2_END_S, 0.0, 1.0)).unwrap();
    assert!(early.dir.y > 0.0 && late.dir.y > 0.0);
    assert!(!early.in_lunar_transit && !late.in_lunar_transit);
    assert_eq!(late.sunlit, 0.0);
}

#[test]
fn orionid_meteors_radiate_from_radiant_and_are_deterministic() {
    assert!((ORIONID_RADIANT_RA_DEG - 95.0).abs() < 1e-4);
    assert!((ORIONID_RADIANT_DEC_DEG - 16.0).abs() < 1e-4);
    assert!(active_meteors(f64::NAN, &SkyState::epoch()).is_empty());

    let mut orionid_count = 0usize;
    let mut bolide_count = 0usize;
    let mut sporadic_count = 0usize;

    // Sample both early evening (radiant rising) and midnight (radiant well above horizon).
    for &window_start in &[0.0_f64, 14_400.0_f64] {
        for step in 0..3600 {
            let t = window_start + f64::from(step) * 0.5;
            let sky = SkyState::at(t, 0.0, 1.0);
            let radiant = orionid_radiant(&sky);
            assert_unit(radiant, "Orionid radiant");

            let meteors = active_meteors(t, &sky);
            // Determinism check: identical call must produce bit-identical results.
            assert_eq!(meteors, active_meteors(t, &sky));

            for m in meteors {
                assert_unit(m.head, "meteor head");
                assert_unit(m.tail, "meteor tail");
                assert!(m.head.y > 0.05 && m.tail.y > 0.05, "meteor must stay above horizon at t={t}");
                assert!(m.color.is_finite() && m.mag.is_finite());
                assert!((0.0..=1.0).contains(&m.alpha));
                assert!((0.0..=1.0).contains(&m.age_frac));
                assert!(angular_separation(m.head, m.tail) > 0.005, "streak must have non-zero length");

                if m.is_orionid {
                    orionid_count += 1;
                    // Head must lie strictly farther from the Orionid radiant than tail.
                    let head_dist = angular_separation(m.head, radiant);
                    let tail_dist = angular_separation(m.tail, radiant);
                    assert!(
                        head_dist > tail_dist + 0.004,
                        "Orionid streak must point away from radiant: head={head_dist}, tail={tail_dist}"
                    );
                    // Great circle through tail -> head must pass directly through the radiant.
                    let plane_normal = m.tail.cross(m.head).direction().expect("distinct head/tail");
                    assert!(
                        plane_normal.dot(radiant).abs() < 1e-4,
                        "Orionid streak not coplanar with radiant: dot={}",
                        plane_normal.dot(radiant)
                    );
                    // Tangent direction at tail must point strictly away from the radiant.
                    let streak_dir = (m.head - m.tail).along_plane(m.tail).direction().unwrap();
                    let away_dir = (-radiant).along_plane(m.tail).direction().unwrap();
                    assert!(
                        streak_dir.dot(away_dir) > 0.999,
                        "Orionid tangent does not point away from radiant: {}",
                        streak_dir.dot(away_dir)
                    );
                } else {
                    sporadic_count += 1;
                }

                if m.is_bolide {
                    bolide_count += 1;
                    assert!(m.mag <= -1.9, "bolide should be bright, got mag {}", m.mag);
                    assert!(m.color.y > m.color.x, "bolide should show green-white [O I] tint");
                }
            }
        }
    }

    assert!(orionid_count >= 40, "expected plenty of Orionid meteor samples, got {orionid_count}");
    assert!(bolide_count >= 4, "expected occasional bright bolides, got {bolide_count}");
    assert!(sporadic_count >= 4, "expected occasional sporadic meteors, got {sporadic_count}");
}

#[test]
fn leo_satellites_glide_steadily_and_fade_into_shadow() {
    let sky0 = SkyState::epoch();
    let sats0 = active_satellites(0.0, &sky0);
    assert!(!sats0.is_empty(), "expected sunlit LEO satellites at epoch");
    assert_eq!(sats0, active_satellites(0.0, &sky0));
    assert!(active_satellites(f64::NAN, &sky0).is_empty());

    let mut seen_ids = [false; 4];
    for step in 0..60 {
        let t = f64::from(step) * 10.0;
        let sky = SkyState::at(t, 0.0, 1.0);
        for sat in active_satellites(t, &sky) {
            assert!((sat.id as usize) < 4);
            assert!(!sat.name.is_empty());
            seen_ids[sat.id as usize] = true;
            assert_unit(sat.dir, sat.name);
            assert_unit(sat.vel_dir, sat.name);
            assert!(sat.dir.dot(sat.vel_dir).abs() < 1e-4);
            assert!(sat.dir.y > 0.05);
            assert!((0.4..=0.9).contains(&sat.angular_speed_deg_s));
            assert!((2.2..=4.5).contains(&sat.mag), "{} mag out of range: {}", sat.name, sat.mag);
            assert!((sat.sunlit - 1.0).abs() < 1e-5);
        }
    }
    assert!(seen_ids.iter().all(|&seen| seen), "all 4 LEO satellites should appear: {seen_ids:?}");

    // Verify smooth steady angular speed over 1.0 s with zero flicker.
    let sky1 = SkyState::at(1.0, 0.0, 1.0);
    let sats1 = active_satellites(1.0, &sky1);
    for a in &sats0 {
        if let Some(b) = sats1.iter().find(|s| s.id == a.id) {
            let moved_deg = angular_separation(a.dir, b.dir) / DEG;
            assert!(
                (moved_deg - a.angular_speed_deg_s).abs() < 0.02,
                "{} moved {moved_deg}° in 1 s vs steady {}°/s",
                a.name,
                a.angular_speed_deg_s
            );
            assert!((a.mag - b.mag).abs() < 0.05, "satellite should not flicker");
        }
    }

    // Past ~2.5 hours after dusk, Earth's shadow overtakes LEO satellites smoothly.
    let deep_night = SkyState::at(14_400.0, 0.0, 1.0);
    assert!(
        active_satellites(14_400.0, &deep_night).is_empty(),
        "LEO satellites must fade into Earth's shadow by midnight"
    );
}

#[test]
fn distant_aircraft_cruises_horizon_with_strobe_and_beacon() {
    assert!(active_aircraft(f64::NAN).is_none());
    assert!(active_aircraft(310.0).is_none(), "expected quiet interval between flights");

    let mut saw_strobe_on = false;
    let mut saw_strobe_off = false;
    let mut saw_beacon_on = false;
    let mut min_mag = f32::INFINITY;
    let mut max_mag = f32::NEG_INFINITY;

    for step in 0..200 {
        let t = f64::from(step) * 0.05;
        let ac = active_aircraft(t).expect("aircraft active during first 260 s");
        assert_unit(ac.dir, "aircraft dir");
        assert_unit(ac.vel_dir, "aircraft vel_dir");
        assert!(ac.dir.dot(ac.vel_dir).abs() < 1e-4);
        assert!(
            (6.0..=14.0).contains(&ac.altitude_deg),
            "aircraft altitude must stay in 6–14°, got {}°",
            ac.altitude_deg
        );
        let actual_alt_deg = angles(ac.dir).1 / DEG;
        assert!((actual_alt_deg - ac.altitude_deg).abs() < 0.05);
        assert!(ac.nav_color.is_finite() && ac.mag.is_finite());
        assert!((0.0..=1.0).contains(&ac.strobe_white));
        assert!((0.0..=1.0).contains(&ac.beacon_red));
        if ac.strobe_white > 0.6 {
            saw_strobe_on = true;
        }
        if ac.strobe_white == 0.0 {
            saw_strobe_off = true;
        }
        if ac.beacon_red > 0.6 {
            saw_beacon_on = true;
        }
        min_mag = min_mag.min(ac.mag);
        max_mag = max_mag.max(ac.mag);
    }

    assert!(saw_strobe_on && saw_strobe_off, "white anti-collision strobe must flash on and off");
    assert!(saw_beacon_on, "red anti-collision beacon must pulse");
    assert!(max_mag - min_mag > 1.2, "strobe flash should brighten apparent magnitude");
}

#[test]
fn comet_atlas_rises_near_lepus_orion_with_antisolar_tail() {
    // At 20:15 MDT epoch, Lepus/Orion have not risen yet.
    assert!(comet_state(0.0, &SkyState::epoch()).is_none());
    assert!(comet_state(f64::NAN, &SkyState::epoch()).is_none());

    // By 01:15 MDT (+5 hours), Orion and Lepus are high in the southeastern/southern sky.
    let t = 5.0 * 3600.0;
    let sky = SkyState::at(t, 0.0, 1.0);
    let comet = comet_state(t, &sky).expect("Comet C/2020 M3 (ATLAS) must be above horizon at +5 h");
    assert_eq!(Some(comet), comet_state(t, &sky));

    assert_unit(comet.dir, "comet dir");
    assert_unit(comet.tail_dir, "comet tail_dir");
    assert!(
        comet.altitude_deg > 10.0,
        "expected comet well above horizon at +5 h, got {}°",
        comet.altitude_deg
    );
    let actual_alt_deg = angles(comet.dir).1 / DEG;
    assert!((actual_alt_deg - comet.altitude_deg).abs() < 0.05);

    // Tail must lie tangent to the sky dome and point strictly anti-solar.
    assert!(comet.tail_dir.dot(comet.dir).abs() < 1e-4, "tail_dir must be tangent to sky dome");
    let anti_solar = (-sky.sun).direction_or(Vec3::Y);
    assert!(
        comet.tail_dir.dot(anti_solar) > 0.5,
        "comet tail must point away from Sun, dot={}",
        comet.tail_dir.dot(anti_solar)
    );

    // Verify comet sits in Lepus just south of M42 (Orion Nebula: RA 83.82°, Dec -5.39°).
    let m42 = sky.to_world(equatorial(83.8186 * DEG, -5.3897 * DEG));
    let sep_from_m42_deg = angular_separation(comet.dir, m42) / DEG;
    assert!(
        sep_from_m42_deg < 15.0,
        "Comet ATLAS should sit near Lepus/Orion (<15° from M42), got {sep_from_m42_deg}°"
    );

    assert!(comet.coma_arcmin > 3.0 && comet.coma_arcmin < 20.0);
    assert!(comet.tail_deg > 0.2 && comet.tail_deg < 3.0);
    assert!(comet.mag > 5.0 && comet.mag < 11.0);
    assert!(
        comet.color.y > comet.color.x && comet.color.z > comet.color.x,
        "C2 coma should be turquoise-green"
    );
}

#[test]
fn shadow_fade_alternating_aircraft_corridor_and_negative_dusk_are_safe() {
    // Intermediate shadow transition (~2 h after epoch / ~2.5 h past astronomical dusk).
    let mut saw_partial_shadow = false;
    for minutes in 90..=180 {
        let t = f64::from(minutes) * 60.0;
        let sky = SkyState::at(t, 0.0, 1.0);
        for sat in active_satellites(t, &sky) {
            if sat.sunlit > 0.05 && sat.sunlit < 0.95 {
                saw_partial_shadow = true;
            }
        }
    }
    assert!(saw_partial_shadow, "LEO satellites should smoothly transition through Earth's shadow");

    // Second alternating aircraft corridor (cycle 1, westbound ENE) and boundary endpoints.
    for t in [0.0_f64, 260.0, 360.0, 490.0, 620.0, -600.0] {
        let ac = active_aircraft(t);
        if let Some(light) = ac {
            assert_unit(light.dir, "aircraft boundary dir");
            assert_unit(light.vel_dir, "aircraft boundary vel_dir");
            assert!(light.dir.dot(light.vel_dir).abs() < 1e-4);
            assert!((6.0..=14.0).contains(&light.altitude_deg));
        }
    }
    let c0 = active_aircraft(130.0).expect("cycle 0 active");
    let c1 = active_aircraft(490.0).expect("cycle 1 active");
    assert_ne!(c0.dir, c1.dir, "alternating corridors should traverse distinct sky tracks");

    // Negative dusk timestamps must remain finite, deterministic, and panic-free.
    let dusk_t = -1800.0;
    let dusk_sky = SkyState::at(dusk_t, 0.0, 1.0);
    assert!(iss_pass(dusk_t, &dusk_sky).is_none());
    assert_eq!(next_pass_in_s(dusk_t), Some((ISS_PASS_1_START_S - dusk_t, false)));
    assert_eq!(active_meteors(dusk_t, &dusk_sky), active_meteors(dusk_t, &dusk_sky));
    assert!(!active_satellites(dusk_t, &dusk_sky).is_empty());
    assert!(comet_state(dusk_t, &dusk_sky).is_none());
}
