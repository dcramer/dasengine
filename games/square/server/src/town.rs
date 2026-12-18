//! Builds the square: houses on three sides, a fountain, stalls, lamps, and a balcony to look at it all from.

use crate::people::Sight;
use das_entity::{Entity, World};
use das_game::{Lamp, Shape, material};
use das_math::{Quat, Random, Vec3, cos, sin};
use das_physics::Collider;
use das_place::Spot;
use square_shared::{FRONTS, Front};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Half of the square's width and length.
pub const WIDE: f32 = 30.0;
pub const LONG: f32 = 21.0;
/// How high the balcony is, and where its middle is.
pub const HIGH: f32 = 4.8;
pub const BALCONY: f32 = LONG + 4.0;

const WARM: Vec3 = Vec3::new(1.0, 0.72, 0.42);
const STONE: Vec3 = Vec3::new(0.62, 0.57, 0.50);

pub struct Builder<'a> {
    pub world: &'a mut World,
    pub town: Entity,
    /// Where its own axes are on the square.
    pub at: Vec3,
    pub turn: Quat,
}

impl Builder<'_> {
    fn spot(&self, at: Vec3, turn: Quat) -> Spot {
        let at = (self.at + self.turn.turn(at)).wide();
        Spot { at, place: self.town, turn: self.turn * turn }
    }

    /// Something to see.
    fn show(&mut self, at: Vec3, size: Vec3, look: Shape) {
        let spot = self.spot(at, Quat::NONE);
        self.world.spawn((spot, Shape { size, ..look }));
    }

    /// A piece from [`FRONTS`], with its foot on the wall at `at`.
    fn front(&mut self, at: Vec3, name: &str, color: Vec3) {
        let kind = FRONTS.iter().position(|own| *own == name).unwrap_or(0) as u32;
        let spot = self.spot(at, Quat::around(Vec3::Y, PI));
        self.world.spawn((spot, Front { kind, color }));
    }

    /// Something to see that nobody walks through.
    fn solid(&mut self, at: Vec3, size: Vec3, look: Shape) {
        let spot = self.spot(at, Quat::NONE);
        self.world.spawn((spot, Collider { size, ..Collider::default() }, Shape { size, ..look }));
    }

    fn lamp(&mut self, at: Vec3, down: bool, lamp: Lamp) {
        let turn = if down { Quat::around(Vec3::X, -FRAC_PI_2) } else { Quat::NONE };
        let spot = self.spot(at, turn);
        self.world.spawn((spot, lamp));
    }

    /// Something to go to. People stand on its `+Z` side.
    fn sight(&mut self, at: Vec3, turn: f32, around: f32) {
        let spot = self.spot(at, Quat::around(Vec3::Y, turn));
        self.world.spawn((spot, Sight { around }));
    }

    /// The same builder with its axes somewhere else.
    fn moved(&mut self, at: Vec3, turn: f32) -> Builder<'_> {
        let (at, turn) = (self.at + self.turn.turn(at), self.turn * Quat::around(Vec3::Y, turn));
        Builder { world: self.world, town: self.town, at, turn }
    }
}

fn stone(color: Vec3) -> Shape {
    Shape { color, material: material::CONCRETE, roughness: 0.75, rounding: 0.03, ..Shape::default() }
}

fn dark_metal() -> Shape {
    let color = Vec3::new(0.10, 0.11, 0.12);
    Shape { color, metal: 1.0, roughness: 0.45, rounding: 0.01, ..Shape::default() }
}

fn shines(color: Vec3, glow: f32) -> Shape {
    Shape { color, glow, rounding: 0.01, ..Shape::default() }
}

pub fn build(world: &mut World, town: Entity) {
    let mut build = Builder { world, town, at: Vec3::ZERO, turn: Quat::NONE };
    ground(&mut build);
    houses(&mut build);
    fountain(&mut build);
    stalls(&mut build);
    lamps(&mut build);
    balcony(&mut build);
}

/// Paving between bands of lighter stone.
fn ground(build: &mut Builder) {
    let size = Vec3::new(WIDE * 2.0 + 30.0, 1.0, LONG * 2.0 + 40.0);
    let paving = Shape {
        color: Vec3::new(0.50, 0.46, 0.42),
        material: material::PAVING,
        roughness: 0.55,
        ..Shape::default()
    };
    build.solid(Vec3::new(0.0, -0.5, 0.0), size, paving);
    let band = Shape { rounding: 0.004, roughness: 0.4, ..stone(Vec3::new(0.70, 0.65, 0.57)) };
    for x in -4..=4 {
        build.show(Vec3::new(x as f32 * 7.0, 0.0, 0.0), Vec3::new(0.5, 0.02, LONG * 2.0), band);
    }
    for z in -2..=2 {
        build.show(Vec3::new(0.0, 0.002, z as f32 * 8.0), Vec3::new(WIDE * 2.0, 0.02, 0.5), band);
    }
}

/// A row of fronts on all sides. The last one stands behind the balcony, so its first floor is higher, and nobody shops there.
fn houses(build: &mut Builder) {
    let sides = [
        (Vec3::new(0.0, 0.0, -LONG - 3.0), 0.0, WIDE, 4.0),
        (Vec3::new(-WIDE - 3.0, 0.0, 0.0), FRAC_PI_2, LONG + 6.0, 4.0),
        (Vec3::new(WIDE + 3.0, 0.0, 0.0), -FRAC_PI_2, LONG + 6.0, 4.0),
        (Vec3::new(0.0, 0.0, BALCONY + 3.0), PI, WIDE, HIGH + 0.2),
    ];
    let mut random = Random::new(11);
    for (at, turn, half, ground) in sides {
        let mut row = build.moved(at, turn);
        let mut left = -half - 2.0;
        while left < half {
            let bays = 2 + random.below(3) as usize;
            let wide = bays as f32 * 2.9 + 0.8;
            let storeys = 3 + random.below(3) as usize;
            // The floor of the balcony ends at the wall, without a gap to fall into.
            let ahead = if ground > HIGH { 0.0 } else { random.between(-0.5, 0.3) };
            let mut one = row.moved(Vec3::new(left + wide / 2.0, 0.0, ahead), 0.0);
            house(&mut one, &mut random, (bays, storeys), ground);
            left += wide + 0.05;
        }
    }
}

/// `ground` is how high its first floor is, in metres.
fn house(build: &mut Builder, random: &mut Random, (bays, storeys): (usize, usize), ground: f32) {
    let walls = [
        (Vec3::new(0.66, 0.36, 0.27), material::BRICK),
        (Vec3::new(0.74, 0.66, 0.52), material::CONCRETE),
        (Vec3::new(0.52, 0.30, 0.25), material::BRICK),
        (Vec3::new(0.62, 0.64, 0.62), material::CONCRETE),
        (Vec3::new(0.78, 0.60, 0.42), material::CONCRETE),
    ];
    let (color, of) = walls[random.below(walls.len() as u32) as usize];
    let wall = Shape { color, material: of, roughness: 0.8, rounding: 0.02, ..Shape::default() };
    let trim = stone(Vec3::new(0.80, 0.76, 0.68));
    let (bay, floor) = (2.9, 3.2);
    let (wide, high) = (bays as f32 * bay + 0.8, ground + storeys as f32 * floor);
    // The front is made of piers and beams, so that windows lie deep in it.
    let deep = 0.45;
    build.solid(Vec3::new(0.0, high / 2.0, -2.2), Vec3::new(wide, high, 3.5), wall);
    for i in 0..=bays {
        let x = (i as f32 - bays as f32 / 2.0) * bay;
        build.solid(Vec3::new(x, high / 2.0, -deep / 2.0), Vec3::new(0.95, high, deep), wall);
    }
    for storey in 0..=storeys {
        let y = ground + storey as f32 * floor;
        let beam = if storey == 0 { ground - 3.2 } else { 0.8 };
        build.show(Vec3::new(0.0, y - beam / 2.0, -deep / 2.0), Vec3::new(wide, beam, deep), wall);
    }
    // Stone at the ends, where the pieces of the bays do not reach.
    build.show(Vec3::new(0.0, high + 0.2, 0.0), Vec3::new(wide, 0.42, 0.3), trim);
    build.show(Vec3::new(0.0, ground - 0.13, -0.05), Vec3::new(wide, 0.16, 0.24), trim);
    // Every house has its own wood, and windows of its own kind.
    let woods = [
        Vec3::new(0.10, 0.22, 0.17),
        Vec3::new(0.12, 0.18, 0.30),
        Vec3::new(0.34, 0.10, 0.09),
        Vec3::new(0.40, 0.44, 0.42),
        Vec3::new(0.30, 0.19, 0.11),
        Vec3::new(0.10, 0.10, 0.11),
    ];
    let wood = woods[random.below(woods.len() as u32) as usize];
    let (shuts, rails) = (random.below(2) == 0, random.below(2) == 0);
    let door = random.below(bays as u32) as usize;
    for i in 0..bays {
        let x = (i as f32 + 0.5 - bays as f32 / 2.0) * bay;
        build.front(Vec3::new(x, high, 0.0), "cornice", wood);
        build.front(Vec3::new(x, ground - 0.20, 0.0), "ledge", wood);
        if i == door {
            entrance(build, x, wood);
        } else {
            shop(build, random, x, wood, ground < HIGH);
        }
        for storey in 0..storeys {
            let y = ground + storey as f32 * floor;
            let kind = match storey {
                0 if rails => "rail",
                _ if shuts => "shutters",
                _ => "window",
            };
            window(build, random, Vec3::new(x, y, 0.0), kind, wood);
        }
    }
}

/// `kind` is the piece from [`FRONTS`] without a light.
fn window(build: &mut Builder, random: &mut Random, at: Vec3, kind: &str, wood: Vec3) {
    let high = 2.4;
    let is_lit = random.between(0.0, 1.0) < 0.38;
    let glass = if is_lit {
        let color = WARM.blend(Vec3::new(1.0, 0.88, 0.7), random.between(0.0, 1.0));
        shines(color, random.between(0.7, 1.7))
    } else {
        Shape { color: Vec3::new(0.05, 0.06, 0.08), roughness: 0.05, rounding: 0.0, ..Shape::default() }
    };
    let middle = at + Vec3::new(0.0, high / 2.0, -0.38);
    build.show(middle, Vec3::new(1.95, high, 0.06), glass);
    build.front(at, &if is_lit { format!("{kind}-lit") } else { kind.to_owned() }, wood);
}

/// The door to the flats above, with a faint light over it.
fn entrance(build: &mut Builder, x: f32, wood: Vec3) {
    build.show(Vec3::new(x, 1.5, -0.40), Vec3::new(1.95, 3.0, 0.06), shines(WARM, 0.5));
    build.front(Vec3::new(x, 0.0, 0.0), "door", wood);
}

/// A lit shop window, sometimes under an awning.
/// `open` says whether people go there.
fn shop(build: &mut Builder, random: &mut Random, x: f32, wood: Vec3, open: bool) {
    let color = WARM.blend(Vec3::new(0.8, 0.9, 1.0), random.between(0.0, 0.7));
    build.show(
        Vec3::new(x, 1.75, -0.36),
        Vec3::new(1.95, 2.7, 0.06),
        shines(color, random.between(1.2, 2.4)),
    );
    build.front(Vec3::new(x, 0.0, 0.0), "shop", wood);
    if !open {
        return;
    }
    if random.between(0.0, 1.0) < 0.45 {
        build.sight(Vec3::new(x, 0.0, -0.3), 0.0, 1.3);
    }
    if random.between(0.0, 1.0) < 0.5 {
        let colors = [Vec3::new(0.62, 0.16, 0.12), Vec3::new(0.12, 0.32, 0.26), Vec3::new(0.78, 0.60, 0.24)];
        let cloth = Shape {
            color: colors[random.below(3) as usize],
            material: material::CLOTH,
            roughness: 0.9,
            size: Vec3::new(2.4, 0.05, 1.5),
            ..Shape::default()
        };
        let spot = build.spot(Vec3::new(x, 3.05, 0.62), Quat::around(Vec3::X, 0.42));
        build.world.spawn((spot, cloth));
    }
}

/// Two bowls with a rim of stone. Its water is still, so that it shows the evening.
fn fountain(build: &mut Builder) {
    let water =
        Shape { color: Vec3::new(0.03, 0.06, 0.07), roughness: 0.03, rounding: 0.0, ..Shape::default() };
    const SIDES: usize = 16;
    for i in 0..SIDES {
        let turn = i as f32 / SIDES as f32 * TAU;
        let mut side = build.moved(Vec3::new(sin(turn) * 3.6, 0.0, cos(turn) * 3.6), turn);
        side.solid(Vec3::new(0.0, 0.3, 0.0), Vec3::new(1.52, 0.6, 0.4), stone(STONE));
        side.show(Vec3::new(0.0, 0.63, 0.0), Vec3::new(1.60, 0.1, 0.55), stone(Vec3::new(0.76, 0.71, 0.63)));
        if i % 2 == 0 {
            side.sight(Vec3::ZERO, 0.0, 1.1);
            let lamp =
                Lamp { color: Vec3::new(0.45, 0.85, 1.0), strength: 2.2, reach: 4.5, ..Lamp::default() };
            side.lamp(Vec3::new(0.0, 0.62, -0.7), false, lamp);
        }
    }
    for turn in [0.0, PI / 4.0] {
        let mut one = build.moved(Vec3::ZERO, turn);
        one.show(Vec3::new(0.0, 0.42 + turn * 0.002, 0.0), Vec3::new(5.4, 0.08, 5.4), water);
    }
    build.solid(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.8, 2.0, 0.8), stone(STONE));
    let bowl = Shape { rounding: 0.18, ..stone(STONE) };
    for turn in 0..3 {
        let mut one = build.moved(Vec3::ZERO, turn as f32 * PI / 6.0);
        one.show(Vec3::new(0.0, 2.05, 0.0), Vec3::new(1.9, 0.36, 1.9), bowl);
    }
    let brass = Shape {
        color: Vec3::new(0.86, 0.66, 0.36),
        metal: 1.0,
        roughness: 0.2,
        rounding: 0.45,
        ..Shape::default()
    };
    build.show(Vec3::new(0.0, 2.85, 0.0), Vec3::new(0.9, 0.9, 0.9), brass);
}

/// Stalls with a roof of cloth, light inside, and people in front.
fn stalls(build: &mut Builder) {
    let places = [
        (-19.0, -9.0, 0.5),
        (-11.5, -13.0, 0.2),
        (11.5, -13.0, -0.2),
        (19.0, -9.0, -0.5),
        (-20.0, 7.0, 1.9),
        (20.0, 7.0, -1.9),
        (-11.0, 12.5, 2.9),
        (11.0, 12.5, -2.9),
    ];
    let colors = [Vec3::new(0.66, 0.15, 0.11), Vec3::new(0.86, 0.80, 0.68), Vec3::new(0.13, 0.34, 0.38)];
    for (i, (x, z, turn)) in places.into_iter().enumerate() {
        let mut stall = build.moved(Vec3::new(x, 0.0, z), turn);
        let wood = Shape {
            color: Vec3::new(0.46, 0.31, 0.19),
            material: material::WOOD,
            roughness: 0.7,
            rounding: 0.015,
            ..Shape::default()
        };
        stall.solid(Vec3::new(0.0, 0.5, 0.55), Vec3::new(3.2, 1.0, 0.6), wood);
        stall.show(Vec3::new(0.0, 1.03, 0.6), Vec3::new(3.4, 0.07, 0.8), wood);
        stall.solid(Vec3::new(0.0, 1.2, -1.0), Vec3::new(3.2, 2.4, 0.12), wood);
        for (x, z) in [(-1.6, 0.9), (1.6, 0.9), (-1.6, -1.0), (1.6, -1.0)] {
            stall.show(Vec3::new(x, 1.3, z), Vec3::new(0.1, 2.6, 0.1), wood);
        }
        // Stripes of cloth.
        for stripe in 0..7 {
            let color = if stripe % 2 == 0 { colors[i % 3] } else { Vec3::new(0.90, 0.87, 0.80) };
            let size = Vec3::new(0.52, 0.04, 2.7);
            let cloth = Shape { color, size, material: material::CLOTH, roughness: 0.9, ..Shape::default() };
            let at = Vec3::new((stripe as f32 - 3.0) * 0.52, 2.68, 0.1);
            let spot = stall.spot(at, Quat::around(Vec3::X, 0.18));
            stall.world.spawn((spot, cloth));
        }
        // What they sell.
        let mut random = Random::new(40 + i as u64);
        for _ in 0..12 {
            let size = random.between(0.12, 0.24);
            let at = Vec3::new(random.between(-1.45, 1.45), 1.07 + size / 2.0, random.between(0.4, 0.8));
            let color =
                Vec3::new(random.between(0.4, 0.9), random.between(0.25, 0.7), random.between(0.1, 0.35));
            let rounding = if random.below(2) == 0 { size / 2.0 } else { size * 0.3 };
            stall.show(
                at,
                Vec3::new(size, size, size),
                Shape { color, rounding, roughness: 0.5, ..Shape::default() },
            );
        }
        stall.show(
            Vec3::new(0.0, 2.3, 0.0),
            Vec3::new(0.16, 0.16, 0.16),
            Shape { rounding: 0.08, ..shines(WARM, 9.0) },
        );
        let lamp = Lamp { color: WARM, strength: 9.0, reach: 8.0, ..Lamp::default() };
        stall.lamp(Vec3::new(0.0, 2.15, 0.15), false, lamp);
        for x in [-1.0, 0.0, 1.0] {
            stall.sight(Vec3::new(x, 0.0, 0.6), 0.0, 1.0);
        }
    }
}

/// Posts with lamps, and strings of small lights from one to the next.
fn lamps(build: &mut Builder) {
    let mut tops = Vec::new();
    for x in [-22.0_f32, -7.5, 7.5, 22.0] {
        for z in [-16.0, 0.0, 16.0] {
            if x.abs() < 10.0 && z == 0.0 {
                continue;
            }
            build.solid(Vec3::new(x, 0.25, z), Vec3::new(0.42, 0.5, 0.42), dark_metal());
            build.solid(Vec3::new(x, 2.6, z), Vec3::new(0.12, 5.2, 0.12), dark_metal());
            let ball = Shape { rounding: 0.21, ..shines(WARM, 8.0) };
            build.show(Vec3::new(x, 5.35, z), Vec3::new(0.42, 0.42, 0.42), ball);
            let lamp = Lamp { color: WARM, strength: 34.0, reach: 15.0, ..Lamp::default() };
            build.lamp(Vec3::new(x, 5.05, z), false, lamp);
            tops.push(Vec3::new(x, 5.0, z));
        }
    }
    let colors = [WARM, Vec3::new(1.0, 0.45, 0.30), Vec3::new(0.55, 0.85, 1.0), Vec3::new(1.0, 0.88, 0.55)];
    for (i, a) in tops.iter().enumerate() {
        for b in &tops[i + 1..] {
            // Along the rows only.
            if (a.x - b.x).abs() > 0.1 && ((a.z - b.z).abs() > 0.1 || (a.x - b.x).abs() > 16.0) {
                continue;
            }
            if (a.z - b.z).abs() > 17.0 {
                continue;
            }
            let count = ((*b - *a).length() / 1.1) as usize;
            for n in 1..count {
                let part = n as f32 / count as f32;
                let sags = 4.0 * part * (1.0 - part) * 0.9;
                let ball = Shape { rounding: 0.045, ..shines(colors[(n + i) % colors.len()], 6.0) };
                build.show(a.blend(*b, part) - Vec3::Y * sags, Vec3::new(0.09, 0.09, 0.09), ball);
            }
        }
    }
}

/// Where visitors arrive. Stairs go down on both sides.
fn balcony(build: &mut Builder) {
    let floor = Shape { roughness: 0.35, ..stone(Vec3::new(0.66, 0.61, 0.54)) };
    build.solid(Vec3::new(0.0, HIGH / 2.0, BALCONY), Vec3::new(14.0, HIGH, 6.0), floor);
    let rail = Shape { color: Vec3::new(0.86, 0.66, 0.36), roughness: 0.25, ..dark_metal() };
    let edge = BALCONY - 2.9;
    build.solid(Vec3::new(0.0, HIGH + 1.0, edge), Vec3::new(14.0, 0.07, 0.09), rail);
    let bar = Vec3::new(14.0, 1.0, 0.04);
    let spot = build.spot(Vec3::new(0.0, HIGH + 0.5, edge), Quat::NONE);
    build.world.spawn((spot, Collider { size: bar, ..Collider::default() }));
    for i in 0..=56 {
        let at = Vec3::new(i as f32 * 0.25 - 7.0, HIGH + 0.5, edge);
        build.show(at, Vec3::new(0.025, 1.0, 0.025), dark_metal());
    }
    const STEPS: usize = 24;
    let step = HIGH / STEPS as f32;
    for side in [-1.0, 1.0] {
        for i in 0..STEPS {
            let high = HIGH - i as f32 * step;
            let at = Vec3::new(side * (7.0 + (i as f32 + 0.5) * 0.32), high / 2.0, BALCONY + 1.2);
            build.solid(at, Vec3::new(0.32, high, 3.0), Shape { rounding: 0.01, ..floor });
        }
    }
}
