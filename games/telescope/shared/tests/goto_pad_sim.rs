//! Standalone deterministic verification suite for the physical equatorial GoTo hand
//! controller (`games/telescope/shared/src/goto_pad.rs`).

use telescope_shared::{eq_sim, goto_pad, guide, optics_sim, sky};

use das_entity::{Audience, Component, World, read_component, write_component};
use das_math::{Quat, Vec3};
use eq_sim::EqSetup;
use goto_pad::{
    ALIGN_STAR_COUNT, ALIGN_STARS, AlignmentMode, CatalogCategory, GotoPad, LCD_COLS, LCD_ROWS,
    MERIDIAN_LIMIT_DEG, MIN_ALIGN_STAR_ALT_DEG, MeridianCheck, PARK_ALT_RAD, PARK_AZ_RAD, PadAction, PadKey,
    PadNotice, PadScreen, PierSide, SLEW_RATE_1X_DEG_S, SLEW_RATE_8X_DEG_S, SLEW_RATE_64X_DEG_S,
    SLEW_RATE_MAX_DEG_S, SlewRate, TARGET_ALIGN_STAR, angular_separation_deg, catalog_entries,
    check_meridian_flip, find_align_star, guide_target_ra_dec, hour_angle_rad, lst_rad, nominal_pier_side,
    register, visible_align_stars, visible_align_stars_excluding, world_from_az_alt,
};
use sky::{DEG, SkyState, angles};
use std::f32::consts::TAU;

fn assert_lcd_dimensions(lines: &[String; LCD_ROWS], context: &str) {
    for (row, line) in lines.iter().enumerate() {
        let count = line.chars().count();
        assert_eq!(count, LCD_COLS, "{context} row {row} must be {LCD_COLS} chars, got {count}: '{line}'");
    }
}

fn polar_aligned_eq() -> EqSetup {
    let mut eq = EqSetup::on_patio();
    eq.level_x_deg = 0.0;
    eq.level_z_deg = 0.0;
    eq.polar_az_err_deg = 0.0;
    eq.polar_alt_err_deg = 0.0;
    eq.lock_clutches();
    eq.set_saddle_locked(true);
    eq
}

fn slightly_misaligned_eq(az_err_deg: f32, alt_err_deg: f32) -> EqSetup {
    let mut eq = polar_aligned_eq();
    eq.polar_az_err_deg = az_err_deg;
    eq.polar_alt_err_deg = alt_err_deg;
    eq
}

fn star_rigid_world(name: &str, sky: &SkyState) -> (usize, Vec3) {
    let (idx, star) = find_align_star(name).unwrap_or_else(|| panic!("missing star {name}"));
    let eq_v = star.equatorial_vec();
    let w = (sky.axes[0] * eq_v.x + sky.axes[1] * eq_v.y + sky.axes[2] * eq_v.z).direction_or(Vec3::Y);
    (idx, w)
}

#[test]
fn component_registers_replicates_and_roundtrips_bytes() {
    assert_eq!(GotoPad::INFO.audience, Audience::Nearby);
    assert_eq!(size_of::<GotoPad>(), 104);

    let mut world = World::new();
    register(&mut world);
    let mut pad = GotoPad::new_plugged();
    pad.cycle_slew_rate();
    let entity = world.spawn((pad,));
    let stored = *world.get::<GotoPad>(entity).expect("GotoPad attached");
    assert_eq!(stored, pad);

    let mut bytes = vec![0u8; size_of::<GotoPad>()];
    write_component(&mut bytes, stored);
    let decoded = read_component::<GotoPad>(&bytes).expect("valid serialized GotoPad");
    assert_eq!(decoded, stored);
}

#[test]
fn unaligned_goto_refuses_by_default_and_misses_by_twelve_degrees_when_forced() {
    let sky = SkyState::epoch();
    let eq = polar_aligned_eq();
    let (m31_idx, _) = guide::find_target("M31").expect("M31 in catalog");
    let (m31_ra, m31_dec) = guide_target_ra_dec(m31_idx, &sky).expect("M31 coords");

    // Unplugged pad refuses cleanly.
    let mut pad = GotoPad::default();
    assert_eq!(
        pad.request_goto_guide_target(m31_idx, 0.0, 45.0 * DEG, &eq, &sky),
        PadAction::Warning(PadNotice::NotPluggedIn)
    );

    // Plugged but unaligned pad refuses GoTo with explicit alignment warning.
    pad.plug(true);
    assert_eq!(pad.alignment_mode(), AlignmentMode::Unaligned);
    let act = pad.request_goto_guide_target(m31_idx, 0.0, 45.0 * DEG, &eq, &sky);
    assert_eq!(act, PadAction::Warning(PadNotice::AlignRequired));
    assert_eq!(pad.notice().message(), "Align 1-Star or 2-Star first");
    assert!(!pad.slewing);

    let lcd = pad.render_lcd(&sky, 0.0, 45.0 * DEG);
    assert_lcd_dimensions(&lcd, "unaligned warning");
    assert!(lcd[2].contains("ALIGN 1/2-STAR FIRST"), "unexpected line 2: '{}'", lcd[2]);

    // When unaligned GoTo is explicitly allowed, realistic ~12° home error causes a wide miss.
    pad.allow_unaligned_goto = true;
    let miss_deg = pad.pointing_error_deg(m31_ra, m31_dec, &eq, &sky);
    assert!((8.0..=15.0).contains(&miss_deg), "expected ~12° unaligned miss on M31, got {miss_deg:.2}°");

    // Custom home index error scales the unaligned pointing miss deterministically.
    pad.set_home_error_deg(4.0, -3.0);
    let custom_miss = pad.pointing_error_deg(m31_ra, m31_dec, &eq, &sky);
    assert!(
        (3.5..=6.0).contains(&custom_miss),
        "expected ~4-5° miss for (4°,-3°) home error, got {custom_miss:.2}°"
    );
}

#[test]
fn one_star_alignment_captures_index_offset_and_sharply_reduces_nearby_error() {
    let sky = SkyState::epoch();
    // Realistic small residual polar error (~0.8°) + default ~12° home index error.
    let eq = slightly_misaligned_eq(0.6, 0.5);
    let mut pad = GotoPad::new_plugged();

    let (vega_idx, vega_world) = star_rigid_world("Vega", &sky);
    let (m57_idx, _) = guide::find_target("M57").expect("M57 Ring Nebula in catalog");
    let (m57_ra, m57_dec) = guide_target_ra_dec(m57_idx, &sky).expect("M57 coords");

    // Before alignment: M57 misses by ~10°+.
    let err_before = pad.pointing_error_deg(m57_ra, m57_dec, &eq, &sky);
    assert!(err_before > 8.0, "expected large unaligned error, got {err_before:.2}°");

    // Center Vega and confirm 1-Star alignment.
    let mode = pad.confirm_align_star(vega_idx, vega_world, &eq, &sky).expect("1-Star align");
    assert_eq!(mode, AlignmentMode::OneStar);
    assert_eq!(pad.alignment_mode(), AlignmentMode::OneStar);
    assert!(pad.offset_ra_rad.abs() > 5.0 * DEG, "offset_ra should capture index error");
    assert!(pad.offset_dec_rad.abs() > 2.0 * DEG, "offset_dec should capture index error");

    // Right at Vega: virtually zero error; at nearby M57 (~6.6° from Vega): < 0.15°!
    let vega = ALIGN_STARS[vega_idx];
    let err_vega = pad.pointing_error_deg(vega.ra_deg * DEG, vega.dec_deg * DEG, &eq, &sky);
    let err_m57 = pad.pointing_error_deg(m57_ra, m57_dec, &eq, &sky);
    assert!(err_vega < 0.01, "Vega error after 1-star align should be ~0°, got {err_vega:.4}°");
    assert!(err_m57 < 0.15, "nearby M57 error after 1-star align should be <0.15°, got {err_m57:.4}°");

    // Far across the sky (Alpheratz, ~83° away in RA), residual polar tilt still degrades 1-Star accuracy.
    let (_, alph) = find_align_star("Alpheratz").unwrap();
    let err_far = pad.pointing_error_deg(alph.ra_deg * DEG, alph.dec_deg * DEG, &eq, &sky);
    assert!(
        err_far > err_m57 * 3.0,
        "1-Star residual polar skew across sky ({err_far:.3}°) should exceed nearby error ({err_m57:.3}°)"
    );
}

#[test]
fn two_star_alignment_achieves_pinpoint_all_sky_accuracy_and_estimates_polar_error() {
    let sky = SkyState::epoch();
    // Significant unaligned polar error (3.8° az, 2.4° alt -> ~4.5° total polar misalignment).
    let eq = slightly_misaligned_eq(3.8, 2.4);
    let true_polar_err = eq.polar_error_deg();
    assert!(true_polar_err > 3.5, "expected substantial polar error, got {true_polar_err:.2}°");

    let mut pad = GotoPad::new_plugged();
    pad.align_plan = 2;

    // Step 1: Center Vega (West of meridian).
    let (vega_idx, vega_world) = star_rigid_world("Vega", &sky);
    assert_eq!(pad.confirm_align_star(vega_idx, vega_world, &eq, &sky), Ok(AlignmentMode::OneStar));

    // Measure 1-Star cross-sky error on distant eastern & southern targets.
    let check_ids = ["M31", "M45", "M15", "M27", "Saturn", "Mars"];
    let mut max_one_star_err = 0.0_f32;
    for id in check_ids {
        let (idx, _) = guide::find_target(id).unwrap();
        let (ra, dec) = guide_target_ra_dec(idx, &sky).unwrap();
        max_one_star_err = max_one_star_err.max(pad.pointing_error_deg(ra, dec, &eq, &sky));
    }
    assert!(
        max_one_star_err > 1.5,
        "1-Star with {true_polar_err:.2}° polar error must show >1.5° cross-sky error, got {max_one_star_err:.2}°"
    );

    // Step 2: Center Alpheratz (well-separated in East).
    let (alph_idx, alph_world) = star_rigid_world("Alpheratz", &sky);
    assert_eq!(pad.confirm_align_star(alph_idx, alph_world, &eq, &sky), Ok(AlignmentMode::TwoStar));
    assert_eq!(pad.alignment_mode(), AlignmentMode::TwoStar);

    // Every target across the ENTIRE sky must now land within < 0.05°!
    for id in check_ids {
        let (idx, _) = guide::find_target(id).unwrap();
        let (ra, dec) = guide_target_ra_dec(idx, &sky).unwrap();
        let err = pad.pointing_error_deg(ra, dec, &eq, &sky);
        assert!(err < 0.05, "2-Star error on {id} must be < 0.05°, got {err:.4}°");
    }

    // Also verify all 12 alignment stars (including opposite sky regions) land within < 0.05°!
    for star in ALIGN_STARS {
        let err = pad.pointing_error_deg(star.ra_deg * DEG, star.dec_deg * DEG, &eq, &sky);
        assert!(err < 0.05, "2-Star all-sky error on {} must be < 0.05°, got {err:.4}°", star.name);
    }

    // Polar error estimate from the 2-Star model must match the true mount polar error!
    let est_diff = (pad.polar_error_est_deg - true_polar_err).abs();
    assert!(
        est_diff < 0.25,
        "2-Star polar error estimate {:.2}° should match true {:.2}° (diff {:.2}°)",
        pad.polar_error_est_deg,
        true_polar_err,
        est_diff
    );

    // Verify a well-polar-aligned mount reports near-zero estimated polar error.
    let aligned_eq = polar_aligned_eq();
    let mut pad_aligned = GotoPad::new_plugged();
    pad_aligned.align_plan = 2;
    pad_aligned.confirm_align_star(vega_idx, vega_world, &aligned_eq, &sky).unwrap();
    pad_aligned.confirm_align_star(alph_idx, alph_world, &aligned_eq, &sky).unwrap();
    assert!(
        pad_aligned.polar_error_est_deg < 0.15,
        "aligned mount polar estimate should be <0.15°, got {:.3}°",
        pad_aligned.polar_error_est_deg
    );

    // Verify slight human centering jitter (~0.015°) still delivers < 0.05° cross-sky accuracy.
    let mut pad_noisy = GotoPad::new_plugged();
    pad_noisy.align_plan = 2;
    let jitter = Quat::around(Vec3::Y, 0.012 * DEG);
    pad_noisy.confirm_align_star(vega_idx, jitter.turn(vega_world), &eq, &sky).unwrap();
    pad_noisy.confirm_align_star(alph_idx, jitter.inverse().turn(alph_world), &eq, &sky).unwrap();
    let (m31_idx, _) = guide::find_target("M31").unwrap();
    let (m31_ra, m31_dec) = guide_target_ra_dec(m31_idx, &sky).unwrap();
    let noisy_err = pad_noisy.pointing_error_deg(m31_ra, m31_dec, &eq, &sky);
    assert!(noisy_err < 0.05, "noisy 2-Star error on M31 should stay < 0.05°, got {noisy_err:.4}°");
}

#[test]
fn two_star_alignment_rejects_same_or_too_close_second_star() {
    let sky = SkyState::epoch();
    let eq = slightly_misaligned_eq(2.5, 1.5);
    let mut pad = GotoPad::new_plugged();
    pad.align_plan = 2;

    let (vega_idx, vega_world) = star_rigid_world("Vega", &sky);
    assert_eq!(pad.confirm_align_star(vega_idx, vega_world, &eq, &sky), Ok(AlignmentMode::OneStar));

    // Attempting to confirm Vega again as Star 2 must fail cleanly.
    assert_eq!(pad.confirm_align_star(vega_idx, vega_world, &eq, &sky), Err(PadNotice::StarsTooClose));
    assert_eq!(pad.alignment_mode(), AlignmentMode::OneStar);
    assert_eq!(pad.notice(), PadNotice::StarsTooClose);

    // Visible 2nd-star list automatically excludes Star 1.
    let second_choices = visible_align_stars_excluding(&sky, Some(vega_idx));
    assert!(!second_choices.as_slice().contains(&(vega_idx as u8)));
    assert!(second_choices.len() >= 4, "expected several distant 2nd stars, got {}", second_choices.len());
}

#[test]
fn alignment_star_horizon_filtering_never_offers_below_horizon_stars() {
    // At epoch (20:15 MDT Oct 21): Vega, Altair, Deneb, Fomalhaut, Alpheratz, Mirfak are >= 15° alt;
    // Sirius, Rigel, Betelgeuse, Arcturus are below 15° (or below horizon).
    let epoch_sky = SkyState::epoch();
    let vis_epoch = visible_align_stars(&epoch_sky);
    assert!(vis_epoch.len() >= 5, "expected at least 5 visible stars at epoch, got {}", vis_epoch.len());

    for &idx in vis_epoch.as_slice() {
        let star = ALIGN_STARS[idx as usize];
        let (alt_deg, _) = star.alt_az_deg(&epoch_sky);
        assert!(
            alt_deg >= MIN_ALIGN_STAR_ALT_DEG,
            "offered star {} is below {MIN_ALIGN_STAR_ALT_DEG}° ({alt_deg:.2}°)",
            star.name
        );
    }

    // Verify known below-horizon / low winter & spring stars are excluded at epoch.
    for hidden_name in ["Sirius", "Rigel", "Betelgeuse", "Arcturus"] {
        let (idx, star) = find_align_star(hidden_name).unwrap();
        let (alt_deg, _) = star.alt_az_deg(&epoch_sky);
        assert!(alt_deg < MIN_ALIGN_STAR_ALT_DEG, "{hidden_name} expected <15° at epoch, got {alt_deg:.1}°");
        assert!(
            !vis_epoch.as_slice().contains(&(idx as u8)),
            "below-15° star {hidden_name} must never be offered!"
        );
    }

    // 6 hours later (02:15 MDT): winter stars (Aldebaran, Betelgeuse, Rigel, Capella, Sirius) have risen!
    let late_sky = SkyState::at(6.0 * 3600.0, 0.0, 1.0);
    let vis_late = visible_align_stars(&late_sky);
    for &idx in vis_late.as_slice() {
        let star = ALIGN_STARS[idx as usize];
        let (alt_deg, _) = star.alt_az_deg(&late_sky);
        assert!(alt_deg >= MIN_ALIGN_STAR_ALT_DEG, "late-night offered star {} < 15°", star.name);
    }
    let (aldebaran_idx, _) = find_align_star("Aldebaran").unwrap();
    let (betelgeuse_idx, _) = find_align_star("Betelgeuse").unwrap();
    let (sirius_idx, _) = find_align_star("Sirius").unwrap();
    assert!(vis_late.as_slice().contains(&(aldebaran_idx as u8)), "Aldebaran should be visible at 02:15 MDT");
    assert!(
        vis_late.as_slice().contains(&(betelgeuse_idx as u8)),
        "Betelgeuse should be visible at 02:15 MDT"
    );
    assert!(vis_late.as_slice().contains(&(sirius_idx as u8)), "Sirius should be visible at 02:15 MDT");
}

#[test]
fn sync_to_target_promotes_unaligned_refines_one_star_and_trims_two_star() {
    let sky = SkyState::epoch();
    let eq = slightly_misaligned_eq(2.0, 1.5);
    let mut pad = GotoPad::new_plugged();

    // 1. Sync from Unaligned -> promotes to OneStar and zeros pointing error on synced star.
    let (deneb_idx, deneb_world) = star_rigid_world("Deneb", &sky);
    let deneb = ALIGN_STARS[deneb_idx];
    assert_eq!(
        pad.sync_to_star(deneb.ra_deg * DEG, deneb.dec_deg * DEG, deneb_world, &eq, &sky),
        PadNotice::Synced
    );
    assert_eq!(pad.alignment_mode(), AlignmentMode::OneStar);
    assert!(pad.pointing_error_deg(deneb.ra_deg * DEG, deneb.dec_deg * DEG, &eq, &sky) < 0.01);

    // 2. Sync from OneStar onto a new star (Altair) -> zeros error on Altair.
    let (altair_idx, altair_world) = star_rigid_world("Altair", &sky);
    let altair = ALIGN_STARS[altair_idx];
    pad.sync_to_star(altair.ra_deg * DEG, altair.dec_deg * DEG, altair_world, &eq, &sky);
    assert!(pad.pointing_error_deg(altair.ra_deg * DEG, altair.dec_deg * DEG, &eq, &sky) < 0.01);

    // 3. Sync from TwoStar preserves 2-star model & polar estimate while applying fine local trim.
    pad.clear_alignment();
    pad.align_plan = 2;
    let (vega_idx, vega_world) = star_rigid_world("Vega", &sky);
    let (alph_idx, alph_world) = star_rigid_world("Alpheratz", &sky);
    pad.confirm_align_star(vega_idx, vega_world, &eq, &sky).unwrap();
    pad.confirm_align_star(alph_idx, alph_world, &eq, &sky).unwrap();
    let saved_polar = pad.polar_error_est_deg;

    // Simulate a slight 0.08° mechanical bump after 2-star alignment, then Sync on Deneb.
    pad.home_err_ra_rad += 0.08 * DEG;
    pad.sync_to_star(deneb.ra_deg * DEG, deneb.dec_deg * DEG, deneb_world, &eq, &sky);
    assert_eq!(pad.alignment_mode(), AlignmentMode::TwoStar);
    assert_eq!(pad.polar_error_est_deg, saved_polar);
    assert!(pad.pointing_error_deg(deneb.ra_deg * DEG, deneb.dec_deg * DEG, &eq, &sky) < 0.02);
}

#[test]
fn lcd_renders_exact_4x20_across_all_six_screens() {
    let sky = SkyState::epoch();
    let eq = slightly_misaligned_eq(2.2, 1.4);
    let mut pad = GotoPad::new_plugged();
    let (cur_az, cur_alt) = (210.0 * DEG, 42.0 * DEG);

    // 1. Home screen
    let home = pad.render_lcd(&sky, cur_az, cur_alt);
    assert_lcd_dimensions(&home, "Home");
    assert!(home[0].contains("UNALIGNED") && home[0].contains("SIDEREAL"));
    assert!(home[1].contains("RA ") && home[1].contains("DEC "));
    assert!(home[2].contains("1:ALIGN") && home[2].contains("2:CATALOG"));
    assert!(home[3].contains("3:UTILITY"));

    // 2. AlignSelect (mode -> star pick -> centering)
    pad.press_key(PadKey::Enter, cur_az, cur_alt, &eq, &sky);
    assert_eq!(pad.screen(), PadScreen::AlignSelect);
    let align_mode = pad.render_lcd(&sky, cur_az, cur_alt);
    assert_lcd_dimensions(&align_mode, "AlignSelect mode");
    assert!(align_mode[1].contains("1-STAR ALIGN"));
    assert!(align_mode[2].contains("2-STAR ALIGN"));

    pad.press_key(PadKey::Enter, cur_az, cur_alt, &eq, &sky); // pick star
    let align_pick = pad.render_lcd(&sky, cur_az, cur_alt);
    assert_lcd_dimensions(&align_pick, "AlignSelect pick");
    assert!(align_pick[0].contains("ALIGN STAR 1/1"));
    assert!(align_pick[1].contains("VEGA"));
    assert!(align_pick[2].contains("ALT ") && align_pick[2].contains("AZ "));

    pad.press_key(PadKey::Enter, cur_az, cur_alt, &eq, &sky); // slew or tripod-clash flip prompt
    if pad.screen() == PadScreen::MeridianFlipPrompt {
        pad.press_key(PadKey::Enter, cur_az, cur_alt, &eq, &sky);
        let (mut saz, mut salt) = (cur_az, cur_alt);
        for _ in 0..400 {
            let (na, nl, arrived) = pad.tick_slew(saz, salt, 0.1);
            saz = na;
            salt = nl;
            if arrived {
                break;
            }
        }
    }
    let align_center = pad.render_lcd(&sky, cur_az, cur_alt);
    assert_lcd_dimensions(&align_center, "AlignSelect center");
    assert!(align_center[0].contains("SLEW TO VEGA"));
    assert!(align_center[1].contains("CENTER IN EYEPIECE"));
    assert!(align_center[2].contains("PRESS ENTER TO ALIGN"));

    // Complete 1-Star alignment on Vega.
    let (_, vega_w) = star_rigid_world("Vega", &sky);
    let (vaz, valt) = angles(vega_w);
    pad.press_key(PadKey::Enter, vaz, valt, &eq, &sky);
    assert_eq!(pad.screen(), PadScreen::Home);
    assert!(pad.render_lcd(&sky, vaz, valt)[0].contains("1-STAR OK"));

    // 3. CatalogBrowse (categories + visible target + below-horizon target)
    pad.press_key(PadKey::Enter, vaz, valt, &eq, &sky); // cursor is on 2:CATALOG after alignment
    assert_eq!(pad.screen(), PadScreen::CatalogBrowse);
    let cat_menu = pad.render_lcd(&sky, vaz, valt);
    assert_lcd_dimensions(&cat_menu, "CatalogBrowse categories 0-1");
    assert!(cat_menu[1].contains("SOLAR SYSTEM"));
    assert!(cat_menu[2].contains("MESSIER"));

    pad.press_key(PadKey::Down, vaz, valt, &eq, &sky);
    pad.press_key(PadKey::Down, vaz, valt, &eq, &sky);
    let cat_menu2 = pad.render_lcd(&sky, vaz, valt);
    assert_lcd_dimensions(&cat_menu2, "CatalogBrowse categories 2-3");
    assert!(cat_menu2[1].contains("DOUBLE STARS"));
    assert!(cat_menu2[2].contains("NAMED STARS"));

    // Open Named Stars and scroll to Sirius (below horizon at epoch).
    pad.press_key(PadKey::Down, vaz, valt, &eq, &sky); // cursor = 3 (NamedStars)
    pad.press_key(PadKey::Enter, vaz, valt, &eq, &sky);
    let ok_star = pad.render_lcd(&sky, vaz, valt); // Vega
    assert_lcd_dimensions(&ok_star, "CatalogBrowse visible star");
    assert!(ok_star[1].contains("VEGA"));
    assert!(ok_star[3].contains("OK TO SLEW"));

    let (sirius_idx, _) = find_align_star("Sirius").unwrap();
    pad.cursor = sirius_idx as u8;
    let below_star = pad.render_lcd(&sky, vaz, valt);
    assert_lcd_dimensions(&below_star, "CatalogBrowse below horizon");
    assert!(below_star[1].contains("SIRIUS"));
    assert!(below_star[3].contains("BELOW HORIZON"));

    // 4. MeridianFlipPrompt (clear Southern meridian crossing from Altair SW to Fomalhaut SSE)
    let (_, altair_w) = star_rigid_world("Altair", &sky);
    let (aaz, aalt) = angles(altair_w);
    pad.pier_side = PierSide::East.as_u8();
    let (fom_idx, _) = find_align_star("Fomalhaut").unwrap();
    pad.cursor = fom_idx as u8;
    pad.press_key(PadKey::Enter, aaz, aalt, &eq, &sky);
    assert_eq!(pad.screen(), PadScreen::MeridianFlipPrompt);
    let flip_lcd = pad.render_lcd(&sky, aaz, aalt);
    assert_lcd_dimensions(&flip_lcd, "MeridianFlipPrompt");
    assert!(flip_lcd[0].contains("MERIDIAN FLIP REQ"), "got '{}'", flip_lcd[0]);
    assert!(flip_lcd[1].contains("FOMALHAUT"), "got '{}'", flip_lcd[1]);
    assert!(flip_lcd[2].contains("EAST -> WEST"), "got '{}'", flip_lcd[2]);

    // 5. Slewing (confirm flip -> transitions straight into Slewing!)
    pad.press_key(PadKey::Enter, aaz, aalt, &eq, &sky);
    assert_eq!(pad.screen(), PadScreen::Slewing);
    let slew_lcd = pad.render_lcd(&sky, aaz, aalt);
    assert_lcd_dimensions(&slew_lcd, "Slewing");
    assert!(slew_lcd[0].contains("SLEWING: FOMALHAUT"), "got '{}'", slew_lcd[0]);
    assert!(slew_lcd[1].contains("DIST:"));
    assert!(slew_lcd[3].contains("[STOP] ABORT SLEW"));

    // 6. Utility
    pad.press_key(PadKey::Menu, vaz, valt, &eq, &sky);
    pad.cursor = 2;
    pad.press_key(PadKey::Enter, vaz, valt, &eq, &sky);
    assert_eq!(pad.screen(), PadScreen::Utility);
    let util_lcd = pad.render_lcd(&sky, vaz, valt);
    assert_lcd_dimensions(&util_lcd, "Utility");
    assert!(util_lcd[0].contains("LST ") && util_lcd[0].contains("ERR "));
    assert!(util_lcd[1].contains("SPEED:"));
    assert!(util_lcd[2].contains("PARK MOUNT"));
    assert!(util_lcd[3].contains("CLEAR ALIGN"));
}

#[test]
fn catalog_browse_covers_all_36_guide_targets_and_refuses_below_horizon_slew() {
    let (_, n_solar) = catalog_entries(CatalogCategory::SolarSystem);
    let (_, n_messier) = catalog_entries(CatalogCategory::Messier);
    let (_, n_double) = catalog_entries(CatalogCategory::DoubleStars);
    let (_, n_named) = catalog_entries(CatalogCategory::NamedStars);
    assert_eq!(n_solar, 4);
    assert_eq!(n_messier, 28);
    assert_eq!(n_double, 4);
    assert_eq!(n_solar + n_messier + n_double, guide::TARGETS.len());
    assert_eq!(n_named, ALIGN_STAR_COUNT);

    // Confirm below-horizon catalog target (M104 Sombrero Galaxy at Oct 21 20:15 MDT) is refused.
    let sky = SkyState::epoch();
    let eq = polar_aligned_eq();
    let mut pad = GotoPad::new_plugged();
    let (vega_idx, vega_world) = star_rigid_world("Vega", &sky);
    pad.confirm_align_star(vega_idx, vega_world, &eq, &sky).unwrap();

    let (m104_idx, m104_spec) = guide::find_target("M104").unwrap();
    let (m104_alt, _) = guide::alt_az_deg(guide::target_direction(m104_spec, &sky));
    assert!(m104_alt <= 0.0, "expected M104 below horizon at epoch, got {m104_alt:.1}°");

    let action = pad.request_goto_guide_target(m104_idx, 0.0, 45.0 * DEG, &eq, &sky);
    assert_eq!(action, PadAction::Warning(PadNotice::BelowHorizon));
    assert!(!pad.slewing);
}

#[test]
fn slew_rate_cycling_and_manual_nudge_scaling() {
    let sky = SkyState::epoch();
    let eq = polar_aligned_eq();
    let mut pad = GotoPad::new_plugged();

    assert_eq!(pad.slew_rate(), SlewRate::RateMax);
    assert_eq!(pad.slew_rate().label(), "MAX");
    assert!((pad.slew_rate().deg_per_sec() - SLEW_RATE_MAX_DEG_S).abs() < 1e-6);

    // Cycle via PadKey::Rate across all 4 presets: MAX -> 1× -> 8× -> 64× -> MAX.
    let expected = [
        (SlewRate::Rate1x, "1×", SLEW_RATE_1X_DEG_S),
        (SlewRate::Rate8x, "8×", SLEW_RATE_8X_DEG_S),
        (SlewRate::Rate64x, "64×", SLEW_RATE_64X_DEG_S),
        (SlewRate::RateMax, "MAX", SLEW_RATE_MAX_DEG_S),
    ];
    for (rate, label, dps) in expected {
        pad.press_key(PadKey::Rate, 0.0, 45.0 * DEG, &eq, &sky);
        assert_eq!(pad.slew_rate(), rate);
        assert_eq!(pad.slew_rate().label(), label);
        assert!((pad.slew_rate().deg_per_sec() - dps).abs() < 1e-6);
    }

    // Strict monotonicity and cos(alt) azimuth compensation on manual nudges.
    pad.slew_rate = SlewRate::Rate1x.as_u8();
    let (_, dalt_1x) = pad.manual_nudge(PadKey::Up, 60.0 * DEG, 1.0);
    pad.slew_rate = SlewRate::Rate8x.as_u8();
    let (daz_8x_eq, dalt_8x) = pad.manual_nudge(PadKey::Right, 0.0, 1.0);
    let (daz_8x_left, _) = pad.manual_nudge(PadKey::Left, 0.0, 1.0);
    let (daz_8x_hi, _) = pad.manual_nudge(PadKey::Right, 60.0 * DEG, 1.0);
    let (_, dalt_8x_up) = pad.manual_nudge(PadKey::Up, 60.0 * DEG, 1.0);
    assert!((dalt_8x_up / dalt_1x - 8.0).abs() < 1e-4);
    assert_eq!(dalt_8x, 0.0);
    assert!((daz_8x_left + daz_8x_eq).abs() < 1e-6, "Left nudge must negate Right nudge");
    assert!((daz_8x_hi / daz_8x_eq - 2.0).abs() < 1e-3, "cos(60°)=0.5 should double az rate");
}

#[test]
fn meridian_flip_detected_on_pier_crossing_and_confirmed_via_keypad() {
    let sky = SkyState::epoch();
    let eq = polar_aligned_eq();
    let mut pad = GotoPad::new_plugged();

    // Align 2-Star on Vega + Alpheratz.
    pad.align_plan = 2;
    let (vega_idx, vega_w) = star_rigid_world("Vega", &sky);
    let (alph_idx, alph_w) = star_rigid_world("Alpheratz", &sky);
    pad.confirm_align_star(vega_idx, vega_w, &eq, &sky).unwrap();
    pad.confirm_align_star(alph_idx, alph_w, &eq, &sky).unwrap();

    // Verify hour angles: Vega is well West of meridian (HA > +10°), Alpheratz is well East (HA < -10°).
    let lst = lst_rad(&sky);
    let ha_vega = hour_angle_rad(ALIGN_STARS[vega_idx].ra_deg * DEG, lst) / DEG;
    let ha_alph = hour_angle_rad(ALIGN_STARS[alph_idx].ra_deg * DEG, lst) / DEG;
    assert!(ha_vega > MERIDIAN_LIMIT_DEG, "Vega HA should be > +{MERIDIAN_LIMIT_DEG}°, got {ha_vega:.1}°");
    assert!(
        ha_alph < -MERIDIAN_LIMIT_DEG,
        "Alpheratz HA should be < -{MERIDIAN_LIMIT_DEG}°, got {ha_alph:.1}°"
    );
    assert_eq!(nominal_pier_side(ALIGN_STARS[vega_idx].ra_deg * DEG, &sky), PierSide::East);
    assert_eq!(nominal_pier_side(ALIGN_STARS[alph_idx].ra_deg * DEG, &sky), PierSide::West);

    // Currently on PierSide::East aiming at Vega; request GoTo to Alpheratz (East of meridian).
    let (vaz, valt) = angles(vega_w);
    pad.pier_side = PierSide::East.as_u8();
    let act = pad.request_goto_equatorial(
        TARGET_ALIGN_STAR,
        alph_idx as u8,
        ALIGN_STARS[alph_idx].ra_deg * DEG,
        ALIGN_STARS[alph_idx].dec_deg * DEG,
        vaz,
        valt,
        &eq,
        &sky,
    );
    assert_eq!(act, PadAction::None);
    assert_eq!(pad.screen(), PadScreen::MeridianFlipPrompt);
    assert!(!pad.slewing);

    // Pressing Back cancels cleanly and preserves PierSide::East.
    pad.press_key(PadKey::Back, vaz, valt, &eq, &sky);
    assert_eq!(pad.pier_side(), PierSide::East);
    assert_eq!(pad.notice(), PadNotice::SlewAborted);

    // Request again and confirm with Enter -> flips pier to West and begins slewing!
    pad.request_goto_equatorial(
        TARGET_ALIGN_STAR,
        alph_idx as u8,
        ALIGN_STARS[alph_idx].ra_deg * DEG,
        ALIGN_STARS[alph_idx].dec_deg * DEG,
        vaz,
        valt,
        &eq,
        &sky,
    );
    let flip_act = pad.press_key(PadKey::Enter, vaz, valt, &eq, &sky);
    assert!(matches!(flip_act, PadAction::MeridianFlip { new_pier: PierSide::West, .. }));
    assert_eq!(pad.pier_side(), PierSide::West);
    assert_eq!(pad.screen(), PadScreen::Slewing);
    assert!(pad.slewing);
}

#[test]
fn tracking_past_meridian_limit_and_tripod_clash_trigger_flip_prompt() {
    let sky = SkyState::epoch();
    let mut pad = GotoPad::new_plugged();

    // 1. Sidereal tracking on PierSide::West while aimed at Vega (HA ≈ +40° > 10° limit) triggers flip!
    let (_, vega_w) = star_rigid_world("Vega", &sky);
    let (vaz, valt) = angles(vega_w);
    pad.pier_side = PierSide::West.as_u8();
    pad.tracking = true;

    assert!(pad.tick_tracking(vaz, valt, &sky), "West pier at HA +40° must trigger meridian limit");
    assert!(!pad.tracking, "tracking should pause safely at meridian limit");
    assert_eq!(pad.screen(), PadScreen::MeridianFlipPrompt);
    assert_eq!(pad.notice(), PadNotice::MeridianLimitHit);

    // 2. Direct slew through a tripod-leg collision zone returns MeridianCheck::TripodClash!
    // Aiming very high near zenith over the North leg (az = 0°, alt = 85°) hits the tripod pier/leg.
    assert!(optics_sim::check_tripod_clash(0.0, 85.0 * DEG, true));
    let clash = check_meridian_flip(
        PierSide::East,
        10.0 * DEG,
        55.0 * DEG,
        ALIGN_STARS[0].ra_deg * DEG,
        0.0,
        85.0 * DEG,
        &sky,
    );
    assert_eq!(clash, MeridianCheck::TripodClash { target_pier: PierSide::West });

    // Triggering tripod clash via request_goto shows "PIER CLASH - FLIP?" on LCD.
    let eq = polar_aligned_eq();
    let mut pad_clash = GotoPad::new_plugged();
    let (vega_idx, _) = star_rigid_world("Vega", &sky);
    pad_clash.confirm_align_star(vega_idx, vega_w, &eq, &sky).unwrap();
    let zenith_eq = sky.to_equatorial(world_from_az_alt(0.0, 85.0 * DEG));
    let (z_ra, z_dec) = goto_pad::vec_to_ra_dec(zenith_eq);
    pad_clash.pier_side = PierSide::East.as_u8();
    pad_clash.request_goto_equatorial(TARGET_ALIGN_STAR, 0, z_ra, z_dec, 10.0 * DEG, 55.0 * DEG, &eq, &sky);
    assert_eq!(pad_clash.screen(), PadScreen::MeridianFlipPrompt);
    let lcd = pad_clash.render_lcd(&sky, 10.0 * DEG, 55.0 * DEG);
    assert_lcd_dimensions(&lcd, "Tripod clash prompt");
    assert!(lcd[0].contains("PIER CLASH - FLIP?"), "got '{}'", lcd[0]);
}

#[test]
fn interactive_full_two_star_keypad_workflow_park_and_clear() {
    let sky = SkyState::epoch();
    let eq = slightly_misaligned_eq(3.2, 2.0);
    let mut pad = GotoPad::new_plugged();
    let (mut az, mut alt) = (0.0_f32, 40.0 * DEG);

    // Home -> AlignSelect -> select 2-Star Align.
    pad.press_key(PadKey::Enter, az, alt, &eq, &sky); // open AlignSelect
    pad.press_key(PadKey::Down, az, alt, &eq, &sky); // highlight 2-STAR ALIGN
    pad.press_key(PadKey::Enter, az, alt, &eq, &sky); // pick star 1 (Vega is index 0)
    let act1 = pad.press_key(PadKey::Enter, az, alt, &eq, &sky); // rough slew to Vega (or pier-clash flip)
    if pad.screen() == PadScreen::MeridianFlipPrompt {
        let flip1 = pad.press_key(PadKey::Enter, az, alt, &eq, &sky);
        assert!(matches!(flip1, PadAction::MeridianFlip { .. }));
        for _ in 0..400 {
            let (na, nl, arrived) = pad.tick_slew(az, alt, 0.1);
            az = na;
            alt = nl;
            if arrived {
                break;
            }
        }
    } else {
        assert!(matches!(act1, PadAction::StartSlew { .. }));
    }

    // Player nudges with keypad (test ManualNudge), then centers Vega and hits Enter.
    let nudge = pad.press_key(PadKey::Up, az, alt, &eq, &sky);
    assert!(matches!(nudge, PadAction::ManualNudge { d_alt_rad, .. } if d_alt_rad > 0.0));

    let (_, vega_w) = star_rigid_world("Vega", &sky);
    (az, alt) = angles(vega_w);
    assert_eq!(pad.press_key(PadKey::Enter, az, alt, &eq, &sky), PadAction::Aligned(AlignmentMode::OneStar));
    assert_eq!(pad.screen(), PadScreen::AlignSelect); // advances straight to Star 2 picker!

    // Pick Star 2: scroll to Alpheratz in visible list (excluding Vega).
    let vis2 = visible_align_stars_excluding(&sky, Some(0));
    let (alph_idx, alph_w) = star_rigid_world("Alpheratz", &sky);
    let pos = vis2.as_slice().iter().position(|&i| i == alph_idx as u8).expect("Alpheratz visible");
    for _ in 0..pos {
        pad.press_key(PadKey::Down, az, alt, &eq, &sky);
    }
    let act2 = pad.press_key(PadKey::Enter, az, alt, &eq, &sky);
    if pad.screen() == PadScreen::MeridianFlipPrompt {
        let flip2 = pad.press_key(PadKey::Enter, az, alt, &eq, &sky);
        assert!(matches!(flip2, PadAction::MeridianFlip { .. }));
        for _ in 0..400 {
            let (na, nl, arrived) = pad.tick_slew(az, alt, 0.1);
            az = na;
            alt = nl;
            if arrived {
                break;
            }
        }
    } else {
        assert!(matches!(act2, PadAction::StartSlew { .. }));
    }
    (az, alt) = angles(alph_w);
    assert_eq!(pad.press_key(PadKey::Enter, az, alt, &eq, &sky), PadAction::Aligned(AlignmentMode::TwoStar));
    assert_eq!(pad.screen(), PadScreen::Home);
    assert_eq!(pad.alignment_mode(), AlignmentMode::TwoStar);

    // Go to Utility -> PARK MOUNT, then abort with STOP, then CLEAR ALIGN.
    pad.cursor = 2;
    pad.press_key(PadKey::Enter, az, alt, &eq, &sky); // Utility
    let park_act = pad.press_key(PadKey::Enter, az, alt, &eq, &sky); // PARK MOUNT
    assert_eq!(park_act, PadAction::ParkMount { az_rad: PARK_AZ_RAD, alt_rad: PARK_ALT_RAD });
    assert_eq!(pad.screen(), PadScreen::Slewing);

    let stop_act = pad.press_key(PadKey::Stop, az, alt, &eq, &sky);
    assert_eq!(stop_act, PadAction::StopSlew);
    assert!(!pad.slewing);
    assert_eq!(pad.screen(), PadScreen::Home);

    pad.cursor = 2;
    pad.press_key(PadKey::Enter, az, alt, &eq, &sky); // Utility
    pad.press_key(PadKey::Down, az, alt, &eq, &sky); // CLEAR ALIGN
    pad.press_key(PadKey::Enter, az, alt, &eq, &sky);
    assert_eq!(pad.alignment_mode(), AlignmentMode::Unaligned);
    assert_eq!(pad.notice(), PadNotice::AlignCleared);
}

#[test]
fn slew_execution_reaches_target_along_shortest_azimuth_arc() {
    let sky = SkyState::epoch();
    let eq = polar_aligned_eq();
    let mut pad = GotoPad::new_plugged();

    // Align 1-star and start a slew across the 355° -> 5° North wrap boundary (only 10° apart!).
    let (vega_idx, vega_w) = star_rigid_world("Vega", &sky);
    pad.confirm_align_star(vega_idx, vega_w, &eq, &sky).unwrap();

    // Aim at a target at az = 5°, alt = 45° from current az = 355°, alt = 45°.
    let target_w = world_from_az_alt(5.0 * DEG, 45.0 * DEG);
    let (t_ra, t_dec) = goto_pad::vec_to_ra_dec(sky.to_equatorial(target_w));
    pad.pier_side = nominal_pier_side(t_ra, &sky).as_u8();

    let mut az = 355.0 * DEG;
    let mut alt = 45.0 * DEG;
    let act = pad.request_goto_equatorial(TARGET_ALIGN_STAR, 0, t_ra, t_dec, az, alt, &eq, &sky);
    assert!(matches!(act, PadAction::StartSlew { .. }));
    assert!(pad.slewing);

    let mut prev_rem = pad.slew_remaining_deg;
    let mut arrived = false;
    for _ in 0..40 {
        let (naz, nalt, done) = pad.tick_slew(az, alt, 0.1);
        // Must cross North (never swing southward around 180°!).
        assert!(naz >= 350.0 * DEG || naz <= 10.0 * DEG, "slew took long azimuth arc: {:.1}°", naz / DEG);
        assert!(pad.slew_remaining_deg <= prev_rem + 1e-3);
        prev_rem = pad.slew_remaining_deg;
        az = naz;
        alt = nalt;
        if done {
            arrived = true;
            break;
        }
    }
    assert!(arrived, "10° slew at 8°/s must arrive well within 4 seconds");
    assert!(!pad.slewing);
    assert_eq!(pad.screen(), PadScreen::Home);
    assert_eq!(pad.notice(), PadNotice::SlewArrived);
    assert_eq!(pad.slew_remaining_deg, 0.0);

    let sep = angular_separation_deg(world_from_az_alt(az, alt), world_from_az_alt(5.0 * DEG, 45.0 * DEG));
    assert!(sep < 0.05, "arrived direction should match target within 0.05°, got {sep:.4}°");
}

#[test]
fn deterministic_byte_identical_state_reproduction_across_runs() {
    let run_scenario = || -> (Vec<u8>, [String; LCD_ROWS]) {
        let sky = SkyState::at(1800.0, 0.05, 0.9);
        let eq = slightly_misaligned_eq(2.9, -1.7);
        let mut pad = GotoPad::new_plugged();
        pad.align_plan = 2;

        let (vega_idx, vega_w) = star_rigid_world("Vega", &sky);
        let (mirfak_idx, mirfak_w) = star_rigid_world("Mirfak", &sky);
        pad.confirm_align_star(vega_idx, vega_w, &eq, &sky).unwrap();
        pad.confirm_align_star(mirfak_idx, mirfak_w, &eq, &sky).unwrap();

        let (mut az, mut alt) = angles(mirfak_w);
        pad.pier_side = PierSide::West.as_u8();
        pad.press_key(PadKey::Rate, az, alt, &eq, &sky);
        pad.press_key(PadKey::Rate, az, alt, &eq, &sky);

        let (m31_idx, _) = guide::find_target("M31").unwrap();
        pad.request_goto_guide_target(m31_idx, az, alt, &eq, &sky);
        if pad.screen() == PadScreen::MeridianFlipPrompt {
            pad.press_key(PadKey::Enter, az, alt, &eq, &sky);
        }
        for _ in 0..15 {
            let (naz, nalt, done) = pad.tick_slew(az, alt, 0.05);
            az = naz;
            alt = nalt;
            if done {
                break;
            }
        }
        let lcd = pad.render_lcd(&sky, az, alt);
        let mut bytes = vec![0u8; size_of::<GotoPad>()];
        write_component(&mut bytes, pad);
        (bytes, lcd)
    };

    let (bytes_a, lcd_a) = run_scenario();
    let (bytes_b, lcd_b) = run_scenario();
    assert_eq!(bytes_a, bytes_b, "GotoPad bytes must be bit-for-bit identical across runs");
    assert_eq!(lcd_a, lcd_b, "LCD output must be identical across runs");
    assert_lcd_dimensions(&lcd_a, "deterministic run");
}

#[test]
fn all_sky_two_star_solution_handles_mixed_hemisphere_star_pair() {
    // Test Vega (+38.78° Dec) + Fomalhaut (-29.62° Dec) where dec1 + dec2 is small (+9.16°),
    // confirming the exact closed-form Dec-index root disambiguation works cleanly.
    let sky = SkyState::epoch();
    let eq = slightly_misaligned_eq(-3.1, 2.2);
    let mut pad = GotoPad::new_plugged();
    pad.align_plan = 2;

    let (vega_idx, vega_w) = star_rigid_world("Vega", &sky);
    let (fom_idx, fom_w) = star_rigid_world("Fomalhaut", &sky);
    pad.confirm_align_star(vega_idx, vega_w, &eq, &sky).unwrap();
    pad.confirm_align_star(fom_idx, fom_w, &eq, &sky).unwrap();

    for name in ["Deneb", "Altair", "Alpheratz", "Mirfak", "Capella"] {
        let (_, star) = find_align_star(name).unwrap();
        let err = pad.pointing_error_deg(star.ra_deg * DEG, star.dec_deg * DEG, &eq, &sky);
        assert!(err < 0.05, "mixed-hemisphere 2-Star error on {name} must be <0.05°, got {err:.4}°");
    }
    let true_err = eq.polar_error_deg();
    assert!(
        (pad.polar_error_est_deg - true_err).abs() < 0.25,
        "estimated polar error {:.2}° vs true {:.2}°",
        pad.polar_error_est_deg,
        true_err
    );
}

#[test]
fn obstructed_and_off_target_alignment_is_refused_without_corrupting_model() {
    let sky = SkyState::epoch();
    let eq = polar_aligned_eq();
    let mut pad = GotoPad::new_plugged();

    // 1. Start 1-Star alignment on Altair (clear path from park az=0°, alt=40°).
    let (az0, alt0) = (0.0_f32, 40.0 * DEG);
    pad.press_key(PadKey::Enter, az0, alt0, &eq, &sky); // AlignSelect -> mode
    pad.press_key(PadKey::Enter, az0, alt0, &eq, &sky); // 1-Star -> pick star (Vega=0)
    pad.press_key(PadKey::Down, az0, alt0, &eq, &sky); // Altair=1 (clear)
    let slew = pad.press_key(PadKey::Enter, az0, alt0, &eq, &sky);
    assert!(matches!(slew, PadAction::StartSlew { .. }));
    assert_eq!(pad.screen(), PadScreen::AlignSelect);
    assert_eq!(pad.align_step, goto_pad::ALIGN_STEP_CENTER);

    // 2. Simulate a tripod-leg obstruction halting the slew 17° short!
    let halted_az = (pad.slew_cmd_az_rad - 20.0 * DEG).rem_euclid(TAU);
    let halted_alt = (pad.slew_cmd_alt_rad - 10.0 * DEG).clamp(0.0, 80.0 * DEG);
    pad.mark_obstructed();
    let obstructed_lcd = pad.render_lcd(&sky, halted_az, halted_alt);
    assert_lcd_dimensions(&obstructed_lcd, "obstructed align");
    assert!(obstructed_lcd[0].contains("MOUNT OBSTRUCTED"), "got {:?}", obstructed_lcd);

    // Pressing Enter while obstructed MUST refuse and leave Unaligned model intact!
    let refused = pad.press_key(PadKey::Enter, halted_az, halted_alt, &eq, &sky);
    assert_eq!(refused, PadAction::Warning(PadNotice::MountObstructed));
    assert_eq!(pad.alignment_mode(), AlignmentMode::Unaligned);
    assert_eq!(pad.align_stars_done, 0);
    assert_eq!(pad.offset_ra_rad, 0.0);
    assert_eq!(pad.offset_dec_rad, 0.0);

    // 3. Even if notice was cleared manually, pressing Enter > 6° away from BOTH the star
    //    and the commanded arrival point must ALSO refuse without corrupting alignment!
    pad.notice = goto_pad::NOTICE_NONE;
    let refused_far = pad.press_key(PadKey::Enter, halted_az, halted_alt, &eq, &sky);
    assert_eq!(refused_far, PadAction::Warning(PadNotice::MountObstructed));
    assert_eq!(pad.alignment_mode(), AlignmentMode::Unaligned);
    assert_eq!(pad.align_stars_done, 0);

    // 4. Selecting Vega from park (0°, 40°) crosses a tripod leg -> triggers MeridianFlipPrompt!
    let mut clash_pad = GotoPad::new_plugged();
    let (clash_az, clash_alt) = (0.0_f32, 40.0 * DEG);
    clash_pad.press_key(PadKey::Enter, clash_az, clash_alt, &eq, &sky); // AlignSelect
    clash_pad.press_key(PadKey::Enter, clash_az, clash_alt, &eq, &sky); // 1-Star -> pick star (Vega)
    let pick_act = clash_pad.press_key(PadKey::Enter, clash_az, clash_alt, &eq, &sky);
    assert_eq!(pick_act, PadAction::Warning(PadNotice::StarBlocked));
    assert_eq!(clash_pad.screen(), PadScreen::MeridianFlipPrompt);
    assert_eq!(clash_pad.flip_reason, goto_pad::FLIP_TRIPOD_CLASH);

    // Confirming the flip slews cleanly and lands back in AlignSelect (ALIGN_STEP_CENTER) on arrival!
    let flip_act = clash_pad.press_key(PadKey::Enter, clash_az, clash_alt, &eq, &sky);
    assert!(matches!(flip_act, PadAction::MeridianFlip { .. }));
    let (mut cur_az, mut cur_alt) = (clash_az, clash_alt);
    for _ in 0..400 {
        let (na, nl, arrived) = clash_pad.tick_slew(cur_az, cur_alt, 0.1);
        cur_az = na;
        cur_alt = nl;
        if arrived {
            break;
        }
    }
    assert_eq!(clash_pad.screen(), PadScreen::AlignSelect);
    assert_eq!(clash_pad.align_step, goto_pad::ALIGN_STEP_CENTER);
}
