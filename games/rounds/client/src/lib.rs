//! What Rounds looks and sounds like, and how it is controlled. Nothing here decides anything: the server does.

use das_client::{Action, Camera, Controls, Heard, Models, Page, Session, View};
use das_entity::{Entity, World};
use das_math::Vec3;
use das_movement::{Legs, Walker, eyes_after};
use das_place::seen_from;
use das_render::Scene;
use rounds_shared::{Gathered, Input, Points, Round, Rounds, button};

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
pub struct RoundsView {
    /// Looked since the last tick. Shown at once, and part of the next input.
    left: f32,
    up: f32,
    /// When the last picture was, and how far we walked since the last step.
    before: f64,
    walked: f32,
}

/// Metres from one step to the next.
const STEP: f32 = 1.3;

impl View for RoundsView {
    type Game = Rounds;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, _: &mut Models, page: &mut Page) -> Result<(), String> {
        page.load_sounds(include_str!("../sounds/rounds.sounds"))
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

    fn camera(&self, session: &Session<Rounds>, now: f64) -> Option<Camera> {
        let (world, me) = (&session.world, session.me);
        let body = session.shown(me, now)?;
        let (walker, legs) = (world.get_or_default::<Walker>(me), world.get_or_default::<Legs>(me));
        Some(Camera { spot: eyes_after(&body, &walker, &legs, self.left, self.up), field_of_view: 1.2 })
    }

    /// Everything with a `Shape` and every `Lamp` is in the picture already. Here goes what is more than that, and
    /// what the page says.
    fn show(&mut self, session: &Session<Rounds>, now: f64, _: &mut Scene, page: &mut Page) {
        let world = &session.world;
        page.set("points", world.get_or_default::<Points>(session.me).points.to_string());
        let round =
            world.only::<Round>().map(|round| world.get_or_default::<Round>(round)).unwrap_or_default();
        page.set("left", format!("{:.0}", round.seconds_left.ceil()));
        let news = match round.winner {
            Entity::NONE => "",
            winner if winner == session.me => "You won the last round",
            _ => "Somebody else won the last round",
        };
        page.set("news", news);
        let Some(Camera { spot: eye, .. }) = self.looks_from(session, now) else { return };
        page.keep_playing(1, "wind", Heard::default());
        let walker = world.get_or_default::<Walker>(session.me);
        let seconds = (now - self.before).clamp(0.0, 0.1) as f32;
        self.before = now;
        if walker.air_time == 0.0 {
            self.walked += walker.velocity.length() * seconds;
        }
        if self.walked > STEP {
            self.walked = 0.0;
            page.play("step", Heard { loud: 0.7, ..Heard::from(Vec3::new(0.0, -1.6, 0.0)) });
        }
        for (spot, gathered) in session.happening::<Gathered>() {
            let at = (seen_from(world, &spot, eye.place).0 - eye.at).narrow();
            let pitch = 1.0 + gathered.worth as f32 * 0.1;
            page.play("gather", Heard { pitch, ..Heard::from(eye.turn.inverse().turn(at)) });
        }
    }
}

#[cfg(target_arch = "wasm32")]
das_client::play!(RoundsView);
