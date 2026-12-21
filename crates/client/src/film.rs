//! A camera that is in nobody's eyes, for trailers, pictures and looking around. Every game has it without doing anything:
//! see "Film it" in `docs/guides/looks-and-sound.md`.

use crate::Session;
use das_entity::Entity;
use das_game::Game;
use das_math::{Quat, Vec3};
use das_place::Spot;

const HOW: &str = "Write one of these:
  camera at 0 2 5 to 0 1 0                       stand there and look there
  camera at 0 2 5 to 0 1 0 | 4 at 6 2 5 to 0 1 0 wide 40   be there after 4 seconds, and see 40 degrees from top to bottom
  camera with e12 from 0.6 1.9 2.4 to 0 1.5 -4   go along with something. From where, to its right, up and back
  camera off";

/// Degrees from top to bottom, where nothing else is said.
const WIDE: f32 = 58.0;

/// One point of a path.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stop {
    /// Seconds after the start.
    when: f32,
    at: Vec3,
    to: Vec3,
    wide: f32,
}

#[derive(Clone, Debug, PartialEq)]
enum Way {
    Path(Vec<Stop>),
    /// Both points turn with it.
    With(Entity, Stop),
}

/// What such a camera does.
#[derive(Clone, Debug, PartialEq)]
pub struct Film {
    way: Way,
    /// Our time at its first picture.
    began: Option<f64>,
}

/// The numbers behind a word, and what is left of the line.
fn after(words: &mut &[&str], name: &str, count: usize) -> Result<Option<Vec<f32>>, String> {
    if words.first() != Some(&name) {
        return Ok(None);
    }
    let numbers: Vec<f32> = words.iter().skip(1).take(count).filter_map(|word| word.parse().ok()).collect();
    if numbers.len() != count || numbers.iter().any(|number| !number.is_finite()) {
        return Err(format!("\"{name}\" needs {count} numbers after it. {HOW}"));
    }
    *words = &words[count + 1..];
    Ok(Some(numbers))
}

fn stop(mut words: &[&str], first: &str, when: f32, me: Vec3) -> Result<Stop, String> {
    let point = |numbers: Vec<f32>| Vec3::new(numbers[0], numbers[1], numbers[2]);
    let at =
        after(&mut words, first, 3)?.map(point).ok_or_else(|| format!("\"{first}\" is missing. {HOW}"))?;
    let to = after(&mut words, "to", 3)?.map_or(me, point);
    let wide = after(&mut words, "wide", 1)?.map_or(WIDE, |numbers| numbers[0]);
    if let Some(word) = words.first() {
        return Err(format!("nobody knows what \"{word}\" means here. {HOW}"));
    }
    if !(5.0..=130.0).contains(&wide) {
        return Err(format!("a camera sees from 5 to 130 degrees, and not {wide}"));
    }
    if at.distance(to) < 1e-3 {
        return Err("a camera cannot look at the point where it is. Move \"to\" away from it".to_owned());
    }
    Ok(Stop { when, at, to, wide: wide.to_radians() })
}

impl Film {
    /// From what follows the word `camera`. `None` if it is over.
    pub fn read(text: &str, me: Entity) -> Result<Option<Self>, String> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let way = match words[..] {
            [] | ["off"] => return Ok(None),
            ["with", who, ref rest @ ..] => {
                let who = if who == "me" { me } else { who.parse()? };
                Way::With(who, stop(rest, "from", 0.0, Vec3::Y)?)
            }
            _ => {
                let mut stops: Vec<Stop> = Vec::new();
                for part in words.split(|word| *word == "|") {
                    let when = part.first().and_then(|word| word.parse::<f32>().ok());
                    let part = if when.is_some() { &part[1..] } else { part };
                    let when = when.unwrap_or(0.0);
                    if stops.last().is_some_and(|last| when <= last.when) || !(0.0..=3600.0).contains(&when) {
                        return Err(format!(
                            "each point of a path needs a later second than the one before. {HOW}"
                        ));
                    }
                    stops.push(stop(part, "at", when, Vec3::ZERO)?);
                }
                Way::Path(stops)
            }
        };
        Ok(Some(Self { way, began: None }))
    }

    /// Its clock starts with the first picture.
    pub fn begin(&mut self, now: f64) {
        self.began.get_or_insert(now);
    }

    /// Where it is, and how much it sees from top to bottom. `None` once what it goes along with is gone.
    pub(crate) fn eye<G: Game>(&self, session: &Session<G>, now: f64) -> Option<(Spot, f32)> {
        match &self.way {
            Way::Path(stops) => {
                let place = session.world.get::<Spot>(session.me)?.place;
                let seen = along(stops, (now - self.began.unwrap_or(now)) as f32);
                let turn = Quat::facing(seen.to - seen.at, Vec3::Y);
                Some((Spot { at: seen.at.wide(), turn, place }, seen.wide))
            }
            Way::With(who, seen) => {
                let body = session.shown(*who, now)?;
                let turn = body.turn * Quat::facing(seen.to - seen.at, Vec3::Y);
                let at = body.at + body.turn.turn(seen.at).wide();
                Some((Spot { at, turn, place: body.place }, seen.wide))
            }
        }
    }
}

/// Smoothly through every point. It leaves the first one and comes to the last one at an even speed.
fn along(stops: &[Stop], time: f32) -> Stop {
    let next = stops.partition_point(|stop| stop.when <= time);
    let (Some(from), Some(to)) = (next.checked_sub(1).and_then(|i| stops.get(i)), stops.get(next)) else {
        // Before the first, or after the last.
        return stops[next.min(stops.len() - 1)];
    };
    if cfg!(fault = "a_film_jumps_from_point_to_point") {
        return *from;
    }
    let long = to.when - from.when;
    let part = (time - from.when) / long;
    let mix = |value: fn(&Stop) -> Vec3| {
        // How fast it goes by a point, from the ones on both sides of it.
        let speed = |i: usize| {
            let (a, b) = (&stops[i.saturating_sub(1)], &stops[(i + 1).min(stops.len() - 1)]);
            (value(b) - value(a)) / (b.when - a.when)
        };
        let (a, b) = (value(from), value(to));
        let (p, q) = (speed(next - 1) * long, speed(next) * long);
        let (two, three) = (part * part, part * part * part);
        a * (2.0 * three - 3.0 * two + 1.0)
            + p * (three - 2.0 * two + part)
            + b * (3.0 * two - 2.0 * three)
            + q * (three - two)
    };
    Stop {
        when: time,
        at: mix(|stop| stop.at),
        to: mix(|stop| stop.to),
        wide: from.wide + (to.wide - from.wide) * part,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(text: &str) -> Vec<Stop> {
        match Film::read(text, Entity::NONE).unwrap().unwrap().way {
            Way::Path(stops) => stops,
            Way::With(..) => panic!("not a path"),
        }
    }

    #[test]
    fn a_camera_goes_smoothly_through_every_point() {
        let stops = path("at 0 1 0 to 0 1 -9 wide 60 | 2 at 4 2 0 to 0 1 -9 | 3 at 4 2 -6 to 9 1 -9 wide 30");
        for stop in &stops {
            assert!(along(&stops, stop.when).at.distance(stop.at) < 1e-3, "it misses {stop:?}");
        }
        assert_eq!(along(&stops, -1.0).at, stops[0].at);
        assert_eq!(along(&stops, 99.0).at, stops[2].at);
        // From one picture to the next, neither the place nor the speed may jump.
        let step = 1.0 / 60.0;
        let at = |i: usize| along(&stops, i as f32 * step).at;
        for i in 1..179 {
            let (before, after) = (at(i) - at(i - 1), at(i + 1) - at(i));
            assert!(before.length() < 0.2, "a jump of {} m at picture {i}", before.length());
            assert!(before.distance(after) < 0.012, "the speed jumps at picture {i}: {before:?} {after:?}");
        }
    }

    #[test]
    fn mistakes_in_a_camera_are_explained() {
        for (wrong, says) in [
            ("at 0 1", "needs 3 numbers"),
            ("to 0 1 0", "\"at\" is missing"),
            ("at 0 1 0 to 0 1 0", "cannot look at the point"),
            ("at 0 1 0 to 5 1 0 | at 1 1 0 to 5 1 0", "later second"),
            ("at 0 1 0 to 5 1 0 fast", "\"fast\""),
            ("at 0 1 0 to 5 1 0 wide 900", "130 degrees"),
            ("at 0 NaN 0 to 5 1 0", "needs 3 numbers"),
            ("with bob from 1 1 1", "not an entity id"),
        ] {
            let told = Film::read(wrong, Entity::NONE).unwrap_err();
            assert!(told.contains(says), "{wrong}: {told}");
        }
        assert_eq!(Film::read("off", Entity::NONE), Ok(None));
    }
}
