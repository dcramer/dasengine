//! What the people on the square look like, and how a visitor moves.

use das_client::{Action, Camera, Controls, Loaded, Models, Page, Session, View};
use das_entity::{Entity, World};
use das_figures::{Act, Build, Figures, Now};
use das_math::{DVec3, Quat};
use das_movement::{Legs, Walker, eyes_after};
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::{Body, Scene};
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

#[derive(Default)]
pub struct SquareView {
    left: f32,
    up: f32,
    bodies: Option<Bodies>,
    figures: Figures,
    before: f64,
}

impl View for SquareView {
    type Game = Square;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, models: &mut Models, _: &mut Page) -> Result<(), String> {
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
        everybody(bodies, &mut self.figures, session, &eye, now, seconds, scene);
    }
}

/// Everybody on the square. Your own body is only in mirrors and shadows.
fn everybody(
    bodies: &Bodies,
    figures: &mut Figures,
    session: &Session<Square>,
    eye: &Spot,
    now: f64,
    seconds: f32,
    scene: &mut Scene,
) {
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
        let looks = Body { id: who.to_bits(), at, turn, tint: person.color, hidden, ..Body::default() };
        body.show(scene, looks, bones);
    }
    figures.forget(seconds);
}

#[cfg(target_arch = "wasm32")]
das_client::play!(SquareView);
