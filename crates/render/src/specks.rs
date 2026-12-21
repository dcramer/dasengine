//! Specks: sparks, drops, dust, splinters, snow. The graphics card makes them, moves them and lets them bounce, so there
//! can be hundreds of thousands at once. What they are like is written as text.

use das_math::{Vec3, cos};
use std::{collections::VecDeque, sync::Arc};

/// There are never more at once. When more come, the oldest are gone.
pub const MOST_SPECKS: u32 = 1 << 18;
/// Bytes of one on the graphics card.
pub(crate) const SPECK_BYTES: u64 = 64;
const MOST_KINDS: usize = 48;
const MOST_BIRTHS: usize = 64;
const KIND_FLOATS: usize = 20;
const BIRTH_FLOATS: usize = 24;
/// Floats before the kinds.
const HEAD: usize = 12;
pub(crate) const TABLE_FLOATS: usize = HEAD + MOST_KINDS * KIND_FLOATS + MOST_BIRTHS * BIRTH_FLOATS;
/// Longer steps than this would let them jump through walls, so time runs slower for them.
const LONGEST: f32 = 0.05;

/// What one kind of speck is like. Read them from text with [`SpeckKind::read`].
#[derive(Clone, Debug, PartialEq)]
pub struct SpeckKind {
    pub name: String,
    /// How many come at once when a [`Jet`] starts.
    pub burst: f32,
    /// How many come each second for as long as it goes on.
    pub stream: f32,
    /// Seconds: the shortest and the longest.
    pub lives: [f32; 2],
    /// Metres a second: the slowest and the fastest.
    pub speed: [f32; 2],
    /// Radians from the way of the jet to where the widest go.
    pub spread: f32,
    /// They start somewhere in a ball of this radius.
    pub from: f32,
    /// How much of the pull they feel. Less than 0 rises.
    pub falls: f32,
    /// How fast the air takes them along. 0 is not at all, as in space.
    pub slows: f32,
    /// How much of the wind that air has.
    pub wind: f32,
    /// How fast it turns in small circles, in metres a second.
    pub swirls: f32,
    /// How much speed is left after they hit something: 0 stays where it hits. `None` flies through everything.
    pub bounces: Option<f32>,
    pub shape: SpeckShape,
    /// Radius in metres: the smallest and the largest.
    pub size: [f32; 2],
    /// How many times as large they are at the end.
    pub grows: f32,
    /// How many seconds of its path one covers, as in a photograph.
    pub trail: f32,
    /// At first and at the end.
    pub color: [Vec3; 2],
    pub glow: [f32; 2],
    /// How much of what is behind it one hides, from 0 to 1.
    pub hides: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SpeckShape {
    /// Only shines, as a spark does.
    Line = 0,
    /// Round and solid.
    Ball = 1,
    /// A little cloud.
    Soft = 2,
    /// A bead of liquid: it thins out behind, and light gleams on it.
    Drop = 3,
}

impl Default for SpeckKind {
    fn default() -> Self {
        Self {
            name: String::new(),
            burst: 0.0,
            stream: 0.0,
            lives: [0.5, 1.0],
            speed: [1.0, 2.0],
            spread: std::f32::consts::PI,
            from: 0.0,
            falls: 1.0,
            slows: 0.0,
            wind: 0.0,
            swirls: 0.0,
            bounces: None,
            shape: SpeckShape::Ball,
            size: [0.01, 0.02],
            grows: 1.0,
            trail: 0.0,
            color: [Vec3::new(0.7, 0.7, 0.7); 2],
            glow: [0.0; 2],
            hides: 1.0,
        }
    }
}

impl SpeckKind {
    /// Reads a file of kinds. `looks/standard.specks` is one, and every other can start from what is in it with `like`.
    ///
    /// # Errors
    /// If a line means nothing. It says which, and what it could be.
    pub fn read(text: &str) -> Result<Vec<Arc<Self>>, String> {
        let ready =
            if text == crate::STANDARD_SPECKS { Vec::new() } else { Self::read(crate::STANDARD_SPECKS)? };
        let mut kinds: Vec<Self> = Vec::new();
        for (number, line) in text.lines().enumerate() {
            let line = line.split("//").next().unwrap_or_default().trim();
            let words: Vec<&str> = line.split_whitespace().collect();
            let wrong = |what: String| format!("line {}: {what}\n  {line}", number + 1);
            match words[..] {
                [] => {}
                ["specks", name] | ["specks", name, "like", _] => {
                    if kinds.iter().any(|kind| kind.name == name) {
                        return Err(wrong(format!("there are two specks called \"{name}\"")));
                    }
                    let start = match words.get(3) {
                        None => Self::default(),
                        Some(like) => {
                            let ready = ready.iter().map(|kind| &**kind);
                            let found = kinds.iter().chain(ready).find(|kind| kind.name == *like);
                            let missing = || {
                                wrong(format!(
                                    "there are no specks \"{like}\" above this line, and no ready-made ones"
                                ))
                            };
                            found.ok_or_else(missing)?.clone()
                        }
                    };
                    kinds.push(Self { name: name.to_owned(), ..start });
                }
                ["specks", ..] => {
                    return Err(wrong(
                        "after \"specks\" comes a name, and perhaps like and another name".to_owned(),
                    ));
                }
                [key, ref rest @ ..] => {
                    let Some(kind) = kinds.last_mut() else {
                        return Err(wrong("first comes a line with specks and a name".to_owned()));
                    };
                    kind.set(key, rest).map_err(wrong)?;
                }
            }
        }
        for kind in &kinds {
            if kind.burst + kind.stream <= 0.0 {
                let name = &kind.name;
                return Err(format!("\"{name}\" makes no specks. Give it a line with burst or stream"));
            }
        }
        Ok(kinds.into_iter().map(Arc::new).collect())
    }

    fn set(&mut self, key: &str, words: &[&str]) -> Result<(), String> {
        let numbers = |low: f32, high: f32| -> Vec<f32> {
            let all = words.iter().filter(|word| **word != "to").map(|word| word.parse::<f32>());
            let all: Result<Vec<f32>, _> = all.collect();
            all.ok().filter(|all| all.iter().all(|n| (low..=high).contains(n))).unwrap_or_default()
        };
        let one = |low: f32, high: f32| match numbers(low, high)[..] {
            [n] => Ok(n),
            _ => Err(format!("after \"{key}\" comes one number from {low} to {high}")),
        };
        let two = |low: f32, high: f32| match numbers(low, high)[..] {
            [n] => Ok([n, n]),
            [a, b] => Ok([a, b]),
            _ => Err(format!(
                "after \"{key}\" comes a number from {low} to {high}, or two with \"to\" between"
            )),
        };
        match key {
            "burst" => self.burst = one(0.0, 100_000.0)?.round(),
            "stream" => self.stream = one(0.0, 100_000.0)?,
            "lives" => self.lives = two(0.02, 60.0)?,
            "speed" => self.speed = two(0.0, 500.0)?,
            "spread" => self.spread = one(0.0, 180.0)?.to_radians(),
            "from" => self.from = one(0.0, 100.0)?,
            "falls" => self.falls = one(-10.0, 10.0)?,
            "slows" => self.slows = one(0.0, 100.0)?,
            "wind" => self.wind = one(0.0, 2.0)?,
            "swirls" => self.swirls = one(0.0, 20.0)?,
            "bounces" => self.bounces = Some(one(0.0, 1.0)?),
            "size" => self.size = two(0.0005, 20.0)?,
            "grows" => self.grows = one(0.0, 50.0)?,
            "trail" => self.trail = one(0.0, 1.0)?,
            "glow" => self.glow = two(0.0, 1000.0)?,
            "hides" => self.hides = one(0.0, 1.0)?,
            "shape" => {
                self.shape = match words {
                    ["line"] => SpeckShape::Line,
                    ["ball"] => SpeckShape::Ball,
                    ["soft"] => SpeckShape::Soft,
                    ["drop"] => SpeckShape::Drop,
                    _ => return Err("after \"shape\" comes line, ball, soft or drop".to_owned()),
                }
            }
            "color" => {
                self.color = match numbers(0.0, 1.0)[..] {
                    [r, g, b] => [Vec3::new(r, g, b); 2],
                    [r, g, b, x, y, z] => [Vec3::new(r, g, b), Vec3::new(x, y, z)],
                    _ => {
                        return Err(
                            "after \"color\" come red, green and blue from 0 to 1, and perhaps \"to\" \
                                    and three more for the end"
                                .to_owned(),
                        );
                    }
                }
            }
            _ => {
                return Err(format!(
                    "\"{key}\" means nothing here. There is burst, stream, lives, speed, spread, from, falls, slows, \
                     wind, swirls, bounces, shape, size, grows, trail, color, glow, hides"
                ));
            }
        }
        Ok(())
    }

    fn packed(&self) -> [f32; KIND_FLOATS] {
        let ([a, b], [glow, later]) = (self.color, self.glow);
        let mut out = [0.0; KIND_FLOATS];
        out[..4].copy_from_slice(&[self.falls, self.slows, self.wind, self.swirls]);
        out[4..8].copy_from_slice(&[self.size[0], self.size[1], self.grows, self.trail]);
        out[8..12].copy_from_slice(&[a.x, a.y, a.z, glow]);
        out[12..16].copy_from_slice(&[b.x, b.y, b.z, later]);
        out[16..19].copy_from_slice(&[f32::from(self.shape as u8), self.hides, self.bounces.unwrap_or(-1.0)]);
        out
    }
}

/// Something that throws out specks: an explosion, a drill, a chimney. Put it into [`Scene::jets`](crate::Scene::jets)
/// for as long as it goes on. A burst only comes in the first picture that has it.
#[derive(Clone, Debug)]
pub struct Jet {
    /// The same in every picture, and different from every other jet.
    pub id: u64,
    pub kind: Arc<SpeckKind>,
    /// From the eye, in the eye's place.
    pub at: Vec3,
    /// Where most of them go.
    pub way: Vec3,
    /// How fast it moves itself, in metres a second. They keep that speed.
    pub moves: Vec3,
    /// What pulls them down, in metres a second, each second. Usually `das_place::gravity_at` of where it is.
    pub pull: Vec3,
    /// Times as many, as fast and as far as the text says.
    pub power: f32,
}

/// The specks that are made together, and when the last of them is gone.
#[derive(Clone, Copy, Debug)]
struct Batch {
    count: u32,
    until: f64,
}

/// Knows which specks are alive, without asking the graphics card.
#[derive(Default)]
pub(crate) struct Specks {
    /// Those of the last picture, with the part of a speck that is still to come.
    jets: Vec<(u64, f32)>,
    kinds: Vec<(Option<Arc<SpeckKind>>, f64)>,
    batches: VecDeque<Batch>,
    /// Where the next one goes, in a ring of [`MOST_SPECKS`].
    next: u32,
    alive: u32,
    seconds: f64,
    seed: u32,
    /// Its own clock, which never jumps.
    clock: f64,
}

/// What the graphics card has to do in one picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SpeckPlan {
    pub new: u32,
    pub alive: u32,
}

impl Specks {
    /// The table for the shader, and how much there is to do. `shift` is how far the eye moved in its place. After a `cut`
    /// nobody knows where anything was, so all are gone.
    pub fn plan(&mut self, jets: &[Jet], seconds: f64, shift: Vec3, cut: bool) -> (Vec<f32>, SpeckPlan) {
        let back = seconds < self.seconds;
        let passed = ((seconds - self.seconds) as f32).clamp(0.0, LONGEST);
        self.seconds = seconds;
        self.clock += f64::from(passed);
        if cut || back {
            self.batches.clear();
            self.alive = 0;
        }
        while let Some(batch) = self.batches.front().filter(|batch| batch.until <= self.clock).copied() {
            self.alive -= batch.count;
            self.batches.pop_front();
        }
        let first_new = self.next;
        let (mut births, mut new) = (Vec::new(), 0);
        let before = std::mem::take(&mut self.jets);
        for jet in jets {
            let known = before.iter().find(|(id, _)| *id == jet.id).map(|(_, rest)| *rest);
            #[cfg(fault = "bursts_go_off_again")]
            let known = known.filter(|_| jet.kind.burst == 0.0);
            let kind = &jet.kind;
            let power = jet.power.max(0.0);
            // A stream only begins now, so nothing has come out of it yet.
            let all = match known {
                Some(rest) => rest + kind.stream * power * passed,
                None => (kind.burst * power).round(),
            };
            let there = jet.at.is_finite() && jet.way.is_finite() && jet.moves.is_finite() && all.is_finite();
            let count = if there { (all.max(0.0) as u32).min(MOST_SPECKS / 2) } else { 0 };
            self.jets.push((jet.id, if there { all - all.floor() } else { 0.0 }));
            if count == 0 || births.len() == MOST_BIRTHS || new + count > MOST_SPECKS {
                continue;
            }
            let until = self.clock + f64::from(kind.lives[1]);
            let Some(number) = self.number_of(kind, until) else { continue };
            new += count;
            self.batches.push_back(Batch { count, until });
            self.seed = (self.seed + 1) % 60_000;
            let fast = power.sqrt();
            let way = jet.way.direction_or(Vec3::Y);
            let over = if known.is_some() { passed } else { 0.0 };
            births.push([
                jet.at.x,
                jet.at.y,
                jet.at.z,
                count as f32,
                way.x,
                way.y,
                way.z,
                cos(kind.spread),
                jet.moves.x,
                jet.moves.y,
                jet.moves.z,
                over,
                jet.pull.x,
                jet.pull.y,
                jet.pull.z,
                number as f32,
                kind.speed[0] * fast,
                kind.speed[1] * fast,
                kind.lives[0],
                kind.lives[1],
                kind.from * fast,
                self.seed as f32,
                0.0,
                0.0,
            ]);
        }
        self.next = (self.next + new) % MOST_SPECKS;
        self.alive += new;
        // The oldest had to make room.
        while self.alive > MOST_SPECKS {
            let Some(oldest) = self.batches.pop_front() else { break };
            self.alive -= oldest.count;
        }
        let first = (self.next + MOST_SPECKS - self.alive) % MOST_SPECKS;
        let whole = |n: u32| f32::from_bits(n);
        let mut table = Vec::with_capacity(TABLE_FLOATS);
        table.extend([first, MOST_SPECKS, new, births.len() as u32].map(whole));
        table.extend([first_new, 0, 0, 0].map(whole));
        table.extend([shift.x, shift.y, shift.z, passed]);
        for (kind, _) in &self.kinds {
            table.extend(kind.as_ref().map_or([0.0; KIND_FLOATS], |kind| kind.packed()));
        }
        table.resize(HEAD + MOST_KINDS * KIND_FLOATS, 0.0);
        table.extend(births.as_flattened());
        (table, SpeckPlan { new, alive: self.alive })
    }

    /// The number of a kind, for as long as any of it are alive.
    fn number_of(&mut self, kind: &Arc<SpeckKind>, until: f64) -> Option<usize> {
        let same = |known: &Option<Arc<SpeckKind>>| {
            known.as_ref().is_some_and(|known| Arc::ptr_eq(known, kind) || known == kind)
        };
        let found = self.kinds.iter().position(|(known, _)| same(known));
        let free = || self.kinds.iter().position(|(_, used)| *used <= self.clock);
        let number = found.or_else(free).or_else(|| {
            (self.kinds.len() < MOST_KINDS).then(|| {
                self.kinds.push((None, 0.0));
                self.kinds.len() - 1
            })
        })?;
        let used = &mut self.kinds[number];
        *used = (Some(kind.clone()), if found.is_some() { used.1.max(until) } else { until });
        Some(number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<Arc<SpeckKind>> {
        SpeckKind::read(text).unwrap()
    }

    fn jet(id: u64, kind: &Arc<SpeckKind>) -> Jet {
        Jet {
            id,
            kind: kind.clone(),
            at: Vec3::ZERO,
            way: Vec3::Y,
            moves: Vec3::ZERO,
            pull: Vec3::ZERO,
            power: 1.0,
        }
    }

    #[test]
    fn text_says_what_is_wrong_with_it() {
        let read = kinds(
            "specks a // hot\nburst 5\ncolor 1 0 0 to 0 0 1\nspecks b like a\nlives 2 to 3\nbounces 0\nspecks c like steam",
        );
        assert!(read[2].stream > 0.0 && read[2].name == "c");
        assert_eq!((read[1].lives, read[1].burst, read[1].bounces), ([2.0, 3.0], 5.0, Some(0.0)));
        assert_eq!(read[0].color[1], Vec3::Z);
        for (text, says) in [
            ("burst 5", "first comes a line with specks"),
            ("specks a\nburst many", "line 2: after \"burst\" comes one number"),
            ("specks a\nburst 5\nlives 1 to nan", "two with \"to\" between"),
            ("specks a\nburst 5\nsparkles 3", "There is burst, stream"),
            ("specks a\nshape round\nburst 2", "line, ball, soft or drop"),
            ("specks a\nsize 1", "makes no specks"),
            ("specks a\nburst 1\nspecks b like c", "no specks \"c\" above"),
        ] {
            let problem = SpeckKind::read(text).unwrap_err();
            assert!(problem.contains(says), "{text:?} says: {problem}");
        }
        let standard = kinds(crate::STANDARD_SPECKS);
        assert!(standard.len() >= 8);
    }

    #[test]
    fn a_burst_comes_once_and_a_stream_comes_evenly() {
        let read = kinds("specks a\nburst 100\nlives 1\nspecks b\nstream 90\nlives 1");
        let mut specks = Specks::default();
        let jets = [jet(1, &read[0]), jet(2, &read[1])];
        let (mut all, mut now) = (0, 10.0);
        for picture in 0..150 {
            let (table, plan) = specks.plan(&jets, now, Vec3::ZERO, false);
            assert!(table.len() <= TABLE_FLOATS);
            all += plan.new;
            // The burst is there for a second, and then only the last second of the stream.
            let after = if picture < 55 { 100 } else { 0 };
            if !(55..70).contains(&picture) {
                assert!((after..after + 95).contains(&plan.alive), "{plan:?} in picture {picture}");
            }
            now += 1.0 / 60.0;
        }
        // 2.5 seconds of 90. The first picture knows of no time before it.
        assert!((all as i32 - 323).abs() <= 2, "{all}");
        // Gone for one picture, it is another burst.
        specks.plan(&jets[1..], now, Vec3::ZERO, false);
        assert!(specks.plan(&jets, now + 0.01, Vec3::ZERO, false).1.new >= 100);
        // When time goes back, nothing is left of what was to come.
        assert!(specks.plan(&[], now - 1.0, Vec3::ZERO, false).1.alive == 0);
    }

    #[test]
    fn too_many_push_out_the_oldest_and_kinds_make_room() {
        let mut specks = Specks::default();
        let mut most = 0;
        for i in 0..200_u32 {
            // A kind of its own every time.
            let read = kinds(&format!("specks a\nburst 30000\nlives 0.5\nsize {}", 0.01 + i as f32 * 0.01));
            let (_, plan) =
                specks.plan(&[jet(u64::from(i), &read[0])], f64::from(i) / 60.0, Vec3::ZERO, false);
            assert!(plan.new == 30_000 && plan.alive <= MOST_SPECKS, "{plan:?} in picture {i}");
            most = most.max(plan.alive);
        }
        assert!(most > MOST_SPECKS - 30_000 && specks.kinds.len() < MOST_KINDS);
        let wild = Jet { at: Vec3::new(f32::NAN, 0.0, 0.0), ..jet(999, &kinds("specks a\nburst 9")[0]) };
        assert_eq!(specks.plan(&[wild], 4.0, Vec3::ZERO, false).1.new, 0);
    }
}
