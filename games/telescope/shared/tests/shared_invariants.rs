use telescope_shared::{
    AIM_BARLOW, AIM_CAP_ON, AIM_CMOS, Aim, VIEW_CAMERA,
    astro_cam::{CaptureInput, ExposurePreset, ObservatoryProgress, QualityGrade, target_hash},
    eq_sim::EqSetup,
    goto_pad::{self, AlignmentMode, GotoPad, PadAction, PadKey},
    guide, items,
    optics_sim::{FILTER_MOON, FILTER_NONE, FILTER_UHC, RigOptics, filter_effect, filter_focus_shift_mm},
    sky::{self, DEG, SkyState},
};

#[test]
fn rough_stops_need_centering_before_two_star_certification() {
    let eq = EqSetup {
        level_x_deg: 0.,
        level_z_deg: 0.,
        polar_az_err_deg: 1.5,
        polar_alt_err_deg: -0.75,
        ..EqSetup::on_patio()
    };
    let sky = SkyState::at(0., 0., 1.);
    let mut pad = GotoPad::new_plugged();
    pad.align_plan = 2;
    for (done, name, mode) in [(0, "Vega", AlignmentMode::OneStar), (1, "Alpheratz", AlignmentMode::TwoStar)]
    {
        let (idx, star) = goto_pad::find_align_star(name).unwrap();
        pad.screen = goto_pad::SCREEN_ALIGN_SELECT;
        pad.align_step = goto_pad::ALIGN_STEP_CENTER;
        pad.target_kind = goto_pad::TARGET_ALIGN_STAR;
        pad.target_index = idx as u8;
        pad.target_ra_rad = star.ra_deg * DEG;
        pad.target_dec_rad = star.dec_deg * DEG;
        assert!(pad.refresh_destination(&eq, &sky));
        pad.finish_slew();
        let (az, alt) = (pad.slew_cmd_az_rad, pad.slew_cmd_alt_rad);
        let rough = goto_pad::world_from_az_alt(az, alt);
        let miss = goto_pad::angular_separation_deg(rough, star.world_dir(&sky));
        assert!(miss > 0.1 && miss < 6., "{name} rough miss {miss} degrees");
        let before = pad.alignment_mode();
        assert_eq!(
            pad.press_key(PadKey::Enter, az, alt, &eq, &sky),
            PadAction::Warning(goto_pad::PadNotice::CenterStar)
        );
        assert!(pad.render_lcd(&sky, az, alt)[1].contains("CENTER IN EYEPIECE"));
        assert!(pad.notice().message().contains("eyepiece"));
        assert!(pad.confirm_align_star(idx, rough, &eq, &sky).is_err());
        assert_eq!(pad.alignment_mode(), before);
        assert_eq!(pad.align_stars_done, done);
        assert_eq!(pad.align_step, goto_pad::ALIGN_STEP_CENTER);
        let (az, alt) = sky::angles(star.world_dir(&sky));
        assert_eq!(pad.press_key(PadKey::Enter, az, alt, &eq, &sky), PadAction::Aligned(mode));
    }
    assert_eq!(pad.alignment_mode(), AlignmentMode::TwoStar);
    for name in ["M31", "M13"] {
        let (idx, spec) = guide::find_target(name).unwrap();
        let (ra, dec) = goto_pad::guide_target_ra_dec(idx, &sky).unwrap();
        let landed = pad.commanded_goto_world(ra, dec, &eq, &sky);
        let arcmin = goto_pad::angular_separation_deg(landed, guide::target_direction(spec, &sky)) * 60.;
        eprintln!("{name} miss {arcmin:.4} arcmin");
        assert!(arcmin < 1., "{name} missed by {arcmin} arcmin");
    }
}

#[test]
fn every_eyepiece_retains_transmission_and_glass_focus_shift() {
    let mut optics = RigOptics::default();
    let clear = filter_effect(FILTER_NONE);
    let eyepieces = [
        items::PART_EYEPIECE_40,
        items::PART_EYEPIECE_32,
        items::PART_EYEPIECE_20,
        items::PART_EYEPIECE_13,
        items::PART_EYEPIECE_9,
        items::PART_EYEPIECE_6,
    ];
    for filter in [FILTER_NONE, FILTER_MOON, FILTER_UHC] {
        for ep in eyepieces {
            assert!(optics.set_filter(ep, filter));
            assert_eq!(optics.filter_for(ep), filter);
            let effect = optics.active_filter_effect(ep);
            assert_eq!(effect, filter_effect(filter));
            if filter != FILTER_NONE {
                assert_ne!(effect, clear);
                assert!(
                    effect.moon_transmission < 1.
                        && effect.star_transmission < 1.
                        && effect.sky_glow_transmission < 1.
                );
                assert_eq!(effect.nebula_contrast_boost, if filter == FILTER_UHC { 2.6 } else { 1. });
                assert_eq!(filter_focus_shift_mm(optics.filter_for(ep)), 0.15);
                assert!(eyepieces.iter().all(|&other| other == ep || optics.filter_for(other) != filter));
            }
            assert!(optics.set_filter(ep, FILTER_NONE));
            assert_eq!(optics.active_filter_effect(ep), clear);
            assert_eq!(filter_focus_shift_mm(optics.filter_for(ep)), 0.);
            assert!(optics.set_filter(ep, filter));
        }
    }
}

#[test]
fn integration_counts_only_completed_exposures_at_their_original_duration() {
    let mut obs = ObservatoryProgress::default();
    let m31 = CaptureInput::for_target("M31");
    obs.set_stacking_active(true);
    for _ in 0..12 {
        obs.tick_stacking(5., m31).unwrap();
    }
    obs.set_stacking_active(false);
    obs.set_exposure_preset(ExposurePreset::Sec30);
    assert_eq!(obs.stack_state().total_integration_s(), 60.);
    obs.capture_subframe(m31);
    assert_eq!(obs.stack_state().total_integration_s(), 90.);
    obs.reset_stack();
    assert_eq!(obs.stack_state().total_integration_s(), 0.);
}

fn camera_on(name: &str, sky: &SkyState) -> Aim {
    let dir = guide::target_direction(guide::find_target(name).unwrap().1, sky);
    let (az, alt) = sky::angles(dir);
    Aim {
        az,
        alt,
        flags: AIM_CMOS,
        view: VIEW_CAMERA,
        focus_mm: items::best_focus_mm(items::PART_CMOS_CAMERA),
        ..Aim::default()
    }
}

#[test]
fn no_camera_credit_for_invalid_views_or_interrupted_subs() {
    let sky = SkyState::epoch();
    let good = camera_on("M31", &sky);
    let mut obs = ObservatoryProgress::default();
    let invalid = [
        (Aim { alt: -4. * DEG, ..good }, true),
        (Aim { alt: good.alt + 0.51 * good.optic().field(), ..good }, true),
        (Aim { flags: good.flags | AIM_CAP_ON, ..good }, true),
        (Aim { focus_mm: good.focus_mm + 4., ..good }, true),
        (Aim { flags: 0, ..good }, true),
        (good, false),
    ];
    for (aim, clear) in invalid {
        assert!(obs.accept_sub(aim, &sky, clear, 0.).is_err());
        assert_eq!(obs, ObservatoryProgress::default());
    }
    let below = CaptureInput { altitude_deg: -4., ..CaptureInput::default() };
    assert_eq!(obs.capture_subframe(below).grade, QualityGrade::None);
    obs.set_stacking_active(true);
    assert!(obs.tick_stacking(5., below).is_none());
    assert_eq!(obs.sub_count, 0);
    assert_eq!(obs.best_quality_grade(), QualityGrade::None);
    assert!(obs.tick_capture(4., good, &sky, true, 0.).unwrap().is_none());
    assert!(obs.tick_capture(1., good, &sky, false, 0.).is_err());
    assert!(obs.tick_capture(1., good, &sky, true, 0.).unwrap().is_none());
    assert_eq!(obs.sub_count, 0);
    assert_eq!(obs.sub_elapsed_s, 1.);
}

#[test]
fn stack_depth_follows_only_its_target_even_when_paused() {
    let sky = SkyState::epoch();
    let m31 = camera_on("M31", &sky);
    let mut obs = ObservatoryProgress::default();
    for _ in 0..12 {
        obs.accept_sub(m31, &sky, true, 0.).unwrap();
    }
    obs.set_stacking_active(false);
    for other in ["Moon", "Saturn", "M13"] {
        assert!(obs.stack_for_view(camera_on(other, &sky), &sky, true).is_none());
    }
    assert!(obs.stack_for_view(m31, &sky, false).is_none());
    assert!(obs.accept_sub(m31, &sky, false, 0.).is_err());
    assert_eq!(obs.stack_for_view(m31, &sky, true).unwrap().sub_count, 12);
    let m13 = camera_on("M13", &sky);
    obs.set_stacking_active(true);
    obs.tick_capture(4., m31, &sky, true, 0.).unwrap();
    assert!(obs.tick_capture(1., m13, &sky, true, 0.).unwrap().is_none());
    assert_eq!(obs.quality_grade(), QualityGrade::None);
    assert_eq!(obs.total_exposure_s, 0);
    obs.tick_capture(4., m13, &sky, true, 0.).unwrap().unwrap();
    assert_eq!(obs.stack_target_hash, target_hash("M13"));
    assert_eq!(obs.sub_count, 1);
    assert_eq!(obs.total_exposure_s, 5);
    assert!(obs.stack_for_view(m31, &sky, true).is_none());
}

#[test]
fn untracked_m31_follows_sky_clock_and_stretch_only_affects_preview() {
    let sky = SkyState::epoch();
    let m31 = camera_on("M31", &sky);
    let mut obs = ObservatoryProgress::default();
    let mut linear = obs;
    linear.auto_stretch = false;
    assert!(obs.preview_stretch(0.02) > 0.05);
    assert_eq!(linear.preview_stretch(0.02), 0.02);
    assert_eq!(obs.preview_stretch(1.), 1.);
    let report = obs.accept_sub(m31, &sky, true, 0.).unwrap();
    assert_eq!(report, linear.accept_sub(m31, &sky, true, 0.).unwrap());
    let end = SkyState::at(f64::from(sky::TIME_SCALE * report.exposure_s), 0., 1.);
    let dir = |sky| guide::target_direction(guide::find_target("M31").unwrap().1, sky);
    let arcsec = goto_pad::angular_separation_deg(dir(&sky), dir(&end)) * 3600.;
    assert!((report.drift_arcsec - arcsec).abs() < 1., "reported {} vs actual {arcsec}", report.drift_arcsec);
}

#[test]
fn log_requires_visible_overlap_through_the_actual_stop() {
    use telescope_shared::tools::FieldTools;
    let sky = SkyState::epoch();
    let (idx, target) = guide::find_target("M13").unwrap();
    let (az, alt) = sky::angles(guide::target_direction(target, &sky));
    let ep = items::PART_EYEPIECE_6;
    let aim = Aim {
        view: 2,
        flags: AIM_BARLOW,
        eyepiece: ep,
        az,
        alt,
        focus_mm: items::best_focus_mm(ep),
        ..Aim::default()
    };
    let optics = RigOptics::default();
    let mut tools = FieldTools::default();
    let offset = |arcmin| Aim { alt: alt + arcmin * DEG / 60., ..aim };
    assert!((aim.optic().field() * 30. / DEG - 4.35).abs() < 1e-4);
    assert_eq!(tools.check_and_log(offset(15.).tube().forward(), 0., &sky), None);
    for (view, clear) in [
        (offset(15.), true),
        (offset(14.4), true),
        (Aim { flags: aim.flags | AIM_CAP_ON, ..aim }, true),
        (Aim { alt: -4. * DEG, ..aim }, true),
        (Aim { view: 0, ..aim }, true),
        (aim, false),
    ] {
        assert_eq!(tools.check_and_log_view(view, &optics, 0., &sky, clear), None);
        assert_eq!(tools.logged_mask(), 0);
    }
    // M13's 10′ halo still overlaps just inside the 14.35′ outer limit.
    assert_eq!(tools.check_and_log_view(offset(14.3), &optics, 0., &sky, true), Some(idx));
    assert_eq!(tools.check_and_log_view(aim, &optics, 0., &sky, true), None);
    tools.set_logged_mask(0);
    let wider = Aim { flags: 0, ..offset(15.) };
    assert_eq!(tools.check_and_log_view(wider, &optics, 0., &sky, true), Some(idx));
    tools.set_logged_mask(0);
    let camera = camera_on("Saturn", &sky);
    let outside =
        Aim { alt: camera.alt + camera.optic().field() * 0.51, flags: camera.flags | AIM_BARLOW, ..camera };
    assert_eq!(tools.check_and_log_view(outside, &optics, 0., &sky, true), None);
    assert_eq!(
        tools.check_and_log_view(camera, &optics, 0., &sky, true),
        Some(guide::find_target("Saturn").unwrap().0)
    );
}
