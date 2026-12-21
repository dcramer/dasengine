use crate::{Action, Keys, Models, Page, Session};
use das_entity::{Entity, World};
use das_game::{Game, Lamp, Shape, Surroundings};
use das_math::{DVec3, Quat, Vec3};
use das_place::{Inside, Place, Spot, seen_from, up_at};
use das_render::{
    Air, Atmosphere, Clouds, Dry, Eye, Globe, Item, Light, Look, MeshId, Packed, Rain, Scene, Sky,
};
use std::collections::{BTreeMap, BTreeSet};

/// A key, named by where it is on a US keyboard, so that WASD works on every layout. Or an [`Action`].
pub type Key = String;

/// What the player is doing with the keyboard and mouse, a gamepad or a touch screen.
///
/// `held`, `pressed` and `struck` have both the keys and the names of the actions that they do.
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
    /// Which key does what.
    pub keys: Keys,
    /// How far each key that is held is pressed, from 0 to 1. Only sticks and triggers stop half way. Change it with
    /// [`push`](Self::push).
    pub down: BTreeMap<Key, f32>,
    /// The last thing pressed was on a gamepad or a touch screen.
    pub pad: bool,
}

/// From here on, a stick or a trigger counts as pressed.
const PRESSED: f32 = 0.5;

/// Radians for each point of mouse movement, to the side and up. Close to what most shooters begin with: a hand's width
/// of a usual mouse is half a turn. Up and down is slower, because there is less to see there.
const TURN: (f32, f32) = (0.0012, 0.00096);

impl Controls {
    /// How far the head turned to the left and up since the last look, in radians, with a mouse, a stick or a finger.
    /// Multiply it by the player's own setting, if there is one.
    pub fn turn(&self) -> (f32, f32) {
        (-self.mouse.0 * TURN.0, -self.mouse.1 * TURN.1)
    }

    /// Moves the mouse so far that [`turn`](Self::turn) grows by this. For tests that look at something.
    pub fn turn_by(&mut self, left: f32, up: f32) {
        self.mouse.0 -= left / TURN.0;
        self.mouse.1 -= up / TURN.1;
    }

    /// A key is pressed this far now. 0 lets it go.
    pub fn push(&mut self, key: &str, far: f32) {
        let before = self.down.get(key).copied().unwrap_or(0.0) >= PRESSED;
        if far > 0.0 {
            self.down.insert(key.to_owned(), far.min(1.0));
        } else {
            self.down.remove(key);
        }
        if far >= PRESSED && !before {
            // A button on the page is called like its action, and does not say what the player holds.
            if self.keys.actions().iter().all(|action| action.name != key) {
                self.pad = crate::keys::of_a_pad(key);
            }
            if let Some(action) = self.keys.waits.take() {
                // This press chose a key, and does nothing else.
                if key != "Escape" && key != "PadMenu" {
                    self.keys.give(action, key);
                }
                self.down.remove(key);
                return;
            }
            for name in self.keys.does(key).chain([key]) {
                self.pressed.insert(name.to_owned());
                self.struck.insert(name.to_owned());
            }
        }
        // An action is held for as long as any of its keys is.
        let held = self.down.iter().filter(|(_, far)| **far >= PRESSED);
        self.held =
            held.flat_map(|(key, _)| self.keys.does(key).chain([key.as_str()])).map(str::to_owned).collect();
    }

    /// Lets go of everything.
    pub fn let_go(&mut self) {
        self.down.clear();
        self.held.clear();
    }

    /// How far a key or an action is pressed, from 0 to 1.
    pub fn how_far(&self, name: &str) -> f32 {
        let far = |(key, far): (&Key, &f32)| {
            (key == name || self.keys.does(key).any(|own| own == name)).then_some(*far)
        };
        let most = self.down.iter().filter_map(far).fold(0.0, f32::max);
        if most == 0.0 && self.is_down(name) { 1.0 } else { most }
    }

    pub fn is_down(&self, key: &str) -> bool {
        self.held.contains(key) || self.pressed.contains(key)
    }

    /// One bit for each pair whose key is down.
    pub fn buttons(&self, keys: &[(&str, u32)]) -> u32 {
        keys.iter().filter(|(key, _)| self.is_down(key)).fold(0, |all, (_, button)| all | button)
    }

    /// From -1 to 1. A stick can be anywhere between them.
    pub fn axis(&self, more: &str, less: &str) -> f32 {
        self.how_far(more) - self.how_far(less)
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

    /// What the player can do, with the keys for it. They can choose others in a menu with `data-list="keys"`: see
    /// [`Page`].
    fn actions() -> &'static [Action] {
        &[]
    }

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

    /// Where this picture is taken from: [`View::camera`], or a camera in nobody's eyes while there is one. Ask this in
    /// [`View::show`]. It is the same until the picture is done, also after a camera that follows somebody has moved on.
    fn looks_from(&self, session: &Session<Self::Game>, now: f64) -> Option<Camera> {
        let taken = session.taken_from.get().filter(|_| !cfg!(fault = "a_picture_has_two_cameras"));
        let film = || session.film.as_ref().and_then(|film| film.eye(session, now));
        let film = || film().map(|(spot, field_of_view)| Camera { spot, field_of_view });
        taken.or_else(film).or_else(|| self.camera(session, now))
    }

    /// Whether the camera is outside the player's own body, so that it is drawn.
    fn sees_itself(&self) -> bool {
        false
    }

    /// Changes or adds to what is drawn, and tells the page what to say.
    fn show(&mut self, _session: &Session<Self::Game>, _now: f64, _scene: &mut Scene, _page: &mut Page) {}

    /// Makes a mesh that [`show`](Self::show) asked for in `Scene::orders`. Runs on another thread, which knows
    /// nothing but these bytes. What it finds out can also be something else than a mesh: see `Packed::facts`.
    fn help(_order: &[u8]) -> Result<Packed, String> {
        Err("this game orders meshes, but its View has no help function that makes them".to_owned())
    }

    /// Such a mesh is there, and can be used from the next picture on.
    fn made(&mut self, _mesh: MeshId, _made: &Packed) {}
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

fn light(entity: Entity, lamp: &Lamp, at: Vec3, turn: Quat, now: f64) -> Light {
    let Lamp { color, strength, reach, cone, .. } = *lamp;
    let id = entity.to_bits();
    let (strength, turn) = (strength * lamp.glow(id, now), turn * lamp.sway(id, now));
    let at = at + turn.forward() * lamp.cable;
    Light { id, at, color, strength, reach, way: turn.forward(), cone: cone.to_radians(), ..Light::default() }
}

/// What a lamp hangs from.
fn cable(entity: Entity, lamp: &Lamp, at: Vec3, turn: Quat, now: f64) -> Item {
    let turn = turn * lamp.sway(entity.to_bits(), now);
    let shape = Shape {
        size: Vec3::new(0.03, 0.03, lamp.cable),
        rounding: 0.014,
        color: Vec3::new(0.03, 0.03, 0.03),
        ..Shape::default()
    };
    // The glass of the lamp may already have its number.
    Item { id: 0, ..item(entity, &shape, at + turn.forward() * (lamp.cable * 0.5), turn) }
}

/// The sun and the air belong to the nearest place around the eye that says anything about them. They turn when
/// the eye's own place does.
/// Real air over flat land, which looks as if it were on a ball as large as the Earth. `own` is where the eye is in the place.
fn air_over(around: &Surroundings, own: DVec3, [up, wind]: [Vec3; 2], turn: Quat, now: f64) -> Atmosphere {
    const EARTH: f64 = 6_360_000.0;
    const HIGH: f32 = 60_000.0;
    // Here a world of fair weather does not begin in the shade of a cloud, with the sun of the smallest game.
    const BEGIN: DVec3 = DVec3::new(1500.0, 0.0, 0.0);
    let up = if cfg!(fault = "air_lies_where_down_is_not") { Vec3::Y } else { up };
    let height = own.dot(up.wide());
    let earth = Atmosphere::earth(EARTH as f32, HIGH);
    let rain = around.rain.clamp(0.0, 1.0);
    // In steps, because the maps of the air are made again for each.
    let thicker = 1.0 + (rain * 24.0).round() / 24.0 * 5.0;
    let cover = around.clouds.clamp(0.0, 1.0);
    let clouds = (cover > 0.0).then(|| Clouds {
        cover,
        rain,
        // Up there it blows harder than down here. The axes of clouds have their Y up.
        at: Quat::between(up, Vec3::Y).turn_wide(own - (wind * 3.0).wide() * now) + BEGIN,
        turn: (Quat::between(up, Vec3::Y) * turn.inverse()).normalized(),
        ..Clouds::default()
    });
    Atmosphere {
        middle: turn.turn(-up * (EARTH + height) as f32),
        height: height as f32,
        thick: earth.thick * around.air,
        dust: earth.dust * around.air * thicker,
        clouds,
        ..earth
    }
}

/// How the sky is turned for a place that spins. `spin` is as in [`Surroundings`].
fn spun(spin: Vec3, now: f64) -> Quat {
    let each_second = spin.length();
    if each_second == 0.0 {
        return Quat::NONE;
    }
    // Whole turns are taken off before the number gets short.
    let turns = (now * f64::from(each_second) / 360.0).rem_euclid(1.0) as f32;
    // The place turns one way, so the sky goes the other.
    Quat::around(spin * (1.0 / each_second), -turns * std::f32::consts::TAU)
}

fn surroundings(world: &World, eye: &Spot, view_from: Eye, now: f64) -> Scene {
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
    let spun = turn * spun(around.spin, now);
    let mut sun = spun.turn(around.sun);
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
    let round = world.get::<Place>(place).is_some_and(|place| place.pull != 0.0);
    let air = (around.air > 0.0 && !round).then(|| air_over(&around, own, [up, wind], turn, now));
    let hard = if air.is_some() { around.rain.clamp(0.0, 1.0) } else { 0.0 };
    Scene {
        wind: turn.turn(wind),
        atmosphere: air,
        rain: Rain { hard, wet: hard },
        sky: Sky {
            sun: sun.direction_or(Vec3::Y),
            sun_color: around.sun_color,
            sun_strength: around.sun_strength,
            up: turn.turn(up),
            above: around.above,
            horizon: around.horizon,
            ground: around.ground,
            // Behind real air there is only the night.
            strength: around.sky_strength * if air.is_some() { 0.06 } else { 1.0 },
            stars: around.stars,
            turn: spun,
            globe: (around.globe != Vec3::ZERO).then(|| Globe {
                way: spun.turn(around.globe),
                size: around.globe_size.to_radians(),
                color: around.globe_color,
                air: around.globe_air,
                bands: around.globe_bands,
                rings: around.globe_rings,
            }),
        },
        air: Air {
            color: around.haze_color,
            haze: around.haze,
            low: around.haze_low,
            outside: around.haze_outside,
        },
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
    session.taken_from.set(None);
    let camera = view.looks_from(session, now)?;
    session.taken_from.set(Some(camera));
    page.show("filmed", session.film.is_some());
    let eye = camera.spot;
    // Our own body would only be in the way.
    let shapes = session.seen::<Shape>(&eye, now);
    let itself = view.sees_itself() || session.film.is_some();
    let shapes = shapes.filter(|(entity, ..)| itself || *entity != session.me);
    let view_from = Eye { turn: eye.turn, field_of_view: camera.field_of_view, at: eye.at };
    let mut scene = Scene {
        items: shapes
            .map(|(entity, shape, at, turn)| match session.world.get::<Lamp>(entity) {
                // The glass of a lamp does what its light does.
                Some(lamp) if !lamp.is_still() || lamp.cable > 0.0 => {
                    let id = entity.to_bits();
                    let shape = Shape { glow: shape.glow * lamp.glow(id, now), ..*shape };
                    let turn = turn * lamp.sway(id, now);
                    item(entity, &shape, at + turn.forward() * lamp.cable, turn)
                }
                _ => item(entity, shape, at, turn),
            })
            .collect(),
        lights: session
            .seen::<Lamp>(&eye, now)
            .map(|(who, lamp, at, turn)| light(who, lamp, at, turn, now))
            .collect(),
        seconds: now,
        ..surroundings(&session.world, &eye, view_from, now)
    };
    let hanging = session.seen::<Lamp>(&eye, now).filter(|(_, lamp, ..)| lamp.cable > 0.0);
    scene.items.extend(hanging.map(|(who, lamp, at, turn)| cable(who, lamp, at, turn, now)));
    view.show(session, now, &mut scene, page);
    session.taken_from.set(None);
    if let Some(sea) = &mut scene.sea {
        sea.dry = sea.dry.or_else(|| dry(&session.world, &eye));
    }
    page.finish(now);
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
        light(entity, lamp, at, turn, 0.0)
    });
    let view_from = Eye { turn: eye.turn, field_of_view: camera.field_of_view, at: eye.at };
    Scene { items: shapes.collect(), lights: lamps.collect(), ..surroundings(world, &eye, view_from, 0.0) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the sky is for an eye 30 metres over the ground of a place, and `now`.
    fn sky(place: Place, around: Surroundings, now: f64) -> Scene {
        let mut world = World::new();
        world.register::<Spot>();
        world.register::<Place>();
        world.register::<Surroundings>();
        let up = -place.gravity.direction_or(-Vec3::Y);
        let place = world.spawn((Spot::default(), place, around));
        let eye = Spot { place, at: (up * 30.0).wide(), ..Spot::default() };
        surroundings(&world, &eye, Eye { turn: eye.turn, field_of_view: 1.0, at: eye.at }, now)
    }

    #[test]
    fn air_lies_over_the_ground_wherever_down_is() {
        let around = Surroundings { air: 1.0, clouds: 0.5, ..Surroundings::default() };
        for down in [-Vec3::Y, Vec3::X, Vec3::new(0.6, 0.0, -0.8)] {
            let air = sky(Place { gravity: down * 9.8, ..Place::default() }, around, 0.0).atmosphere.unwrap();
            assert!((air.height - 30.0).abs() < 0.01, "{down:?}: {}", air.height);
            assert!(air.middle.direction_or(Vec3::ZERO).dot(down) > 0.9999, "{down:?}: {:?}", air.middle);
            let clouds = air.clouds.unwrap();
            assert!((clouds.at.y - 30.0).abs() < 0.01, "{down:?}: {:?}", clouds.at);
            assert!(clouds.turn.turn(-down).y > 0.999, "{down:?}: {:?}", clouds.turn);
        }
    }

    #[test]
    fn clouds_go_with_the_wind_and_nothing_needs_air_to_be_seen() {
        let flat = Place { gravity: -Vec3::Y * 9.8, ..Place::default() };
        let windy = Surroundings { air: 1.0, clouds: 0.5, wind: Vec3::X * 2.0, ..Surroundings::default() };
        let at = |now| sky(flat, windy, now).atmosphere.unwrap().clouds.unwrap().at;
        // The eye is left behind.
        assert!(at(10.0).x < at(0.0).x - 1.0);
        let plain = sky(flat, Surroundings { rain: 1.0, ..Surroundings::default() }, 0.0);
        assert!(plain.atmosphere.is_none() && plain.rain == Rain::default() && plain.sky.strength == 1.0);
        // A round world has its own.
        assert!(sky(Place { pull: 9.0, radius: 500.0, ..Place::default() }, windy, 0.0).atmosphere.is_none());
    }
}

#[cfg(test)]
mod turning {
    use super::*;

    #[test]
    fn the_sky_goes_round_a_place_that_spins() {
        let spin = Vec3::new(0.0, 1.5, 0.0);
        let sun = |now: f64| spun(spin, now).turn(Vec3::X);
        assert!(sun(0.0).distance(Vec3::X) < 1e-6);
        // A quarter after a minute, and the same after a whole turn, and after a year.
        assert!(sun(60.0).distance(Vec3::Z) < 1e-4, "{:?}", sun(60.0));
        assert!(sun(240.0).distance(Vec3::X) < 1e-4 && sun(240.0 * 131_400.0).distance(Vec3::X) < 1e-3);
        assert_eq!(spun(Vec3::ZERO, 5.0), Quat::NONE);
    }
}
