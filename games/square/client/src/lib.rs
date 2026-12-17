//! What the people on the square look like, and how a visitor moves.

use das_client::{Action, Bursts, Camera, Controls, Heard, Loaded, Models, Page, Session, View};
use das_ears::Ears;
use das_entity::{Entity, World};
use das_figures::{Act, Build, Figures, Now};
use das_math::{DVec3, Quat, Random, Vec3, cos, sin};
use das_movement::{Legs, Walker, eyes_after};
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::{Body, Jet, Scene};
use square_shared::{Input, Person, Square, button};

const MOUSE_SPEED: f32 = 0.0022;

const ACTIONS: &[Action] = &[
    Action { name: "ahead", says: "Walk ahead", keys: &["KeyW", "StickUp"] },
    Action { name: "back", says: "Walk back", keys: &["KeyS", "StickDown"] },
    Action { name: "left", says: "Walk left", keys: &["KeyA", "StickLeft"] },
    Action { name: "right", says: "Walk right", keys: &["KeyD", "StickRight"] },
    Action { name: "jump", says: "Jump", keys: &["Space", "PadA"] },
    Action { name: "run", says: "Run", keys: &["ShiftLeft", "LeftStick"] },
];

/// The two kinds of bodies, once the page has started. See [`Person::kind`](square_shared::Person).
type Bodies = [(Loaded, Build); 2];

pub struct SquareView {
    left: f32,
    up: f32,
    bodies: Option<Bodies>,
    figures: Figures,
    before: f64,
    specks: Bursts,
    ears: Ears,
    random: Random,
    /// When somebody says something next.
    chat: f64,
}

/// The voices of people and water of the fountain, which stands in the middle of the square.
const CROWD: u32 = 1;
const FOUNTAIN: u32 = 2;
const JETS: u8 = 8;
/// Metres to whom one can hear by themselves.
const NEAR: f32 = 13.0;

impl Default for SquareView {
    fn default() -> Self {
        Self {
            left: 0.0,
            up: 0.0,
            bodies: None,
            figures: Figures::default(),
            before: 0.0,
            specks: Bursts::default(),
            ears: Ears::default(),
            random: Random::new(5),
            chat: 0.0,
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
        let texts = [
            (include_str!("../../../farreach/client/models/suit.model"), "people", "suit"),
            (include_str!("../../../lowlight/client/models/warden.model"), "wardens", "warden"),
        ];
        let mut body = |(text, file, shape)| -> Result<(Loaded, Build), String> {
            let mut body = models.add(text)?;
            body.wear(&models.pack(file), shape);
            let build = Build::new(&body.model)?;
            Ok((body, build))
        };
        let [light, heavy] = texts;
        self.bodies = Some([body(light)?, body(heavy)?]);
        Ok(())
    }

    fn look(&mut self, controls: &Controls, _: &World, _: Entity) {
        self.left -= controls.mouse.0 * MOUSE_SPEED;
        self.up -= controls.mouse.1 * MOUSE_SPEED;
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
        let Some(Camera { spot: eye, .. }) = self.camera(session, now) else { return };
        let seconds = ((now - self.before) as f32).clamp(0.0, 0.1);
        self.before = now;
        let Some(bodies) = &self.bodies else { return };
        let people = session.world.view::<&Person>().count();
        page.set("people", people.to_string());
        let steps = everybody(bodies, &mut self.figures, session, &eye, now, seconds, scene);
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
        let ears = self.ears.clone();
        let from = |at: DVec3, loud: f32| ears.heard(world, space.as_deref(), eye, at, loud, solid);
        page.keep_playing(FOUNTAIN, "fountain", from(DVec3::new(0.0, 1.4, 0.0), 1.0));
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
        let name = match (self.random.below(9), who.to_bits() % 2) {
            (0, _) => "laugh",
            (_, 0) => "chat_low",
            _ => "chat_high",
        };
        let mouth = eye.at + (at + Vec3::Y * 1.5).wide();
        page.play(name, Heard { pitch: 0.88 + 0.26 * own, ..from(mouth, 0.8) });
    }
}

/// Everybody on the square. Your own body is only in mirrors and shadows. Says where feet came down and how loud.
fn everybody(
    bodies: &Bodies,
    figures: &mut Figures,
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
        let (body, build) = &bodies[person.kind.min(1) as usize];
        let bones = figures.show(build, who, &Now { spot, walker, act: Act::Free }, seconds, ground);
        let turn = turn * spot.turn.inverse() * figures.turn(who).unwrap_or(spot.turn);
        let hidden = who == session.me;
        if at.length() < NEAR {
            let loud = (0.2 + 0.09 * walker.velocity.length()) * if hidden { 0.8 } else { 1.0 };
            steps.extend(figures.steps(who).iter().map(|foot| (*foot, loud)));
        }
        let looks = Body { id: who.to_bits(), at, turn, tint: person.color, hidden, ..Body::default() };
        body.show(scene, looks, bones);
    }
    figures.forget(seconds);
    steps
}

#[cfg(target_arch = "wasm32")]
das_client::play!(SquareView);
