//! How a game feels, from where the eye was in every picture: jerks, tilts, hangs, and how soon a key does something.
//! Single pictures and tests of rules do not show any of that.

use das_math::{DVec3, Quat, Vec3};
use std::fmt;

/// Numbers for each picture, as `Player::frame` in das_client writes them.
const EACH: usize = 14;
/// Longer than this between two pictures is a hang.
const HANG: f64 = 0.050;
/// Further than this from one picture to the next is somewhere else, as after a death.
const ELSEWHERE: f64 = 3.0;

#[derive(Clone, Copy, Debug)]
struct Moment {
    seconds: f64,
    at: DVec3,
    turn: Quat,
    /// The mouse moved.
    mouse: bool,
    keys: f64,
    /// Every place has directions of its own.
    place: f64,
    /// Seconds that the game itself needed for the picture before this one.
    work: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Feel {
    seconds: f64,
    pictures: usize,
    /// Each with when it was, in seconds from the start, and how bad.
    hangs: Vec<(f64, f64)>,
    /// The part of all hangs in which the game itself was busy. The rest waits for the browser and the graphics card.
    own: f64,
    /// Degrees in one picture that no mouse asked for.
    jerks: Vec<(f64, f64)>,
    /// Centimetres that the eye was moved at once, beside its way.
    jolts: Vec<(f64, f64)>,
    /// Degrees in half a second that no mouse asked for.
    swings: Vec<(f64, f64)>,
    /// Seconds with a head that leans more than 10 degrees to a side.
    tilted: f64,
    /// Millimetres that the eye goes to and fro from picture to picture, usually.
    shake: f64,
    /// Milliseconds from a key to motion.
    reaction: Vec<(f64, f64)>,
    fastest: f64,
}

fn between(a: Quat, b: Quat) -> f64 {
    let along = a.forward().dot(b.forward()).clamp(-1.0, 1.0);
    let up = a.up().dot(b.up()).clamp(-1.0, 1.0);
    // For small angles the cosine says too little, so it goes by the length of the difference.
    let far = |a: Vec3, b: Vec3| f64::from((a - b).length());
    let small = far(a.forward(), b.forward()).max(far(a.up(), b.up()));
    if along.min(up) > 0.9 {
        small.to_degrees()
    } else {
        f64::from(das_math::acos(along.min(up))).to_degrees()
    }
}

impl Feel {
    pub fn read(text: &str) -> Result<Self, String> {
        let numbers: Result<Vec<f64>, _> = text.split_whitespace().map(str::parse).collect();
        let numbers = numbers.map_err(|error| format!("the browser sent a strange number: {error}"))?;
        let all: Vec<Moment> = numbers
            .as_chunks::<EACH>()
            .0
            .iter()
            .map(|n| Moment {
                seconds: n[0],
                at: DVec3::new(n[1], n[2], n[3]),
                turn: Quat { x: n[4] as f32, y: n[5] as f32, z: n[6] as f32, w: n[7] as f32 },
                mouse: n[9] != 0.0 || n[10] != 0.0,
                keys: n[11],
                place: n[13],
                work: n[12],
            })
            .collect();
        if all.len() < 10 {
            return Err(
                "nothing was watched. Write watch before watched, and wait or play in between".to_owned()
            );
        }
        Ok(Self::of(&all))
    }

    fn of(all: &[Moment]) -> Self {
        let start = all[0].seconds;
        let mut feel =
            Self { seconds: all[all.len() - 1].seconds - start, pictures: all.len(), ..Self::default() };
        let speed = |i: usize| {
            let took = (all[i].seconds - all[i - 1].seconds).max(0.001);
            (all[i].at - all[i - 1].at).length() / took
        };
        let near = |i: usize, far: usize| i.saturating_sub(far)..(i + far + 1).min(all.len());
        let moved_away = |range: std::ops::Range<usize>| {
            range
                .clone()
                .skip(1)
                .any(|i| all[i].place != all[i - 1].place || (all[i].at - all[i - 1].at).length() > ELSEWHERE)
        };
        let (mut shakes, mut waits, mut own, mut hung) = (Vec::new(), None, 0.0, 0.0);
        for i in 1..all.len() {
            let (now, before) = (&all[i], &all[i - 1]);
            let (when, took) = (now.seconds - start, now.seconds - before.seconds);
            if took > HANG {
                feel.hangs.push((when, took * 1000.0));
                own += now.work.min(took);
                hung += took;
            }
            if now.turn.right().y.abs() > 0.174 {
                feel.tilted += took;
            }
            let still = !all[near(i, 4)].iter().any(|moment| moment.mouse);
            if moved_away(near(i, 8)) {
                waits = None;
                continue;
            }
            let turned = between(before.turn, now.turn);
            if still && turned > 3.0 {
                feel.jerks.push((when, turned));
            }
            if i >= 30 && !moved_away(i - 30..i + 1) && !all[i - 30..=i].iter().any(|moment| moment.mouse) {
                let swung = between(all[i - 30].turn, now.turn);
                if swung > 20.0 && feel.swings.last().is_none_or(|(last, _)| when - last > 0.5) {
                    feel.swings.push((when, swung));
                }
            }
            if let Some(next) = all.get(i + 1) {
                // Where it would be on a straight way, in time.
                let part = took / (next.seconds - before.seconds).max(0.001);
                let beside = (now.at - (before.at + (next.at - before.at) * part)).length();
                // A clock that is off by a millisecond is no shake.
                shakes.push((beside - speed(i) * 0.001).max(0.0) * 1000.0);
                if beside > 0.08 && feel.jolts.last().is_none_or(|(last, _)| when - last > 0.1) {
                    feel.jolts.push((when, beside * 100.0));
                }
            }
            feel.fastest = feel.fastest.max(speed(i));
            // From standing, and with a key more than before.
            if now.keys > before.keys && speed(i) < 0.2 {
                waits = Some(now.seconds);
            }
            if let Some(since) = waits {
                if speed(i) > 0.3 {
                    feel.reaction.push((when, (now.seconds - since) * 1000.0));
                    waits = None;
                } else if now.keys == 0.0 || now.seconds - since > 0.5 {
                    // A key that does not walk.
                    waits = None;
                }
            }
        }
        feel.own = if hung > 0.0 { own / hung } else { 0.0 };
        shakes.sort_by(f64::total_cmp);
        feel.shake = shakes.get(shakes.len() * 9 / 10).copied().unwrap_or(0.0);
        feel
    }

    /// What a player would complain about.
    pub fn problems(&self) -> Vec<String> {
        let mut all = Vec::new();
        let mut say = |list: &[(f64, f64)], what: &str, unit: &str| {
            if let Some((_, worst)) = list.iter().max_by(|a, b| a.1.total_cmp(&b.1)) {
                let when: Vec<String> = list.iter().take(6).map(|(when, _)| format!("{when:.1}")).collect();
                let last = list
                    .last()
                    .filter(|_| list.len() > 6)
                    .map_or(String::new(), |(when, _)| format!(" … {when:.1}"));
                all.push(format!(
                    "{} {what}, the worst {worst:.0} {unit}, at {}{last} s",
                    list.len(),
                    when.join(", ")
                ));
            }
        };
        let whose = format!("hangs (the game itself was busy for {:.0}% of them)", self.own * 100.0);
        say(&self.hangs, &whose, "ms");
        say(&self.jerks, "times the view jerked round without the mouse", "degrees in one picture");
        say(&self.swings, "times the view swung round without the mouse", "degrees in half a second");
        say(&self.jolts, "jolts of the eye", "cm beside its way");
        let slow: Vec<(f64, f64)> = self.reaction.iter().copied().filter(|(_, ms)| *ms > 100.0).collect();
        say(&slow, "keys took long to do something", "ms");
        if self.tilted > 0.3 {
            all.push(format!("the head leaned to a side for {:.1} s", self.tilted));
        }
        if self.shake > 6.0 {
            all.push(format!("the eye shakes by {:.0} mm from picture to picture", self.shake));
        }
        all
    }
}

impl fmt::Display for Feel {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        write!(
            out,
            "{:.1} s, {:.0} pictures a second, {:.1} m/s at most, shake {:.1} mm",
            self.seconds,
            self.pictures as f64 / self.seconds.max(0.001),
            self.fastest,
            self.shake
        )?;
        if let Some((_, first)) = self.reaction.first() {
            write!(out, ", {first:.0} ms from key to motion")?;
        }
        self.problems().iter().try_for_each(|problem| write!(out, "\n  PROBLEM {problem}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Someone who stands for a second, and then walks ahead at 5 metres a second.
    fn walk() -> Vec<Moment> {
        (0..300)
            .map(|i| {
                let seconds = f64::from(i) / 60.0;
                let gone = (seconds - 1.05).max(0.0) * 5.0;
                Moment {
                    seconds,
                    at: DVec3::new(0.0, 1.7, -gone),
                    turn: Quat::NONE,
                    mouse: false,
                    keys: f64::from(u8::from(i >= 60)),
                    place: 1.0,
                    work: 0.004,
                }
            })
            .collect()
    }

    fn complains(all: &[Moment], about: &str) {
        let found = Feel::of(all).problems();
        assert!(found.len() == 1 && found[0].contains(about), "{about}: {found:?}");
    }

    #[test]
    fn a_good_walk_has_no_problems() {
        let feel = Feel::of(&walk());
        assert_eq!(feel.problems(), Vec::<String>::new());
        assert!(feel.reaction.len() == 1 && (40.0..80.0).contains(&feel.reaction[0].1), "{feel:?}");
        // Turning with the mouse is what the player wants, and dying is no jolt.
        let mut all = walk();
        for (i, moment) in all.iter_mut().enumerate().skip(100) {
            moment.turn = Quat::around(Vec3::Y, i as f32 * 0.09);
            moment.mouse = true;
        }
        all[250..].iter_mut().for_each(|moment| moment.at.x += 40.0);
        assert_eq!(Feel::of(&all).problems(), Vec::<String>::new());
        // Neither is stepping into a room that turns.
        let mut all = walk();
        all[150..]
            .iter_mut()
            .for_each(|moment| (moment.place, moment.turn) = (2.0, Quat::around(Vec3::Y, 2.0)));
        assert_eq!(Feel::of(&all).problems(), Vec::<String>::new());
    }

    #[test]
    fn what_a_player_would_complain_about_is_found() {
        let mut all = walk();
        all[150..].iter_mut().for_each(|moment| moment.seconds += 0.2);
        complains(&all, "hangs");
        let mut all = walk();
        all[150..].iter_mut().for_each(|moment| moment.turn = Quat::around(Vec3::Y, 0.15));
        complains(&all, "jerked");
        // As the brood's view once did on walls.
        let mut all = walk();
        for (i, moment) in all.iter_mut().enumerate().skip(150) {
            moment.turn = Quat::around(Vec3::Y, ((i - 150) as f32 * 0.02).min(0.8));
        }
        complains(&all, "swung");
        let mut all = walk();
        all[150..].iter_mut().for_each(|moment| moment.at.y += 0.3);
        complains(&all, "jolts");
        let mut all = walk();
        all[150..].iter_mut().for_each(|moment| {
            moment.at.x += if (moment.seconds * 60.0).round() % 2.0 == 0.0 { 0.02 } else { 0.0 }
        });
        complains(&all, "shakes");
        let mut all = walk();
        all.iter_mut().for_each(|moment| moment.turn = Quat::around(Vec3::Z, 0.4));
        complains(&all, "leaned");
        let mut all = walk();
        all[45..].iter_mut().for_each(|moment| moment.keys = 1.0);
        complains(&all, "keys took long");
    }

    #[test]
    fn nonsense_is_refused() {
        assert!(Feel::read("").unwrap_err().contains("nothing was watched"));
        assert!(Feel::read("1 2 cat").unwrap_err().contains("strange"));
    }
}
