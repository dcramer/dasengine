//! What Rooms looks like and how it is controlled.

use das_cameras::Follow;
use das_client::{Action, Camera, Controls, Loaded, Models, Page, Session, View};
use das_entity::{Entity, World};
use das_figures::{Act, Build, Figures, Now};
use das_math::{DVec3, Quat, Vec3};
use das_movement::{Legs, Walker, eyes_after};
use das_physics::{Space, What, layer};
use das_place::Spot;
use das_render::{Body, Pack, Scene};
use rooms_shared::{Guest, Input, Rock, Rooms, button};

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
    seconds: f32,
    folk: Option<(Vec<Loaded>, Build)>,
    figures: Figures,
}

impl RoomsView {
    fn eyes(&self, session: &Session<Rooms>, now: f64) -> Option<Spot> {
        let (world, me) = (&session.world, session.me);
        let body = session.shown(me, now)?;
        let (walker, legs) = (world.get_or_default::<Walker>(me), world.get_or_default::<Legs>(me));
        Some(eyes_after(&body, &walker, &legs, self.left, self.up))
    }

    /// Everybody walks on what is under them, also in a room that turns.
    fn people(&mut self, session: &Session<Rooms>, eye: &Spot, now: f64, scene: &mut Scene) {
        let Some((kinds, build)) = &self.folk else { return };
        let world = &session.world;
        let space = world.derived_before::<Space>();
        for (who, guest, at, turn) in session.seen::<Guest>(eye, now) {
            let Some(spot) = session.shown(who, now) else { continue };
            let ground = |from: DVec3, to: DVec3| {
                let start = Spot { at: from, place: spot.place, turn: Quat::NONE };
                let way = (to - from).narrow();
                let hit = space.as_ref()?.ray(world, &start, way, What::layers(layer::SOLID).but(who))?;
                Some((from + (way * hit.part).wide(), hit.normal))
            };
            let walker = world.get_or_default::<Walker>(who);
            let does = Now { spot, walker, act: Act::Free };
            let bones = self.figures.show(build, who, &does, self.seconds, ground);
            let turn = turn * spot.turn.inverse() * self.figures.turn(who).unwrap_or(spot.turn);
            // Your own is only in mirrors and shadows, unless you look from behind.
            let hidden = who == session.me && !self.from_behind;
            let body = Body { id: who.to_bits(), at, turn, tint: guest.color, hidden, ..Body::default() };
            kinds[(who.to_bits() % 4) as usize].show(scene, body, bones);
        }
        self.figures.forget(self.seconds);
    }
}

impl View for RoomsView {
    type Game = Rooms;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, models: &mut Models, _: &mut Page) -> Result<(), String> {
        self.yard = models.pack("yard");
        let (pack, mut kinds) = (models.pack("folk"), Vec::new());
        for name in ["coat", "jacket", "scarf", "lady"] {
            let mut body = models.add(include_str!("../../../square/client/models/folk.model"))?;
            body.wear(&pack, name);
            kinds.push(body);
        }
        let build = Build::new(&kinds[0].model)?;
        self.folk = Some((kinds, build));
        Ok(())
    }

    fn look(&mut self, controls: &Controls, _: &World, _: Entity) {
        self.left += controls.turn().0;
        self.up += controls.turn().1;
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
        let Some(Camera { spot: eye, .. }) = self.camera(session, now) else { return };
        if let Some(eyes) = self.eyes(session, now) {
            let seconds = (now - std::mem::replace(&mut self.shown_at, now)) as f32;
            self.follow.step(&session.world, &eyes, session.me, seconds);
            self.seconds = seconds.clamp(0.0, 0.1);
        }
        self.people(session, &eye, now, scene);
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
