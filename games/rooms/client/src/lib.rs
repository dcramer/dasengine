//! What Rooms looks like and how it is controlled.

use das_cameras::Follow;
use das_client::{Action, Camera, Controls, Models, Page, Session, View};
use das_entity::{Entity, World};
use das_math::Vec3;
use das_movement::{Legs, Walker, eyes_after};
use das_place::Spot;
use das_render::{Body, Item, Pack, Scene};
use rooms_shared::{Input, Rock, Rooms, button};

/// Radians for each point of mouse movement.
const MOUSE_SPEED: f32 = 0.0022;

/// What the player can do. They can choose other keys.
const ACTIONS: &[Action] = &[
    Action { name: "ahead", says: "Walk ahead", keys: &["KeyW", "StickUp"] },
    Action { name: "back", says: "Walk back", keys: &["KeyS", "StickDown"] },
    Action { name: "left", says: "Walk left", keys: &["KeyA", "StickLeft"] },
    Action { name: "right", says: "Walk right", keys: &["KeyD", "StickRight"] },
    Action { name: "jump", says: "Jump", keys: &["Space", "PadA"] },
    Action { name: "run", says: "Run", keys: &["ShiftLeft", "LeftStick"] },
    Action { name: "crouch", says: "Crouch", keys: &["ControlLeft", "KeyC", "PadB"] },
    Action { name: "view", says: "From behind, or not", keys: &["KeyV", "PadY"] },
];

#[derive(Default)]
pub struct RoomsView {
    /// Looked since the last tick. Shown at once, and part of the next input.
    left: f32,
    up: f32,
    yard: Pack,
    follow: Follow,
    from_behind: bool,
    shown_at: f64,
}

impl RoomsView {
    fn eyes(&self, session: &Session<Rooms>, now: f64) -> Option<Spot> {
        let (world, me) = (&session.world, session.me);
        let body = session.shown(me, now)?;
        let (walker, legs) = (world.get_or_default::<Walker>(me), world.get_or_default::<Legs>(me));
        Some(eyes_after(&body, &walker, &legs, self.left, self.up))
    }
}

impl View for RoomsView {
    type Game = Rooms;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, models: &mut Models, _: &mut Page) -> Result<(), String> {
        self.yard = models.pack("yard");
        Ok(())
    }

    fn look(&mut self, controls: &Controls, _: &World, _: Entity) {
        self.left -= controls.mouse.0 * MOUSE_SPEED;
        self.up -= controls.mouse.1 * MOUSE_SPEED;
        if controls.struck.contains("view") {
            self.from_behind = !self.from_behind;
            self.follow.cut();
        }
    }

    fn control(&mut self, controls: &Controls, _: &World, _: Entity) -> Input {
        Input {
            right: controls.axis("right", "left"),
            ahead: controls.axis("ahead", "back"),
            look_left: std::mem::take(&mut self.left),
            look_up: std::mem::take(&mut self.up),
            buttons: controls.buttons(&[
                ("jump", button::JUMP),
                ("run", button::RUN),
                ("crouch", button::CROUCH),
            ]),
        }
    }

    fn camera(&self, session: &Session<Rooms>, now: f64) -> Option<Camera> {
        let mut spot = self.eyes(session, now)?;
        if self.from_behind {
            spot = self.follow.spot(&session.world, &spot, session.me);
        }
        Some(Camera { spot, field_of_view: 1.2 })
    }

    fn sees_itself(&self) -> bool {
        self.from_behind
    }

    fn show(&mut self, session: &Session<Rooms>, now: f64, scene: &mut Scene, _: &mut Page) {
        // A visor, so that you can see which way others face.
        let Some(Camera { spot: eye, .. }) = self.camera(session, now) else { return };
        if let Some(eyes) = self.eyes(session, now) {
            let seconds = (now - std::mem::replace(&mut self.shown_at, now)) as f32;
            self.follow.step(&session.world, &eyes, session.me, seconds);
        }
        let visors =
            session.seen::<Walker>(&eye, now).filter(|(who, ..)| self.from_behind || *who != session.me);
        scene.items.extend(visors.map(|(who, _, at, turn)| Item {
            id: who.to_bits() ^ 1 << 63,
            at: at + turn.turn(Vec3::new(0.0, Legs::default().eyes - 0.05, -0.24)),
            turn,
            size: Vec3::new(0.46, 0.18, 0.3),
            rounding: 0.08,
            color: Vec3::new(0.05, 0.06, 0.08),
            roughness: 0.12,
            ..Item::default()
        }));
        // It arrives while people play already.
        let rocks = session.seen::<Rock>(&eye, now).filter_map(|(id, rock, at, turn)| {
            let mesh = self.yard.mesh("rock", at.length() / rock.size)?;
            let scale = Vec3::new(rock.size, rock.size, rock.size);
            Some(Body { id: id.to_bits(), mesh, at, turn, scale, ..Body::default() })
        });
        scene.bodies.extend(rocks);
    }
}

#[cfg(target_arch = "wasm32")]
das_client::play!(RoomsView);
