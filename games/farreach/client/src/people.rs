//! Everyone in a suit: players, the keeper and the crew.

use das_client::{Heard, Loaded, Models, Page, Session};
use das_entity::Entity;
use das_figures::{Act, Build, Figures, Now};
use das_math::{DVec3, Quat, Vec3, atan2};
use das_motion::{Around, Cut, Face, FaceRig, Hair, Mood, Round};
use das_movement::{Rider, Walker};
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::{Body, Item, MeshId, Scene, bone};
use das_residents::Doing;
use das_stories::{Talking, said};
use farreach_shared::{
    Farreach, Suit,
    tale::{Keeper, ROUTINES, SCENES, STORY, TICK},
};

/// The back of an animal, over the feet of its rider, and how wide it is.
const BACK: [f32; 2] = [0.92, 0.42];
/// The middle of the glass globe on the keeper's collar, and how wide it is.
const GLOBE: (Vec3, f32) = (Vec3::new(0.0, 1.725, 0.005), 0.345);
/// Over the feet of somebody in a suit, and how near the keeper notices them.
const EYES: Vec3 = Vec3::new(0.0, 1.70, -0.08);
const NOTICES: f64 = 5.0;

/// Further away than this nobody sees single hairs.
const HAIR_SHOWS: f32 = 25.0;
/// The skull, which hair lies on.
const SKULL: [Round; 2] = [
    Round { a: Vec3::new(0.0, 1.800, -0.022), b: Vec3::new(0.0, 1.800, 0.030), radius: 0.0765 },
    Round { a: Vec3::new(0.0, 1.700, 0.020), b: Vec3::new(0.0, 1.620, 0.024), radius: 0.056 },
];

/// The keeper's helmet is all of glass, so there is a face to see.
struct Keepers {
    body: Loaded,
    head: Loaded,
    hair: Hair,
    hairs: MeshId,
    build: Build,
    rig: FaceRig,
    face: Face,
    /// The part of the talk that was said last.
    said: Option<(u32, u32)>,
    /// When the line of a scene began that they say.
    line: Option<f32>,
    mood: Mood,
}

impl Keepers {
    /// How the collar stands, which the helmet sits on.
    fn collar(&self, bones: &[(Quat, Vec3)]) -> Option<(Quat, Vec3)> {
        bones.get(self.body.model.bone("neck")?).copied()
    }
}

pub struct People {
    keeper: Keepers,
    loaded: Loaded,
    build: Build,
    figures: Figures,
    before: f64,
}

impl People {
    pub fn load(models: &mut Models) -> Result<Self, String> {
        let wrong = |problem: String| format!("models/suit.model: {problem}");
        let mut loaded = models.add(include_str!("../models/suit.model")).map_err(wrong)?;
        let better = models.pack("people");
        loaded.wear(&better, "suit");
        let build = Build::new(&loaded.model).map_err(wrong)?;
        let wrong = |problem: String| format!("models/keeper.model: {problem}");
        let mut body = models.add(include_str!("../models/keeper.model")).map_err(wrong)?;
        let mut head = body.clone();
        body.wear(&better, "suit-open");
        head.wear(&better, "keeper-head");
        let wrong = |problem: String| format!("models/keeper.hair: {problem}");
        let skin = Hair::roots(include_str!("../models/keeper.hair")).map_err(wrong)?;
        let cut = Cut {
            long: 0.045,
            stiff: 0.7,
            curl: 0.0025,
            winds: 1.0,
            combed: Vec3::new(0.10, -0.55, 0.80),
            parted: 0.0,
            thick: 0.0009,
        };
        let (hair, hairs) = Hair::grow(&cut, &skin, Vec3::new(0.15, 0.13, 0.115), 5).map_err(wrong)?;
        let hairs = models.add_mesh(&hairs);
        let keeper = Keepers {
            hair,
            hairs,
            build: Build::new(&body.model).map_err(wrong)?,
            rig: FaceRig::new(&body.model).map_err(wrong)?,
            body,
            head,
            face: Face::new(11),
            said: None,
            line: None,
            mood: Mood::default(),
        };
        Ok(Self { keeper, loaded, build, figures: Figures::default(), before: 0.0 })
    }

    /// `under` says what lies under a foot in a place, and whether it is in water.
    pub fn show(
        &mut self,
        session: &Session<Farreach>,
        eye: &Spot,
        now: f64,
        under: &dyn Fn(Entity, DVec3) -> (&'static str, bool),
        (scene, page): (&mut Scene, &mut Page),
    ) {
        let world = &session.world;
        let seconds = ((now - self.before) as f32).clamp(0.0, 0.1);
        self.before = now;
        let space = world.derived_before::<Space>();
        let all: Vec<(Entity, Suit, Vec3, Quat)> =
            session.seen::<Suit>(eye, now).map(|(who, suit, at, turn)| (who, *suit, at, turn)).collect();
        for (who, suit, at, turn) in all {
            let Some(mut spot) = session.shown(who, now) else { continue };
            if world.has::<Keeper>(who) {
                self.show_keeper(session, who, (&mut spot, at, turn), (suit.color, now), seconds, scene);
                continue;
            }
            let ground = |from: DVec3, to: DVec3| {
                let start = Spot { at: from, place: spot.place, turn: Quat::NONE };
                let way = (to - from).narrow();
                let hit = space.as_ref()?.ray(world, &start, way, What::layers(layer::SOLID).but(who))?;
                Some((from + (way * hit.part).wide(), hit.normal))
            };
            let walker = world.get::<Walker>(who).copied();
            // The keeper only stands there.
            let walker = walker.unwrap_or(Walker { surface: spot.turn.up(), ..Walker::default() });
            let act = if world.get::<Rider>(who).is_some_and(|rider| !rider.mount.is_none()) {
                Act::Rides { high: BACK[0], wide: BACK[1] }
            } else {
                match ROUTINES.called(world.get_or_default::<Doing>(who).kind) {
                    "stores" => Act::Works { high: 0.95 },
                    "bench" => Act::Works { high: 0.86 },
                    _ => Act::Free,
                }
            };
            let bones = self.figures.show(&self.build, who, &Now { spot, walker, act }, seconds, ground);
            let faces = self.figures.turn(who).unwrap_or(spot.turn);
            let turn = turn * spot.turn.inverse() * faces;
            let hidden = who == session.me && das_scenes::watched_by(world, who).is_none();
            let body = Body { id: who.to_bits(), at, turn, tint: suit.color, hidden, ..Body::default() };
            self.loaded.show(scene, body, bones);
            for foot in self.figures.steps(who).into_iter().filter(|_| at.length() < 60.0) {
                let fast = (walker.velocity.length() / 6.0).clamp(0.2, 1.0);
                // Our own are below us, and not at one ear.
                let from = if hidden { Vec3::new(0.0, -1.6, 0.0) } else { eye.turn.inverse().turn(at) };
                let (ground, wet) = under(spot.place, foot);
                das_nature::step(page, ground, wet, Heard { loud: 0.35 + 0.75 * fast, ..Heard::from(from) });
            }
        }
        self.figures.forget(seconds);
    }

    /// The keeper turns to whoever is near, and talks with us.
    fn show_keeper(
        &mut self,
        session: &Session<Farreach>,
        who: Entity,
        (spot, at, turn): (&mut Spot, Vec3, Quat),
        (color, now): (Vec3, f64),
        seconds: f32,
        scene: &mut Scene,
    ) {
        let (world, keeper) = (&session.world, &mut self.keeper);
        let plays = das_scenes::acting(world, &SCENES, who, session.time(now), TICK);
        let near = world
            .view::<(&Suit, &Spot)>()
            .filter(|(other, (_, there))| *other != who && there.place == spot.place)
            .map(|(_, (_, there))| (there.at.distance(spot.at), there.at + there.turn.turn(EYES).wide()))
            .filter(|(far, _)| *far < NOTICES)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            // In a scene they look where the scene says.
            .filter(|_| plays.is_none());
        let stood = spot.turn;
        let mut pitch = 0.0;
        // Seen from the keeper as they stand.
        let eyes = near.map(|(_, eyes)| stood.inverse().turn((eyes - spot.at).narrow()));
        if let Some(eyes) = eyes {
            let left = atan2(-eyes.x, -eyes.z).clamp(-1.9, 1.9);
            spot.turn = stood * Quat::around(Vec3::Y, left);
            pitch = atan2(eyes.y - EYES.y, eyes.x.hypot(eyes.z)).clamp(-0.5, 0.5);
        }
        let talking = world.get::<Talking>(session.me).filter(|talking| talking.with == who);
        let part = talking.map(|talking| (talking.talk, talking.part));
        if part != keeper.said {
            keeper.said = part;
            match said(world, &STORY, session.me).filter(|_| part.is_some()) {
                Some(part) => {
                    keeper.face.say(&part.says);
                    keeper.mood = Mood::read(&part.feels).unwrap_or_default();
                }
                None => {
                    keeper.face.hush();
                    keeper.mood = Mood::default();
                }
            }
        }
        let line = plays.and_then(|part| part.says);
        if line.map(|line| line.time) != keeper.line {
            keeper.line = line.map(|line| line.time);
            match line {
                Some(line) => keeper.face.say(&line.says),
                None => keeper.face.hush(),
            }
            keeper.mood = line.and_then(|line| Mood::read(&line.feels).ok()).unwrap_or_default();
        }
        let velocity =
            plays.and_then(|_| world.get::<Walker>(who)).map_or(Vec3::ZERO, |walker| walker.velocity);
        let walker = Walker { surface: stood.up(), pitch, velocity, ..Walker::default() };
        // They stand where they stand.
        let ground = |from: DVec3, to: DVec3| {
            let (over, under) = (from - spot.at, to - spot.at);
            let up = stood.up();
            let (high, low) = (over.narrow().dot(up), under.narrow().dot(up));
            (high >= 0.0 && low < 0.0).then(|| (from.blend(to, f64::from(high / (high - low))), up))
        };
        let now = Now { spot: *spot, walker, act: Act::Free };
        let mut bones = self.figures.show(&keeper.build, who, &now, seconds, ground);
        let faces = self.figures.turn(who).unwrap_or(spot.turn);
        let looks_at = eyes.map(|eyes| (faces.inverse() * stood).turn(eyes));
        keeper.face.step(&keeper.rig, looks_at, &keeper.mood, seconds, &mut bones);
        let body = Body { at, turn: turn * stood.inverse() * faces, ..Body::default() };
        keeper.body.show(
            scene,
            Body { id: who.to_bits(), tint: color, ..body.clone() },
            bones.iter().copied(),
        );
        if let Some((lean, shift)) = keeper.collar(&bones) {
            let (middle, wide) = GLOBE;
            scene.items.push(Item {
                id: who.to_bits() ^ 1 << 56,
                at: at + body.turn.turn(lean.turn(middle) + shift),
                size: Vec3::new(wide, wide, wide),
                rounding: wide / 2.0,
                color: Vec3::new(0.12, 0.15, 0.17),
                roughness: 0.03,
                clear: 0.96,
                ..Item::default()
            });
        }
        let skull = keeper.head.model.bone("head").and_then(|bone| bones.get(bone)).copied();
        if let Some((lean, shift)) = skull.filter(|_| at.length() < HAIR_SHOWS) {
            let around = Around { seconds, gravity: stood.up() * -9.8, solids: &SKULL, ..Around::default() };
            keeper.hair.step(spot.at + faces.turn(shift).wide(), faces * lean, &around);
            let first = scene.bones.len() as u32;
            scene.bones.extend(keeper.hair.bones().map(|(turn, shift)| bone(turn, shift)));
            let bones = first..scene.bones.len() as u32;
            let (at, turn) = (at + body.turn.turn(shift), body.turn * lean);
            let id = who.to_bits() ^ 1 << 58;
            scene.bodies.push(Body { id, mesh: keeper.hairs, at, turn, bones, ..Body::default() });
        }
        keeper.head.show(scene, Body { id: who.to_bits() ^ 1 << 57, ..body }, bones);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_the_keeper_says_has_a_mood_that_faces_know() {
        for part in STORY.talks.iter().flat_map(|talk| &talk.parts) {
            assert!(Mood::read(&part.feels).is_ok(), "{}: {:?}", part.name, Mood::read(&part.feels));
        }
        for line in SCENES.all.iter().flat_map(|scene| &scene.actors).flat_map(|actor| &actor.lines) {
            assert!(Mood::read(&line.feels).is_ok(), "{}: {:?}", line.says, Mood::read(&line.feels));
        }
    }
}
