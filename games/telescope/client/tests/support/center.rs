use super::{Game, PART_LARKSPUR_80, alignment_sky, gear_state, goto_pad, pad_click};
use das_math::{atan2, cos};
use telescope_shared::{
    goto_pad::{ALIGN_STARS, MANUAL_TAP_DT_S},
    optics_sim,
    sky::{DEG, angles},
};

pub fn center_alignment_star(game: &mut Game) {
    let star = ALIGN_STARS[goto_pad(game).target_index as usize];
    // Center via handset taps, choosing the largest step that won't overshoot.
    for _ in 0..300 {
        let (az, alt) = angles(star.world_dir(&alignment_sky(game)));
        let (tube, _) = gear_state(game, PART_LARKSPUR_80);
        let dx = optics_sim::shortest_angle_diff(tube.az, az) * cos(tube.alt);
        let dy = alt - tube.alt;
        let error = dx.abs().max(dy.abs());
        if error < 0.005 * DEG {
            break;
        }
        let mut rate = goto_pad(game).slew_rate();
        let mut best = 0.;
        let mut candidate = rate;
        for _ in 0..4 {
            let step = candidate.rad_per_sec() * MANUAL_TAP_DT_S;
            if step <= 2. * error && step > best {
                rate = candidate;
                best = step;
            }
            candidate = candidate.next();
        }
        let cmd = if rate != goto_pad(game).slew_rate() {
            "pad_rate"
        } else if dx.abs() > dy.abs() {
            if dx > 0. { "pad_right" } else { "pad_left" }
        } else if dy > 0. {
            "pad_up"
        } else {
            "pad_down"
        };
        pad_click(game, cmd);
    }
    let axis = gear_state(game, PART_LARKSPUR_80).1.turn.forward();
    let star_dir = star.world_dir(&alignment_sky(game));
    let err = atan2(axis.cross(star_dir).length(), axis.dot(star_dir)) * 60. / DEG;
    assert!(err < 1., "star centering {err} arcmin");
}
