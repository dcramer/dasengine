//! What Rooms looks like and how it is controlled.

use das_client::{Camera, Controls, Models, Page, Session, View};
use das_entity::{Entity, World};
use das_math::Vec3;
use das_movement::{Legs, Walker, eyes_after};
use das_render::{Body, Item, Pack, Scene};
use rooms_shared::{Input, Rock, Rooms, button};

/// Radians for each point of mouse movement.
const MOUSE_SPEED: f32 = 0.0022;

#[derive(Default)]
pub struct RoomsView {
    /// Looked since the last tick. Shown at once, and part of the next input.
    left: f32,
    up: f32,
    yard: Pack,
}

impl View for RoomsView {
    type Game = Rooms;

    fn start(&mut self, models: &mut Models, _: &mut Page) -> Result<(), String> {
        self.yard = models.pack("yard");
        Ok(())
    }

    fn look(&mut self, controls: &Controls, _: &World, _: Entity) {
        self.left -= controls.mouse.0 * MOUSE_SPEED;
        self.up -= controls.mouse.1 * MOUSE_SPEED;
    }

    fn control(&mut self, controls: &Controls, _: &World, _: Entity) -> Input {
        Input {
            right: controls.axis("KeyD", "KeyA"),
            ahead: controls.axis("KeyW", "KeyS"),
            look_left: std::mem::take(&mut self.left),
            look_up: std::mem::take(&mut self.up),
            buttons: controls.buttons(&[
                ("Space", button::JUMP),
                ("ShiftLeft", button::RUN),
                ("ControlLeft", button::CROUCH),
                ("KeyC", button::CROUCH),
            ]),
        }
    }

    fn camera(&self, session: &Session<Rooms>, now: f64) -> Option<Camera> {
        let (world, me) = (&session.world, session.me);
        let body = session.shown(me, now)?;
        let (walker, legs) = (world.get_or_default::<Walker>(me), world.get_or_default::<Legs>(me));
        Some(Camera { spot: eyes_after(&body, &walker, &legs, self.left, self.up), field_of_view: 1.2 })
    }

    fn show(&mut self, session: &Session<Rooms>, now: f64, scene: &mut Scene, _: &mut Page) {
        // A visor, so that you can see which way others face.
        let Some(Camera { spot: eye, .. }) = self.camera(session, now) else { return };
        let visors = session.seen::<Walker>(&eye, now).filter(|(who, ..)| *who != session.me);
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
