//! Ground: flat lands and whole planets, to walk on, dig into and fly over.
//!
//! Ground belongs to a place. It is a short recipe and a list of what players dug out or filled up, and both sides
//! work out the rest from that. So a planet costs a few hundred bytes to send, and everyone gets the same one.
//!
//! ```text
//! radius 900
//! hills scale 300 height 25
//! caves scale 90 height 3 depth 40
//! matter 1 slope 0 90      rock everywhere
//! matter 2 slope 0 35      and soil where it is not steep
//! ```
//!
//! Read a recipe with [`Recipe::read`], and give it to a place with [`Recipe::put`]. The server changes ground with
//! [`dig`] and [`fill`]. Call [`prepare`] in `Game::prepare`: from then on walking, shots and loose things all know
//! about it.

mod change;
mod columns;
mod dam;
mod flood;
mod grid;
mod growth;
mod noise;
mod recipe;
mod river;
mod scans;
mod shell;
mod timber;

pub use change::{Changed, DEEPEST_STROKE, dig, fell, fill};
pub use columns::{Columns, Exposed, Field, Stroke3};
pub use dam::Dam;
pub use flood::{Pool, run_water};
pub use grid::{Grid, Located, TILE};
pub use growth::Grown;
pub use recipe::Recipe;
pub use river::{Fall, river_speed};
pub use scans::{FORMS, Fit, Scans};
pub use shell::{Lands, Shell};
pub use timber::{Fallen, Rots, rot, topple, topple_around};

use das_entity::World;
use das_math::{DVec3, Vec3};

das_entity::component! {
    /// Turns a place into ground.
    pub struct Land: nearby {
        /// The same recipe with another seed is another land.
        seed: u32 = 1,
        /// Metres from the middle of a round world to its zero level. 0 for flat land around `y = 0`.
        radius: f32 = 0.0,
        /// How far flat land is drawn from its middle.
        wide: f32 = 2000.0,
        /// Metres between the hidden samples. Nothing smaller than this has a shape.
        cell: f32 = 0.5,
        /// Metres below the first surface where nobody can dig any further.
        diggable: f32 = 30.0,
        /// How many layers and matters it has. Until a browser has heard of them all, it has no ground.
        layers: u16 = 0,
        matters: u16 = 0,
        growths: u16 = 0,
        /// Lands of one kind look the same. What each kind looks like is only known to the browser.
        kind: u16 = 0,
        /// Metres above the zero level that water stands. Below -100,000 there is none.
        sea: f32 = -1e6,
        /// How many bends its rivers have.
        bends: u32 = 0,
    }

    /// One step of a recipe. They work in the order of the list.
    pub struct Layer: nearby {
        /// One of [`layer`].
        kind: u16 = 1,
        spare: u16 = 0,
        /// Metres from one hill to the next.
        scale: f32 = 100.0,
        /// Metres from the lowest to the highest, or the radius of a cave.
        height: f32 = 10.0,
        /// How much of its height each finer copy of the hills keeps: 0.3 is smooth, 0.6 is jagged.
        rough: f32 = 0.5,
        /// The part of the land that has it, from 0 to 1.
        share: f32 = 1.0,
        /// Metres from one such part to the next.
        parts: f32 = 1000.0,
        /// How far down caves go.
        depth: f32 = 40.0,
        /// Only within this many metres of `at`. 0 for everywhere.
        reach: f32 = 0.0,
        at: Vec3 = Vec3::ZERO,
        /// Nothing at all stands within this many metres of the middle of a flat place, not even a bush.
        bare: f32 = 0.0,
    }

    /// What ground is made of, and where. The last one in the list that fits is what is there.
    pub struct Matter: nearby {
        /// What the game calls it. From 1.
        number: u16 = 1,
        spare: u16 = 0,
        /// Metres above the zero level.
        low: f32 = -1e6,
        high: f32 = 1e6,
        /// How steep the ground is, in degrees. Below the ground it does not count.
        flattest: f32 = 0.0,
        steepest: f32 = 90.0,
        /// Metres below the first surface.
        shallowest: f32 = -1e6,
        deepest: f32 = 1e6,
        /// The part of all that which has it, in patches this many metres apart.
        share: f32 = 1.0,
        parts: f32 = 20.0,
        /// Only in rivers and up to so many metres from their water. 0 for everywhere.
        shore: f32 = 0.0,
    }

    /// What stands on the ground by itself: a kind of tree, bush or stone. There is up to one of them for each spot of
    /// a grid, where it likes the ground.
    pub struct Growth: nearby {
        /// What the game calls it. From 1.
        number: u16 = 1,
        /// The matter that it grows on. 0 for any.
        matter: u16 = 0,
        /// Metres from one to the next.
        every: f32 = 8.0,
        /// The part of the land that has it, in patches so many metres apart.
        share: f32 = 1.0,
        parts: f32 = 200.0,
        /// Metres above the zero level.
        low: f32 = -1e6,
        high: f32 = 1e6,
        /// In degrees. Nothing holds on where it is steeper.
        steepest: f32 = 30.0,
        /// How large they are, compared with `trunk` and `tall`.
        smallest: f32 = 0.7,
        largest: f32 = 1.3,
        /// The radius of what things bump into. 0 for what everyone walks through.
        trunk: f32 = 0.0,
        tall: f32 = 1.0,
        /// How long it is, for what lies on the ground, such as a dead trunk. 0 for what stands.
        long: f32 = 0.0,
    }

    /// A point on the way of a river, from its spring to its end. [`Recipe::read`] works them out from the lines that
    /// start with `river`. A lake, from a line that starts with `lake`, is one bend alone.
    pub struct Bend: nearby {
        /// In the middle of the river, at the zero level.
        at: DVec3 = DVec3::ZERO,
        /// The surface of the water, in metres above the zero level.
        level: f32 = 0.0,
        /// In metres, from bank to bank.
        wide: f32 = 6.0,
        /// In the middle.
        deep: f32 = 1.5,
        /// Bends with the same number belong together.
        river: u32 = 0,
    }

    /// Somebody dug here, or filled something up. A ball.
    pub struct Stroke: nearby {
        /// From the middle of its region.
        at: Vec3 = Vec3::ZERO,
        radius: f32 = 1.0,
        /// Later ones work on what earlier ones left.
        order: u32 = 0,
        /// What it was filled with. 0 for a hole.
        matter: u16 = 0,
        spare: u16 = 0,
    }

    /// Marks the holder of the strokes in one region of a land.
    pub struct Region: nearby {
        x: i32 = 0,
        y: i32 = 0,
        z: i32 = 0,
    }

    /// The number of the next stroke. Only the server needs it.
    pub struct NextStroke {
        order: u32 = 1,
    }
}

/// What a [`Layer`] can be.
pub mod layer {
    /// Soft hills, with smaller ones on them.
    pub const HILLS: u16 = 1;
    /// Steep mountains with ridges, and valleys where everything has settled.
    pub const MOUNTAINS: u16 = 2;
    pub const CRATERS: u16 = 3;
    /// Turns what came before into steps, `height` metres each.
    pub const TERRACES: u16 = 4;
    /// Winding tunnels.
    pub const CAVES: u16 = 5;
    /// Makes room for a building: flat ground `height` metres above the zero level, `reach` metres around `at`. No
    /// trees or rocks grow near its middle, and no bushes either as far as it is `bare`.
    pub const FLAT: u16 = 6;
    /// Bends everything after it sideways by up to `height` metres, so that nothing looks like it was made by a rule.
    pub const BEND: u16 = 7;

    /// Breaks what came before into rocks where it is steep: ledges about `height` metres high, with gullies between them
    /// about `scale` metres apart. What is level stays as it was.
    pub const CRAGS: u16 = 8;

    pub(crate) const NAMES: [(&str, u16); 8] = [
        ("hills", HILLS),
        ("mountains", MOUNTAINS),
        ("craters", CRATERS),
        ("terraces", TERRACES),
        ("caves", CAVES),
        ("flat", FLAT),
        ("bend", BEND),
        ("crags", CRAGS),
    ];
}

/// Call once where the game registers its components.
pub fn register(world: &mut World) {
    world.register::<Land>();
    world.register_list::<Layer>();
    world.register_list::<Matter>();
    world.register_list::<Growth>();
    world.register_list::<Bend>();
    world.register::<Region>();
    world.register_list::<Stroke>();
    world.register_list::<Pool>();
    world.register_list::<Dam>();
    world.register_list::<flood::Run>();
    world.register_list::<flood::Trapped>();
    world.register::<flood::Looked>();
    world.register_derived::<flood::Floods>();
    world.register::<NextStroke>();
    world.register::<Fallen>();
    world.register::<Rots>();
    world.register::<das_place::Extent>();
    world.register_derived::<Lands>();
}

/// Works out all ground, and tells physics about it. Call it in `Game::prepare`.
pub fn prepare(world: &mut World) {
    world.refresh::<Lands>().offer(world);
}
