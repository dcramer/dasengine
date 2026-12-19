use crate::{Pose, Rig, play::Hangs};
use das_asset::{Bone, PER_SECOND, Take, small_turn};
use das_math::{Quat, Vec3};
use std::f32::consts::PI;

/// A foot rests lower than this part of the height of the hips.
const LOW: f32 = 0.25;

/// Makes a movement of one body fit another, with other bones, other lengths and another resting pose. Both look along -Z
/// at rest. `pairs` says which bone of the recording moves which bone of ours. The hips come first, and at least they are
/// needed. Bones of ours that nobody moves keep still under the one they hang on.
///
/// Whoever has shorter legs gets less far, in the same time. The feet come down where they did in the recording, so what
/// did not slide there does not slide here.
///
/// # Errors
/// If a bone is not there, or the bodies have no legs to compare.
pub fn fit(take: &Take, from: &[Bone], to: &[Bone], pairs: &[(&str, &str)]) -> Result<Take, String> {
    let find = |bones: &[Bone], name: &str, whose: &str| {
        bones.iter().position(|bone| bone.name == name).ok_or_else(|| {
            let names: Vec<&str> = bones.iter().map(|bone| bone.name.as_str()).collect();
            format!("{whose} has no bone {name}. Its bones are {}", names.join(", "))
        })
    };
    let pairs: Vec<(usize, usize)> = pairs
        .iter()
        .map(|(theirs, ours)| Ok((find(from, theirs, "the recording")?, find(to, ours, "our body")?)))
        .collect::<Result<_, String>>()?;
    let hips = *pairs.first().ok_or("say at least which bones are the hips, as the first pair")?;
    let floor = |bones: &[Bone]| bones.iter().map(|bone| bone.at.y).fold(0.0, f32::min);
    let (high, ours) = (from[hips.0].at.y - floor(from), to[hips.1].at.y - floor(to));
    if high < 1e-3 || ours < 1e-3 {
        return Err(
            "the hips, which are the first pair, have to be above the ground in both bodies".to_owned()
        );
    }
    let size = ours / high;
    let (theirs, rig) = (Rig::of(from), Rig::of(to));
    let mut source: Vec<Option<usize>> = vec![None; to.len()];
    pairs.iter().for_each(|(theirs, ours)| source[*ours] = Some(*theirs));
    let legs = legs(&rig, &source, ours);
    let fixes = fixes(&theirs, &rig, &source, &legs);

    let mut turns: Vec<Vec<[i16; 4]>> = vec![Vec::with_capacity(take.moments); to.len()];
    let mut shifts = Vec::with_capacity(take.moments);
    for moment in 0..take.moments {
        let seen = Pose::of_take(&theirs, take, moment as f32 / PER_SECOND);
        let mut pose = Pose::rest(&rig);
        for bone in 0..to.len() {
            let above = rig.parents[bone];
            pose.turn[bone] = match source[bone] {
                Some(source) => (seen.turn[source] * fixes[bone]).normalized(),
                None => above.map_or(Quat::NONE, |above| pose.turn[above]),
            };
            pose.at[bone] = if bone == hips.1 {
                rig.rest[bone] + (seen.at[hips.0] - theirs.rest[hips.0]) * size
            } else {
                above.map_or(rig.rest[bone], |above| {
                    pose.at[above] + pose.turn[above].turn(rig.rest[bone] - rig.rest[above])
                })
            };
        }
        let ahead = seen.turn[hips.0].turn(-Vec3::Z).along_plane(Vec3::Y).direction_or(-Vec3::Z);
        let faces = Quat::facing(ahead, Vec3::Y);
        for leg in legs.iter().filter(|_| !cfg!(fault = "feet_land_anywhere")) {
            let [upper, lower, foot] = leg.map(|bone| source[bone].unwrap_or(hips.0));
            let own = rig.rest[leg[2]] - rig.rest[hips.1] - (theirs.rest[foot] - theirs.rest[hips.0]) * size;
            let goal = pose.at[hips.1] + (seen.at[foot] - seen.at[hips.0]) * size + faces.turn(own);
            // The knee points where theirs did. A straight leg does not say it.
            let knee = seen.at[lower] - seen.at[upper].blend(seen.at[foot], 0.5) + ahead * (0.03 * high);
            let turn = pose.turn[leg[2]];
            pose.reach(&rig, [leg[0], leg[1]], rig.rest[leg[2]], goal, knee);
            pose.face(&rig, leg[2], turn, PI);
        }
        for (bone, turns) in turns.iter_mut().enumerate() {
            let Hangs { turn, shift } = pose.hanging_from(&rig, bone);
            let mut turn = small_turn(turn);
            // The same turn has two forms. Without this it would go the long way round between two moments.
            if let Some(last) = turns.last()
                && turn.iter().zip(last).map(|(a, b)| i64::from(*a) * i64::from(*b)).sum::<i64>() < 0
            {
                turn = turn.map(|v| -v);
            }
            turns.push(turn);
            if bone == hips.1 {
                shifts.push(shift);
            }
        }
    }
    for all in &mut turns {
        if all.iter().all(|turn| *turn == all[0]) {
            all.truncate(1);
        }
    }
    let (name, moments, pace) = (take.name.clone(), take.moments, take.pace * size);
    Ok(Take { name, moments, pace, turns, shifts: vec![(hips.1, shifts)] })
}

/// The bones of each leg that the recording moves: thigh, shin and foot.
fn legs(rig: &Rig, source: &[Option<usize>], high: f32) -> Vec<[usize; 3]> {
    let floor = rig.rest.iter().map(|at| at.y).fold(0.0, f32::min);
    let is_low = |bone: usize| rig.rest[bone].y - floor < high * LOW;
    let leg = |foot: usize| {
        let lower = rig.parents[foot]?;
        let upper = rig.parents[lower]?;
        let moved = [upper, lower, foot].iter().all(|bone| source[*bone].is_some());
        (moved && is_low(foot) && !is_low(lower)).then_some([upper, lower, foot])
    };
    (0..rig.len()).filter_map(leg).collect()
}

/// What to turn each bone by first, because our arms may hang at rest and theirs may point aside.
fn fixes(theirs: &Rig, rig: &Rig, source: &[Option<usize>], legs: &[[usize; 3]]) -> Vec<Quat> {
    let moved_above = |bone: usize| {
        let mut above = rig.parents[bone];
        while let Some(parent) = above.filter(|parent| source[*parent].is_none()) {
            above = rig.parents[parent];
        }
        above
    };
    let above: Vec<Option<usize>> = (0..rig.len()).map(moved_above).collect();
    let mut fixes = vec![Quat::NONE; rig.len()];
    for bone in 0..rig.len() {
        let Some(own) = source[bone] else { continue };
        let is_foot = |bone: usize| legs.iter().any(|leg| leg[2] == bone);
        if is_foot(bone) || above[bone].is_some_and(is_foot) {
            continue;
        }
        let mut next = (0..rig.len()).filter(|next| above[*next] == Some(bone) && source[*next].is_some());
        fixes[bone] = match (next.next(), next.next()) {
            // The end of a limb rests as the limb does.
            (None, _) => above[bone].map_or(Quat::NONE, |above| fixes[above]),
            (Some(next), None) => {
                let ours = (rig.rest[next] - rig.rest[bone]).direction_or(Vec3::Y);
                let there = theirs.rest[source[next].unwrap_or(own)] - theirs.rest[own];
                let there = there.direction_or(ours);
                // A back that rests a little more bent is another body, and not another pose.
                if ours.y > 0.7 && there.y > 0.7 { Quat::NONE } else { Quat::between(ours, there) }
            }
            // Hips and chest carry several limbs, and rest upright.
            _ => Quat::NONE,
        };
        if cfg!(fault = "all_bodies_rest_alike") {
            fixes[bone] = Quat::NONE;
        }
    }
    fixes
}
