//! The animals of Moss: how they walk, graze and run.

use das_client::{Loaded, Models, Session};
use das_entity::Entity;
use das_herds::{Animal, mood};
use das_math::{DVec3, Quat, Vec3, sin};
use das_motion::{Feet, Foot, Gait, Pose, Rig, Spring};
use das_movement::Walker;
use das_place::Spot;
use das_render::{Body, Scene, bone};
use farreach_shared::Farreach;
use std::collections::HashMap;

/// Fore and hind on the right, then on the left: the bones of the leg, its tip, and when it steps. A walk puts one foot
/// after the other, and a hind foot follows the fore foot of its side.
const LEGS: [([&str; 2], &str, f32); 4] = [
    (["fore1.r", "fore2.r"], "fore.r", 0.25),
    (["hind1.r", "hind2.r"], "hind.r", 0.0),
    (["fore1.l", "fore2.l"], "fore.l", 0.75),
    (["hind1.l", "hind2.l"], "hind.l", 0.5),
];
const GAIT: Gait =
    Gait { stride: [1.35, 4.6], quick: 7.0, air: [0.32, 0.66], lift: 0.16, reach: 0.9, loose: 0.22 };
/// Further away than this it is a dot.
const FAR: f32 = 380.0;

struct One {
    feet: Feet,
    /// How far its head is down in the grass, from 0 to 1.
    grazes: Spring,
    runs: Spring,
    place: Entity,
    /// When it was last drawn.
    seen: f64,
    /// So that they do not all chew in time.
    own: f32,
}

pub struct Animals {
    loaded: Loaded,
    rig: Rig,
    homes: Vec<Foot>,
    all: HashMap<Entity, One>,
    before: f64,
}

impl Animals {
    pub fn load(models: &mut Models) -> Result<Self, String> {
        let loaded = models
            .add(include_str!("../models/grazer.model"))
            .map_err(|problem| format!("models/grazer.model: {problem}"))?;
        let rig = Rig::new(&loaded.model);
        let home = |(_, tip, offset): &([&str; 2], &str, f32)| {
            let at =
                loaded.model.spot(tip).ok_or_else(|| format!("models/grazer.model has no spot {tip}"))?.at;
            Ok(Foot { home: Vec3::new(at.x, 0.0, at.z), offset: *offset })
        };
        let homes = LEGS.iter().map(home).collect::<Result<Vec<_>, String>>()?;
        Ok(Self { loaded, rig, homes, all: HashMap::new(), before: 0.0 })
    }

    fn bone(&self, name: &str) -> usize {
        self.loaded.model.bone(name).unwrap_or(0)
    }

    /// `ground` finds the surface of a place between two points.
    pub fn show(
        &mut self,
        session: &Session<Farreach>,
        eye: &Spot,
        now: f64,
        ground: &dyn Fn(Entity, DVec3, DVec3) -> Option<(DVec3, Vec3)>,
        scene: &mut Scene,
    ) {
        let seconds = ((now - self.before) as f32).clamp(0.0, 0.1);
        self.before = now;
        let near = session.seen::<Animal>(eye, now).filter(|(.., at, _)| at.length() < FAR);
        let near: Vec<(Entity, Animal, Vec3, Quat)> =
            near.map(|(who, a, at, turn)| (who, *a, at, turn)).collect();
        for (who, animal, at, turn) in near {
            // The feet live in the place of the animal, which may turn under the eye.
            let Some(spot) = session.shown(who, now) else { continue };
            let velocity = session.world.get_or_default::<Walker>(who).velocity;
            let new = || One {
                feet: Feet::new(&self.homes, spot.at, spot.turn),
                grazes: Spring::at(0.0),
                runs: Spring::at(0.0),
                place: spot.place,
                seen: now,
                own: (who.slot() % 97) as f32,
            };
            let one = self.all.entry(who).or_insert_with(new);
            if one.place != spot.place || now - one.seen > 1.0 {
                *one = new();
            }
            one.seen = now;
            let place = spot.place;
            let down = |from: DVec3, to: DVec3| ground(place, from, to);
            one.feet.walk(&self.homes, &GAIT, spot.at, spot.turn, velocity, true, seconds, down);
            one.grazes.follow(if animal.mood == mood::GRAZE { 1.0 } else { 0.0 }, 0.7, 1.0, seconds);
            one.runs.follow((velocity.length() / 8.0).min(1.0), 1.5, 1.0, seconds);
            let (grazes, runs) = (one.grazes.value.clamp(0.0, 1.0), one.runs.value);
            let pose = self.pose(&spot, &self.all[&who], grazes, runs, now as f32);
            let first = scene.bones.len() as u32;
            scene.bones.extend(pose.bones(&self.rig).map(|(turn, shift)| bone(turn, shift)));
            scene.bodies.push(Body {
                id: who.to_bits(),
                mesh: if at.length() > 26.0 { self.loaded.far } else { self.loaded.mesh },
                at,
                turn,
                bones: first..scene.bones.len() as u32,
                ..Body::default()
            });
        }
        self.all.retain(|_, one| now - one.seen < 5.0);
    }

    fn pose(&self, spot: &Spot, one: &One, grazes: f32, runs: f32, now: f32) -> Pose {
        let rig = &self.rig;
        let mut pose = Pose::rest(rig);
        let (rise, aside) = one.feet.sway();
        let time = now + one.own;
        // In a run the back bends and stretches with every step.
        let bends = sin(one.feet.phase * std::f32::consts::TAU) * runs;
        pose.shift(rig, self.bone("body"), Vec3::new(aside * 0.015, rise * (0.015 + runs * 0.05), 0.0));
        pose.turn(rig, self.bone("body"), Quat::around(Vec3::X, bends * 0.10));
        pose.turn(rig, self.bone("chest"), Quat::around(Vec3::X, -bends * 0.14));
        // Down to the grass, and forward when it runs. It looks about now and then.
        let looks = sin(time * 0.37) * sin(time * 0.9) * 0.35 * (1.0 - grazes) * (1.0 - runs);
        let chews = sin(time * 5.0) * 0.03 * grazes;
        let down = grazes * 0.92 + runs * 0.30;
        pose.turn(
            rig,
            self.bone("neck"),
            Quat::around(Vec3::Y, looks) * Quat::around(Vec3::X, -down - rise * 0.03),
        );
        pose.turn(rig, self.bone("nape"), Quat::around(Vec3::X, -grazes * 0.75));
        pose.turn(
            rig,
            self.bone("head"),
            Quat::around(Vec3::Y, looks * 0.7) * Quat::around(Vec3::X, grazes * 0.55 + runs * 0.22 + chews),
        );
        let flicks = sin(time * 7.0) * (sin(time * 0.6) - 0.6).max(0.0) * 1.5;
        pose.turn(rig, self.bone("tail"), Quat::around(Vec3::X, runs * 0.9) * Quat::around(Vec3::Z, flicks));
        for (index, (bones, tip, _)) in LEGS.iter().enumerate() {
            let tip = self.loaded.model.spot(tip).map_or(Vec3::ZERO, |spot| spot.at);
            let goal = spot.turn.inverse().turn((one.feet.at(index) - spot.at).narrow());
            // Knees bend ahead in front and back behind.
            let bend = if index % 2 == 0 { -Vec3::Z } else { Vec3::Z };
            pose.reach(rig, bones.map(|name| self.bone(name)), tip, goal, bend);
        }
        pose
    }
}
