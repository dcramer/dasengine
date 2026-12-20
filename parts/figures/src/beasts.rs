//! Animals with four legs. They walk and run on their own feet, graze, look about, and flick their tails.

use crate::{Fallen, GONE, whole};
use das_entity::Entity;
use das_math::{DVec3, Quat, Vec3, sin};
use das_model::Model;
use das_motion::{Feet, Foot, Gait, Pose, Rig, Spring, Sway};
use das_place::Spot;
use std::collections::HashMap;

/// Fore and hind on the right, then on the left, and when each steps. A walk puts one foot after the other, and a hind
/// foot follows the fore foot of its side.
const LEGS: [(&str, &str, f32); 4] =
    [("fore", ".r", 0.25), ("hind", ".r", 0.0), ("fore", ".l", 0.75), ("hind", ".l", 0.5)];

/// The bones of one kind of animal: `body`, `chest`, `neck`, `nape`, `head`, `tail`, and with `.r` and `.l` after them
/// `fore1`, `fore2`, `hind1` and `hind2`. Spots `fore.r`, `hind.r` and so on say where each foot ends.
pub struct Frame {
    /// How it steps. The start fits an animal that is as high as a person at its shoulders.
    pub gait: Gait,
    rig: Rig,
    body: usize,
    chest: usize,
    neck: usize,
    nape: usize,
    head: usize,
    tail: usize,
    legs: [[usize; 2]; 4],
    tips: [Vec3; 4],
    homes: [Foot; 4],
}

/// What an animal does at the moment of a picture.
#[derive(Clone, Copy, Debug, Default)]
pub struct Does {
    pub velocity: Vec3,
    /// Its head is down, to graze or to eat.
    pub grazes: bool,
    /// It goes low, with its head ahead.
    pub stalks: bool,
}

impl Frame {
    /// # Errors
    /// If a bone or a spot is missing. It says which.
    pub fn new(model: &Model) -> Result<Self, String> {
        let bone = |name: &str| {
            model.bone(name).ok_or_else(|| {
                let names: Vec<_> = model.bones.iter().map(|bone| bone.name.as_str()).collect();
                format!("an animal with four legs needs a bone {name}. This model has {}", names.join(", "))
            })
        };
        let (mut legs, mut tips) = ([[0; 2]; 4], [Vec3::ZERO; 4]);
        for (leg, (name, side, _)) in LEGS.into_iter().enumerate() {
            legs[leg] = [bone(&format!("{name}1{side}"))?, bone(&format!("{name}2{side}"))?];
            let spot = model.spot(&format!("{name}{side}"));
            tips[leg] = spot
                .ok_or_else(|| {
                    format!("an animal with four legs needs a spot {name}{side}, where that foot ends")
                })?
                .at;
        }
        let home = |leg: usize| Foot { home: Vec3::new(tips[leg].x, 0.0, tips[leg].z), offset: LEGS[leg].2 };
        Ok(Self {
            gait: Gait {
                stride: [1.35, 4.6],
                quick: 7.0,
                air: [0.32, 0.66],
                lift: [0.10, 0.18],
                narrow: 0.0,
                reach: 0.9,
                loose: 0.22,
            },
            rig: Rig::new(model),
            body: bone("body")?,
            chest: bone("chest")?,
            neck: bone("neck")?,
            nape: bone("nape")?,
            head: bone("head")?,
            tail: bone("tail")?,
            homes: [home(0), home(1), home(2), home(3)],
            legs,
            tips,
        })
    }
}

struct Beast {
    feet: Feet,
    /// How far its head is down in the grass, from 0 to 1.
    grazes: Spring,
    runs: Spring,
    stalks: Spring,
    place: Entity,
    clock: f32,
    away: f32,
    velocity: Vec3,
    /// As it was drawn last, from which it falls.
    pose: Pose,
    fallen: Option<Fallen>,
}

/// Every animal that is drawn.
#[derive(Default)]
pub struct Beasts {
    all: HashMap<Entity, Beast>,
}

impl Beasts {
    /// One picture further with an animal at `spot`. Gives the turn and the shift of every bone. `ground` finds the
    /// first solid point on a line in its place, and which way it faces.
    pub fn show(
        &mut self,
        frame: &Frame,
        who: Entity,
        (spot, does): (&Spot, Does),
        seconds: f32,
        ground: impl Fn(DVec3, DVec3) -> Option<(DVec3, Vec3)>,
    ) -> Vec<(Quat, Vec3)> {
        let seconds = if seconds.is_finite() { seconds.clamp(0.0, 0.1) } else { 0.0 };
        let velocity = whole(does.velocity);
        let new = || Beast {
            feet: Feet::new(&frame.homes, spot.at, spot.turn),
            grazes: Spring::at(0.0),
            runs: Spring::at(0.0),
            stalks: Spring::at(0.0),
            place: spot.place,
            // So that they do not all chew in time.
            clock: (who.slot() % 97) as f32,
            away: 0.0,
            velocity,
            pose: Pose::rest(&frame.rig),
            fallen: None,
        };
        let beast = self.all.entry(who).or_insert_with(new);
        if beast.place != spot.place || beast.away > GONE || beast.fallen.is_some() {
            *beast = new();
        }
        beast.away = 0.0;
        beast.clock += seconds;
        beast.feet.walk(&frame.homes, &frame.gait, spot.at, spot.turn, velocity, true, seconds, ground);
        beast.grazes.follow(f32::from(u8::from(does.grazes)), 0.7, 1.0, seconds);
        beast.stalks.follow(f32::from(u8::from(does.stalks)), 0.9, 1.0, seconds);
        beast.runs.follow((velocity.length() / 8.0).min(1.0), 1.5, 1.0, seconds);
        beast.velocity = velocity;
        beast.pose = beast.pose(frame, spot);
        beast.pose.bones(&frame.rig).collect()
    }

    /// One picture further with an animal that is dead. It falls from the step it was in and lies where it comes to rest.
    /// One that nobody saw alive [`lies`](Frame::lies) there. `gravity` is the pull in its place.
    pub fn fall(
        &mut self,
        frame: &Frame,
        who: Entity,
        (spot, gravity): (&Spot, Vec3),
        seconds: f32,
        ground: impl Fn(DVec3, DVec3) -> Option<(DVec3, Vec3)>,
    ) -> Vec<(Quat, Vec3)> {
        let seconds = if seconds.is_finite() { seconds.clamp(0.0, 0.1) } else { 0.0 };
        let known = self.all.get_mut(&who);
        let Some(beast) = known.filter(|beast| beast.place == spot.place && beast.away <= GONE) else {
            self.all.remove(&who);
            return frame.lies();
        };
        beast.away = 0.0;
        let fallen = beast.fallen.get_or_insert_with(|| {
            // To the side, or it would sink down onto its feet.
            let side = if who.slot().is_multiple_of(2) { 1.0 } else { -1.0 };
            let wide = frame.tips[0].x.abs();
            Fallen::new(&frame.rig, &beast.pose, *spot, beast.velocity, Vec3::ZERO)
                .tipped(side * 3.2)
                .thick(frame.body, wide * 1.5)
                .thick(frame.chest, wide * 1.5)
        });
        fallen.advance(gravity, seconds, ground);
        fallen.bones(&frame.rig)
    }

    /// Where a hoof came down in this picture, for the sound of it. Asking again gives nothing.
    pub fn steps(&mut self, who: Entity) -> Vec<DVec3> {
        let Some(beast) = self.all.get_mut(&who) else { return Vec::new() };
        let landed = beast.feet.landed().map(|foot| beast.feet.at(foot)).collect();
        beast.feet.hush();
        landed
    }

    /// Forgets those that have not been drawn for a while. Call it once in every picture.
    pub fn forget(&mut self, seconds: f32) {
        self.all.retain(|_, beast| {
            beast.away += seconds.max(0.0);
            beast.away < 5.0
        });
    }
}

impl Frame {
    /// The bones of one that lies on its side and does not move.
    pub fn lies(&self) -> Vec<(Quat, Vec3)> {
        let rig = &self.rig;
        let mut pose = Pose::rest(rig);
        // Half as thick as its legs are apart, so that it rests on the ground.
        let thick = self.tips[0].x.abs() * 1.5;
        pose.shift(rig, self.body, Vec3::Y * (thick - rig.rest[self.body].y));
        pose.turn(rig, self.body, Quat::around(Vec3::Z, 1.5));
        pose.turn(rig, self.neck, Quat::around(Vec3::X, 0.35) * Quat::around(Vec3::Z, 0.22));
        pose.turn(rig, self.tail, Quat::around(Vec3::X, 0.3));
        for (leg, [upper, lower]) in self.legs.into_iter().enumerate() {
            let fore = LEGS[leg].0 == "fore";
            // Those above hang down a little.
            let hangs = if self.tips[leg].x > 0.0 { -0.30 } else { 0.05 };
            let bends = if fore { 0.35 } else { -0.30 };
            pose.turn(rig, upper, Quat::around(Vec3::Z, hangs) * Quat::around(Vec3::X, bends));
            pose.turn(rig, lower, Quat::around(Vec3::X, -bends * 1.6));
        }
        pose.bones(rig).collect()
    }
}

impl Beast {
    fn pose(&self, frame: &Frame, spot: &Spot) -> Pose {
        let (rig, time) = (&frame.rig, self.clock);
        let (grazes, runs) = (self.grazes.value.clamp(0.0, 1.0), self.runs.value);
        let mut pose = Pose::rest(rig);
        let stalks = self.stalks.value.clamp(0.0, 1.0);
        let Sway { rise, aside, .. } = self.feet.sway();
        // In a run the back bends and stretches with every step.
        let bends = sin(self.feet.phase * std::f32::consts::TAU) * runs;
        let low = stalks * 0.24 * rig.rest[frame.body].y;
        pose.shift(rig, frame.body, Vec3::new(aside * 0.015, rise * (0.015 + runs * 0.02) - low, 0.0));
        pose.turn(rig, frame.body, Quat::around(Vec3::X, bends * 0.10));
        pose.turn(rig, frame.chest, Quat::around(Vec3::X, -bends * 0.14 - grazes * 0.10));
        pose.shift(rig, frame.body, Vec3::Y * -self.dips(frame, &pose, spot));
        // Down to the grass, and forward when it runs. It looks about now and then.
        let looks =
            sin(time * 0.37) * sin(time * 0.9) * 0.35 * (1.0 - grazes) * (1.0 - runs) * (1.0 - stalks);
        let chews = sin(time * 5.0) * 0.03 * grazes;
        let down = grazes * 1.62 + runs * 0.30 + stalks * 0.35 + rise * 0.03;
        pose.turn(rig, frame.neck, Quat::around(Vec3::Y, looks) * Quat::around(Vec3::X, -down));
        pose.turn(rig, frame.nape, Quat::around(Vec3::X, -grazes * 0.80));
        let nods = grazes * 0.60 + runs * 0.22 + stalks * 0.30 + chews;
        pose.turn(rig, frame.head, Quat::around(Vec3::Y, looks * 0.7) * Quat::around(Vec3::X, nods));
        let flicks = sin(time * 7.0) * (sin(time * 0.6) - 0.6).max(0.0) * 1.5;
        pose.turn(rig, frame.tail, Quat::around(Vec3::X, runs * 0.9) * Quat::around(Vec3::Z, flicks));
        for (leg, bones) in frame.legs.into_iter().enumerate() {
            // Knees bend ahead in front and back behind.
            let bend = if LEGS[leg].0 == "fore" { -Vec3::Z } else { Vec3::Z };
            pose.reach(rig, bones, frame.tips[leg], self.stands(frame, spot, leg), bend);
        }
        pose
    }

    /// Where a foot is, seen from the animal.
    fn stands(&self, _frame: &Frame, spot: &Spot, leg: usize) -> Vec3 {
        #[cfg(fault = "hooves_glide_along")]
        return _frame.homes[leg].home;
        #[cfg(not(fault = "hooves_glide_along"))]
        spot.turn.inverse().turn((self.feet.at(leg) - spot.at).narrow())
    }

    /// How far the body must come down so that every foot that stands can stay where it is.
    fn dips(&self, frame: &Frame, pose: &Pose, spot: &Spot) -> f32 {
        let rest = &frame.rig.rest;
        let short = |leg: usize| {
            let [upper, lower] = frame.legs[leg];
            let long = (rest[upper].distance(rest[lower]) + rest[lower].distance(frame.tips[leg])) * 0.99;
            let way = self.stands(frame, spot, leg) - pose.at[upper];
            let reaches = (long * long - way.x * way.x - way.z * way.z).max(0.0).sqrt();
            (-way.y - reaches) * (1.0 - self.feet.lifted(leg))
        };
        (0..4).map(short).fold(0.0, f32::max).min(0.28)
    }
}
