use crate::{Flow, Pose, Rig, play::told};
use das_asset::{PER_SECOND, Take};
use das_math::{Quat, Vec3, exp};

/// Seconds ahead at which a movement is compared with what somebody wants.
const AHEAD: [f32; 3] = [0.33, 0.66, 1.0];
/// Numbers that say what a moment is like: two feet and how fast they swing under the hips, how fast the hips are, and where the body is and
/// where it faces at each time ahead.
const SIZE: usize = 27;
/// Which of these belong together, and how much they count.
const GROUPS: [(std::ops::Range<usize>, f32); 5] =
    [(0..6, 0.75), (6..12, 1.0), (12..15, 1.0), (15..21, 1.3), (21..27, 1.3)];
/// Which of these say how the body gets on, and what counts as slow for them, in metres a second. Next to a run, a slow
/// walk is almost the same as a rest. So the slower the wish, the more each of its differences counts.
const GETS_ON: std::ops::Range<usize> = 12..21;
const SLOW: f32 = 0.7;

/// Moments that share one box, for a quick search. The second is made of the first.
const SMALL: usize = 16;
const LARGE: usize = 128;
/// Seconds between two searches.
const OFTEN: f32 = 0.1;
/// How quickly a wish comes true, as a share of what is missing in each second.
const TURNS: f32 = 4.5;

/// Moments on each side over which the path of a body is evened out: together about as long as two steps of a walk.
const HALF: i32 = 12;

type Like = [f32; SIZE];

/// Where a body is on the ground, and which way it faces.
#[derive(Clone, Copy, Debug)]
struct Ground {
    at: Vec3,
    turn: Quat,
}

impl Ground {
    const START: Self = Self { at: Vec3::ZERO, turn: Quat::NONE };

    fn then(self, next: Self) -> Self {
        Self { at: self.at + self.turn.turn(next.at), turn: (self.turn * next.turn).normalized() }
    }

    /// `other`, seen from here.
    fn sees(self, other: Self) -> Self {
        let back = self.turn.inverse();
        Self { at: back.turn(other.at - self.at), turn: (back * other.turn).normalized() }
    }
}

/// Where somebody wants to go, seen from their body: ahead is -Z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wanted {
    now: Vec3,
    pace: f32,
    at: [Vec3; 3],
    faces: [Vec3; 3],
}

impl Wanted {
    /// Somebody who has the speed `now`, wants to have the speed `soon`, and wants to face along `faces`.
    pub fn new(now: Vec3, soon: Vec3, faces: Vec3) -> Self {
        let level = |way: Vec3| Vec3::new(way.x, 0.0, way.z);
        let (now, soon, faces) = (level(now), level(soon), flat(faces));
        let at = AHEAD.map(|t| soon * t + (now - soon) * ((1.0 - exp(-TURNS * t)) / TURNS));
        let turned = |t: f32| Quat::NONE.blend(around_up(faces), 1.0 - exp(-TURNS * t));
        Self { now, pace: soon.length(), at, faces: AHEAD.map(|t| turned(t).turn(-Vec3::Z)) }
    }
}

/// A moment of a take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub take: usize,
    pub seconds: f32,
}

struct Reel {
    /// Where its first moment is among all.
    first: usize,
    loops: bool,
    /// Where a body that walks on the spot would get to in a second.
    goes: Vec3,
    ground: Vec<Ground>,
}

impl Reel {
    /// Where the body is some moments later, seen from `from`. A take that does not loop goes on as it ended.
    fn later(&self, from: usize, moments: usize) -> Ground {
        let last = self.ground.len() - 1;
        let (mut from, mut left, mut all) = (from, moments, Ground::START);
        while left > last - from {
            all = all.then(self.ground[from].sees(self.ground[last]));
            left -= last - from;
            if !self.loops {
                let step = self.ground[last - 1].sees(self.ground[last]);
                all.at += all.turn.turn(step.at) * left as f32;
                return all;
            }
            from = 0;
        }
        all.then(self.ground[from].sees(self.ground[from + left]))
    }

    fn at(&self, seconds: f32) -> Ground {
        let place = (seconds * PER_SECOND).clamp(0.0, (self.ground.len() - 1) as f32);
        let (a, part) = (place as usize, place.fract());
        let (a, b) = (self.ground[a], self.ground[(a + 1).min(self.ground.len() - 1)]);
        Ground { at: a.at.blend(b.at, part), turn: a.turn.blend(b.turn, part) }
    }
}

/// Which way a body goes that walks on the spot: against the foot that stands. Ahead, if no foot tells.
fn way(poses: &[Pose], feet: [usize; 2]) -> Vec3 {
    let lower = |pose: &Pose| usize::from(pose.at[feet[1]].y < pose.at[feet[0]].y);
    let steps = poses.windows(2).filter(|two| lower(&two[0]) == lower(&two[1]));
    let back = steps.fold(Vec3::ZERO, |sum, two| {
        let foot = feet[lower(&two[0])];
        sum + two[1].at[foot] - two[0].at[foot]
    });
    if cfg!(fault = "everybody_goes_ahead") {
        return -Vec3::Z;
    }
    Vec3::new(-back.x, 0.0, -back.z).direction_or(-Vec3::Z)
}

/// Many recorded movements of one body, from which a [`Chooser`] picks the moment that fits best. This is called motion
/// matching. Nobody has to say which take follows which: starting, stopping and turning are found, if somebody recorded
/// them.
///
/// It takes long to make, so make it once for each kind of body.
pub struct Library {
    takes: Vec<Take>,
    reels: Vec<Reel>,
    like: Vec<Like>,
    of: Vec<u32>,
    /// What each number is divided by, so that metres and metres a second can be compared.
    scale: Like,
    /// How fast a body gets on in the quickest of them, in metres a second.
    quickest: f32,
    small: Vec<[Like; 2]>,
    large: Vec<[Like; 2]>,
}

impl Library {
    /// Each take, and whether it loops. The body may move away from its start in a take, as in a recording, or walk on the
    /// spot with [`Take::pace`]. Names of bones are those of a model. The chest says which way a body faces: whoever runs to
    /// the side turns the hips there.
    ///
    /// # Errors
    /// If there is nothing to choose from.
    pub fn new(
        rig: &Rig,
        hips: usize,
        chest: usize,
        feet: [usize; 2],
        takes: Vec<(Take, bool)>,
    ) -> Result<Self, String> {
        let mut all = Self {
            takes: Vec::new(),
            reels: Vec::new(),
            like: Vec::new(),
            of: Vec::new(),
            scale: [1.0; SIZE],
            quickest: 0.0,
            small: Vec::new(),
            large: Vec::new(),
        };
        if takes.is_empty() {
            return Err(
                "a library needs at least one take. A walk, a run and a rest are a good start".to_owned()
            );
        }
        if let Some(bone) = [hips, chest, feet[0], feet[1]].into_iter().find(|bone| *bone >= rig.len()) {
            return Err(format!("the library asks for bone {bone}, and this body has {}", rig.len()));
        }
        for (take, loops) in takes {
            if take.moments < 3 {
                return Err(format!("take {} is too short: it needs at least 3 moments", take.name));
            }
            all.add(rig, [hips, chest], feet, take, loops);
        }
        all.finish();
        Ok(all)
    }

    fn add(&mut self, rig: &Rig, [hips, chest]: [usize; 2], feet: [usize; 2], take: Take, loops: bool) {
        let count = take.moments;
        let poses: Vec<Pose> = (0..count).map(|m| Pose::of_take(rig, &take, m as f32 / PER_SECOND)).collect();
        let last = count - 1;
        let goes = way(&poses, feet) * take.pace;
        let walked = |m: usize| goes * (m as f32 / PER_SECOND);
        let place = |m: usize| {
            let at = poses[m].at[hips] + walked(m);
            Ground {
                at: Vec3::new(at.x, 0.0, at.z),
                turn: around_up(flat(
                    poses[m].turn[if cfg!(fault = "hips_say_where_it_faces") { hips } else { chest }]
                        .turn(-Vec3::Z),
                )),
            }
        };
        // One round of a loop, which leads from its first moment to its last.
        let turn = (place(last).turn * place(0).turn.inverse()).normalized();
        let round = Ground { at: place(last).at - turn.turn(place(0).at), turn };
        let step = (place(last).at - place(0).at) * (1.0 / last as f32);
        // Also before the first moment and after the last. Then the body goes on as it did.
        let any = |m: i32| match (m, m - last as i32) {
            (..0, _) if loops => {
                let one = place((m + last as i32).max(0) as usize);
                let back = round.turn.inverse();
                Ground { at: back.turn(one.at - round.at), turn: (back * one.turn).normalized() }
            }
            (..0, _) => Ground { at: place(0).at + step * m as f32, turn: place(0).turn },
            (_, 1..) if loops => round.then(place(((m - last as i32) as usize).min(last))),
            (_, after @ 1..) => Ground { at: place(last).at + step * after as f32, turn: place(last).turn },
            _ => place(m as usize),
        };
        // Hips sway and turn with each step. Over a whole one that evens out.
        let ground = (0..count as i32).map(|m| {
            let near = || (m - HALF..m + HALF + 1).map(any);
            let at = near().fold(Vec3::ZERO, |sum, one| sum + one.at) * (1.0 / (2 * HALF + 1) as f32);
            let faces = near().fold(Vec3::ZERO, |sum, one| sum + one.turn.turn(-Vec3::Z));
            let (turn, rest) = (around_up(flat(faces)), rig.rest[hips]);
            Ground { at: at - turn.turn(Vec3::new(rest.x, 0.0, rest.z)), turn }
        });
        let reel = Reel { first: self.like.len(), loops, goes, ground: ground.collect() };
        // Where a bone is over the ground, seen from the body.
        let seen = |m: usize, bone: usize| {
            let here = reel.ground[m];
            here.turn.inverse().turn(poses[m].at[bone] + walked(m) - here.at)
        };
        let speed = |m: usize, bone: usize| {
            let (a, b) = if m + 1 < count { (m, m + 1) } else { (m - 1, m) };
            let step = reel.ground[a].sees(reel.ground[b]);
            (step.at + step.turn.turn(seen(b, bone)) - seen(a, bone)) * PER_SECOND
        };
        for m in 0..count {
            let mut like = [0.0; SIZE];
            let mut parts = vec![seen(m, feet[0]), seen(m, feet[1])];
            let body = speed(m, hips);
            parts.extend([speed(m, feet[0]) - body, speed(m, feet[1]) - body, body]);
            like[..15]
                .iter_mut()
                .zip(parts.iter().flat_map(|part| part.to_array()))
                .for_each(|(a, b)| *a = b);
            let later = AHEAD.map(|t| reel.later(m, (t * PER_SECOND).round() as usize));
            path(&mut like, later.map(|there| there.at), later.map(|there| there.turn.turn(-Vec3::Z)));
            self.like.push(like);
            self.of.push(self.takes.len() as u32);
        }
        self.reels.push(reel);
        self.takes.push(take);
    }

    fn finish(&mut self) {
        let count = self.like.len() as f32;
        let pace = |like: &Like| Vec3::new(like[12], 0.0, like[14]).length();
        self.quickest = self.like.iter().map(pace).fold(0.0, f32::max);
        for (group, weight) in GROUPS {
            let spread = |i: usize| {
                let mean = self.like.iter().map(|like| like[i]).sum::<f32>() / count;
                self.like.iter().map(|like| (like[i] - mean) * (like[i] - mean)).sum::<f32>() / count
            };
            let spread = (group.clone().map(spread).sum::<f32>() / group.len() as f32).sqrt();
            // Where all are alike, small differences must not become large ones.
            group.for_each(|i| self.scale[i] = spread.max(0.05) / weight);
        }
        for like in &mut self.like {
            like.iter_mut().zip(self.scale).for_each(|(value, scale)| *value /= scale);
        }
        let around = |all: &mut dyn Iterator<Item = [Like; 2]>| {
            let nothing = [[f32::MAX; SIZE], [f32::MIN; SIZE]];
            all.fold(nothing, |mut out, [low, high]| {
                for i in 0..SIZE {
                    out[0][i] = out[0][i].min(low[i]);
                    out[1][i] = out[1][i].max(high[i]);
                }
                out
            })
        };
        self.small =
            self.like.chunks(SMALL).map(|some| around(&mut some.iter().map(|like| [*like, *like]))).collect();
        self.large = self.small.chunks(LARGE / SMALL).map(|some| around(&mut some.iter().copied())).collect();
    }

    pub fn takes(&self) -> &[Take] {
        &self.takes
    }

    /// How many moments there are to choose from.
    pub fn moments(&self) -> usize {
        self.like.len()
    }

    /// The moment that fits a body which is at the moment `from`, and how far off it is.
    pub fn best(&self, from: Moment, wanted: &Wanted) -> (Moment, f32) {
        let (ask, counts) = (self.question(from, wanted), self.counts(wanted));
        let mut best = (0, f32::MAX);
        for (l, large) in self.large.iter().enumerate() {
            if outside(large, &ask, &counts, best.1) >= best.1 {
                continue;
            }
            let first = l * (LARGE / SMALL);
            for (s, small) in self.small.iter().enumerate().skip(first).take(LARGE / SMALL) {
                if outside(small, &ask, &counts, best.1) >= best.1 {
                    continue;
                }
                for (i, like) in self.like.iter().enumerate().skip(s * SMALL).take(SMALL) {
                    if self.may_start(i) {
                        let off = apart(like, &ask, &counts, best.1);
                        best = if off < best.1 { (i, off) } else { best };
                    }
                }
            }
        }
        (self.moment(best.0), best.1)
    }

    /// The same as [`best`](Self::best), by looking at every moment. For tests.
    #[doc(hidden)]
    pub fn best_slowly(&self, from: Moment, wanted: &Wanted) -> (Moment, f32) {
        let (ask, counts) = (self.question(from, wanted), self.counts(wanted));
        let fits = (0..self.like.len()).filter(|i| self.may_start(*i));
        let all = fits.map(|i| (i, apart(&self.like[i], &ask, &counts, f32::MAX)));
        let best = all.min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or_default();
        (self.moment(best.0), best.1)
    }

    fn question(&self, from: Moment, wanted: &Wanted) -> Like {
        let mut ask = self.like[self.index(from)];
        // The world knows how fast the body is. A recording may still be a little behind.
        (ask[12], ask[13], ask[14]) = (wanted.now.x, ask[13] * self.scale[13], wanted.now.z);
        path(&mut ask, wanted.at, wanted.faces);
        ask[12..].iter_mut().zip(&self.scale[12..]).for_each(|(value, scale)| *value /= scale);
        ask
    }

    /// How much each number counts for this wish.
    fn counts(&self, wanted: &Wanted) -> Like {
        let quick = wanted.pace.max(wanted.now.length()).max(SLOW);
        let slow = if cfg!(fault = "slow_wishes_drown") { 1.0 } else { (self.quickest / quick).max(1.0) };
        let mut counts = [1.0; SIZE];
        counts[GETS_ON].fill(slow);
        counts
    }

    fn index(&self, moment: Moment) -> usize {
        let reel = &self.reels[moment.take];
        reel.first + ((moment.seconds * PER_SECOND).round() as usize).min(reel.ground.len() - 1)
    }

    fn moment(&self, index: usize) -> Moment {
        let take = self.of[index] as usize;
        Moment { take, seconds: (index - self.reels[take].first) as f32 / PER_SECOND }
    }

    /// The end of a take that does not loop is no place to begin.
    fn may_start(&self, index: usize) -> bool {
        let reel = &self.reels[self.of[index] as usize];
        reel.loops || index - reel.first + 10 < reel.ground.len() || index == reel.first
    }
}

fn flat(way: Vec3) -> Vec3 {
    Vec3::new(way.x, 0.0, way.z).direction_or(-Vec3::Z)
}

fn around_up(faces: Vec3) -> Quat {
    // Exactly the other way there are many ways to turn. This one stays upright.
    let half = -Vec3::Z + faces;
    if half.length() < 1e-3 {
        Quat::around(Vec3::Y, std::f32::consts::PI)
    } else {
        Quat::between(-Vec3::Z, faces)
    }
}

fn path(like: &mut Like, at: [Vec3; 3], faces: [Vec3; 3]) {
    for i in 0..3 {
        (like[15 + i * 2], like[16 + i * 2]) = (at[i].x, at[i].z);
        (like[21 + i * 2], like[22 + i * 2]) = (faces[i].x, faces[i].z);
    }
}

/// How far apart two moments are. It may stop once that is more than `most`.
fn apart(a: &Like, b: &Like, counts: &Like, most: f32) -> f32 {
    let mut sum = 0.0;
    for from in (0..SIZE).step_by(9) {
        for i in from..from + 9 {
            let off = (a[i] - b[i]) * counts[i];
            sum += off * off;
        }
        if sum >= most {
            break;
        }
    }
    sum
}

/// Nothing in the box is nearer than this.
fn outside([low, high]: &[Like; 2], to: &Like, counts: &Like, most: f32) -> f32 {
    let mut sum = 0.0;
    for from in (0..SIZE).step_by(9) {
        for i in from..from + 9 {
            #[cfg(not(fault = "a_box_is_only_its_corner"))]
            let off = (low[i] - to[i]).max(to[i] - high[i]).max(0.0);
            #[cfg(fault = "a_box_is_only_its_corner")]
            let off = (low[i] - to[i]).abs().min((high[i] - to[i]).abs() + 9.0);
            sum += off * off * counts[i] * counts[i];
        }
        if sum >= most {
            break;
        }
    }
    sum
}

/// Moves one body with a [`Library`]. It shows a movement for as long as that fits, and flows into another when one fits
/// better.
///
/// The server says where the body is. So the pose stays on the spot, and the feet can slide a little when the recorded
/// speed is another. [`Feet`](crate::Feet) can hold them.
#[derive(Clone, Debug)]
pub struct Chooser {
    now: Moment,
    since: f32,
    flow: Flow,
}

impl Default for Chooser {
    fn default() -> Self {
        Self { now: Moment { take: 0, seconds: 0.0 }, since: OFTEN, flow: Flow::default() }
    }
}

impl Chooser {
    /// What it shows now.
    pub fn now(&self) -> Moment {
        self.now
    }

    /// Bodies that begin together should not all search in the same picture. `part` is from 0 to 1.
    pub fn wait(&mut self, part: f32) {
        self.since = OFTEN * (1.0 - part.clamp(0.0, 1.0));
    }

    /// The pose after some more seconds.
    pub fn step(&mut self, rig: &Rig, library: &Library, wanted: &Wanted, seconds: f32) -> Pose {
        let seconds = if seconds.is_finite() { seconds.clamp(0.0, 0.25) } else { 0.0 };
        self.now.take = self.now.take.min(library.takes.len() - 1);
        let (reel, long) = (&library.reels[self.now.take], library.takes[self.now.take].seconds());
        let step = library.reels[self.now.take].later(library.index(self.now) - reel.first, 10);
        // A little quicker or slower is not seen, and a foot that slides is.
        let pace = step.at.length() * PER_SECOND / 10.0;
        let speed = if pace > 0.3 && wanted.pace > 0.3 { (wanted.pace / pace).clamp(0.85, 1.2) } else { 1.0 };
        self.now.seconds += seconds * speed;
        let over = self.now.seconds >= long;
        if over {
            self.now.seconds = if reel.loops && long > 0.0 { self.now.seconds % long } else { long };
        }
        self.since += seconds;
        if self.since >= OFTEN || over && !reel.loops {
            self.since %= OFTEN;
            self.choose(library, wanted, over && !reel.loops);
        }
        let mut all = told(rig, &library.takes[self.now.take], self.now.seconds);
        let walks = library.reels[self.now.take].goes * self.now.seconds;
        let ground = library.reels[self.now.take].at(self.now.seconds);
        let back = ground.turn.inverse();
        for bone in (0..rig.len()).filter(|bone| rig.parents[*bone].is_none()) {
            let at = back.turn(rig.rest[bone] + all[bone].shift + walks - ground.at);
            all[bone].shift = at - rig.rest[bone];
            all[bone].turn = (back * all[bone].turn).normalized();
        }
        self.flow.smooth_all(&mut all, seconds);
        Pose::hanging(rig, &all)
    }

    fn choose(&mut self, library: &Library, wanted: &Wanted, must: bool) {
        let (best, off) = library.best(self.now, wanted);
        let (ask, counts) = (library.question(self.now, wanted), library.counts(wanted));
        let own = apart(&library.like[library.index(self.now)], &ask, &counts, f32::MAX);
        let same = best.take == self.now.take && (best.seconds - self.now.seconds).abs() < 0.2;
        // Without this it would change all the time between two that fit as well.
        if must || !same && off < own * 0.9 - 0.05 {
            self.now = best;
            self.flow.change();
        }
    }
}
