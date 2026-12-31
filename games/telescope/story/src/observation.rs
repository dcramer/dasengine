//! Evidence comes from a clear live view, never a command or the selected guide target.
use das_entity::World;
use das_math::{cos, sin};
use telescope_shared::{
    Aim, Observing,
    goto_pad::ALIGN_STARS,
    house_state::HouseLights,
    items::{self, GearItem},
    optics_sim, repair_sim,
    sky::{DEG, SkyState},
    story::*,
};

/// Called after the yard's obstruction ray and live focuser update.
pub fn observe(world: &mut World, obs: Observing, aim: Aim, sky: &SkyState, newly_logged: u64) {
    let Some((id, c)) = campaign(world) else { return };
    let tube = obs.tube;
    let Some(gear) = world.get::<GearItem>(tube).copied() else { return };
    if !items::can_observe(world, tube) || items::cap_on(&gear) || aim.cap_blocked() {
        return;
    }
    let optic = match aim.view {
        1 => items::fitted_finder(world, tube),
        2 => items::fitted_eyepiece(world, tube),
        _ => None,
    };
    let Some(ep) = optic.and_then(|e| world.get::<GearItem>(e)) else { return };
    if aim.view == 2 && ep.kind != aim.eyepiece {
        return;
    }
    let barlow = aim.view == 2 && items::fitted_barlow(world, tube).is_some();
    let diagonal = aim.view == 2 && items::fitted_diagonal(world, tube).is_some();
    let power = items::tube_magnification(gear.kind, ep.kind, barlow);
    let filter = optic
        .and_then(|e| items::fitted_filter(world, e))
        .and_then(|e| world.get::<GearItem>(e))
        .map_or(0, |g| items::filter_code(g.kind));
    let defocus = items::tube_defocus_arcsec(
        gear.kind,
        ep.kind,
        ep.focus_mm - optics_sim::filter_focus_shift_mm(filter),
    );

    if newly_logged != 0
        && let Some(root) = world.only::<HouseLights>()
        && let Some(lights) = world.get::<HouseLights>(root)
        && let Some(progress) = items::observatory_progress(world)
    {
        let mut page = LogPage {
            unix_s: c.night_unix_s + lights.elapsed as u64,
            evening: c.evening,
            tube: gear.kind,
            eyepiece: ep.kind,
            power,
            sqm: sky.night.sqm,
            site: progress.site() as u8,
            filter,
            barlow,
            diagonal,
            ..Default::default()
        };
        let mut mask = newly_logged;
        while mask != 0 {
            page.target = mask.trailing_zeros() as u16;
            world.list_push(id, page);
            mask &= mask - 1;
        }
    }

    if c.job != MAYA
        || aim.view != 2
        || sky.sun.y >= sin(-6. * DEG)
        || power < repair_sim::STAR_TEST_MIN_MAGNIFICATION
        || items::fitted_bahtinov(world, tube).is_some()
        || !world.get::<Customer>(tube).is_some_and(|g| g.job == c.job)
    {
        return;
    }
    let axis = aim.tube().forward();
    let Some(index) = ALIGN_STARS.iter().position(|star| {
        let dir = star.world_dir(sky);
        star.mag < 3.5
            && dir.y >= sin(repair_sim::STAR_TEST_MIN_ALT_DEG * DEG)
            && axis.dot(dir) >= cos(aim.optic().field() * 0.2)
    }) else {
        return;
    };
    let star = (index + 1) as u8;
    if let Some(mut customer) = world.get_mut::<Customer>(tube)
        && customer.state & REFOCUSED == 0
    {
        if defocus > 6. {
            customer.state = star;
        } else if defocus < 2.5 && customer.state == star {
            customer.state |= REFOCUSED;
        }
    }
}
