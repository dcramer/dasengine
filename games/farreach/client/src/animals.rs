//! The animals of Moss.

use das_client::{Heard, Loaded, Models, Page, Session};
use das_entity::Entity;
use das_figures::{Beasts, Does, Frame};
use das_herds::{Animal, Killed, mood};
use das_math::{DVec3, Random, Vec3};
use das_movement::Walker;
use das_place::Spot;
use das_render::{Body, Scene};
use farreach_shared::Farreach;

/// Further away than this it is a dot.
const FAR: f32 = 380.0;

pub struct Animals {
    /// Grazers and hunters.
    kinds: [(Loaded, Frame); 2],
    all: Beasts,
    before: f64,
    random: Random,
    /// When one of a pack howls next, and when one snarls.
    howls: f64,
    snarls: f64,
}

impl Animals {
    pub fn load(models: &mut Models) -> Result<Self, String> {
        let mut load = |text, name: &str| -> Result<(Loaded, Frame), String> {
            let wrong = |problem| format!("models/{name}.model: {problem}");
            let mut loaded = models.add(text).map_err(wrong)?;
            loaded.wear(&models.pack("animals"), name);
            let frame = Frame::new(&loaded.model).map_err(wrong)?;
            Ok((loaded, frame))
        };
        let grazer = load(include_str!("../models/grazer.model"), "grazer")?;
        let mut hunter = load(include_str!("../models/hunter.model"), "hunter")?;
        // It is smaller, so its steps are shorter and quicker.
        hunter.1.gait.stride = [0.95, 4.2];
        (hunter.1.gait.lift, hunter.1.gait.reach) = (0.10, 0.62);
        let kinds = [grazer, hunter];
        let random = Random::new(8);
        Ok(Self { kinds, all: Beasts::default(), before: 0.0, random, howls: 20.0, snarls: 0.0 })
    }

    /// `ground` finds the surface of a place between two points.
    pub fn show(
        &mut self,
        session: &Session<Farreach>,
        eye: &Spot,
        now: f64,
        ground: &dyn Fn(Entity, DVec3, DVec3) -> Option<(DVec3, Vec3)>,
        (scene, page): (&mut Scene, &mut Page),
    ) {
        let seconds = ((now - self.before) as f32).clamp(0.0, 0.1);
        self.before = now;
        for (who, animal, at, turn) in session.seen::<Animal>(eye, now) {
            // The feet live in the place of the animal, which may turn under the eye.
            let Some(spot) = session.shown(who, now).filter(|_| at.length() < FAR) else { continue };
            let velocity = session.world.get_or_default::<Walker>(who).velocity;
            let (loaded, frame) = &self.kinds[animal.kind.min(1) as usize];
            let body = Body { id: who.to_bits(), at, turn, ..Body::default() };
            if session.world.has::<Killed>(who) {
                loaded.show(scene, body, frame.lies());
                continue;
            }
            let does =
                Does { velocity, grazes: animal.mood == mood::GRAZE, stalks: animal.mood == mood::STALK };
            let down = |from: DVec3, to: DVec3| ground(spot.place, from, to);
            let bones = self.all.show(frame, who, (&spot, does), seconds, down);
            loaded.show(scene, body, bones);
            let hunts = animal.kind == 1;
            let from = Heard::from(eye.turn.inverse().turn(at));
            if hunts && animal.mood == mood::RUN && now > self.snarls && at.length() < 80.0 {
                self.snarls = now + f64::from(self.random.between(0.5, 1.6));
                page.play("snarl", from);
            } else if hunts && animal.mood < mood::RUN && now > self.howls {
                self.howls = now + f64::from(self.random.between(25.0, 70.0));
                page.play("howl", Heard { loud: 5.0, pitch: self.random.between(0.9, 1.15), ..from });
            }
            for _ in self.all.steps(who).iter().take(1).filter(|_| at.length() < 60.0) {
                // Paws are soft.
                let loud = (0.35 + velocity.length() * 0.08) * if hunts { 0.3 } else { 1.0 };
                page.play("hoof", Heard { loud, ..from });
            }
        }
        self.all.forget(seconds);
    }
}
