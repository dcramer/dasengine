use crate::{Models, Page, Session};
use das_entity::{Entity, World};
use das_game::{Game, Lamp, Shape, Surroundings};
use das_math::{Quat, Vec3};
use das_place::{Inside, Spot, seen_from, up_at};
use das_render::{Air, Dry, Eye, Item, Light, Look, MeshId, Packed, Scene, Sky};
use std::collections::BTreeSet;

/// A key, named by where it is on a US keyboard, so that WASD works on every layout.
pub type Key = String;

/// What the player is doing with the keyboard and mouse.
#[derive(Clone, Debug, Default)]
pub struct Controls {
    pub held: BTreeSet<Key>,
    /// Pressed since the last tick, even if already let go.
    pub pressed: BTreeSet<Key>,
    /// Keys that went down since the last look. For what happens on the screen, such as opening a menu.
    pub struck: BTreeSet<Key>,
    /// Mouse movement since the last look, in screen points.
    pub mouse: (f32, f32),
    /// Where a free mouse is: from -1 at the left and at the bottom to 1.
    pub pointer: (f32, f32),
    /// Notches of the wheel since the last look. More than 0 is away from you.
    pub wheel: f32,
    /// What the page asked for since the last look: buttons with `data-do`, and `name=value` from `data-keep`.
    pub asked: Vec<String>,
    /// The mouse turns the head. If not, a menu should be there.
    pub locked: bool,
    /// Width divided by height.
    pub aspect: f32,
}

impl Controls {
    pub fn is_down(&self, key: &str) -> bool {
        self.held.contains(key) || self.pressed.contains(key)
    }

    /// One bit for each pair whose key is down.
    pub fn buttons(&self, keys: &[(&str, u32)]) -> u32 {
        keys.iter().filter(|(key, _)| self.is_down(key)).fold(0, |all, (_, button)| all | button)
    }

    /// 1, 0 or -1.
    pub fn axis(&self, more: &str, less: &str) -> f32 {
        f32::from(i8::from(self.is_down(more)) - i8::from(self.is_down(less)))
    }
}

/// Where the player looks from.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub spot: Spot,
    /// Top to bottom, in radians.
    pub field_of_view: f32,
}

/// What a game looks like and how it is controlled. None of it can change what is true.
pub trait View: Default + 'static {
    type Game: Game;

    /// Once, before anything is shown: models for the graphics card, and sounds for the page.
    fn start(&mut self, _models: &mut Models, _page: &mut Page) -> Result<(), String> {
        Ok(())
    }

    /// Mouse movement, as soon as it happens.
    fn look(&mut self, controls: &Controls, world: &World, me: Entity);

    /// One tick's wish.
    fn control(&mut self, controls: &Controls, world: &World, me: Entity) -> <Self::Game as Game>::Input;

    /// Where to look from. `None` while there is nothing to see. [`Session::shown`] says where the player's own
    /// body is drawn.
    fn camera(&self, session: &Session<Self::Game>, now: f64) -> Option<Camera>;

    /// Changes or adds to what is drawn, and tells the page what to say.
    fn show(&mut self, _session: &Session<Self::Game>, _now: f64, _scene: &mut Scene, _page: &mut Page) {}

    /// Makes a mesh that [`show`](Self::show) asked for in `Scene::orders`. Runs on another thread, which knows
    /// nothing but these bytes.
    fn help(_order: &[u8]) -> Result<Packed, String> {
        Err("this game orders meshes, but its View has no help function that makes them".to_owned())
    }

    /// Such a mesh is there, and can be used from the next picture on.
    fn made(&mut self, _mesh: MeshId) {}
}

fn item(entity: Entity, shape: &Shape, at: Vec3, turn: Quat) -> Item {
    Item {
        id: entity.to_bits(),
        at: at + turn.turn(shape.middle),
        turn,
        size: shape.size,
        rounding: shape.rounding,
        color: shape.color,
        roughness: shape.roughness,
        metal: shape.metal,
        glow: shape.glow,
        lines: shape.lines,
        material: shape.material,
        clear: shape.clear,
    }
}

fn light(entity: Entity, lamp: &Lamp, at: Vec3, turn: Quat) -> Light {
    let Lamp { color, strength, reach, cone } = *lamp;
    let id = entity.to_bits();
    Light { id, at, color, strength, reach, way: turn.forward(), cone: cone.to_radians(), shadows: true }
}

/// The sun and the air belong to the nearest place around the eye that says anything about them. They turn when
/// the eye's own place does.
fn surroundings(world: &World, eye: &Spot, view_from: Eye) -> Scene {
    let mut place = eye.place;
    for _ in 0..16 {
        if world.has::<Surroundings>(place) {
            break;
        }
        place = world.get::<Spot>(place).map_or(Entity::NONE, |spot| spot.place);
    }
    let around = world.get_or_default::<Surroundings>(place);
    let turn_of = |place| seen_from(world, &Spot { place, turn: Quat::NONE, ..Spot::default() }, eye.place).1;
    let turn = turn_of(place);
    // The sun may belong to a place further out.
    let mut sun = turn.turn(around.sun);
    let mut outer = place;
    for _ in 0..16 {
        if sun != Vec3::ZERO {
            break;
        }
        outer = world.get::<Spot>(outer).map_or(Entity::NONE, |spot| spot.place);
        sun = turn_of(outer).turn(world.get_or_default::<Surroundings>(outer).sun);
    }
    let own = seen_from(world, eye, place).0;
    let up = up_at(world, place, own).unwrap_or(Vec3::Y);
    let wind = around.wind - up * around.wind.dot(up);
    Scene {
        wind: turn.turn(wind),
        sky: Sky {
            sun: sun.direction_or(Vec3::Y),
            sun_color: around.sun_color,
            sun_strength: around.sun_strength,
            up: turn.turn(up),
            above: around.above,
            horizon: around.horizon,
            ground: around.ground,
            strength: around.sky_strength,
            stars: around.stars,
        },
        air: Air { color: around.haze_color, haze: around.haze, low: around.haze_low },
        look: Look {
            darkest: around.darkest,
            brightest: around.brightest,
            adapts: around.adapts,
            ..Look::default()
        },
        ..Scene::empty(view_from)
    }
}

/// The room around the eye. A ship keeps the sea out, but a planet does not.
fn dry(world: &World, eye: &Spot) -> Option<Dry> {
    let room = world.get::<Inside>(eye.place).filter(|room| !room.loose)?;
    let middle = ((room.low + room.high) * 0.5).wide() - eye.at;
    Some(Dry { middle: middle.narrow(), turn: Quat::NONE, half: (room.high - room.low) * 0.5 })
}

/// Everything there is to see. `None` until the player is in the world.
pub fn scene<V: View>(view: &mut V, session: &Session<V::Game>, now: f64, page: &mut Page) -> Option<Scene> {
    let camera = view.camera(session, now)?;
    let eye = camera.spot;
    // Our own body would only be in the way.
    let shapes = session.seen::<Shape>(&eye, now).filter(|(entity, ..)| *entity != session.me);
    let view_from = Eye { turn: eye.turn, field_of_view: camera.field_of_view, at: eye.at };
    let mut scene = Scene {
        items: shapes.map(|(entity, shape, at, turn)| item(entity, shape, at, turn)).collect(),
        lights: session
            .seen::<Lamp>(&eye, now)
            .map(|(who, lamp, at, turn)| light(who, lamp, at, turn))
            .collect(),
        seconds: now,
        ..surroundings(&session.world, &eye, view_from)
    };
    view.show(session, now, &mut scene, page);
    if let Some(sea) = &mut scene.sea {
        sea.dry = sea.dry.or_else(|| dry(&session.world, &eye));
    }
    Some(scene)
}

/// A world that stands still, from any side. For tools and tests.
pub fn still(world: &World, camera: &Camera) -> Scene {
    let eye = camera.spot;
    let from_eye = |spot: &Spot| {
        let (at, turn) = seen_from(world, spot, eye.place);
        ((at - eye.at).narrow(), turn)
    };
    let shapes = world.view::<(&Shape, &Spot)>().map(|(entity, (shape, spot))| {
        let (at, turn) = from_eye(spot);
        item(entity, shape, at, turn)
    });
    let lamps = world.view::<(&Lamp, &Spot)>().map(|(entity, (lamp, spot))| {
        let (at, turn) = from_eye(spot);
        light(entity, lamp, at, turn)
    });
    let view_from = Eye { turn: eye.turn, field_of_view: camera.field_of_view, at: eye.at };
    Scene { items: shapes.collect(), lights: lamps.collect(), ..surroundings(world, &eye, view_from) }
}
