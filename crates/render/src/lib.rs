//! Draws the world: what is lit, by which lamps, and what the light does next.
//!
//! A game describes a [`Scene`] for every picture. Everything in it is given relative to the eye, so a place
//! 100,000 km out looks as steady as one at zero.
//!
//! What it does for a picture, in this order: bounced light, shadows, depth, shade in corners, light in the air,
//! surfaces, mirrors, glass, smoke and sparks, steady edges, glow, brightness and colour. Each step is timed. See
//! [`Renderer::times`].

mod carry;
mod copies;
mod gpu;
mod hidden;
mod keep_up;
mod kit;
mod lamps;
mod look;
mod mesh;
mod pack;
mod picture;
mod rays;
mod renderer;
#[cfg(not(target_arch = "wasm32"))]
mod screen;
mod sea;
mod skins;
mod specks;
mod store;
mod volume;

pub use copies::{Copied, Copies, CopyKind, RoughPart};
pub use das_asset::{Level, Packed};
pub use das_model::{Mesh, MeshPoint, material};
pub use gpu::Gpu;
pub use keep_up::KeepUp;
pub use look::{Look, Shows, standard as standard_looks};
pub use mesh::{GROUND, GROUND_REPEATS, MeshId};
pub use pack::{Card, Finer, Moving, NoCard, Pack};
pub use picture::{Picture, wait};
pub use rays::Shape as RayShape;
#[cfg(not(target_arch = "wasm32"))]
pub use renderer::Sheet;
pub use renderer::{Detail, Renderer, Unshaped};
#[cfg(not(target_arch = "wasm32"))]
pub use screen::{Frame, Screen};
pub use skins::{Number as SkinNumber, SkinCount};
pub use specks::{Jet, MOST_SPECKS, SpeckKind, SpeckShape};

/// Sparks, dust, embers, steam and more, for [`SpeckKind::read`].
pub const STANDARD_SPECKS: &str = include_str!("../looks/standard.specks");

use das_math::{DVec3, Quat, Vec3};
use std::ops::Range;
use std::sync::Arc;

/// Where the picture is taken from.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub turn: Quat,
    /// Top to bottom, in radians.
    pub field_of_view: f32,
    /// Position in the eye's own place. Only used to tell what stands still while the eye moves.
    pub at: DVec3,
}

/// An id for something that no entity stands for, such as the pieces of a wall: the name of its group, and its number there.
/// Groups with different names never get in each other's way, as they do when every file counts from a number of its own.
pub const fn named(group: &str, number: u64) -> u64 {
    let bytes = group.as_bytes();
    let (mut sum, mut i) = (0xcbf2_9ce4_8422_2325_u64, 0);
    while i < bytes.len() {
        sum = (sum ^ bytes[i] as u64).wrapping_mul(0x0100_0000_01b3);
        i += 1;
    }
    // The highest bit keeps it apart from the ids of entities.
    1 << 63 | (sum << 24 & !(1 << 63)) | (number & 0xff_ffff)
}

/// A box with rounded edges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    /// The same in every picture, and different from everything else. 0 if it does not matter. Without it,
    /// something that moves leaves a blur.
    pub id: u64,
    /// From the eye, in the eye's place.
    pub at: Vec3,
    pub turn: Quat,
    pub size: Vec3,
    pub rounding: f32,
    /// As the eye sees it, from 0 to 1.
    pub color: Vec3,
    pub roughness: f32,
    pub metal: f32,
    pub glow: f32,
    /// Linear RGB light added along the visible silhouette. Zero leaves the surface alone.
    pub highlight: Vec3,
    /// Lines every this many metres, to see sizes. 0 for none.
    pub lines: f32,
    /// See [`material`].
    pub material: u32,
    /// How much of what is behind it can be seen, from 0 to 1, as through glass. It has no lines and no shadow then,
    /// but mirrors what is around it. Rough glass is milky in bright light, and smooth glass stays clear.
    pub clear: f32,
}

impl Default for Item {
    fn default() -> Self {
        Self {
            id: 0,
            at: Vec3::ZERO,
            turn: Quat::NONE,
            size: Vec3::new(1.0, 1.0, 1.0),
            rounding: 0.0,
            color: Vec3::new(0.6, 0.6, 0.6),
            roughness: 0.6,
            metal: 0.0,
            glow: 0.0,
            highlight: Vec3::ZERO,
            lines: 0.0,
            material: 0,
            clear: 0.0,
        }
    }
}

/// A model somewhere in the world.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    /// As in [`Item::id`].
    pub id: u64,
    pub mesh: MeshId,
    pub at: Vec3,
    pub turn: Quat,
    pub scale: Vec3,
    /// White leaves the model's own colours.
    pub tint: Vec3,
    /// How much of the model's own glow shows. 1 for all.
    pub glow: f32,
    /// As in [`Item::highlight`], independent of the model's tint and glow.
    pub highlight: Vec3,
    /// Throws shadows. What only its own player sees should not.
    pub casts: bool,
    /// As in [`Item::clear`], for all of the model.
    pub clear: f32,
    /// The eye does not see it, only mirrors and shadows do. For the player's own body.
    pub hidden: bool,
    /// For going from one mesh to another without a jump. 0.3 shows it on three of ten pixels, and -0.3 on the other seven.
    /// At 0 all of it is there. See `das_client::Loaded`, which does this by itself.
    pub fades: f32,
    /// Which of [`Scene::bones`] move it. Empty for a stiff one.
    pub bones: Range<u32>,
}

impl Default for Body {
    fn default() -> Self {
        let one = Vec3::new(1.0, 1.0, 1.0);
        Self {
            id: 0,
            mesh: MeshId::default(),
            at: Vec3::ZERO,
            turn: Quat::NONE,
            scale: one,
            tint: one,
            glow: 1.0,
            highlight: Vec3::ZERO,
            casts: true,
            clear: 0.0,
            hidden: false,
            fades: 0.0,
            bones: 0..0,
        }
    }
}

/// How a bone moves the points of its model: three rows of a turn and a shift.
pub type Bone = [[f32; 4]; 3];

/// A bone that turns by `turn` and then moves by `shift`.
pub fn bone(turn: Quat, shift: Vec3) -> Bone {
    let (x, y, z) = (turn.turn(Vec3::X), turn.turn(Vec3::Y), turn.turn(Vec3::Z));
    [[x.x, y.x, z.x, shift.x], [x.y, y.y, z.y, shift.y], [x.z, y.z, z.z, shift.z]]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// As in [`Item::id`]. Without it a lamp casts no shadows.
    pub id: u64,
    pub at: Vec3,
    pub color: Vec3,
    pub strength: f32,
    pub reach: f32,
    /// Where it points.
    pub way: Vec3,
    /// How far from there its light goes, in radians. More than a half turn is all around.
    pub cone: f32,
    pub shadows: bool,
    /// How much it lights the dust in the air, where 1 is as much as it would. A lamp that an eye looks along needs next
    /// to none, or its own fog hides what it points at.
    pub air: f32,
    /// From 0 for a lamp that is as bright everywhere in its cone, to 1 for the lens of a flashlight: a bright middle, a
    /// wide and soft light around it, and a faint ring.
    pub lens: f32,
    /// Half its width in metres. A ball of fire is no point: from close by, its light does not get brighter without end.
    pub size: f32,
    /// Metres. A beam from a deep mirror spreads as if it came from this far behind the lamp, so up to about there it is
    /// nearly as bright on what is close as on what is far, and floors get as much of it as walls. For what somebody looks
    /// along, such as a flashlight. 0 for all others.
    pub even: f32,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            id: 0,
            at: Vec3::ZERO,
            color: Vec3::new(1.0, 1.0, 1.0),
            strength: 10.0,
            reach: 10.0,
            way: -Vec3::Y,
            cone: 7.0,
            shadows: true,
            air: 1.0,
            lens: 0.0,
            size: 0.0,
            even: 0.0,
        }
    }
}

/// The light from far away: a sun and a sky.
#[derive(Clone, Copy, Debug)]
pub struct Sky {
    /// Towards the sun.
    pub sun: Vec3,
    pub sun_color: Vec3,
    pub sun_strength: f32,
    pub up: Vec3,
    pub above: Vec3,
    pub horizon: Vec3,
    pub ground: Vec3,
    /// How strong the light of the sky is. 0 for the dark of space.
    pub strength: f32,
    /// How bright the stars are where the sky is dark. 0 for none, as under ground.
    pub stars: f32,
    /// How the stars and what is on the globe are turned. For a ship or a station that spins.
    pub turn: Quat,
    pub globe: Option<Globe>,
}

/// A world that hangs in the sky, too far away to be a thing in the scene. The sun lights it, and goes behind it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Globe {
    /// Towards its middle.
    pub way: Vec3,
    /// Half of the angle that it fills, in radians.
    pub size: f32,
    pub color: Vec3,
    /// The colour of the air at its edge.
    pub air: Vec3,
}

impl Globe {
    /// How much of the sun's light comes past it, from 0 to 1.
    #[must_use]
    pub fn lets_by(&self, sun: Vec3) -> f32 {
        let apart = das_math::acos(self.way.direction_or(Vec3::Y).dot(sun).clamp(-1.0, 1.0));
        #[cfg(fault = "the_sun_shines_through_worlds")]
        let apart = apart + 10.0;
        let part = ((apart - self.size) / 0.02 + 0.5).clamp(0.0, 1.0);
        part * part * (3.0 - 2.0 * part)
    }
}

impl Default for Sky {
    fn default() -> Self {
        Self {
            sun: Vec3::new(0.45, 0.7, 0.35).direction_or(Vec3::Y),
            sun_color: Vec3::new(1.0, 0.94, 0.84),
            sun_strength: 3.2,
            up: Vec3::Y,
            above: Vec3::new(0.16, 0.32, 0.66),
            horizon: Vec3::new(0.62, 0.72, 0.84),
            ground: Vec3::new(0.20, 0.19, 0.17),
            strength: 1.0,
            stars: 1.0,
            turn: Quat::NONE,
            globe: None,
        }
    }
}

/// The air around a round world. The colours of the sky by day, at dusk and at night come from it, and the haze over far
/// hills, as seen from the ground and from space. The sun's light on everything gets weaker and redder in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Atmosphere {
    /// From the eye to the middle of the world.
    pub middle: Vec3,
    /// Metres from the middle to the ground, or to the sea.
    pub radius: f32,
    /// How high the eye is above that. By itself, because on a large world the middle is too far away to tell.
    pub height: f32,
    /// How high the air goes.
    pub high: f32,
    /// How much of a red, a green and a blue light from straight above is scattered on its way down. On Earth, 0.05,
    /// 0.11 and 0.27. The same numbers give a similar sky on a world of any size.
    pub thick: Vec3,
    /// The same for the dust in it, which stays lower and makes it pale. On a clear day on Earth about 0.03.
    pub dust: f32,
    pub dust_color: Vec3,
    pub clouds: Option<Clouds>,
}

/// Rain, everywhere in the open. Roofs and trees keep it off, up to 30 metres from the eye.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rain {
    /// How hard it rains, from 0 to 1.
    pub hard: f32,
    /// How wet everything is that stands in the open, from 0 to 1.
    pub wet: f32,
}

/// Clouds in the air around a world. They throw shadows, the sea mirrors them, and one can fly through them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clouds {
    /// Metres above the ground where they begin, and where the highest of them end.
    pub low: f32,
    pub high: f32,
    /// How much of the sky they cover, from 0 to 1.
    pub cover: f32,
    /// How much light one metre of cloud takes. Thinner clouds need more to look as thick as large ones.
    pub thick: f32,
    /// Metres from one to the next.
    pub wide: f32,
    /// How dark they are below, from 0 to 1.
    pub rain: f32,
    /// Where the eye is from the middle of the world, or from anywhere on a flat one, along axes that move with the
    /// clouds. Exact, because clouds must not jump when the eye moves.
    pub at: DVec3,
    /// From the axes of the eye's place to those.
    pub turn: Quat,
}

impl Default for Clouds {
    /// Those of a fine day on Earth.
    fn default() -> Self {
        Self {
            low: 1200.0,
            high: 2800.0,
            cover: 0.4,
            thick: 0.02,
            wide: 4200.0,
            rain: 0.0,
            at: DVec3::ZERO,
            turn: Quat::NONE,
        }
    }
}

impl Atmosphere {
    /// Air like that of the Earth, for a world of any size, with the eye at its middle until that is set.
    pub fn earth(radius: f32, high: f32) -> Self {
        let thick = Vec3::new(0.05, 0.11, 0.27);
        Self {
            middle: -Vec3::Y * radius,
            radius,
            height: 0.0,
            high,
            thick,
            dust: 0.03,
            dust_color: Vec3::new(0.95, 0.93, 0.9),
            clouds: None,
        }
    }

    /// Everything that the maps which stay depend on.
    fn stamp(&self, ground: Vec3) -> [f32; 11] {
        let (t, d, g) = (self.thick, self.dust_color, ground);
        [self.radius, self.high, t.x, t.y, t.z, self.dust, d.x * d.y * d.z, d.x + d.y, g.x, g.y, g.z]
    }
}

/// Water up to one level all around a world, or over all of a flat one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sea {
    /// Where the eye is, along the axes of the land that the water belongs to. Waves stand still in those.
    pub at: DVec3,
    /// From those axes to the ones of the eye's place.
    pub turn: Quat,
    /// Which way is up at the eye, in its own place, and how high it is above the water.
    pub up: Vec3,
    pub height: f32,
    /// Metres from the middle of the world to the water. For flat water, something very large.
    pub radius: f32,
    /// The colour of deep water in white light.
    pub color: Vec3,
    /// Metres through which one can see well.
    pub clear: f32,
    /// Metres from the bottom to the top of its largest waves.
    pub waves: f32,
    /// How white it is where waves break. 1 for a sea.
    pub foam: f32,
    /// The room that the eye is in, if that keeps the water out, such as a ship.
    pub dry: Option<Dry>,
}

/// A box without water in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dry {
    /// From the eye to its middle, and how it is turned, along the axes of the eye's place.
    pub middle: Vec3,
    pub turn: Quat,
    /// Metres from the middle to its sides.
    pub half: Vec3,
}

impl Default for Sea {
    fn default() -> Self {
        Self {
            at: DVec3::ZERO,
            turn: Quat::NONE,
            up: Vec3::Y,
            height: 2.0,
            radius: 6_360_000.0,
            color: Vec3::new(0.012, 0.065, 0.075),
            clear: 7.0,
            waves: 0.35,
            foam: 1.0,
            dry: None,
        }
    }
}

/// Dust and mist, which make light visible.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    pub color: Vec3,
    /// How much of the view it hides in each metre.
    pub haze: f32,
    /// How much more of it there is near the ground.
    pub low: f32,
    /// How much of it there is outside of walls and glass. 0 for a station with nothing around it.
    pub outside: f32,
}

impl Default for Air {
    fn default() -> Self {
        Self { color: Vec3::new(1.0, 1.0, 1.0), haze: 0.0015, low: 0.0, outside: 1.0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PuffKind {
    #[default]
    Smoke,
    /// A bright streak along `way`, for sparks and bullets.
    Spark,
    /// A star of light, for the end of a barrel.
    Flash,
    /// A tongue of fire that licks up along `way`, which is as long as it is high. `at` is its middle, `size` half as wide
    /// as it is, and `glow` how bright. It moves by itself, and `seed` makes it another one.
    Flame,
    /// A round additive point of light. Half as bright at about a third of the radius.
    Point,
}

/// A point on the surface of a river.
#[derive(Clone, Copy, Debug)]
pub struct Stream {
    /// In the middle, from the eye.
    pub at: Vec3,
    /// From there to one bank.
    pub side: Vec3,
    /// Metres a second.
    pub flow: Vec3,
    /// How many metres it goes down in one along. Steep water is white.
    pub fall: f32,
    /// 1 for water, less where it turns into the sea.
    pub hides: f32,
    /// The first point of a river. Nothing connects it with the point before.
    pub starts: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkKind {
    /// A pit with a broken rim, from a bullet.
    #[default]
    Hole,
    /// Burnt, with rays outwards.
    Soot,
    /// Blood, oil or slime, with drops around it. It shines.
    Wet,
    Crack,
    /// Runs down from the top.
    Leak,
    /// The print of a tread.
    Track,
    /// These are paint: warning stripes, an arrow up, a ring and a cross.
    Stripes,
    Arrow,
    Ring,
    Cross,
    /// Burnt ground, and all that stands on it, such as grass. Many beside each other make one black field.
    Burnt,
}

/// Something on a surface. It wraps around whatever lies within its box, and has its own relief and shine.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub kind: MarkKind,
    /// On the surface, from the eye.
    pub at: Vec3,
    /// Where the surface faces.
    pub way: Vec3,
    /// Half its width and half its height, in metres.
    pub size: [f32; 2],
    /// How far it reaches in front of `at` and behind it, along `way`. More wraps around larger bumps.
    pub deep: f32,
    /// Around `way`. At 0 its top is up, or on a floor its top is ahead.
    pub turn: f32,
    /// Where its top points instead, from the eye. For what has a direction of its own, such as tracks on a floor. None if
    /// it is zero.
    pub top: Vec3,
    pub color: Vec3,
    /// How much it hides, from 0 to 1.
    pub alpha: f32,
    pub glow: f32,
    /// That of its kind if there is none.
    pub roughness: Option<f32>,
    /// Any number. The same one always has the same form.
    pub seed: f32,
}

impl Default for Mark {
    fn default() -> Self {
        Self {
            kind: MarkKind::Hole,
            at: Vec3::ZERO,
            way: Vec3::Y,
            size: [0.1, 0.1],
            deep: 0.1,
            turn: 0.0,
            top: Vec3::ZERO,
            color: Vec3::new(0.05, 0.05, 0.05),
            alpha: 0.9,
            glow: 0.0,
            roughness: None,
            seed: 0.0,
        }
    }
}

/// Something small and soft: smoke, a spark or a flash.
#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub kind: PuffKind,
    pub at: Vec3,
    /// Radius in metres. For a spark, half its width.
    pub size: f32,
    pub color: Vec3,
    /// How much it hides, from 0 to 1.
    pub alpha: f32,
    pub way: Vec3,
    pub turn: f32,
    pub glow: f32,
    /// Any number. The same one always has the same form.
    pub seed: f32,
    /// How many metres in front of a surface it starts to fade.
    pub soft: f32,
}

impl Default for Puff {
    fn default() -> Self {
        Self {
            kind: PuffKind::Smoke,
            at: Vec3::ZERO,
            size: 0.2,
            color: Vec3::new(0.7, 0.7, 0.7),
            alpha: 0.5,
            way: Vec3::Y,
            turn: 0.0,
            glow: 0.0,
            seed: 0.0,
            soft: 0.25,
        }
    }
}

/// A box that light bounces off. See [`Scene::rough`].
#[derive(Clone, Copy, Debug)]
pub struct Rough {
    /// As in [`Item::id`].
    pub id: u64,
    pub at: Vec3,
    pub turn: Quat,
    pub size: Vec3,
    pub color: Vec3,
}

/// Everything in one picture.
#[derive(Clone, Debug)]
pub struct Scene {
    pub eye: Eye,
    pub sky: Sky,
    /// Air around a world. With it, the colours of [`Scene::sky`] shine from behind the air, as stars do, so its
    /// strength should be small. Its colour of the ground is what the air sees of the world.
    pub atmosphere: Option<Atmosphere>,
    pub sea: Option<Sea>,
    pub air: Air,
    pub look: Look,
    pub items: Vec<Item>,
    pub bodies: Vec<Body>,
    /// Lists of many copies that stand still, such as woods.
    pub copies: Vec<Copies>,
    pub bones: Vec<Bone>,
    pub lights: Vec<Light>,
    pub puffs: Vec<Puff>,
    /// What throws out specks now. The graphics card does the rest.
    pub jets: Vec<Jet>,
    /// What is on surfaces. Later ones lie over earlier ones.
    pub marks: Vec<Mark>,
    /// Rivers, point by point from the spring to the end. Only seen with a [`Scene::sea`], whose colours they have.
    pub streams: Vec<Stream>,
    /// Balls that the surface of the sea is not in, such as holes in the ground: from the eye to their middle, and how
    /// far they reach. The first 64 count.
    pub dry_holes: Vec<(Vec3, f32)>,
    /// Meshes that changed since the last picture. `None` for one that is no longer needed.
    pub meshes: Vec<(MeshId, Option<Arc<Packed>>)>,
    /// Meshes that take too long to make between two pictures, and what they are made from. The client has them made on
    /// another thread by `View::help`. A renderer that is used alone leaves them out.
    pub orders: Vec<(MeshId, Vec<u8>)>,
    /// What bodies are roughly made of. Never seen, but light bounces off it.
    pub rough: Vec<Rough>,
    /// Where the air goes, in metres a second. Leaves and grass bend with it.
    pub wind: Vec3,
    /// How far from the eye blades of grass stand close together. Ground that looks like grass lies in their shade there. 0 if
    /// there are none.
    pub grass: f32,
    pub rain: Rain,
    /// Shows left and right the other way round, as a mirror does, or a telescope with one. Only the finished picture is
    /// flipped, so everything in the scene stays where it is, and nothing starts anew when this changes.
    pub flip_x: bool,
    /// A clock that only goes forward.
    pub seconds: f64,
}

impl Scene {
    pub fn empty(eye: Eye) -> Self {
        Self {
            eye,
            sky: Sky::default(),
            atmosphere: None,
            sea: None,
            air: Air::default(),
            look: Look::default(),
            items: Vec::new(),
            bodies: Vec::new(),
            copies: Vec::new(),
            bones: Vec::new(),
            lights: Vec::new(),
            puffs: Vec::new(),
            jets: Vec::new(),
            marks: Vec::new(),
            streams: Vec::new(),
            dry_holes: Vec::new(),
            meshes: Vec::new(),
            orders: Vec::new(),
            rough: Vec::new(),
            wind: Vec3::ZERO,
            grass: 0.0,
            rain: Rain::default(),
            flip_x: false,
            seconds: 0.0,
        }
    }
}
