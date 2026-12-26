//! What Rooms looks like and how it is controlled.

use das_cameras::{Director, Follow, Seen};
use das_client::{Action, Camera, Controls, Heard, Loaded, Models, Page, Session, View};
use das_ears::Ears;
use das_entity::{Entity, World};
use das_figures::{Act, Build, Figures, Now};
use das_game::{Shape, material};
use das_math::{DVec3, Quat, Vec3};
use das_movement::{EasedSteps, Legs, Walker, eyes_after};
use das_physics::{Collider, Space, What, layer};
use das_place::{Place, Spot, seen_from};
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
    Action { name: "watch", says: "Watch the others, or not", keys: &["KeyB", "PadX"] },
];

#[derive(Default)]
pub struct RoomsView {
    /// Looked since the last tick. Shown at once, and part of the next input.
    left: f32,
    up: f32,
    stairs: EasedSteps,
    yard: Pack,
    follow: Follow,
    from_behind: bool,
    refocus: f32,
    /// Shows whoever does the most, while somebody only watches.
    director: Option<Director>,
    shown_at: f64,
    seconds: f32,
    folk: Option<(Vec<Loaded>, Build)>,
    figures: Figures,
    ears: Ears,
    /// Where feet came down in this picture, how loud, and on what.
    steps: Vec<(Spot, f32, &'static str)>,
}

/// Nobody hears steps from further away, in metres.
const STEPS: f32 = 25.0;
const WIND: u32 = 1;
const REFOCUS_SECONDS: f32 = 0.18;

/// Everybody else, for a camera that watches. Nobody fights here, so it is about who moves.
fn others(session: &Session<Rooms>, now: f64) -> Vec<Seen> {
    let world = &session.world;
    let all = world.view::<(&Walker, &Legs)>().filter(|(who, _)| *who != session.me);
    all.filter_map(|(who, (walker, legs))| {
        let eyes = eyes_after(&session.shown(who, now)?, walker, legs, 0.0, 0.0);
        Some(Seen { who, side: 0, eyes, busy: walker.velocity.length() / 6.0 })
    })
    .collect()
}

impl RoomsView {
    fn eyes(&self, session: &Session<Rooms>, now: f64) -> Option<Spot> {
        let (world, me) = (&session.world, session.me);
        let body = session.shown(me, now)?;
        let (walker, legs) = (world.get_or_default::<Walker>(me), world.get_or_default::<Legs>(me));
        let mut eyes = eyes_after(&body, &walker, &legs, self.left, self.up);
        eyes.at += self.stairs.at(&body, walker.surface, now).wide();
        Some(eyes)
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
            if at.length() < STEPS {
                let loud = 0.2 + 0.09 * walker.velocity.length();
                for foot in self.figures.steps(who) {
                    let below =
                        Spot { at: foot + (Vec3::Y * 0.3).wide(), place: spot.place, turn: Quat::NONE };
                    let on = space.as_ref().and_then(|space| {
                        space.ray(world, &below, Vec3::Y * -0.8, What::layers(layer::SOLID).but(who))
                    });
                    let made_of = on.and_then(|on| world.get::<Shape>(on.entity)).map(|shape| shape.material);
                    self.steps.push((below, loud, step_on(made_of)));
                }
            }
            let turn = turn * spot.turn.inverse() * self.figures.turn(who).unwrap_or(spot.turn);
            // Your own is only in mirrors and shadows, unless you look from behind.
            let hidden = who == session.me && !self.sees_itself() && session.film.is_none();
            let body = Body { id: who.to_bits(), at, turn, tint: guest.color, hidden, ..Body::default() };
            kinds[(who.to_bits() % 4) as usize].show(scene, body, bones);
        }
        self.figures.forget(self.seconds);
    }

    /// Steps, wind, and the motor of everything that turns or rises.
    fn hear(&mut self, session: &Session<Rooms>, eye: &Spot, now: f64, page: &mut Page) {
        let world = &session.world;
        let space = world.derived_before::<Space>();
        let solid = What::layers(layer::SOLID);
        let mut open = 1.0;
        if let Some(space) = &space {
            let room = self.ears.listen(world, space, eye, now, solid);
            open = room.open;
            page.room(room);
        }
        let from = |spot: &Spot, loud: f32| {
            let at = seen_from(world, spot, eye.place).0;
            self.ears.heard(world, space.as_deref(), eye, at, loud, solid)
        };
        for (spot, loud, name) in &self.steps {
            page.play(name, from(spot, *loud));
        }
        self.steps.clear();
        page.keep_playing(WIND, "wind", Heard { loud: 0.25 + 0.75 * open, ..Heard::default() });
        for (who, (place, spot)) in world.view::<(&Place, &Spot)>() {
            // Under its floor.
            let below = Spot { at: DVec3::new(0.0, 0.3, 0.0), place: who, turn: Quat::NONE };
            let id = 1 << 28 | who.to_bits() as u32;
            if place.spin.length() > 0.01 {
                page.keep_playing(id, "turns", from(&below, 0.8));
            } else if place.velocity.length() > 0.01 && !spot.place.is_none() {
                let pitch = if place.velocity.y > 0.0 { 1.0 } else { 0.86 };
                page.keep_playing(id, "lifts", Heard { pitch, ..from(&below, 0.7) });
            }
        }
    }
}

/// Mark the sliding panel ahead while there is still time to see it before it opens.
fn highlight_door(world: &World, me: Entity, eye: &Spot, scene: &mut Scene) {
    let Some(space) = world.derived_before::<Space>() else { return };
    let what = What::layers(layer::SOLID | layer::BODY).but(me);
    if let Some(hit) = space.ray(world, eye, eye.turn.forward() * 6.0, what)
        && let Some(solid) = world.get::<Collider>(hit.entity)
        && solid.layers & layer::DOOR != 0
        && let Some(panel) = scene.items.iter_mut().find(|item| item.id == hit.entity.to_bits())
    {
        panel.highlight = Vec3::new(0.85, 0.72, 0.45);
    }
}

/// The sound of a step on what something is made of.
fn step_on(made_of: Option<u32>) -> &'static str {
    match made_of {
        Some(material::WOOD) => "step_wood",
        Some(material::PLATES | material::GRATE) => "step_steel",
        _ => "step_stone",
    }
}

impl View for RoomsView {
    type Game = Rooms;

    fn actions() -> &'static [Action] {
        ACTIONS
    }

    fn start(&mut self, models: &mut Models, page: &mut Page) -> Result<(), String> {
        self.yard = models.pack("yard");
        page.load_clips("rooms");
        page.load_sounds(include_str!("../sounds/rooms.sounds"))?;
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
            self.refocus = REFOCUS_SECONDS;
        }
        if controls.struck.contains("watch") {
            self.director = if self.director.is_some() { None } else { Some(Director::default()) };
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
        if let Some(shown) = self.director.and_then(|it| it.spot(&session.world, &others(session, now))) {
            spot = shown;
        } else if self.from_behind {
            spot = self.follow.spot(&session.world, &spot, session.me);
        }
        Some(Camera { spot, field_of_view: 1.2 })
    }

    fn sees_itself(&self) -> bool {
        self.from_behind || self.director.is_some()
    }

    fn show(&mut self, session: &Session<Rooms>, now: f64, scene: &mut Scene, page: &mut Page) {
        let Some(Camera { spot: eye, .. }) = self.looks_from(session, now) else { return };
        if let Some(eyes) = self.eyes(session, now) {
            let seconds = (now - std::mem::replace(&mut self.shown_at, now)) as f32;
            self.follow.step(&session.world, &eyes, session.me, seconds);
            self.seconds = seconds.clamp(0.0, 0.1);
            if let Some(director) = &mut self.director {
                director.step(&session.world, &others(session, now), self.seconds);
            }
        }
        // The lens settles after switching between the player's eyes and the camera behind them.
        if self.refocus > 0.0 {
            if self.director.is_none() && session.film.is_none() {
                let left = self.refocus / REFOCUS_SECONDS;
                scene.look.blur = scene.look.blur.max(0.004 * left * left);
            }
            self.refocus -= self.seconds;
        }
        self.people(session, &eye, now, scene);
        self.hear(session, &eye, now, page);
        if self.director.is_none() && session.film.is_none() {
            highlight_door(&session.world, session.me, &eye, scene);
        }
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

#[test]
fn only_a_door_in_reach_and_in_sight_lights_up() {
    use das_render::{Eye, Item};

    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    das_physics::register(&mut world);
    let place = world.spawn((Spot::default(), Place::default()));
    let at = |z| Spot { at: DVec3::Z * z, place, ..Spot::default() };
    let panel = Collider { layers: layer::SOLID | layer::DOOR, ..Collider::default() };
    let door = world.spawn((at(0.0), panel));
    world.refresh::<Space>();
    let highlight = |world: &World, z| {
        let mut scene = Scene::empty(Eye { turn: Quat::NONE, field_of_view: 1.2, at: at(z).at });
        scene.items.push(Item { id: door.to_bits(), ..Item::default() });
        highlight_door(world, Entity::NONE, &at(z), &mut scene);
        scene.items[0].highlight
    };
    assert_ne!(highlight(&world, 4.0), Vec3::ZERO);
    assert_eq!(highlight(&world, 8.0), Vec3::ZERO, "the door is too far away");
    world.spawn((at(2.0), Collider::default()));
    world.refresh::<Space>();
    assert_eq!(highlight(&world, 4.0), Vec3::ZERO, "a wall is in the way");
}
