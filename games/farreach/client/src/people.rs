//! Everyone in a suit: players, the keeper and the crew.

use das_client::{Heard, Loaded, Models, Page, Session};
use das_entity::Entity;
use das_figures::{Act, Build, Figures, Now};
use das_math::{DVec3, Quat, Vec3};
use das_movement::{Rider, Walker};
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::{Body, Scene};
use das_residents::Doing;
use farreach_shared::{Farreach, Suit, tale::ROUTINES};

/// The back of an animal, over the feet of its rider, and how wide it is.
const BACK: [f32; 2] = [0.92, 0.42];

pub struct People {
    loaded: Loaded,
    build: Build,
    figures: Figures,
    before: f64,
}

impl People {
    pub fn load(models: &mut Models) -> Result<Self, String> {
        let wrong = |problem: String| format!("models/suit.model: {problem}");
        let mut loaded = models.add(include_str!("../models/suit.model")).map_err(wrong)?;
        loaded.wear(&models.pack("people"), "suit");
        let build = Build::new(&loaded.model).map_err(wrong)?;
        Ok(Self { loaded, build, figures: Figures::default(), before: 0.0 })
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
            let Some(spot) = session.shown(who, now) else { continue };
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
            let hidden = who == session.me;
            let body = Body { id: who.to_bits(), at, turn, tint: suit.color, hidden, ..Body::default() };
            self.loaded.show(scene, body, bones);
            for foot in self.figures.steps(who).into_iter().filter(|_| at.length() < 60.0) {
                let fast = (walker.velocity.length() / 6.0).clamp(0.2, 1.0);
                // Our own are below us, and not at one ear.
                let from = if hidden { Vec3::new(0.0, -1.6, 0.0) } else { eye.turn.inverse().turn(at) };
                let (ground, wet) = under(spot.place, foot);
                das_nature::step(page, ground, wet, Heard { loud: 0.2 + 0.5 * fast, ..Heard::from(from) });
            }
        }
        self.figures.forget(seconds);
    }
}
