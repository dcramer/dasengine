//! What Valley looks and sounds like, and how it is controlled. Nothing here decides anything: the server does.

use das_birds::{Birds, Downed, Flocks, Sky, Wings, asleep};
use das_client::{Action, Camera, Controls, Heard, Loaded, Models, Page, Session, View};
use das_entity::{Entity, World};
use das_figures::{Act, Beasts, Build, Does, Figures, Frame, Now};
use das_ground::Lands;
use das_ground_view::GroundView;
use das_herds::{Animal, Killed, mood};
use das_math::{DVec3, Random, Vec3};
use das_movement::{Legs, Walker, eyes_after};
use das_nature::{Nature, Outdoors};
use das_physics::Ground;
use das_place::{Spot, gravity_at};
use das_render::{Body, Item, MeshId, Packed, Scene};
use das_weather::Weather;
use valley_shared::{Guest, Input, LAND, Stone, Struck, VIEWS, Valley, button, roosts};

/// Animals further away than this are dots.
const FAR: f32 = 420.0;
/// Meshes of the ground are numbered from here, away from those of models.
const GROUND_MESHES: u32 = 1 << 24;
/// Seconds that the sign with the name of a view stays.
const SIGN: f64 = 4.0;

const ACTIONS: &[Action] = &[
    Action { name: "ahead", says: "Walk ahead", keys: &["KeyW", "StickUp"] },
    Action { name: "back", says: "Walk back", keys: &["KeyS", "StickDown"] },
    Action { name: "left", says: "Walk left", keys: &["KeyA", "StickLeft"] },
    Action { name: "right", says: "Walk right", keys: &["KeyD", "StickRight"] },
    Action { name: "jump", says: "Jump", keys: &["Space", "PadA"] },
    Action { name: "run", says: "Run", keys: &["ShiftLeft", "LeftStick"] },
    Action { name: "throw", says: "Throw a stone", keys: &["KeyF", "Mouse0", "PadX"] },
    Action { name: "next", says: "Go to the next view", keys: &["KeyE", "PadRight"] },
    Action { name: "later", says: "Three hours later", keys: &["KeyT", "PadUp"] },
];

/// What is there once the page has started.
struct Kit {
    suit: Loaded,
    build: Build,
    /// Grazers and hunters.
    kinds: [(Loaded, Frame); 2],
    bird: Loaded,
    wings: Wings,
}

pub struct ValleyView {
    left: f32,
    up: f32,
    kit: Option<Kit>,
    ground: GroundView,
    figures: Figures,
    beasts: Beasts,
    flocks: Flocks,
    ears: Nature,
    before: f64,
    /// The view where the player went last, from 0, and since when the sign says so.
    view: usize,
    since: Option<f64>,
    random: Random,
    /// When one of a pack howls next, and when one snarls.
    howls: f64,
    snarls: f64,
}

impl Default for ValleyView {
    fn default() -> Self {
        Self {
            left: 0.0,
            up: 0.0,
            kit: None,
            ground: GroundView::new(GROUND_MESHES),
            figures: Figures::default(),
            beasts: Beasts::default(),
            flocks: Flocks::default(),
            ears: Nature::default(),
            before: 0.0,
            view: 0,
            since: None,
            random: Random::new(8),
            howls: 20.0,
            snarls: 0.0,
        }
    }
}

impl View for ValleyView {
    type Game = Valley;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, models: &mut Models, page: &mut Page) -> Result<(), String> {
        let mut suit = models.add(include_str!("../../../farreach/client/models/suit.model"))?;
        suit.wear(&models.pack("people"), "suit");
        let mut animal = |text, name| -> Result<(Loaded, Frame), String> {
            let mut loaded = models.add(text)?;
            loaded.wear(&models.pack("animals"), name);
            let frame = Frame::new(&loaded.model)?;
            Ok((loaded, frame))
        };
        let grazer = animal(include_str!("../../../farreach/client/models/grazer.model"), "grazer")?;
        let mut hunter = animal(include_str!("../../../farreach/client/models/hunter.model"), "hunter")?;
        // It is smaller, so its steps are shorter and quicker.
        hunter.1.gait.stride = [0.95, 4.2];
        (hunter.1.gait.lift, hunter.1.gait.reach) = ([0.06, 0.12], 0.62);
        let bird = models.add(include_str!("../models/bird.model"))?;
        let (build, wings) = (Build::new(&suit.model)?, Wings::new(&bird.model)?);
        self.kit = Some(Kit { build, suit, kinds: [grazer, hunter], bird, wings });
        self.ground.use_pack(models.pack("nature"));
        self.ground.read_looks(LAND)?;
        page.load_clips("valley");
        page.load_sounds(das_nature::SOUNDS)?;
        page.load_sounds(include_str!("../sounds/valley.sounds"))
    }

    fn look(&mut self, controls: &Controls, _: &World, _: Entity) {
        self.left += controls.turn().0;
        self.up += controls.turn().1;
    }

    fn control(&mut self, controls: &Controls, _: &World, _: Entity) -> Input {
        let digit = (1..=VIEWS.len()).find(|i| controls.pressed.contains(&format!("Digit{i}")));
        let next = controls.pressed.contains("next").then_some((self.view + 1) % VIEWS.len() + 1);
        let view = digit.or(next).unwrap_or(0);
        if view != 0 {
            (self.view, self.since) = (view - 1, None);
        }
        let later = if controls.pressed.contains("later") { button::LATER } else { 0 };
        Input {
            right: controls.axis("right", "left"),
            ahead: controls.axis("ahead", "back"),
            look_left: std::mem::take(&mut self.left),
            look_up: std::mem::take(&mut self.up),
            buttons: controls.buttons(&[
                ("jump", button::JUMP),
                ("run", button::RUN),
                ("throw", button::THROW),
            ]) | later,
            view: view as u32,
        }
    }

    fn camera(&self, session: &Session<Valley>, now: f64) -> Option<Camera> {
        let (world, me) = (&session.world, session.me);
        let body = session.shown(me, now)?;
        let (walker, legs) = (world.get_or_default::<Walker>(me), world.get_or_default::<Legs>(me));
        let mut spot = eyes_after(&body, &walker, &legs, self.left, self.up);
        if let Some(lands) = world.derived_before::<Lands>() {
            das_ground_view::keep_clear(&lands, &mut spot);
        }
        Some(Camera { spot, field_of_view: 1.1 })
    }

    fn help(order: &[u8]) -> Result<Packed, String> {
        das_ground_view::help(order)
    }

    fn made(&mut self, mesh: MeshId, made: &Packed) {
        self.ground.made(mesh, made);
    }

    fn show(&mut self, session: &Session<Valley>, now: f64, scene: &mut Scene, page: &mut Page) {
        let Some(Camera { spot: eye, .. }) = self.looks_from(session, now) else { return };
        let seconds = ((now - self.before) as f32).clamp(0.0, 0.1);
        self.before = now;
        let since = *self.since.get_or_insert(now);
        page.set("sign", if now - since < SIGN { VIEWS[self.view] } else { "" }.to_owned());
        let world = &session.world;
        let Some(lands) = world.derived_before::<Lands>() else { return };
        for (land, weather) in world.view::<&Weather>() {
            self.ground.set_weather(land, weather, now);
        }
        self.ground.show(&lands, |land| session.eye_in(&eye, land, now), scene);
        for (land, shell) in lands.all() {
            let (from, turn) = session.eye_in(&eye, land, now);
            for roar in das_ground_view::spray(shell, from, turn, now, scene) {
                let heard = Heard { loud: roar.loud * 1.8, ..Heard::from(eye.turn.inverse().turn(roar.at)) };
                page.keep_playing(1 << 30 | roar.id, "falls", heard);
            }
        }
        let place = world.get_or_default::<Spot>(session.me).place;
        if let Some(shell) = lands.of(place) {
            let rain = world.get_or_default::<Weather>(place).rain;
            let outdoors = Outdoors { looks: eye.turn, sun: scene.sky.sun, rain, open: 1.0 };
            self.ears.listen(shell, session.eye_in(&eye, place, now), &outdoors, now, page);
        }
        let ground = |place: Entity, from: DVec3, to: DVec3| {
            let at = lands.of(place)?.first_surface(from);
            (at.distance(from) <= to.distance(from)).then(|| (at, at.narrow().direction_or(Vec3::Y)))
        };
        let Some(kit) = &self.kit else { return };
        for (who, animal, at, turn) in session.seen::<Animal>(&eye, now) {
            let Some(spot) = session.shown(who, now).filter(|_| at.length() < FAR) else { continue };
            let velocity = world.get_or_default::<Walker>(who).velocity;
            let (loaded, frame) = &kit.kinds[animal.kind.min(1) as usize];
            let body = Body { id: who.to_bits(), at, turn, ..Body::default() };
            if world.has::<Killed>(who) {
                let pull = gravity_at(world, spot.place, spot.at);
                let down = |from, to| ground(spot.place, from, to);
                loaded.show(scene, body, self.beasts.fall(frame, who, (&spot, pull), seconds, down));
                continue;
            }
            let (grazes, stalks) = (animal.mood == mood::GRAZE, animal.mood == mood::STALK);
            let down = |from, to| ground(spot.place, from, to);
            let bones =
                self.beasts.show(frame, who, (&spot, Does { velocity, grazes, stalks }), seconds, down);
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
            for _ in self.beasts.steps(who).iter().take(1).filter(|_| at.length() < 60.0) {
                // Paws are soft.
                let loud = (0.35 + velocity.length() * 0.08) * if hunts { 0.3 } else { 1.0 };
                page.play("hoof", Heard { loud, ..from });
            }
        }
        self.beasts.forget(seconds);
        for (who, guest, at, turn) in session.seen::<Guest>(&eye, now) {
            let Some(spot) = session.shown(who, now) else { continue };
            let walker = world.get_or_default::<Walker>(who);
            let does = Now { spot, walker, act: Act::Free };
            let down = |from: DVec3, to: DVec3| ground(spot.place, from, to);
            let bones = self.figures.show(&kit.build, who, &does, seconds, down);
            let turn = turn * spot.turn.inverse() * self.figures.turn(who).unwrap_or(spot.turn);
            let hidden = who == session.me;
            let body = Body { id: who.to_bits(), at, turn, tint: guest.color, hidden, ..Body::default() };
            kit.suit.show(scene, body, bones);
            let Some(shell) = lands.of(spot.place) else { continue };
            for foot in self.figures.steps(who) {
                let fast = (walker.velocity.length() / 6.0).clamp(0.2, 1.0);
                // Our own are below us, and not at one ear.
                let from = if hidden { Vec3::new(0.0, -1.6, 0.0) } else { eye.turn.inverse().turn(at) };
                let heard = Heard { loud: 0.25 + 0.6 * fast, ..Heard::from(from) };
                let ground = self.ground.underfoot(spot.place, shell, foot);
                let wet = shell.water_over(foot).is_some_and(|over| over > 0.05);
                das_nature::step(page, ground, wet, heard);
            }
        }
        self.figures.forget(seconds);
        let Some(shell) = lands.of(place) else { return };
        // The rules say who flies up and who was hit, so everybody sees the same.
        self.flocks.follow(world, place);
        let (from, turn) = session.eye_in(&eye, place, now);
        let sleep = asleep(scene.sky.sun.dot(turn.turn(from.narrow().direction_or(Vec3::Y))));
        let sky = Sky { place: place.to_bits(), eye: from, now: session.time(now), seconds, sleep };
        for bird in self.flocks.show(&Birds::START, &sky, |at| roosts(shell, at)) {
            let at = turn.turn((bird.at - from).narrow());
            let body = Body { id: bird.id, at, turn: turn * bird.turn, ..Body::default() };
            kit.bird.show(scene, body, kit.wings.pose(&bird));
        }
        for at in self.flocks.left() {
            let at = eye.turn.inverse().turn(turn.turn((*at - from).narrow()));
            page.play("flutter", Heard::from(at));
        }
        for (_, fallen, at, turn) in session.seen::<Downed>(&eye, now).filter(|(_, one, ..)| !one.taken) {
            let body = Body { id: fallen.bird, at, turn, ..Body::default() };
            kit.bird.show(scene, body, kit.wings.pose(&fallen.bird(DVec3::ZERO, turn)));
        }
        scene.items.extend(session.seen::<Stone>(&eye, now).map(|(who, _, at, turn)| Item {
            id: who.to_bits(),
            at,
            turn,
            size: Vec3::new(0.12, 0.09, 0.11),
            rounding: 0.04,
            color: Vec3::new(0.32, 0.30, 0.27),
            roughness: 0.9,
            ..Item::default()
        }));
        for (spot, struck) in session.happening::<Struck>() {
            let at = (das_place::seen_from(world, &spot, eye.place).0 - eye.at).narrow();
            page.play(if struck.bird { "caw" } else { "thud" }, Heard::from(eye.turn.inverse().turn(at)));
        }
    }
}

#[cfg(target_arch = "wasm32")]
das_client::play!(ValleyView);
