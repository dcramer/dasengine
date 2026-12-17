use crate::{APART, Bird, Birds, Flock, LEAVES, Moment, SCARED, flown};
use das_entity::{Entity, World, component};
use das_math::{DVec3, Quat, Vec3, exp};
use das_place::{Extent, Spot, up_at};

/// Seconds between two times that the browsers hear that a flock is still afraid.
const AGAIN: f64 = 2.0;
/// A flock is looked for this far from whatever may have hit a bird, beside how wide it circles. Metres.
const LOOSE: f32 = 15.0;
/// Metres from the middle of a bird that still hit it.
const BODY: f32 = 0.16;
/// Seconds after which a new bird takes the place of one that fell, once nobody is within so many metres.
const RETURNS: f64 = 180.0;
const UNSEEN: f64 = 150.0;

component! {
    /// A flock that was frightened, for everybody alike. It ends by itself.
    pub struct Flushed: nearby {
        flock: u64 = 0,
        /// Seconds of the world, when it took off and when it was last afraid.
        first: f64 = 0.0,
        last: f64 = 0.0,
        /// Seconds that landing takes.
        lands: f32 = 7.0,
        spare: u32 = 0,
    }

    /// A bird that was hit. It falls, and then it lies there. A game that lets people take it sets `taken`: its flock goes
    /// on without it all the same.
    pub struct Downed: nearby {
        bird: u64 = 0,
        /// Seconds of the world.
        since: f64 = 0.0,
        /// Metres a second. Zero once it lies.
        velocity: Vec3 = Vec3::ZERO,
        taken: bool = false,
        lies: bool = false,
        spare: u16 = 0,
    }
}

pub fn register(world: &mut World) {
    world.register::<Flushed>();
    world.register::<Downed>();
}

impl Downed {
    /// For `Wings::pose`: limp, with its wings half open.
    pub fn bird(&self, at: DVec3, turn: Quat) -> Bird {
        Bird { id: self.bird, at, turn, stroke: 0.0, effort: 0.0, folded: 0.45, pecks: 0.3 }
    }
}

/// How frightened a flock is at a moment, from 0 to 1.
pub(crate) fn fright((first, last, lands): (f64, f64, f32), now: f64) -> f32 {
    if now <= first {
        return 0.0;
    }
    let up = ((now - first) as f32 / (lands * LEAVES)).min(1.0);
    let calms = ((now - last - SCARED) as f32 / lands).max(0.0);
    (up - calms).max(0.0)
}

/// The birds of one place at one moment, as the rules see them. Everything is worked out from the seed and from
/// [`Flushed`] and [`Downed`], so they are where every browser shows them.
pub struct Wild<'a> {
    pub place: Entity,
    pub kind: &'a Birds,
    /// Seconds of the world: its tick by the ticks in a second.
    pub now: f64,
    /// See [`asleep`](crate::asleep).
    pub sleep: f32,
    /// As for [`Flocks::show`](crate::Flocks::show).
    pub ground: &'a dyn Fn(DVec3) -> Option<(DVec3, Vec3)>,
}

impl Wild<'_> {
    /// Once in each tick: fallen birds fall, and flocks calm down.
    pub fn live(&self, world: &mut World, people: &[DVec3], seconds: f32) {
        let seconds = if cfg!(fault = "fallen_birds_stay_in_the_air") { 0.0 } else { seconds };
        let calm = world.view::<(&Spot, &Flushed)>().filter(|(_, (spot, flushed))| {
            spot.place == self.place && self.now > flushed.last + SCARED + f64::from(flushed.lands)
        });
        let calm: Vec<Entity> = calm.map(|(flock, _)| flock).collect();
        for flock in calm {
            world.despawn(flock);
        }
        let fallen = world.view::<(&Spot, &Downed)>().filter(|(_, (spot, _))| spot.place == self.place);
        let fallen: Vec<(Entity, Spot, Downed)> =
            fallen.map(|(who, (spot, one))| (who, *spot, *one)).collect();
        for (who, mut spot, mut one) in fallen {
            if one.lies || one.taken {
                let seen = people.iter().any(|at| at.distance(spot.at) < UNSEEN);
                if self.now - one.since > RETURNS && !seen {
                    world.despawn(who);
                }
                continue;
            }
            let up = up_at(world, self.place, spot.at).unwrap_or(Vec3::Y);
            // Feathers hold it back.
            one.velocity = (one.velocity - up * (9.8 * seconds)) * exp(-0.5 * seconds);
            spot.at += (one.velocity * seconds).wide();
            spot.turn = (spot.turn * Quat::around(Vec3::X, 6.0 * seconds)).normalized();
            let ground = (self.ground)(spot.at);
            let lands = ground.filter(|(at, up)| (spot.at - *at).narrow().dot(*up) < 0.06);
            if let Some((at, up)) = lands {
                // On its back.
                let lying = Quat::between(Vec3::Y, up) * Quat::around(Vec3::Y, one.bird as f32 % 6.0);
                (spot.at, spot.turn) = (at + (up * 0.06).wide(), lying * Quat::around(Vec3::Z, 2.7));
                (one.lies, one.velocity) = (true, Vec3::ZERO);
            } else if ground.is_none() && self.now - one.since > 20.0 {
                // It fell where there is no ground, such as into the sea.
                (one.lies, one.taken) = (true, true);
            }
            world.insert(who, spot);
            world.insert(who, one);
        }
    }

    /// Every flock with its middle within so many metres takes off, or stays in the air for longer.
    pub fn startle(&self, world: &mut World, at: DVec3, metres: f32) {
        if !at.is_finite() || !metres.is_finite() || !self.kind.is_sensible() {
            return;
        }
        for flock in self.flocks(at, metres, |away, _| away.length() < metres) {
            let known =
                world.view::<&Flushed>().find(|(_, one)| one.flock == flock.id).map(|(who, one)| (who, *one));
            let Some((who, mut flushed)) = known else {
                let spot = Spot { at: flock.middle, place: self.place, ..Spot::default() };
                let (first, last) = (self.now, self.now);
                let flushed =
                    Flushed { flock: flock.id, first, last, lands: flock.lands, ..Flushed::default() };
                // Whoever can see them has to know.
                world.spawn((spot, flushed, Extent { radius: self.kind.far }));
                continue;
            };
            if self.now - flushed.last < AGAIN {
                continue;
            }
            if self.now > flushed.last + SCARED {
                // It was on its way down, and turns around where it is.
                let still = fright((flushed.first, flushed.last, flushed.lands), self.now);
                flushed.first = self.now - f64::from(still * flushed.lands * LEAVES);
            }
            flushed.last = self.now;
            world.insert(who, flushed);
        }
    }

    /// The first bird that something meets on its way, such as a stone or a shot. It is `wide` metres across.
    pub fn hit(&self, world: &World, from: DVec3, way: Vec3, wide: f32) -> Option<Bird> {
        if !from.is_finite() || !way.is_finite() || !self.kind.is_sensible() {
            return None;
        }
        let circles = self.kind.wide[1] * 1.35 + LOOSE;
        let near = |away: Vec3, up: Vec3| away.along_plane(up).length() < circles + way.length();
        let down: Vec<u64> = world.view::<&Downed>().map(|(_, one)| one.bird).collect();
        let reach = circles + way.length() + self.kind.high[1] * 2.0;
        let mut first: Option<(f32, Bird)> = None;
        for flock in self.flocks(from, reach, near) {
            for bird in self.birds(world, flock) {
                let to = (bird.at - from).narrow();
                let along = if way.length() > 0.0 { to.dot(way) / way.dot(way) } else { 0.0 }.clamp(0.0, 1.0);
                let misses = (to - way * along).length() > BODY + wide / 2.0;
                if misses || down.contains(&bird.id) || first.is_some_and(|(before, _)| before <= along) {
                    continue;
                }
                first = Some((along, bird));
            }
        }
        first.map(|(_, bird)| bird)
    }

    /// All birds of the flocks with their middle within so many metres.
    pub fn near(&self, world: &World, at: DVec3, metres: f32) -> Vec<Bird> {
        if !at.is_finite() || !metres.is_finite() || !self.kind.is_sensible() {
            return Vec::new();
        }
        let down: Vec<u64> = world.view::<&Downed>().map(|(_, one)| one.bird).collect();
        let flocks = self.flocks(at, metres, |away, _| away.length() < metres);
        let birds = flocks.into_iter().flat_map(|flock| self.birds(world, flock));
        birds.filter(|bird| !down.contains(&bird.id)).collect()
    }

    /// It falls out of its flock, with this speed at first. The entity has a `Spot` and [`Downed`], for a game to add to.
    pub fn fell(&self, world: &mut World, bird: &Bird, velocity: Vec3) -> Entity {
        let spot = Spot { at: bird.at, turn: bird.turn, place: self.place };
        let fallen = Downed { bird: bird.id, since: self.now, velocity, ..Downed::default() };
        world.spawn((spot, fallen, Extent { radius: self.kind.far }))
    }

    fn flocks(&self, at: DVec3, reach: f32, near: impl Fn(Vec3, Vec3) -> bool) -> Vec<Flock> {
        let square = f64::from(self.kind.square);
        // A flock can be this far from the middle of its square.
        let far = f64::from(reach.min(self.kind.square * 3.0)) + square * 0.6;
        let low = (at - DVec3::new(far, far, far)).to_array().map(|v| (v / square).floor() as i32);
        let high = (at + DVec3::new(far, far, far)).to_array().map(|v| (v / square).floor() as i32);
        let mut flocks = Vec::new();
        for x in low[0]..=high[0] {
            for y in low[1]..=high[1] {
                for z in low[2]..=high[2] {
                    let roost = Flock::roost(self.kind, [x, y, z], &self.ground);
                    let roost = roost.filter(|roost| near((roost.middle - at).narrow(), roost.up));
                    flocks.extend(roost.map(|roost| Flock::new(self.kind, roost, &self.ground)));
                }
            }
        }
        flocks
    }

    fn birds(&self, world: &World, mut flock: Flock) -> Vec<Bird> {
        let known = world.view::<&Flushed>().find(|(_, one)| one.flock == flock.id);
        #[cfg(fault = "the_rules_miss_that_birds_fled")]
        let known = known.filter(|_| self.sleep > 2.0);
        if let Some((_, one)) = known {
            let fear = |by: f64| fright((one.first, one.last, one.lands), self.now + by);
            flock.fright = fear(0.0);
            flock.rises = (fear(APART) - fear(-APART)) / (2.0 * APART as f32);
        }
        let now = Moment { now: self.now, sleep: self.sleep };
        flown(&flock, self.kind, now).collect()
    }
}
