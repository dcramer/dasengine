//! What the people on the square look like, and how a visitor moves.

use das_client::{Action, Bursts, Camera, Controls, Heard, Loaded, Models, Page, Session, View};
use das_ears::Ears;
use das_entity::{Entity, World};
use das_figures::{Act, Build, Figures, Now};
use das_math::{DVec3, Quat, Random, Vec3, cos, sin};
use das_motion::{Face, FaceRig, Features, Mood};
use das_movement::{Legs, Walker, eyes_after};
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::{Body, Jet, Pack, Scene};
use square_shared::{FRONTS, Front, Input, KINDS, Person, Square, button};
use std::collections::BTreeMap;

const ACTIONS: &[Action] = &[
    Action { name: "ahead", says: "Walk ahead", keys: &["KeyW", "StickUp"] },
    Action { name: "back", says: "Walk back", keys: &["KeyS", "StickDown"] },
    Action { name: "left", says: "Walk left", keys: &["KeyA", "StickLeft"] },
    Action { name: "right", says: "Walk right", keys: &["KeyD", "StickRight"] },
    Action { name: "jump", says: "Jump", keys: &["Space", "PadA"] },
    Action { name: "run", says: "Run", keys: &["ShiftLeft", "LeftStick"] },
];

/// How tall the first and the last of each kind are, as a part of the model. See [`KINDS`].
const TALL: [[f32; 2]; 4] = [[0.93, 1.01], [0.93, 1.02], [0.86, 0.94], [0.86, 0.94]];

/// Those who live here, once the page has started. All have the same bones.
struct Folk {
    kinds: Vec<Loaded>,
    build: Build,
    rig: FaceRig,
}

pub struct SquareView {
    left: f32,
    up: f32,
    folk: Option<Folk>,
    fronts: Option<Pack>,
    figures: Figures,
    /// Of those who are near.
    faces: BTreeMap<u64, Face>,
    before: f64,
    specks: Bursts,
    ears: Ears,
    random: Random,
    /// When somebody says something next.
    chat: f64,
    /// When something of the town around is heard next: cups, a dove, a dog.
    town: f64,
    /// How often the clock has struck.
    strokes: u64,
}

/// The voices of people and water of the fountain, which stands in the middle of the square.
const CROWD: u32 = 1;
const FOUNTAIN: u32 = 2;
const JETS: u8 = 8;
/// Seconds from one hour of the clock to the next, how often it strikes, and seconds between two strokes.
const HOUR: f64 = 120.0;
const STROKES: f64 = 7.0;
const STROKE: f64 = 2.6;
/// Metres to whom one can hear by themselves.
const NEAR: f32 = 13.0;

impl Default for SquareView {
    fn default() -> Self {
        Self {
            left: 0.0,
            up: 0.0,
            folk: None,
            fronts: None,
            figures: Figures::default(),
            faces: BTreeMap::new(),
            before: 0.0,
            specks: Bursts::default(),
            ears: Ears::default(),
            random: Random::new(5),
            chat: 0.0,
            town: 0.0,
            strokes: 0,
        }
    }
}

impl View for SquareView {
    type Game = Square;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, models: &mut Models, page: &mut Page) -> Result<(), String> {
        page.load_clips("square");
        page.load_sounds(include_str!("../sounds/square.sounds"))?;
        self.specks = Bursts::read(include_str!("../looks/square.specks"))?;
        self.fronts = Some(models.pack("fronts"));
        let pack = models.pack("folk");
        let mut kinds = Vec::new();
        for name in KINDS {
            let mut body = models.add(include_str!("../models/folk.model"))?;
            body.wear(&pack, name);
            kinds.push(body);
        }
        let model = &kinds[0].model;
        self.folk = Some(Folk { build: Build::new(model)?, rig: FaceRig::new(model)?, kinds });
        Ok(())
    }

    fn look(&mut self, controls: &Controls, _: &World, _: Entity) {
        self.left += controls.turn().0;
        self.up += controls.turn().1;
    }

    fn control(&mut self, controls: &Controls, _: &World, _: Entity) -> Input {
        Input {
            right: controls.axis("right", "left"),
            ahead: controls.axis("ahead", "back"),
            look_left: std::mem::take(&mut self.left),
            look_up: std::mem::take(&mut self.up),
            buttons: controls.buttons(&[("jump", button::JUMP), ("run", button::RUN)]),
        }
    }

    fn camera(&self, session: &Session<Square>, now: f64) -> Option<Camera> {
        let (world, me) = (&session.world, session.me);
        let body = session.shown(me, now)?;
        let (walker, legs) = (world.get_or_default::<Walker>(me), world.get_or_default::<Legs>(me));
        Some(Camera { spot: eyes_after(&body, &walker, &legs, self.left, self.up), field_of_view: 1.15 })
    }

    fn show(&mut self, session: &Session<Square>, now: f64, scene: &mut Scene, page: &mut Page) {
        let Some(Camera { spot: eye, .. }) = self.looks_from(session, now) else { return };
        let seconds = ((now - self.before) as f32).clamp(0.0, 0.1);
        self.before = now;
        let Some(folk) = &self.folk else { return };
        let people = session.world.view::<&Person>().count();
        page.set("people", people.to_string());
        let steps = everybody(folk, (&mut self.figures, &mut self.faces), session, &eye, now, seconds, scene);
        if let Some(pack) = &self.fronts {
            for (who, front, at, turn) in session.seen::<Front>(&eye, now) {
                let name = FRONTS.get(front.kind as usize).unwrap_or(&FRONTS[0]);
                let Some(mesh) = pack.mesh(name, at.length()) else { continue };
                scene.bodies.push(Body {
                    id: who.to_bits(),
                    mesh,
                    at,
                    turn,
                    tint: front.color,
                    ..Body::default()
                });
            }
        }
        self.water(&eye, scene);
        self.hear(session, &eye, &steps, now, page);
    }
}

impl SquareView {
    /// Eight jets that rise from the basin and fall towards its middle.
    fn water(&self, eye: &Spot, scene: &mut Scene) {
        for i in 0..JETS {
            let turn = f32::from(i) * std::f32::consts::TAU / f32::from(JETS);
            let out = Vec3::new(sin(turn), 0.0, cos(turn));
            scene.jets.push(Jet {
                id: u64::from(FOUNTAIN) << 8 | u64::from(i),
                kind: self.specks.kind("fountain").clone(),
                at: ((out * 2.6 + Vec3::Y * 0.5).wide() - eye.at).narrow(),
                way: (Vec3::Y * 2.4 - out).direction_or(Vec3::Y),
                moves: Vec3::ZERO,
                pull: Vec3::Y * -9.81,
                power: 1.0,
            });
        }
    }

    /// The square itself, steps, and what those close by say. `steps` are those of this picture.
    fn hear(
        &mut self,
        session: &Session<Square>,
        eye: &Spot,
        steps: &[(DVec3, f32)],
        now: f64,
        page: &mut Page,
    ) {
        let world = &session.world;
        let space = world.derived_before::<Space>();
        let solid = What::layers(layer::SOLID);
        if let Some(space) = &space {
            page.room(self.ears.listen(world, space, eye, now, solid));
        }
        let fountain = (FOUNTAIN, DVec3::new(0.0, 1.4, 0.0));
        let heard = self.ears.steady(world, space.as_deref(), eye, fountain, 1.0, solid);
        page.keep_playing(FOUNTAIN, "fountain", heard);
        self.around(session, eye, now, page);
        let ears = &self.ears;
        let from = |at: DVec3, loud: f32| ears.heard(world, space.as_deref(), eye, at, loud, solid);
        for (at, loud) in steps {
            page.play("step", from(*at, *loud));
        }
        // Whoever is near, and how full it is around us.
        let (mut near, mut full, mut middle) = (Vec::new(), 0.0_f32, Vec3::ZERO);
        for (who, _, at, _) in session.seen::<Person>(eye, now) {
            let far = at.length();
            if who == session.me || far > 40.0 {
                continue;
            }
            let part = 1.0 / (1.0 + far * far / 60.0);
            (full, middle) = (full + part, middle + at * part);
            if far < NEAR {
                near.push((who, at));
            }
        }
        // All around when we are in it, and from one side when we are not.
        let loud = (full / 14.0).min(1.0).sqrt();
        let at = eye.turn.inverse().turn(middle * (1.0 / full.max(0.01)));
        page.keep_playing(CROWD, "crowd", Heard { loud, ..Heard::from(at) });
        if now < self.chat || near.is_empty() {
            return;
        }
        // The more there are, the sooner the next one says something.
        self.chat = now + f64::from(self.random.between(0.4, 6.0) / (near.len() as f32).sqrt());
        let (who, at) = near[self.random.below(near.len() as u32) as usize];
        // Everybody keeps their voice.
        let own = (who.to_bits() % 7) as f32 / 7.0;
        let kind = world.get_or_default::<Person>(who).kind;
        let name = match (self.random.below(9), kind) {
            (0, _) => "laugh",
            (_, 0 | 1) => "chat_low",
            _ => "chat_high",
        };
        if let Some(face) = self.faces.get_mut(&who.to_bits()) {
            // Only the mouth needs words.
            face.say(if name == "laugh" { "ha ha ha ha" } else { "have you ever seen a finer evening" });
        }
        let mouth = eye.at + (at + Vec3::Y * 1.5).wide();
        page.play(name, Heard { pitch: 0.88 + 0.26 * own, ..from(mouth, 0.8) });
    }
}

impl SquareView {
    /// The town behind the houses, and the shops.
    fn around(&mut self, session: &Session<Square>, eye: &Spot, now: f64, page: &mut Page) {
        // What is streets away comes over the roofs, from one side and as loud as its text says. So it stands close by for
        // the ear, and only its direction is right.
        let over_roofs = |way: Vec3, loud: f32| Heard { loud, ..Heard::from(eye.turn.inverse().turn(way)) };
        // By the time of the world, so everybody hears the same stroke. Those missed while the page slept are not made up.
        let hours = (now / HOUR).floor();
        let struck = (((now - hours * HOUR) / STROKE).floor() + 1.0).min(STROKES);
        let strokes = (hours * STROKES + struck) as u64;
        if strokes != self.strokes {
            let first = self.strokes == 0;
            self.strokes = strokes;
            if !first {
                page.play("bell", over_roofs(Vec3::new(2.0, 1.0, -3.0), 0.8));
            }
        }
        if now < self.town {
            return;
        }
        self.town = now + f64::from(self.random.between(1.5, 7.0));
        let side = self.random.between(0.0, std::f32::consts::TAU);
        let way = Vec3::new(sin(side), 0.6, cos(side)) * 3.0;
        match self.random.below(8) {
            0 => page.play("dog", over_roofs(way, 0.25)),
            1 | 2 => page.play("dove", over_roofs(way, self.random.between(0.3, 0.7))),
            _ => {
                let shop = FRONTS.iter().position(|name| *name == "shop").unwrap_or(0) as u32;
                let shops = session.seen::<Front>(eye, now).filter(|(_, front, ..)| front.kind == shop);
                let shops: Vec<Vec3> =
                    shops.map(|(_, _, at, _)| at).filter(|at| at.length() < 25.0).collect();
                if shops.is_empty() {
                    return;
                }
                let at = shops[self.random.below(shops.len() as u32) as usize] + Vec3::Y;
                page.play("cups", Heard::from(eye.turn.inverse().turn(at)));
            }
        }
    }
}

/// Everybody on the square. Your own body is only in mirrors and shadows. Says where feet came down and how loud.
fn everybody(
    folk: &Folk,
    (figures, faces): (&mut Figures, &mut BTreeMap<u64, Face>),
    session: &Session<Square>,
    eye: &Spot,
    now: f64,
    seconds: f32,
    scene: &mut Scene,
) -> Vec<(DVec3, f32)> {
    let mut steps = Vec::new();
    let world = &session.world;
    let space = world.derived_before::<Space>();
    for (who, person, at, turn) in session.seen::<Person>(eye, now) {
        let Some(spot) = session.shown(who, now) else { continue };
        let ground = |from: DVec3, to: DVec3| {
            let start = Spot { at: from, place: spot.place, turn: Quat::NONE };
            let way = (to - from).narrow();
            let hit = space.as_ref()?.ray(world, &start, way, What::layers(layer::SOLID).but(who))?;
            Some((from + (way * hit.part).wide(), hit.normal))
        };
        let walker = world.get_or_default::<Walker>(who);
        let kind = (person.kind as usize).min(folk.kinds.len() - 1);
        let mut bones =
            figures.show(&folk.build, who, &Now { spot, walker, act: Act::Free }, seconds, ground);
        let turn = turn * spot.turn.inverse() * figures.turn(who).unwrap_or(spot.turn);
        let hidden = who == session.me;
        if at.length() < NEAR {
            let loud = (0.2 + 0.09 * walker.velocity.length()) * if hidden { 0.8 } else { 1.0 };
            steps.extend(figures.steps(who).iter().map(|foot| (*foot, loud)));
        }
        let [short, tall] = TALL[kind];
        let size = short + (tall - short) * (who.to_bits() % 11) as f32 / 10.0;
        if at.length() < NEAR && !hidden {
            // Whoever comes close is looked at, if the head can turn that far.
            let me = turn.inverse().turn(-at) * (1.0 / size);
            let looks_at = (at.length() < 4.5 && me.z < 0.0).then_some(me);
            let mood = Mood { joy: 0.15 + 0.35 * (who.to_bits() % 5) as f32 / 4.0, ..Mood::default() };
            let face = faces
                .entry(who.to_bits())
                .or_insert_with(|| Face::new(who.to_bits()).with(Features::of(who.to_bits())));
            face.step(&folk.rig, looks_at, &mood, seconds, &mut bones);
        } else {
            faces.remove(&who.to_bits());
        }
        let scale = Vec3::new(size, size, size);
        let looks =
            Body { id: who.to_bits(), at, turn, scale, tint: person.color, hidden, ..Body::default() };
        folk.kinds[kind].show(scene, looks, bones);
    }
    figures.forget(seconds);
    steps
}

#[cfg(target_arch = "wasm32")]
das_client::play!(SquareView);
