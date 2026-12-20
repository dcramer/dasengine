//! The animals of Moss.

use das_behaviours::Shown;
use das_birds::{Downed, Flocks, Sky, Wings, asleep};
use das_client::{Heard, Loaded, Models, Page, Session};
use das_entity::Entity;
use das_figures::{Beasts, Does, Frame};
use das_ground::Shell;
use das_herds::{Animal, Killed, mood};
use das_math::{DVec3, Random, Vec3};
use das_movement::Walker;
use das_place::{Spot, gravity_at};
use das_render::{Body, Scene};
use farreach_shared::{Creature, FLYERS, Farreach, roosts, shows};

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
    flyer: (Loaded, Wings),
    flocks: Flocks,
    /// When one of the flyers calls next.
    calls: f64,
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
        (hunter.1.gait.lift, hunter.1.gait.reach) = ([0.06, 0.12], 0.62);
        let kinds = [grazer, hunter];
        let random = Random::new(8);
        let wrong = |problem| format!("models/flyer.model: {problem}");
        let mut flyer = models.add(include_str!("../models/flyer.model")).map_err(wrong)?;
        flyer.wear(&models.pack("animals"), "flyer");
        let wings = Wings::new(&flyer.model).map_err(wrong)?;
        Ok(Self {
            kinds,
            all: Beasts::default(),
            before: 0.0,
            random,
            howls: 20.0,
            snarls: 0.0,
            flyer: (flyer, wings),
            flocks: Flocks::default(),
            calls: 5.0,
        })
    }

    /// The flyers over a world. Before [`Self::show`], which counts the time.
    pub fn show_flyers(
        &mut self,
        session: &Session<Farreach>,
        eye: &Spot,
        now: f64,
        (place, shell): (Entity, &Shell),
        (scene, page): (&mut Scene, &mut Page),
    ) {
        let (flyer, wings) = &self.flyer;
        let seconds = ((now - self.before) as f32).clamp(0.0, 0.1);
        // The rules say who flies up and who was hit, so everybody sees the same.
        self.flocks.follow(&session.world, place);
        let (from, turn) = session.eye_in(eye, place, now);
        let sleep = asleep(scene.sky.sun.dot(turn.turn(from.narrow().direction_or(Vec3::Y))));
        let sky = Sky { place: place.to_bits(), eye: from, now: session.time(now), seconds, sleep };
        let heard = |at: DVec3| Heard::from(eye.turn.inverse().turn(turn.turn((at - from).narrow())));
        let birds = self.flocks.show(&FLYERS, &sky, |at| roosts(shell, at));
        for bird in &birds {
            let at = turn.turn((bird.at - from).narrow());
            let body = Body { id: bird.id, at, turn: turn * bird.turn, ..Body::default() };
            flyer.show(scene, body, wings.pose(bird));
        }
        for at in self.flocks.left() {
            page.play("flap", heard(*at));
        }
        if now > self.calls {
            self.calls = now + f64::from(self.random.between(4.0, 14.0));
            let which = self.random.below(birds.len().max(1) as u32) as usize;
            if let Some(bird) = birds.get(which).filter(|bird| bird.folded < 0.5) {
                let pitch = self.random.between(0.88, 1.12);
                page.play("skree", Heard { loud: 2.5, pitch, ..heard(bird.at) });
            }
        }
        for (_, fallen, at, turn) in session.seen::<Downed>(eye, now) {
            let body = Body { id: fallen.bird, at, turn, ..Body::default() };
            flyer.show(scene, body, wings.pose(&fallen.bird(DVec3::ZERO, turn)));
        }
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
                let pull = gravity_at(&session.world, spot.place, spot.at);
                let down = |from: DVec3, to: DVec3| ground(spot.place, from, to);
                loaded.show(scene, body, self.all.fall(frame, who, (&spot, pull), seconds, down));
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
        self.show_creatures(session, eye, now, seconds, ground, (scene, page));
        self.all.forget(seconds);
    }

    /// Those that the seed of a world made: the same bodies in other sizes and colours.
    fn show_creatures(
        &mut self,
        session: &Session<Farreach>,
        eye: &Spot,
        now: f64,
        seconds: f32,
        ground: &dyn Fn(Entity, DVec3, DVec3) -> Option<(DVec3, Vec3)>,
        (scene, page): (&mut Scene, &mut Page),
    ) {
        for (who, creature, at, turn) in session.seen::<Creature>(eye, now) {
            let Some(spot) = session.shown(who, now).filter(|_| at.length() < FAR) else { continue };
            let velocity = session.world.get_or_default::<Walker>(who).velocity;
            let shown = session.world.get_or_default::<Shown>(who).what;
            let (loaded, frame) = &self.kinds[creature.form.min(1) as usize];
            // Its feet walk in a world that is smaller or larger by as much, so that they fit the model.
            let size = creature.size.clamp(0.2, 4.0);
            let wide = f64::from(size);
            let small = Spot { at: spot.at * (1.0 / wide), ..spot };
            let does = Does {
                velocity: velocity * (1.0 / size),
                grazes: shown == shows::GRAZES,
                stalks: shown == shows::STALKS,
            };
            let down = |from: DVec3, to: DVec3| {
                ground(spot.place, from * wide, to * wide).map(|(at, up)| (at * (1.0 / wide), up))
            };
            let bones = self.all.show(frame, who, (&small, does), seconds, down);
            let scale = Vec3::new(size, size, size);
            let body = Body { id: who.to_bits(), at, turn, scale, tint: creature.color, ..Body::default() };
            loaded.show(scene, body, bones);
            let from = Heard::from(eye.turn.inverse().turn(at));
            if shown == shows::THREATENS && now > self.snarls && at.length() < 60.0 {
                self.snarls = now + f64::from(self.random.between(1.2, 3.0));
                page.play("snarl", Heard { pitch: (1.2 / size).clamp(0.6, 1.6), ..from });
            }
            for _ in self.all.steps(who).iter().take(1).filter(|_| at.length() < 60.0) {
                page.play("hoof", Heard { loud: (0.25 + velocity.length() * 0.06) * size.min(1.5), ..from });
            }
        }
    }
}
