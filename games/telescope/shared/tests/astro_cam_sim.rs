//! Standalone deterministic verification suite for the cooled CMOS/IR live-stacking camera,
//! multi-site dark-sky observatory locations, and Astronomy Club quest chains (`astro_cam.rs`).

use das_entity::{Audience, Component, World, read_component, write_component};
use telescope_shared::astro_cam::{
    AMBIENT_TEMP_C, APOD_MIN_SUBS, BASE_MAG_LIMIT, COOLER_RAMP_C_PER_S, COOLER_TARGET_C, CaptureInput,
    DARK_CURRENT_AT_AMBIENT_E_S, DARK_CURRENT_COOLED_FACTOR, DEEP_MAG_TARGET, ExposurePreset,
    FOOTHILLS_UNLOCK_CREDITS, GOLD_MIN_SUBS, HALPHA_CONTRAST_BOOST, HALPHA_GLARE_REDUCTION,
    NIR_DUST_CONTRAST_BOOST, NIR_SEEING_IMPROVEMENT, OIII_CONTRAST_BOOST, ObservatoryError,
    ObservatoryProgress, QUEST_COUNT, QUESTS, QualityGrade, SITE_COUNT, SITES, SensorMode, SiteId,
    TargetSpectralClass, dark_current_e_per_s, effective_seeing_arcsec, evaluate_quality_grade,
    ramp_sensor_temp, register, subframe_drift_arcsec, target_hash, thermal_noise_reduction_factor,
    trailing_metrics,
};

fn make_cooled_observatory() -> ObservatoryProgress {
    let mut obs = ObservatoryProgress::default();
    obs.set_cooler_enabled(true);
    obs.tick_cooler(20.0);
    assert!(obs.is_cooler_regulated());
    obs
}

#[test]
fn observatory_progress_component_layout_registration_and_roundtrip() {
    assert_eq!(ObservatoryProgress::INFO.audience, Audience::Nearby);
    assert_eq!(size_of::<ObservatoryProgress>(), 84);
    assert_eq!(ObservatoryProgress::INFO.size, 84);

    let mut world = World::new();
    register(&mut world);

    let default_obs = ObservatoryProgress::default();
    assert_eq!(default_obs.site(), SiteId::BackyardPatio);
    assert_eq!(default_obs.mode(), SensorMode::RgbBroadband);
    assert_eq!(default_obs.quality_grade(), QualityGrade::None);
    assert_eq!(default_obs.sensor_temp_c, AMBIENT_TEMP_C);
    assert_eq!(default_obs.target_temp_c, COOLER_TARGET_C);
    assert_eq!(default_obs.stack_mag_limit, BASE_MAG_LIMIT);
    assert!(default_obs.is_site_unlocked(SiteId::BackyardPatio));
    assert!(!default_obs.is_site_unlocked(SiteId::FoothillsOverlook));
    assert!(!default_obs.is_site_unlocked(SiteId::HighDesertMesa));
    assert!(!default_obs.is_site_unlocked(SiteId::MountainObservatory));

    let mut obs = default_obs;
    obs.set_cooler_enabled(true);
    obs.tick_cooler(10.0);
    obs.set_sensor_mode(SensorMode::HAlpha);
    obs.set_exposure_preset(ExposurePreset::Sec15);
    obs.capture_subframe(CaptureInput::for_target("M42"));

    let entity = world.spawn((obs,));
    let stored = *world.get::<ObservatoryProgress>(entity).expect("ObservatoryProgress attached");
    assert_eq!(stored, obs);

    // Binary component serialization roundtrip (zero padding guarantees exact byte equality).
    let mut bytes = [0u8; 84];
    write_component(&mut bytes, stored);
    let decoded = read_component::<ObservatoryProgress>(&bytes).expect("valid component bytes");
    assert_eq!(decoded, stored);
}

#[test]
fn deterministic_replay_produces_bit_exact_state() {
    let run_timeline = || {
        let mut obs = ObservatoryProgress::default();
        obs.set_cooler_enabled(true);
        obs.set_sensor_mode(SensorMode::HAlpha);
        obs.set_exposure_preset(ExposurePreset::Sec15);
        obs.set_stacking_active(true);

        let input = CaptureInput::for_target("M42");
        for _ in 0..180 {
            obs.tick_stacking(1.0, input);
        }
        obs.record_visual_target("Moon");
        obs.record_visual_target("Jupiter");
        obs.record_polar_alignment_deg(0.11).expect("valid polar");
        obs.record_messier_count(10);
        obs.travel_to_site(SiteId::FoothillsOverlook).expect("unlocked by quest 4");
        obs.set_sensor_mode(SensorMode::NearInfrared);
        obs.set_exposure_preset(ExposurePreset::Sec30);
        for _ in 0..4 {
            obs.capture_subframe(CaptureInput::for_target("M31"));
        }
        obs
    };

    let a = run_timeline();
    let b = run_timeline();
    assert_eq!(a, b);

    let mut bytes_a = [0u8; 84];
    let mut bytes_b = [0u8; 84];
    write_component(&mut bytes_a, a);
    write_component(&mut bytes_b, b);
    assert_eq!(bytes_a, bytes_b);
}

#[test]
fn sensor_cooling_ramp_and_eight_times_dark_current_reduction() {
    let mut obs = ObservatoryProgress::default();
    assert!((obs.sensor_temp_c - 6.0).abs() < 1e-6);
    assert!((obs.dark_current_e_per_s() - DARK_CURRENT_AT_AMBIENT_E_S).abs() < 1e-6);
    assert!((obs.thermal_noise_reduction_factor() - 1.0).abs() < 1e-5);
    assert!(!obs.is_cooler_regulated());

    // Power on Peltier cooler toward -10°C at exact 1.2°C/s ramp.
    obs.set_cooler_enabled(true);
    obs.tick_cooler(5.0);
    assert!((obs.sensor_temp_c - (6.0 - 5.0 * COOLER_RAMP_C_PER_S)).abs() < 1e-5);
    assert!(!obs.is_cooler_regulated());

    obs.tick_cooler(5.0);
    assert!((obs.sensor_temp_c - (-6.0)).abs() < 1e-5);

    // Remaining 4°C takes 4.0 / 1.2 = 3.333... s; 4.0 s settles cleanly at exact -10.0°C.
    obs.tick_cooler(4.0);
    assert!((obs.sensor_temp_c - COOLER_TARGET_C).abs() < 1e-6);
    assert!(obs.is_cooler_regulated());

    // Exact 8× dark-current reduction at -10°C vs +6°C.
    let cooled_dc = obs.dark_current_e_per_s();
    let reduction = obs.thermal_noise_reduction_factor();
    assert!((reduction - DARK_CURRENT_COOLED_FACTOR).abs() < 1e-4, "expected 8× reduction, got {reduction}");
    assert!(
        (cooled_dc - DARK_CURRENT_AT_AMBIENT_E_S / 8.0).abs() < 1e-5,
        "expected 0.10 e-/s at -10°C, got {cooled_dc}"
    );

    // Turning cooler off ramps smoothly back up to ambient (+6°C) at 1.2°C/s.
    obs.set_cooler_enabled(false);
    obs.tick_cooler(5.0);
    assert!((obs.sensor_temp_c - (-4.0)).abs() < 1e-5);
    obs.tick_cooler(10.0);
    assert!((obs.sensor_temp_c - AMBIENT_TEMP_C).abs() < 1e-5);

    // Custom target clamping and non-finite rejection.
    obs.set_cooler_target_c(-50.0).expect("clamped");
    assert_eq!(obs.target_temp_c, -20.0);
    assert!(obs.set_cooler_target_c(f32::NAN).is_err());
}

#[test]
fn cooled_sensor_improves_snr_over_uncooled_sensor() {
    let mut warm = ObservatoryProgress::default();
    warm.set_sensor_mode(SensorMode::HAlpha);
    warm.set_exposure_preset(ExposurePreset::Sec30);

    let mut cooled = make_cooled_observatory();
    cooled.set_sensor_mode(SensorMode::HAlpha);
    cooled.set_exposure_preset(ExposurePreset::Sec30);

    let faint_nebula = CaptureInput { target_flux_scale: 0.12, ..CaptureInput::for_target("M42") };
    let r_warm = warm.capture_subframe(faint_nebula);
    let r_cooled = cooled.capture_subframe(faint_nebula);

    assert!((r_warm.sub_dark_e / r_cooled.sub_dark_e - 8.0).abs() < 1e-4);
    assert!(r_cooled.sub_noise_var_e2 < r_warm.sub_noise_var_e2);
    assert!(
        r_cooled.sub_snr > r_warm.sub_snr * 1.20,
        "cooled SNR ({:.3}) should significantly exceed warm SNR ({:.3})",
        r_cooled.sub_snr,
        r_warm.sub_snr
    );
    assert!(r_cooled.stack_mag_limit > r_warm.stack_mag_limit);
}

#[test]
fn exact_sqrt_n_snr_scaling_across_live_stacked_subframes() {
    let mut obs = make_cooled_observatory();
    obs.set_sensor_mode(SensorMode::HAlpha);
    obs.set_exposure_preset(ExposurePreset::Sec15);

    let input = CaptureInput { target_flux_scale: 0.65, ..CaptureInput::for_target("M42") };
    let first = obs.capture_subframe(input);
    let snr1 = first.stack_snr;
    assert!(snr1 > 0.0);

    for n in 2..=25u32 {
        let rep = obs.capture_subframe(input);
        assert_eq!(rep.sub_index, n);
        let expected_snr = snr1 * (n as f32).sqrt();
        assert!(
            (rep.stack_snr - expected_snr).abs() < 1e-4,
            "frame {n}: expected exact sqrt({n}) scaling ({expected_snr:.5}), got {:.5}",
            rep.stack_snr
        );
    }

    let snap = obs.stack_state();
    assert_eq!(snap.sub_count, 25);
    assert!((snap.total_integration_s() - 375.0).abs() < 1e-4);
    assert_eq!(snap.quality_grade(), QualityGrade::Apod);
    assert_eq!(obs.quality_grade(), QualityGrade::Apod);
    assert_eq!(QualityGrade::Apod.label(), "APOD");
}

#[test]
fn star_trailing_penalty_from_poor_polar_alignment_and_unguided_drift() {
    let mut aligned = make_cooled_observatory();
    aligned.set_exposure_preset(ExposurePreset::Sec30);
    let good_input = CaptureInput {
        polar_err_deg: 0.08, // 0.2625 * 0.08 * 30 = 0.63″ <= 1.5″ threshold
        tracking_enabled: true,
        ..CaptureInput::for_target("M31")
    };
    let r_good = aligned.capture_subframe(good_input);
    assert!(r_good.drift_arcsec < 1.5, "tight polar drift should be < 1.5″, got {:.2}″", r_good.drift_arcsec);
    assert_eq!(r_good.elongation, 1.0);
    assert_eq!(r_good.trailing_penalty, 1.0);

    // Poor polar alignment (1.5° -> ~11.8″ drift over 30s >> 1.5″ threshold).
    let mut poor_polar = make_cooled_observatory();
    poor_polar.set_exposure_preset(ExposurePreset::Sec30);
    let bad_input =
        CaptureInput { polar_err_deg: 1.5, tracking_enabled: true, ..CaptureInput::for_target("M31") };
    let r_bad = poor_polar.capture_subframe(bad_input);
    assert!(r_bad.drift_arcsec > 1.5);
    assert!(r_bad.elongation > 3.0, "expected severe star elongation, got {:.2}", r_bad.elongation);
    assert!(r_bad.trailing_penalty < 0.25, "expected steep SNR penalty, got {:.3}", r_bad.trailing_penalty);
    assert!(r_bad.sub_snr < r_good.sub_snr * 0.35);

    // Even 20 trailed sub-frames cannot achieve Gold or APOD because elongation fails star roundness.
    for _ in 0..19 {
        poor_polar.capture_subframe(bad_input);
    }
    assert!(poor_polar.quality_grade() < QualityGrade::Gold);

    // Unguided (tracking off) causes immediate massive sidereal trailing even in a 2s sub-frame.
    let mut unguided = make_cooled_observatory();
    unguided.set_exposure_preset(ExposurePreset::Sec2);
    let r_unguided = unguided
        .capture_subframe(CaptureInput { tracking_enabled: false, ..CaptureInput::for_target("M31") });
    assert!(r_unguided.drift_arcsec > 20.0);
    assert!(r_unguided.elongation > 10.0);
    assert!(r_unguided.trailing_penalty < 0.20);
}

#[test]
fn sensor_mode_contrast_glare_and_seeing_multipliers() {
    // Verify mode metadata & enum round-trips.
    for mode in SensorMode::ALL {
        assert_eq!(SensorMode::from_u8(mode.as_u8()), mode);
        assert!(!mode.label().is_empty());
        assert!(mode.wavelength_nm() >= 500.0);
        assert!(mode.palette_rgb().iter().all(|&c| (0.0..=1.0).contains(&c)));
    }
    assert_eq!(SensorMode::from_u8(99), SensorMode::RgbBroadband);
    assert_eq!(TargetSpectralClass::from_u8(99), TargetSpectralClass::BroadbandDeepSky);

    // H-alpha (656.3 nm): 3.2× contrast on M42/M8/M20/M17 and 85% moonlight/Bortle glare cut.
    assert!((SensorMode::HAlpha.wavelength_nm() - 656.3).abs() < 1e-4);
    assert!((SensorMode::HAlpha.glare_reduction_frac() - HALPHA_GLARE_REDUCTION).abs() < 1e-5);
    assert!((SensorMode::HAlpha.skyglow_transmission() - 0.15).abs() < 1e-5);
    for id in ["M42", "M8", "M20", "M17"] {
        assert!((SensorMode::HAlpha.target_contrast_multiplier(id) - HALPHA_CONTRAST_BOOST).abs() < 1e-5);
    }

    // O-III (500.7 nm): 3.0× contrast on M57/M27/M1.
    assert!((SensorMode::OiiiNarrowband.wavelength_nm() - 500.7).abs() < 1e-4);
    for id in ["M57", "M27", "M1"] {
        assert!(
            (SensorMode::OiiiNarrowband.target_contrast_multiplier(id) - OIII_CONTRAST_BOOST).abs() < 1e-5
        );
    }

    // Near-Infrared (850 nm): dust-lane contrast boost on M31/M45/MilkyWayCore & 45% seeing improvement.
    assert!((SensorMode::NearInfrared.wavelength_nm() - 850.0).abs() < 1e-4);
    for id in ["M31", "M45", "MilkyWayCore"] {
        assert!(
            (SensorMode::NearInfrared.target_contrast_multiplier(id) - NIR_DUST_CONTRAST_BOOST).abs() < 1e-5
        );
    }
    let seeing_rgb = effective_seeing_arcsec(1.6, SensorMode::RgbBroadband, 60.0);
    let seeing_nir = effective_seeing_arcsec(1.6, SensorMode::NearInfrared, 60.0);
    assert!(
        ((seeing_rgb - seeing_nir) / seeing_rgb - NIR_SEEING_IMPROVEMENT).abs() < 1e-5,
        "Near-IR must improve seeing by 45% (rgb={seeing_rgb:.3}, nir={seeing_nir:.3})"
    );

    // Under a Full Moon, H-α slashes sky background by 85% and crushes RGB broadband SNR on M42.
    let mut rgb_obs = make_cooled_observatory();
    rgb_obs.set_exposure_preset(ExposurePreset::Sec15);
    let mut ha_obs = make_cooled_observatory();
    ha_obs.set_sensor_mode(SensorMode::HAlpha);
    ha_obs.set_exposure_preset(ExposurePreset::Sec15);

    let full_moon_m42 = CaptureInput { moon_phase: 1.0, ..CaptureInput::for_target("M42") };
    let r_rgb = rgb_obs.capture_subframe(full_moon_m42);
    let r_ha = ha_obs.capture_subframe(full_moon_m42);

    assert!((r_ha.sub_sky_e / r_rgb.sub_sky_e - 0.15).abs() < 1e-5);
    assert!(r_ha.sub_snr > r_rgb.sub_snr * 3.0);
}

#[test]
fn faint_magnitude_reach_boost_from_16_5_to_19_5_plus() {
    // Baseline 2s uncooled single exposure at Backyard Patio starts right at ~16.5 mag.
    let mut baseline = ObservatoryProgress::default();
    baseline.set_exposure_preset(ExposurePreset::Sec2);
    let r1 = baseline.capture_subframe(CaptureInput::for_target("M31"));
    assert!(
        (r1.stack_mag_limit - BASE_MAG_LIMIT).abs() < 0.05,
        "single 2s uncooled backyard sub should start near 16.5 mag, got {:.3}",
        r1.stack_mag_limit
    );

    // Deep cooled stack at High Desert Mesa reaches ultra-faint >= 19.5 mag.
    let mut deep = make_cooled_observatory();
    deep.unlocked_sites_mask |= SiteId::HighDesertMesa.bit();
    deep.travel_to_site(SiteId::HighDesertMesa).expect("unlocked");
    deep.set_sensor_mode(SensorMode::NearInfrared);
    deep.set_exposure_preset(ExposurePreset::Sec30);

    let mut prev_mag = 0.0_f32;
    for _ in 0..16 {
        let rep = deep.capture_subframe(CaptureInput::for_target("M31"));
        assert!(rep.stack_mag_limit >= prev_mag);
        prev_mag = rep.stack_mag_limit;
    }
    assert!(
        deep.stack_mag_limit >= DEEP_MAG_TARGET,
        "deep cooled dark-sky stack must reach >= 19.5 mag, got {:.2}",
        deep.stack_mag_limit
    );

    // Trailing smears point-source flux and reduces magnitude reach.
    let mut trailed = make_cooled_observatory();
    trailed.set_exposure_preset(ExposurePreset::Sec30);
    let r_clean = deep.capture_subframe(CaptureInput::for_target("M31"));
    let r_trailed =
        trailed.capture_subframe(CaptureInput { polar_err_deg: 2.0, ..CaptureInput::for_target("M31") });
    assert!(r_trailed.stack_mag_limit < r_clean.stack_mag_limit - 1.5);
}

#[test]
fn tick_stacking_and_exposure_presets_integration() {
    assert_eq!(ExposurePreset::ALL.map(ExposurePreset::seconds), [2.0, 5.0, 15.0, 30.0]);
    assert_eq!(ExposurePreset::nearest(2.1), ExposurePreset::Sec2);
    assert_eq!(ExposurePreset::nearest(5.0), ExposurePreset::Sec5);
    assert_eq!(ExposurePreset::nearest(14.9), ExposurePreset::Sec15);
    assert_eq!(ExposurePreset::nearest(45.0), ExposurePreset::Sec30);

    let mut obs = ObservatoryProgress::default();
    obs.set_cooler_enabled(true);
    obs.set_exposure_preset(ExposurePreset::Sec5);

    // Inactive stacking still cools sensor but captures no sub-frames.
    assert!(obs.tick_stacking(5.0, CaptureInput::for_target("M57")).is_none());
    assert_eq!(obs.sub_count, 0);
    assert!(obs.sensor_temp_c < AMBIENT_TEMP_C);

    // Active stacking captures on every 5 s boundary.
    obs.set_stacking_active(true);
    assert!(obs.tick_stacking(2.5, CaptureInput::for_target("M57")).is_none());
    let first = obs.tick_stacking(2.5, CaptureInput::for_target("M57")).expect("5s frame completes");
    assert_eq!(first.sub_index, 1);

    // Switching target automatically saves previous stack count and starts a fresh stack.
    let switched = obs.capture_subframe(CaptureInput::for_target("M42"));
    assert_eq!(switched.sub_index, 1);
    assert_eq!(obs.total_stacks_captured, 1);
    assert_eq!(obs.stack_target_hash, target_hash("M42"));

    // Switching filter mode also resets the live stack and increments saved stack count.
    obs.set_sensor_mode(SensorMode::OiiiNarrowband);
    assert_eq!(obs.sub_count, 0);
    assert_eq!(obs.total_stacks_captured, 2);
}

#[test]
fn multi_site_specs_sqm_bortle_seeing_progression() {
    assert_eq!(SITES.len(), SITE_COUNT);
    for site in SiteId::ALL {
        assert_eq!(SiteId::from_u8(site.as_u8()), site);
        assert_eq!(site.spec().id, site);
    }
    assert_eq!(SiteId::from_u8(99), SiteId::BackyardPatio);

    let backyard = SiteId::BackyardPatio.spec();
    let foothills = SiteId::FoothillsOverlook.spec();
    let mesa = SiteId::HighDesertMesa.spec();
    let summit = SiteId::MountainObservatory.spec();

    assert_eq!(backyard.bortle, 4);
    assert!((backyard.sqm - 21.1).abs() < 1e-4);
    assert!((backyard.seeing_arcsec - 1.6).abs() < 1e-4);

    assert_eq!(foothills.bortle, 3);
    assert!((foothills.sqm - 21.6).abs() < 1e-4);
    assert!((foothills.seeing_arcsec - 1.3).abs() < 1e-4);

    assert_eq!(mesa.bortle, 1);
    assert!((mesa.sqm - 21.95).abs() < 1e-4);
    assert!((mesa.seeing_arcsec - 1.0).abs() < 1e-4);
    assert!(mesa.zodiacal_light);
    assert!(mesa.milky_way_vividness >= 0.95);

    assert_eq!(summit.bortle, 1);
    assert!((summit.sqm - 22.0).abs() < 1e-4);
    assert!((summit.seeing_arcsec - 0.65).abs() < 1e-4);
    assert!((summit.wind_shielding - 1.0).abs() < 1e-5);
    assert!(summit.has_permanent_pier);

    // Strictly improving sky darkness (SQM) and sharper seeing across the 4-site ladder.
    assert!(backyard.sqm < foothills.sqm && foothills.sqm < mesa.sqm && mesa.sqm < summit.sqm);
    assert!(
        backyard.seeing_arcsec > foothills.seeing_arcsec
            && foothills.seeing_arcsec > mesa.seeing_arcsec
            && mesa.seeing_arcsec > summit.seeing_arcsec
    );
}

#[test]
fn multi_site_unlock_guards_credit_purchase_and_error_messages() {
    let mut obs = ObservatoryProgress::default();

    // Locked sites reject travel with actionable error messages explaining how to unlock.
    for locked in [SiteId::FoothillsOverlook, SiteId::HighDesertMesa, SiteId::MountainObservatory] {
        let err = obs.travel_to_site(locked).expect_err("locked site must reject travel");
        assert!(matches!(err, ObservatoryError::SiteLocked { site, .. } if site == locked));
        let msg = err.to_string();
        assert!(msg.contains(locked.spec().name));
        assert!(msg.contains("Quest"));
    }

    // Buying FoothillsOverlook fails when credits < 450.
    obs.credits = FOOTHILLS_UNLOCK_CREDITS - 50;
    let err = obs.unlock_site_with_credits(SiteId::FoothillsOverlook).expect_err("insufficient credits");
    assert!(matches!(
        err,
        ObservatoryError::InsufficientCredits { site: SiteId::FoothillsOverlook, have: 400, need: 450 }
    ));
    assert!(err.to_string().contains("50 more"));

    // Buying FoothillsOverlook succeeds once credits >= 450, then rejects duplicate purchase.
    obs.credits = FOOTHILLS_UNLOCK_CREDITS + 25;
    let unlocked = obs.unlock_site_with_credits(SiteId::FoothillsOverlook).expect("credit unlock");
    assert_eq!(unlocked.id, SiteId::FoothillsOverlook);
    assert_eq!(obs.credits, 25);
    assert!(obs.is_site_unlocked(SiteId::FoothillsOverlook));
    assert!(matches!(
        obs.unlock_site_with_credits(SiteId::FoothillsOverlook),
        Err(ObservatoryError::AlreadyUnlocked { site: SiteId::FoothillsOverlook })
    ));

    // Travel updates active site and ambient temperature.
    let spec = obs.travel_to_site(SiteId::FoothillsOverlook).expect("can travel once unlocked");
    assert_eq!(obs.site(), SiteId::FoothillsOverlook);
    assert_eq!(obs.ambient_temp_c, spec.ambient_temp_c);

    // HighDesertMesa and MountainObservatory are quest-gated and explain which quest is required.
    obs.credits = 9999;
    let mesa_err = obs.unlock_site_with_credits(SiteId::HighDesertMesa).expect_err("quest gated");
    assert!(matches!(mesa_err, ObservatoryError::SiteRequiresQuest { site: SiteId::HighDesertMesa, .. }));
    assert!(mesa_err.to_string().contains("Narrowband Nebulae"));

    let obs_err = obs.unlock_site_with_credits(SiteId::MountainObservatory).expect_err("quest gated");
    assert!(matches!(obs_err, ObservatoryError::SiteRequiresQuest { site: SiteId::MountainObservatory, .. }));
    assert!(obs_err.to_string().contains("Observatory Key"));
}

#[test]
fn mountain_observatory_dome_wind_shielding_and_heavy_pier() {
    let windy_input = CaptureInput {
        polar_err_deg: 0.05,
        tracking_enabled: true,
        unguided_drift_arcsec_s: 0.12, // periodic worm drift
        wind_drift_arcsec_s: 0.25,     // gusty ridge wind
        ..CaptureInput::for_target("M51")
    };

    let mut patio = make_cooled_observatory();
    patio.set_exposure_preset(ExposurePreset::Sec15);
    let r_patio = patio.capture_subframe(windy_input);

    let mut summit = make_cooled_observatory();
    summit.unlocked_sites_mask |= SiteId::MountainObservatory.bit();
    summit.travel_to_site(SiteId::MountainObservatory).expect("unlocked");
    summit.set_exposure_preset(ExposurePreset::Sec15);
    let r_summit = summit.capture_subframe(windy_input);

    // Patio gets hammered by wind + unguided drift (~5.7″ > 1.5″); Summit dome+pier stays < 0.6″!
    assert!(r_patio.drift_arcsec > 5.0);
    assert!(r_patio.elongation > 2.5);
    assert!(
        r_summit.drift_arcsec < 0.7,
        "summit dome+pier drift should be < 0.7″, got {:.2}″",
        r_summit.drift_arcsec
    );
    assert_eq!(r_summit.elongation, 1.0);
    assert_eq!(r_summit.trailing_penalty, 1.0);
    assert!(r_summit.sub_snr > r_patio.sub_snr * 3.0);
}

#[test]
fn quest_1_2_3_first_light_precision_polar_and_double_double() {
    use telescope_shared::astro_cam::QuestId;
    assert_eq!(QUESTS.len(), QUEST_COUNT);
    for q in QuestId::ALL {
        assert_eq!(QuestId::from_u8(q.as_u8()), Some(q));
        assert_eq!(q.spec().id, q);
    }
    assert_eq!(QuestId::from_u8(99), None);

    let mut obs = ObservatoryProgress::default();

    // Quest 1: First Light (Moon & Jupiter visually -> +150 cr).
    let d1 = obs.record_visual_target("Moon");
    assert!(!d1.any());
    assert!(!obs.is_quest_completed(QuestId::FirstLight));
    let d2 = obs.record_visual_target("Jupiter");
    assert!(d2.completed_quest(QuestId::FirstLight));
    assert_eq!(d2.credits_awarded, 150);
    assert_eq!(obs.credits, 150);
    // Re-logging Moon/Jupiter does not double-pay.
    assert!(!obs.record_visual_target("Jupiter").any());
    assert_eq!(obs.credits, 150);

    // Quest 2: Precision Polar (< 0.15° -> +200 cr).
    assert!(obs.record_polar_alignment_deg(-0.1).is_err());
    assert!(obs.record_polar_alignment_deg(f32::NAN).is_err());
    assert!(!obs.record_polar_alignment_deg(0.20).expect("valid").any());
    assert!(!obs.record_polar_alignment_deg(0.15).expect("boundary is strictly < 0.15").any());
    let dp = obs.record_polar_alignment_deg(0.14).expect("valid");
    assert!(dp.completed_quest(QuestId::PrecisionPolar));
    assert_eq!(dp.credits_awarded, 200);
    assert_eq!(obs.credits, 350);

    // Quest 3: Split the Double-Double (ε¹ & ε² Lyrae at high power -> +200 cr).
    let low_power_err = obs.record_double_double_split(38.0, 1.4).expect_err("too low power");
    assert!(matches!(low_power_err, ObservatoryError::InsufficientPowerForDoubleDouble { .. }));
    assert!(low_power_err.to_string().contains("120×"));

    let bad_seeing_err = obs.record_double_double_split(200.0, 3.0).expect_err("too turbulent");
    assert!(matches!(bad_seeing_err, ObservatoryError::PoorSeeingForDoubleDouble { .. }));
    assert!(bad_seeing_err.to_string().contains("2.2″"));

    let dd = obs.record_double_double_split(133.0, 1.6).expect("clean split");
    assert!(dd.completed_quest(QuestId::SplitDoubleDouble));
    assert_eq!(dd.credits_awarded, 200);
    assert_eq!(obs.credits, 550);
}

#[test]
fn quest_4_5_6_messier_technician_and_iss_hunter() {
    use telescope_shared::astro_cam::QuestId;
    let mut obs = ObservatoryProgress::default();

    // Quest 4: Messier Apprentice (10 distinct Messier objects -> +300 cr, unlocks FoothillsOverlook).
    assert!(!obs.record_messier_count(9).any());
    assert!(!obs.is_site_unlocked(SiteId::FoothillsOverlook));
    let dm = obs.record_messier_count(10);
    assert!(dm.completed_quest(QuestId::MessierApprentice));
    assert!(dm.unlocked_site(SiteId::FoothillsOverlook));
    assert_eq!(dm.credits_awarded, 300);
    assert!(obs.is_site_unlocked(SiteId::FoothillsOverlook));

    // Quest 5: Master Technician (3 verified bench repairs with star-test -> +350 cr).
    assert!(!obs.record_verified_repair().any());
    assert!(!obs.record_verified_repair().any());
    let dr = obs.record_verified_repair();
    assert!(dr.completed_quest(QuestId::MasterTechnician));
    assert_eq!(dr.credits_awarded, 350);

    // Quest 6: ISS Hunter (observe ISS pass or Lunar Transit -> +300 cr).
    let di = obs.record_iss_observation(true);
    assert!(di.completed_quest(QuestId::IssHunter));
    assert_eq!(di.credits_awarded, 300);
    assert_eq!(obs.credits, 300 + 350 + 300);
}

#[test]
fn quest_7_narrowband_nebulae_unlocks_high_desert_mesa() {
    use telescope_shared::astro_cam::QuestId;

    // A Gold RGB Broadband stack must NOT complete Narrowband Nebulae.
    let mut rgb = make_cooled_observatory();
    rgb.set_sensor_mode(SensorMode::RgbBroadband);
    rgb.set_exposure_preset(ExposurePreset::Sec30);
    for _ in 0..GOLD_MIN_SUBS + 4 {
        rgb.capture_subframe(CaptureInput { target_flux_scale: 2.0, ..CaptureInput::for_target("M42") });
    }
    assert!(rgb.best_quality_grade() >= QualityGrade::Gold);
    assert_eq!(rgb.best_narrowband_quality_grade(), QualityGrade::None);
    assert!(!rgb.is_quest_completed(QuestId::NarrowbandNebulae));
    assert!(!rgb.is_site_unlocked(SiteId::HighDesertMesa));

    // A Gold H-α stack DOES complete Quest #7 (+400 cr) and unlocks HighDesertMesa!
    let mut ha = make_cooled_observatory();
    ha.set_sensor_mode(SensorMode::HAlpha);
    ha.set_exposure_preset(ExposurePreset::Sec15);
    for _ in 0..GOLD_MIN_SUBS {
        ha.capture_subframe(CaptureInput::for_target("M42"));
    }
    assert!(ha.best_narrowband_quality_grade() >= QualityGrade::Gold);
    assert!(ha.is_quest_completed(QuestId::NarrowbandNebulae));
    assert_eq!(ha.credits, 400);
    assert!(ha.is_site_unlocked(SiteId::HighDesertMesa));

    // O-III Gold stack also completes Quest #7.
    let mut oiii = make_cooled_observatory();
    oiii.set_sensor_mode(SensorMode::OiiiNarrowband);
    oiii.set_exposure_preset(ExposurePreset::Sec15);
    for _ in 0..GOLD_MIN_SUBS {
        oiii.capture_subframe(CaptureInput::for_target("M57"));
    }
    assert!(oiii.is_quest_completed(QuestId::NarrowbandNebulae));
    assert!(oiii.is_site_unlocked(SiteId::HighDesertMesa));
}

#[test]
fn quest_8_observatory_key_requires_six_quests_and_apod_stack() {
    use telescope_shared::astro_cam::QuestId;

    // Case A: 5 completed quests + APOD stack -> NOT enough yet (needs 6 quests).
    let mut obs = make_cooled_observatory();
    obs.record_visual_target("Moon");
    obs.record_visual_target("Jupiter"); // #1
    obs.record_polar_alignment_deg(0.10).unwrap(); // #2
    obs.record_double_double_split(150.0, 1.3).unwrap(); // #3
    obs.record_messier_count(10); // #4
    for _ in 0..3 {
        obs.record_verified_repair(); // #5
    }
    assert_eq!(obs.completed_quest_count(), 5);

    // Achieve APOD in RGB broadband (so Quest #7 Narrowband does not trigger).
    obs.set_sensor_mode(SensorMode::RgbBroadband);
    obs.set_exposure_preset(ExposurePreset::Sec30);
    for _ in 0..APOD_MIN_SUBS + 4 {
        obs.capture_subframe(CaptureInput { target_flux_scale: 2.0, ..CaptureInput::for_target("M31") });
    }
    assert_eq!(obs.best_quality_grade(), QualityGrade::Apod);
    assert_eq!(obs.completed_quest_count(), 5);
    assert!(!obs.is_quest_completed(QuestId::ObservatoryKey));
    assert!(!obs.is_site_unlocked(SiteId::MountainObservatory));

    // Completing the 6th quest (ISS Hunter) immediately triggers Observatory Key (+600 cr) & MountainObservatory!
    let delta = obs.record_iss_observation(false);
    assert!(delta.completed_quest(QuestId::IssHunter));
    assert!(delta.completed_quest(QuestId::ObservatoryKey));
    assert!(delta.unlocked_site(SiteId::MountainObservatory));
    assert_eq!(delta.credits_awarded, 300 + 600);
    assert!(obs.is_site_unlocked(SiteId::MountainObservatory));

    // Case B: 6 completed quests without an APOD stack -> Observatory Key remains locked.
    let mut no_apod = ObservatoryProgress::default();
    no_apod.record_visual_target("Moon");
    no_apod.record_visual_target("Jupiter");
    no_apod.record_polar_alignment_deg(0.08).unwrap();
    no_apod.record_double_double_split(140.0, 1.4).unwrap();
    no_apod.record_messier_count(10);
    for _ in 0..3 {
        no_apod.record_verified_repair();
    }
    no_apod.record_iss_observation(true);
    assert_eq!(no_apod.completed_quest_count(), 6);
    assert!(!no_apod.is_quest_completed(QuestId::ObservatoryKey));
    assert!(!no_apod.is_site_unlocked(SiteId::MountainObservatory));
}

#[test]
fn full_endgame_campaign_all_eight_quests_total_credits_and_all_sites() {
    use telescope_shared::astro_cam::QuestId;
    let mut obs = make_cooled_observatory();

    // Complete Quests #1 through #6.
    obs.record_visual_target("Moon");
    obs.record_visual_target("Jupiter");
    obs.record_polar_alignment_deg(0.09).unwrap();
    obs.record_double_double_split(133.0, 1.5).unwrap();
    obs.record_messier_count(12);
    for _ in 0..3 {
        obs.record_verified_repair();
    }
    obs.record_iss_observation(true);

    // Travel to FoothillsOverlook and shoot a deep cooled H-α stack on M42 -> unlocks #7 and #8!
    obs.travel_to_site(SiteId::FoothillsOverlook).expect("unlocked by quest 4");
    obs.set_sensor_mode(SensorMode::HAlpha);
    obs.set_exposure_preset(ExposurePreset::Sec15);
    for _ in 0..APOD_MIN_SUBS + 4 {
        obs.capture_subframe(CaptureInput::for_target("M42"));
    }

    assert_eq!(obs.completed_quest_count(), 8);
    for q in QuestId::ALL {
        assert!(obs.is_quest_completed(q), "expected quest {:?} completed", q);
    }
    // 150 + 200 + 200 + 300 + 350 + 300 + 400 + 600 = 2500 credits total.
    assert_eq!(obs.credits, 2500);

    // All 4 observing sites are unlocked and travelable.
    for site in SiteId::ALL {
        assert!(obs.is_site_unlocked(site));
        let spec = obs.travel_to_site(site).expect("all sites travelable");
        assert_eq!(obs.site(), spec.id);
    }

    // Re-evaluating quests is strictly idempotent with zero double-rewarding.
    let again = obs.evaluate_quests();
    assert!(!again.any());
    assert_eq!(obs.credits, 2500);
}

#[test]
fn nan_and_extreme_inputs_remain_finite_and_safe() {
    assert!(dark_current_e_per_s(f32::NAN).is_finite());
    assert!(thermal_noise_reduction_factor(f32::INFINITY).is_finite());
    assert!(ramp_sensor_temp(f32::NAN, -10.0, 5.0).is_finite());
    assert!(ramp_sensor_temp(6.0, f32::NAN, 5.0).is_finite());
    assert!(effective_seeing_arcsec(f32::NAN, SensorMode::NearInfrared, f32::NAN).is_finite());
    assert!(
        subframe_drift_arcsec(
            SiteId::BackyardPatio.spec(),
            f32::NAN,
            f32::INFINITY,
            true,
            f32::NAN,
            f32::NEG_INFINITY
        )
        .is_finite()
    );
    let (fwhm, elong, pen) = trailing_metrics(f32::NAN, f32::NAN);
    assert!(fwhm.is_finite() && elong.is_finite() && pen.is_finite());
    assert_eq!(evaluate_quality_grade(10, f32::NAN, 1.0), QualityGrade::None);

    let mut obs = ObservatoryProgress::default();
    let bad = CaptureInput {
        target_hash: 42,
        target_class: TargetSpectralClass::EmissionNebula,
        aperture_mm: f32::NAN,
        target_flux_scale: f32::INFINITY,
        polar_err_deg: f32::NAN,
        tracking_enabled: true,
        unguided_drift_arcsec_s: f32::NAN,
        wind_drift_arcsec_s: f32::NAN,
        moon_phase: f32::NAN,
        altitude_deg: f32::NAN,
    };
    let rep = obs.capture_subframe(bad);
    assert!(rep.sub_snr.is_finite());
    assert!(rep.stack_snr.is_finite());
    assert!(rep.stack_mag_limit.is_finite());
    assert!(obs.record_double_double_split(f32::NAN, 1.5).is_err());
    assert!(obs.record_double_double_split(150.0, f32::NAN).is_err());
    assert_eq!(QualityGrade::from_u8(99), QualityGrade::None);
    assert_eq!(QualityGrade::None.label(), "No Data");
    assert_eq!(QualityGrade::Bronze.label(), "Bronze");
    assert_eq!(QualityGrade::Silver.label(), "Silver");
    assert_eq!(QualityGrade::Gold.label(), "Gold");
}
