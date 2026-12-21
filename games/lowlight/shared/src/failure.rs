//! The reactor fails now and then, and the station goes dark room by room. Wardens can start it again by hand, if they
//! hold its room. The brood wants them not to.

use crate::{Match, map, stage};
use das_math::DVec3;

/// Seconds that everybody is warned, as in `lowlight.incidents`, and in which the light sags before it goes.
pub const WARNS: u32 = 20;
const SAGS: u32 = 7;
/// Seconds from one room to the next.
const STEP: f32 = 1.0;
/// Where they have to stand, and how near.
pub const PANEL: DVec3 = DVec3::new(-53.5, 0.0, 0.0);
pub const NEAR: f64 = 5.0;
/// What the side gets that had its way.
pub const PAYS: f32 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Power {
    Good,
    /// It will fail soon.
    Failing,
    Gone,
}

/// How the reactor does at a tick.
pub fn power(game: &Match, tick: u32) -> Power {
    if game.stage == stage::OVER || game.fails_at == 0 || tick + WARNS * 60 < game.fails_at {
        Power::Good
    } else if tick < game.fails_at {
        Power::Failing
    } else {
        Power::Gone
    }
}

/// Whether the failure has reached a room yet. It goes out from the reactor.
pub fn is_dark(game: &Match, tick: u32, room: u32) -> bool {
    if power(game, tick) != Power::Gone {
        return false;
    }
    let far = |room: u32| {
        let [x, z] = map::ROOMS.get((room as usize).wrapping_sub(1)).map_or([0.0, 0.0], |room| room.well);
        f64::from(x - PANEL.x as f32).hypot(f64::from(z - PANEL.z as f32))
    };
    // The ring goes last, when everybody already looks around for light.
    let before = (1..=map::ROOMS.len() as u32).filter(|other| far(*other) < far(room)).count();
    let turn = if room == map::RING { map::ROOMS.len() } else { before };
    tick >= game.fails_at + (turn as f32 * STEP * 60.0) as u32
}

/// How bright lamps are that have power, from 0 to 1. Before it fails, the light sags again and again.
pub fn strength(game: &Match, tick: u32) -> f32 {
    let left = game.fails_at.saturating_sub(tick);
    if power(game, tick) != Power::Failing || left > SAGS * 60 {
        return 1.0;
    }
    // Two short dips and a long one in each two seconds.
    match left % 120 {
        96..=104 | 76..=82 => 0.35,
        20..=48 => 0.55,
        _ => 1.0,
    }
}
