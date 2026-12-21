//! What a game tells the engine about itself, for the server and the browser alike.
//!
//! A game has three crates: `shared` (this trait), `server` (everything else that is true) and `client`
//! (what it looks like). The browser is only ever given `shared` and `client`.

mod lamp;

use das_entity::{Component, Entity, Reader, World};
use das_math::Vec3;
use das_net::{Detail, Everywhere, KeptSecret, OwnedBy, get_component, put_component};
use das_place::{Place, Spot};

/// What a [`Shape`] can be made of.
pub use das_model::material;

das_entity::component! {
    /// Something simple to see: a box with rounded edges. With enough rounding it is a capsule or a ball.
    pub struct Shape: nearby {
        /// Width, height and depth in metres.
        size: Vec3 = Vec3::new(1.0, 1.0, 1.0),
        /// From the entity's spot to the middle of the shape.
        middle: Vec3 = Vec3::ZERO,
        /// Radius of the edges in metres.
        rounding: f32 = 0.02,
        /// Red, green and blue from 0 to 1, as the eye sees them.
        color: Vec3 = Vec3::new(0.6, 0.6, 0.6),
        /// 0 is a mirror, 1 is chalk.
        roughness: f32 = 0.6,
        /// 0 for everything but bare metal, which is 1.
        metal: f32 = 0.0,
        /// Light it gives off itself, compared with white paper in daylight.
        glow: f32 = 0.0,
        /// Lines every this many metres, which make movement easy to see. 0 for none.
        lines: f32 = 0.0,
        /// What it is made of. One of [`material`]: 0 is plain.
        material: u32 = 0,
        /// How much can be seen through it, from 0 to 1, as through glass.
        clear: f32 = 0.0,
    }

    /// The light from far away and the air, for everything in a place and in the places inside it. Goes on the
    /// place. Without one it is a clear day.
    pub struct Surroundings: nearby {
        /// Towards the sun, along the axes of the place. Zero for the sun of the place around it, so that it rises and sets
        /// where a world turns.
        sun: Vec3 = Vec3::new(0.45, 0.7, 0.35),
        sun_color: Vec3 = Vec3::new(1.0, 0.94, 0.84),
        /// 0 for none, as inside a mountain.
        sun_strength: f32 = 3.2,
        /// How strong the light of the sky itself is.
        sky_strength: f32 = 1.0,
        /// How bright the stars are where the sky is dark. 0 for none, as under ground.
        stars: f32 = 1.0,
        /// How the place spins under the sky: the axis, as long as the degrees it turns in a second. The sun, the stars and
        /// the globe go round.
        spin: Vec3 = Vec3::ZERO,
        /// Towards a world that hangs in the sky, or zero for none. The sun lights it, and goes behind it.
        globe: Vec3 = Vec3::ZERO,
        /// Half of the angle that it fills, in degrees.
        globe_size: f32 = 20.0,
        globe_color: Vec3 = Vec3::new(0.62, 0.44, 0.30),
        globe_air: Vec3 = Vec3::new(0.45, 0.62, 1.0),
        /// From 0 for land and seas to 1 for a giant of gas.
        globe_bands: f32 = 1.0,
        /// How dense its rings of ice are, from 0 for none to 1. They lie around the axis of `spin`, or level without one.
        globe_rings: f32 = 0.0,
        above: Vec3 = Vec3::new(0.16, 0.32, 0.66),
        horizon: Vec3 = Vec3::new(0.62, 0.72, 0.84),
        ground: Vec3 = Vec3::new(0.20, 0.19, 0.17),
        /// How much of the view the air hides in each metre, and how much more of it hangs low.
        haze: f32 = 0.0015,
        haze_low: f32 = 0.0,
        /// How much of the haze there is outside of walls and glass. 0 for a station with nothing around it.
        haze_outside: f32 = 1.0,
        haze_color: Vec3 = Vec3::new(1.0, 1.0, 1.0),
        /// How much real air there is over flat land: 1 as on Earth, 0 for none. The colours of the sky then come from it and
        /// from how high the sun is, from noon over dusk to night, and those above only shine through at night. Round
        /// worlds have their own in the recipe of their ground.
        air: f32 = 0.0,
        /// How much of the sky clouds cover, from 0 to 1, and how hard it rains from them. Both need `air`.
        clouds: f32 = 0.0,
        rain: f32 = 0.0,
        /// Where the air goes, in metres a second. On a round world it follows the ground.
        wind: Vec3 = Vec3::ZERO,
        /// The darkest and the brightest that the eye gets used to, and how much it does, from 0 to 1.
        darkest: f32 = 0.05,
        brightest: f32 = 4.0,
        adapts: f32 = 0.6,
    }

    /// Lights up what is around it.
    pub struct Lamp: nearby {
        color: Vec3 = Vec3::new(1.0, 1.0, 1.0),
        strength: f32 = 10.0,
        /// Nothing further than this many metres is lit.
        reach: f32 = 10.0,
        /// How far from straight ahead its light goes, in degrees. More than 180 is all around.
        cone: f32 = 360.0,
        /// From 0 for a lamp that shines steadily to 1 for one that is about to fail.
        flicker: f32 = 0.0,
        /// How far it swings to each side, in degrees, like a lamp on a cable.
        swing: f32 = 0.0,
        /// Metres of cable, along the way it shines, between its spot and the lamp. The cable is drawn.
        cable: f32 = 0.0,
        /// Degrees a second around its own up, like the light on a police car.
        turns: f32 = 0.0,
    }
}

/// The part of a game that the server and the browser both run.
pub trait Game: 'static {
    const NAME: &'static str;
    const TICKS_PER_SECOND: u16 = 60;
    /// What a player does in one tick. A wish, such as "forward", never a fact, such as "I am here".
    type Input: Component + Copy + Default;

    /// Registers the game's own components. The order must not depend on anything.
    fn register(world: &mut World);

    /// Works out what follows from what was sent, such as the hull of a ship from its parts. So it need not be
    /// sent as well. Runs on both sides before anyone acts, after everything new has arrived.
    fn prepare(_world: &mut World) {}

    /// Lets one player act for one tick. The server's result is the truth. The player's browser runs the
    /// same code to guess it early, so it may only use what the browser knows.
    fn act(world: &mut World, player: Entity, input: &Self::Input, seconds: f32);

    /// Lets everyone act for one tick, nobody twice. A game with hundreds of players shares the slow parts between the
    /// cores here, such as walking. For one player alone it must do exactly what [`act`](Self::act) does, or their
    /// browser guesses wrong.
    fn act_all(world: &mut World, acts: &[(Entity, Self::Input)], seconds: f32) {
        acts.iter().for_each(|(player, input)| Self::act(world, *player, input, seconds));
    }

    /// What else the player's browser guesses in each tick, after the player acted and before places move. Such as
    /// how the ship goes on that they steer. The server never calls this, because its rules know better.
    fn guess(_world: &mut World, _seconds: f32) {}
}

pub fn seconds_per_tick<G: Game>() -> f32 {
    1.0 / f32::from(G::TICKS_PER_SECOND)
}

/// An empty world with the engine's components and the game's.
pub fn new_world<G: Game>() -> World {
    let mut world = World::new();
    world.register::<Spot>();
    world.register::<Place>();
    world.register::<OwnedBy>();
    world.register::<Everywhere>();
    world.register::<KeptSecret>();
    world.register::<Shape>();
    world.register::<Lamp>();
    world.register::<Surroundings>();
    G::register(&mut world);
    world.tick = 1;
    world
}

/// An input as it travels. The browser must act on what comes back from [`read_input`], because the trip
/// rounds numbers, and both sides must use the same ones.
pub fn write_input<I: Component + Copy>(input: &I) -> Vec<u8> {
    let mut bytes = vec![0; I::INFO.size];
    das_entity::write_component(&mut bytes, *input);
    let mut out = Vec::new();
    put_component(&mut out, I::INFO, &bytes, Detail::Compact);
    out
}

/// Reads an input from a player who may be cheating. Numbers that are not numbers are refused.
pub fn read_input<I: Component + Copy>(bytes: &[u8]) -> Result<I, String> {
    let mut reader = Reader::new(bytes);
    let mut out = vec![0; I::INFO.size];
    get_component(&mut reader, I::INFO, Detail::Compact, &mut out)?;
    if reader.left() > 0 {
        return Err("the input is too long".to_owned());
    }
    for field in I::INFO.fields {
        let value = das_entity::Value::read(field.kind, &out[field.offset..][..field.kind.size()]);
        if !value.is_finite() {
            return Err(format!("{} is not a number", field.name));
        }
    }
    das_entity::read_component(&out).ok_or_else(|| "the input is damaged".to_owned())
}
