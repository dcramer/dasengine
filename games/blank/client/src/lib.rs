//! What Blank looks and sounds like, and how it is controlled. Nothing here decides anything: the server does.

use blank_shared::{Blank, Gathered, Input, Points, button};
use das_client::{Action, Camera, Controls, Heard, Models, Page, Session, View};
use das_entity::{Entity, World};
use das_movement::{Legs, Walker, eyes_after};
use das_place::seen_from;
use das_render::Scene;

/// What the player can do. They can choose other keys.
const ACTIONS: &[Action] = &[
    Action { name: "ahead", says: "Walk ahead", keys: &["KeyW", "StickUp"] },
    Action { name: "back", says: "Walk back", keys: &["KeyS", "StickDown"] },
    Action { name: "left", says: "Walk left", keys: &["KeyA", "StickLeft"] },
    Action { name: "right", says: "Walk right", keys: &["KeyD", "StickRight"] },
    Action { name: "jump", says: "Jump", keys: &["Space", "PadA"] },
    Action { name: "run", says: "Run", keys: &["ShiftLeft", "LeftStick"] },
];

#[derive(Default)]
pub struct BlankView {
    /// Looked since the last tick. Shown at once, and part of the next input.
    left: f32,
    up: f32,
    /// When the last picture was, and how many metres the player walked since their last step.
    before: f64,
    walked: f32,
}

/// One step every this many metres.
const STRIDE: f32 = 1.5;
/// Tells sounds that go on apart from each other.
const WIND: u32 = 1;

impl View for BlankView {
    type Game = Blank;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, _: &mut Models, page: &mut Page) -> Result<(), String> {
        page.load_sounds(include_str!("../sounds/blank.sounds"))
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

    fn camera(&self, session: &Session<Blank>, now: f64) -> Option<Camera> {
        let (world, me) = (&session.world, session.me);
        let body = session.shown(me, now)?;
        let (walker, legs) = (world.get_or_default::<Walker>(me), world.get_or_default::<Legs>(me));
        Some(Camera { spot: eyes_after(&body, &walker, &legs, self.left, self.up), field_of_view: 1.2 })
    }

    /// Everything with a `Shape` and every `Lamp` is in the picture already. Here goes what is more than that, and
    /// what the page says.
    fn show(&mut self, session: &Session<Blank>, now: f64, _: &mut Scene, page: &mut Page) {
        let world = &session.world;
        page.set("points", world.get_or_default::<Points>(session.me).points.to_string());
        let Some(Camera { spot: eye, .. }) = self.looks_from(session, now) else { return };
        page.keep_playing(WIND, "wind", Heard::default());
        // Their own steps, for as long as there is ground below.
        let walker = world.get_or_default::<Walker>(session.me);
        let speed = if walker.air_time < 0.1 { walker.velocity.length() } else { 0.0 };
        self.walked += speed * (now - self.before).clamp(0.0, 0.1) as f32;
        self.before = now;
        if self.walked > STRIDE {
            self.walked = 0.0;
            page.play("step", Heard { loud: 0.4 + speed * 0.08, ..Heard::default() });
        }
        for (spot, gathered) in session.happening::<Gathered>() {
            let at = (seen_from(world, &spot, eye.place).0 - eye.at).narrow();
            let pitch = 1.0 + gathered.worth as f32 * 0.1;
            page.play("gather", Heard { pitch, ..Heard::from(eye.turn.inverse().turn(at)) });
        }
    }
}

#[cfg(target_arch = "wasm32")]
das_client::play!(BlankView);
