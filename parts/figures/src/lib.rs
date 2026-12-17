//! Bodies of people and of [animals with four legs](Beasts), for the picture alone. The server knows where somebody is and where they look, and this makes a body
//! of that: feet that stay where they stand, hips that go up and down, arms that swing, a head that looks.
//!
//! It fits every model with two legs that has these bones: `hips`, `spine`, `chest`, `neck`, `head`, and with `.r` and
//! `.l` after them `arm`, `fore`, `hand`, `leg`, `shin`, `foot`. A spot `palm.r` and one `palm.l` say where hands take
//! hold. In a model text, `both bone arm in chest at …` makes both sides at once.
//!
//! ```text
//! let build = Build::new(&loaded.model)?;                       // once
//! let bones = figures.show(&build, who, &now, seconds, ground); // for everyone in every picture
//! figures.forget(seconds);                                      // once in every picture, after that
//! ```

mod beasts;

pub use beasts::{Beasts, Does, Frame};
use das_entity::Entity;
use das_math::{DVec3, Quat, Vec3, exp, sin};
use das_model::Model;
use das_motion::{Feet, Foot, Gait, Hips, Pose, Rig, Spring, Spring3};
use das_movement::Walker;
use das_place::Spot;
use std::collections::HashMap;

/// How people walk.
const GAIT: Gait =
    Gait { stride: [1.3, 2.7], quick: 5.6, air: [0.4, 0.6], lift: 0.13, reach: 0.8, loose: 0.12 };
/// From an ankle over the ground to where a foot bends at the toes.
const TOES: Vec3 = Vec3::new(0.0, 0.0, -0.13);
/// Seconds after which somebody who was not drawn starts anew.
const GONE: f32 = 1.0;
const SIDES: [(&str, f32); 2] = [(".r", 1.0), (".l", -1.0)];

/// The bones of one kind of body.
pub struct Build {
    rig: Rig,
    hips: usize,
    spine: usize,
    chest: usize,
    neck: usize,
    head: usize,
    /// Upper, lower and end, on the right and on the left.
    arms: [[usize; 3]; 2],
    legs: [[usize; 3]; 2],
    palms: [Vec3; 2],
    homes: [Foot; 2],
}

impl Build {
    /// # Errors
    /// If a bone or a spot is missing. It says which.
    pub fn new(model: &Model) -> Result<Self, String> {
        let bone = |name: &str| {
            model.bone(name).ok_or_else(|| {
                let names: Vec<_> = model.bones.iter().map(|bone| bone.name.as_str()).collect();
                format!("a body needs a bone {name}. This model has {}", names.join(", "))
            })
        };
        let limb = |names: [&str; 3], side: &str| -> Result<[usize; 3], String> {
            let [a, b, c] = names.map(|name| bone(&format!("{name}{side}")));
            Ok([a?, b?, c?])
        };
        let palm = |side: &str| {
            let spot = model.spot(&format!("palm{side}"));
            spot.map(|spot| spot.at)
                .ok_or_else(|| format!("a body needs a spot palm{side}, where its hand takes hold"))
        };
        let rig = Rig::new(model);
        let legs = [limb(["leg", "shin", "foot"], ".r")?, limb(["leg", "shin", "foot"], ".l")?];
        let home = |leg: usize| {
            let at = rig.rest[legs[leg][2]];
            Foot { home: Vec3::new(at.x, 0.0, at.z), offset: leg as f32 * 0.5 }
        };
        Ok(Self {
            hips: bone("hips")?,
            spine: bone("spine")?,
            chest: bone("chest")?,
            neck: bone("neck")?,
            head: bone("head")?,
            arms: [limb(["arm", "fore", "hand"], ".r")?, limb(["arm", "fore", "hand"], ".l")?],
            palms: [palm(".r")?, palm(".l")?],
            homes: [home(0), home(1)],
            legs,
            rig,
        })
    }
}

/// What somebody does with their body, next to walking.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Act {
    #[default]
    Free,
    /// Both hands are busy with something ahead, so many metres over their feet.
    Works { high: f32 },
    /// Sits astride something. What it sits on is so many metres over their feet, and so wide.
    Rides { high: f32, wide: f32 },
}

/// Somebody at this moment, as the world says.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    /// Where the feet are, in their place.
    pub spot: Spot,
    pub walker: Walker,
    pub act: Act,
}

struct Figure {
    feet: Feet,
    hips: Hips,
    place: Entity,
    turn: Quat,
    velocity: Vec3,
    lean: Spring3,
    low: Spring,
    pitch: Spring,
    /// How much of what the hands do is work, and how much of the body sits.
    works: Spring,
    rides: Spring,
    floats: Spring,
    /// What it last worked at and sat on, for the way out of it.
    high: f32,
    seat: [f32; 2],
    clock: f32,
    away: f32,
}

/// Everyone that is drawn.
#[derive(Default)]
pub struct Figures {
    all: HashMap<Entity, Figure>,
}

impl Figures {
    /// One picture further with somebody. Gives the turn and the shift of every bone, for a body at their spot with
    /// [`turn`](Self::turn). `ground` finds the first solid point on a line in their place, and which way it faces.
    pub fn show(
        &mut self,
        build: &Build,
        who: Entity,
        now: &Now,
        seconds: f32,
        ground: impl Fn(DVec3, DVec3) -> Option<(DVec3, Vec3)>,
    ) -> Vec<(Quat, Vec3)> {
        let seconds = if seconds.is_finite() { seconds.clamp(0.0, 0.1) } else { 0.0 };
        let new = || Figure::new(build, who, now);
        let figure = self.all.entry(who).or_insert_with(new);
        if figure.place != now.spot.place || figure.away > GONE {
            *figure = new();
        }
        figure.advance(build, now, seconds, ground);
        figure.pose(build, now).bones(&build.rig).collect()
    }

    /// Which way the body faces. That is a little later than where somebody looks.
    pub fn turn(&self, who: Entity) -> Option<Quat> {
        self.all.get(&who).map(|figure| figure.turn)
    }

    /// Where a foot came down in this picture, for the sound of steps. Asking again gives nothing.
    pub fn steps(&mut self, who: Entity) -> Vec<DVec3> {
        let Some(figure) = self.all.get_mut(&who) else { return Vec::new() };
        let landed = figure.feet.landed().map(|foot| figure.feet.at(foot)).collect();
        figure.feet.hush();
        landed
    }

    /// Forgets those who have not been drawn for a while.
    pub fn forget(&mut self, seconds: f32) {
        self.all.retain(|_, figure| {
            figure.away += seconds.max(0.0);
            figure.away < 5.0
        });
    }
}

impl Figure {
    fn new(build: &Build, who: Entity, now: &Now) -> Self {
        Self {
            feet: Feet::new(&build.homes, now.spot.at, now.spot.turn),
            hips: Hips::default(),
            place: now.spot.place,
            turn: now.spot.turn,
            velocity: whole(now.walker.velocity),
            lean: Spring3::default(),
            low: Spring::at(now.walker.crouch),
            pitch: Spring::at(now.walker.pitch),
            works: Spring::default(),
            rides: Spring::default(),
            floats: Spring::default(),
            high: 1.0,
            seat: [0.8, 0.5],
            // So that people who stand together do not breathe in time.
            clock: (who.slot() % 97) as f32,
            away: 0.0,
        }
    }

    fn advance(
        &mut self,
        build: &Build,
        now: &Now,
        seconds: f32,
        ground: impl Fn(DVec3, DVec3) -> Option<(DVec3, Vec3)>,
    ) {
        self.away = 0.0;
        self.clock += seconds;
        self.turn = self.turn.blend(now.spot.turn, 1.0 - exp(-seconds * 16.0)).normalized();
        let velocity = whole(now.walker.velocity);
        let change = self.turn.inverse().turn(velocity - self.velocity);
        self.velocity = velocity;
        let on_ground = now.walker.surface != Vec3::ZERO || now.walker.air_time < 0.08;
        if on_ground {
            self.hips.follow(self.turn.inverse().turn(velocity), seconds);
        }
        let (gait, turn) = (self.hips.gait(&GAIT), self.turn * self.hips.turn());
        self.feet.walk(&build.homes, &gait, now.spot.at, turn, velocity, on_ground, seconds, ground);
        self.lean.speed += Vec3::new(change.x, change.y.clamp(-6.0, 6.0), change.z) * 0.16;
        self.lean.follow(Vec3::ZERO, 1.5, 0.75, seconds);
        self.low.follow(now.walker.crouch, 3.0, 0.95, seconds);
        self.pitch.follow(now.walker.pitch, 3.5, 1.0, seconds);
        let (mut works, mut rides) = (0.0, 0.0);
        match now.act {
            Act::Free => {}
            Act::Works { high } => (works, self.high) = (1.0, high),
            Act::Rides { high, wide } => (rides, self.seat) = (1.0, [high, wide]),
        }
        self.works.follow(works, 1.2, 1.0, seconds);
        self.rides.follow(rides, 2.0, 1.0, seconds);
        let floats = if on_ground || rides > 0.0 { 0.0 } else { 1.0 };
        self.floats.follow(floats, 1.0, 1.0, seconds);
    }

    fn pose(&self, build: &Build, now: &Now) -> Pose {
        let rig = &build.rig;
        let mut pose = Pose::rest(rig);
        let (rise, aside) = self.feet.sway();
        let pace = (self.velocity.length() / 6.0).min(1.0) * self.feet.going;
        let (crouch, lean) = (self.low.value, self.lean.value);
        let part = |spring: &Spring| spring.value.clamp(0.0, 1.0);
        let (works, rides, floats) =
            (part(&self.works) * (1.0 - self.feet.going), part(&self.rides), part(&self.floats));
        let breath = sin(self.clock * 1.7);
        // Weight goes from one leg to the other now and then.
        let shifts = sin(self.clock * 0.31) * (1.0 - self.feet.going) * (1.0 - rides) * (1.0 - floats);

        let down = crouch * 0.40 + pace * 0.045 + (lean.y * -0.12).clamp(-0.05, 0.28) + 0.012;
        let turned = self.hips.turn();
        let stands = turned.turn(Vec3::X * (aside * 0.025))
            + Vec3::new(
                lean.x * 0.03 + shifts * 0.022,
                rise * 0.022 - down,
                (lean.z * 0.03).clamp(-0.1, 0.1) + crouch * 0.10,
            );
        let sits = Vec3::new(0.0, self.seat[0] + 0.12 - rig.rest[build.hips].y, 0.0);
        pose.shift(rig, build.hips, stands.blend(sits, rides));
        let swing = aside * 0.13 * pace;
        // Along the axes of the hips.
        let lean = turned.inverse().turn(lean);
        let tilt = -(pace * 0.09 * self.hips.ahead() + crouch * 0.22 + works * 0.05 + floats * 0.12)
            + (lean.z * 0.10).clamp(-0.3, 0.3);
        let roll = (-lean.x * 0.08).clamp(-0.25, 0.25) + shifts * 0.02;
        pose.turn(
            rig,
            build.hips,
            turned.blend(Quat::NONE, rides)
                * Quat::around(Vec3::Y, swing)
                * Quat::around(Vec3::X, tilt * 0.6)
                * Quat::around(Vec3::Z, roll),
        );
        let dips = self.dips(build, &pose, now) * (1.0 - rides) * (1.0 - floats);
        pose.shift(rig, build.hips, Vec3::Y * -dips);
        let pitch = self.pitch.value.clamp(-1.4, 1.4);
        let back = self.hips.back(0.5).blend(Quat::NONE, rides);
        pose.turn(rig, build.spine, back * Quat::around(Vec3::X, pitch * 0.18 + tilt * 0.2));
        pose.turn(
            rig,
            build.chest,
            back * Quat::around(Vec3::Y, -swing * 1.9)
                * Quat::around(Vec3::X, pitch * 0.14 - tilt * 0.3 + breath * 0.006),
        );
        pose.turn(rig, build.neck, Quat::around(Vec3::X, pitch * 0.2));
        pose.face(rig, build.head, Quat::around(Vec3::X, pitch * 0.9), 1.1);
        for (leg, (_, side)) in SIDES.into_iter().enumerate() {
            self.stand(build, &mut pose, now, (leg, side), rides);
        }
        for (arm, (_, side)) in SIDES.into_iter().enumerate() {
            let [upper, lower, _] = build.arms[arm];
            let palm = build.palms[arm];
            let shoulder = pose.at[upper];
            let from = |out: f32, down: f32, ahead: f32| shoulder + Vec3::new(side * out, -down, -ahead);
            // Arms go with the other leg, and bend more the faster one goes.
            let goes = aside * side * (0.08 + 0.42 * pace) * self.feet.going;
            let hangs = from(0.10 + breath * 0.004, 0.56 - pace * 0.18, 0.05 + pace * 0.12 - goes);
            let drifts = from(0.30 + breath * 0.03, 0.34, 0.26);
            // Short moves, one hand after the other.
            let beat = self.clock * 2.6 + side;
            let busy = Vec3::new(
                side * (0.15 + sin(beat * 0.6) * 0.05),
                self.high + 0.06 + sin(beat).max(0.0) * 0.07,
                -0.46 + sin(beat * 0.8) * 0.06,
            );
            let reins = Vec3::new(side * 0.12, self.seat[0] + 0.32, -0.42);
            let goal = hangs.blend(drifts, floats).blend(busy, works).blend(reins, rides);
            pose.reach(rig, [upper, lower], palm, goal, Vec3::new(side * 0.55, -0.35, 1.0));
        }
        pose
    }

    /// Where the ankle of a leg should be, and how its foot turns. A foot that is left behind rolls over its toes.
    fn ankle(&self, build: &Build, now: &Now, leg: usize) -> (Vec3, Quat) {
        let rest = build.rig.rest[build.legs[leg][2]];
        // Along the axes of the hips, and at the end along those of the body.
        let hips = self.hips.turn();
        let axes = (self.turn * hips).inverse();
        let own = |at: DVec3| axes.turn((at - now.spot.at).narrow());
        let up = axes.turn(self.feet.up(leg)).direction_or(Vec3::Y);
        let at = own(self.feet.at(leg));
        let rolls = ((at.z - rest.z - 0.12) * 1.9).clamp(0.0, 0.75) * self.feet.going;
        let turn = Quat::between(Vec3::Y, up) * Quat::around(Vec3::X, -rolls);
        #[cfg(fault = "feet_hang_in_the_air")]
        let at = at + Vec3::Y * 0.05;
        let toes = Quat::between(Vec3::Y, up).turn(TOES);
        (hips.turn(at + toes + turn.turn(Vec3::Y * rest.y - TOES)), hips * turn)
    }

    /// How far the hips must come down so that every foot that stands can stay where it is.
    fn dips(&self, build: &Build, pose: &Pose, now: &Now) -> f32 {
        let rest = &build.rig.rest;
        let short = |leg: usize| {
            let [upper, lower, foot] = build.legs[leg];
            let long = (rest[upper].distance(rest[lower]) + rest[lower].distance(rest[foot])) * 0.995;
            let way = self.ankle(build, now, leg).0 - pose.at[upper];
            let flat = way.x * way.x + way.z * way.z;
            let reaches = (long * long - flat).max(0.0).sqrt();
            (-way.y - reaches) * (1.0 - self.feet.lifted(leg))
        };
        short(0).max(short(1)).clamp(0.0, 0.25)
    }

    /// Bends a leg so that its foot is where it stands.
    fn stand(&self, build: &Build, pose: &mut Pose, now: &Now, (leg, side): (usize, f32), rides: f32) {
        let rig = &build.rig;
        let [upper, lower, foot] = build.legs[leg];
        let (stands, turn) = self.ankle(build, now, leg);
        let hangs = Vec3::new(side * (self.seat[1] * 0.5 + 0.10), self.seat[0] - 0.62, -0.10);
        let goal = stands.blend(hangs, rides);
        let knee = Vec3::new(side * (0.15 + rides * 0.5), 0.0, -1.0);
        let knee = self.hips.turn().blend(Quat::NONE, rides).turn(knee);
        pose.reach(rig, [upper, lower], rig.rest[foot], goal, knee);
        pose.face(rig, foot, turn.blend(Quat::NONE, rides), 1.4);
    }
}

/// A speed that a body can show.
fn whole(velocity: Vec3) -> Vec3 {
    if velocity.length().is_finite() { velocity.shortened_to(60.0) } else { Vec3::ZERO }
}
