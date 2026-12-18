//! What the browser of somebody who watches makes of the text.

use crate::{Acting, Aim, Line, Scene, Scenes, Stage, watched_by};
use das_entity::{Entity, World};
use das_math::{Quat, Vec3, exp, sin};
use das_place::Spot;

/// How high eyes are, in metres.
const EYES: Vec3 = Vec3::new(0.0, 1.6, 0.0);

/// The picture at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Shot<'a> {
    pub spot: Spot,
    /// From top to bottom, in radians.
    pub view: f32,
    /// How black it is, from 0 to 1.
    pub dark: f32,
    /// Who says something, and what.
    pub says: Option<(&'a str, &'a Line)>,
    pub can_skip: bool,
}

/// What an actor does at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part<'a> {
    /// The word after `does`, or nothing.
    pub does: &'a str,
    pub says: Option<&'a Line>,
}

/// Seconds since a scene began.
fn since(stage: &Stage, time: f64, tick: f32) -> f32 {
    (time - f64::from(stage.began) * f64::from(tick)).max(0.0) as f32
}

/// What `player` sees of the scene that they watch. `time` comes from `Session::time`, and `tick` is how many seconds a
/// tick has.
pub fn shot<'a>(world: &World, scenes: &'a Scenes, player: Entity, time: f64, tick: f32) -> Option<Shot<'a>> {
    let stage = watched_by(world, player)?;
    let (now, spot) = (world.get::<Stage>(stage)?, world.get::<Spot>(stage)?);
    let scene = scenes.number(now.scene)?;
    let time = since(now, time, tick).min(scene.seconds);
    let (at, to, view) = scene.look(time);
    let turn = Quat::facing((to - at).direction_or(-Vec3::Z), Vec3::Y) * scene.shaken(time);
    let says = scene.actors.iter().find_map(|actor| Some((actor.name.as_str(), actor.says(time)?)));
    Some(Shot {
        spot: Spot {
            at: spot.at + spot.turn.turn(at).wide(),
            turn: (spot.turn * turn).normalized(),
            place: spot.place,
        },
        view: view.to_radians(),
        dark: scene.dark(time),
        says,
        can_skip: !scene.whole,
    })
}

/// What somebody does in a scene. `None` if they are in none.
pub fn acting<'a>(world: &World, scenes: &'a Scenes, who: Entity, time: f64, tick: f32) -> Option<Part<'a>> {
    let acting = world.get::<Acting>(who)?;
    let stage = world.get::<Stage>(acting.stage)?;
    let actor = scenes.number(stage.scene)?.actors.get(acting.actor as usize)?;
    let time = since(stage, time, tick);
    Some(Part { does: actor.does(time), says: actor.says(time) })
}

/// Says when a sound of a scene begins. Keep one in the view.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sounds {
    /// The scene, and up to when its sounds have been given.
    last: Option<(Entity, f32)>,
}

impl Sounds {
    /// The sounds that begin in this picture: the name, how loud, and where.
    pub fn step<'a>(
        &mut self,
        world: &World,
        scenes: &'a Scenes,
        player: Entity,
        time: f64,
        tick: f32,
    ) -> Vec<(&'a str, f32, Option<Spot>)> {
        let found = watched_by(world, player).and_then(|stage| {
            let (now, spot) = (world.get::<Stage>(stage)?, world.get::<Spot>(stage)?);
            Some((stage, since(now, time, tick), scenes.number(now.scene)?, *spot))
        });
        let Some((stage, now, scene, spot)) = found else {
            self.last = None;
            return Vec::new();
        };
        // Whoever comes in late does not hear all of it at once.
        let from = self.last.filter(|(last, _)| *last == stage).map_or(now - 0.5, |(_, until)| until);
        self.last = Some((stage, now.max(from)));
        let new = scene.sounds.iter().filter(|sound| sound.time > from && sound.time <= now);
        new.map(|sound| {
            let at = sound.at.map(|at| Spot { at: spot.at + spot.turn.turn(at).wide(), ..spot });
            (sound.name.as_str(), sound.loud, at)
        })
        .collect()
    }
}

impl Scene {
    /// Where the camera is at some time, what it looks at, and how much it sees, in degrees.
    pub fn look(&self, time: f32) -> (Vec3, Vec3, f32) {
        let aim = |to: Aim| match to {
            Aim::Point(at) => at,
            Aim::Actor(actor) => self.actors.get(actor).map_or(Vec3::ZERO, |actor| actor.spot(time).0 + EYES),
        };
        let all = &self.cameras;
        let Some(i) = all.iter().rposition(|camera| camera.time <= time).or((!all.is_empty()).then_some(0))
        else {
            return (Vec3::ZERO, -Vec3::Z, 50.0);
        };
        let here = &all[i];
        let Some(next) = all.get(i + 1).filter(|next| !next.cut) else {
            return (here.at, aim(here.to), here.view);
        };
        let whole = next.time - here.time;
        let part = ((time - here.time) / whole).clamp(0.0, 1.0);
        // A curve through all of them that never changes its speed at once. Where a glide begins and ends it stands still.
        let speed = |i: usize, value: &dyn Fn(usize) -> Vec3| {
            let (before, after) = (i.checked_sub(1).filter(|_| !all[i].cut), Some(i + 1));
            match (before, after.filter(|i| all.get(*i).is_some_and(|next| !next.cut))) {
                (Some(a), Some(b)) => (value(b) - value(a)) / (all[b].time - all[a].time),
                _ => Vec3::ZERO,
            }
        };
        #[cfg(fault = "cameras_stop_at_every_point")]
        let speed = |i: usize, value: &dyn Fn(usize) -> Vec3| speed(i, value) * 0.0;
        let glide = |value: &dyn Fn(usize) -> Vec3| {
            let (a, b) = (value(i), value(i + 1));
            let (leave, arrive) = (speed(i, value) * whole, speed(i + 1, value) * whole);
            let (s, s2, s3) = (part, part * part, part * part * part);
            a * (2.0 * s3 - 3.0 * s2 + 1.0)
                + leave * (s3 - 2.0 * s2 + s)
                + b * (3.0 * s2 - 2.0 * s3)
                + arrive * (s3 - s2)
        };
        let view = glide(&|i| Vec3::X * all[i].view).x.clamp(1.0, 150.0);
        (glide(&|i| all[i].at), glide(&|i| aim(all[i].to)), view)
    }

    fn dark(&self, time: f32) -> f32 {
        let Some(i) = self.darks.iter().rposition(|(when, _)| *when <= time) else {
            // Before the first one nothing is dark, unless it begins with it.
            return 0.0;
        };
        let (from, dark) = self.darks[i];
        let Some((until, next)) = self.darks.get(i + 1) else { return dark };
        dark + (next - dark) * ((time - from) / (until - from)).clamp(0.0, 1.0)
    }

    fn shaken(&self, time: f32) -> Quat {
        let left = |(from, strong): &(f32, f32)| {
            if time < *from { 0.0 } else { strong * exp(-(time - from) * 3.0) }
        };
        let much = self.shakes.iter().map(left).sum::<f32>().min(1.0) * 0.05;
        // Rhythms that never meet.
        let swing = |a: f32, b: f32| (sin(time * a) + sin(time * b + a)) * 0.5 * much;
        Quat::around(Vec3::X, swing(41.0, 67.0))
            * Quat::around(Vec3::Y, swing(37.0, 59.0))
            * Quat::around(Vec3::Z, swing(31.0, 53.0))
    }
}
