//! Air in the rooms of machines from das_machines: pressure, holes that it rushes out of, and vents that bring new air.
//!
//! A room is whatever parts close off from outside. Nobody marks it: build walls, a floor and a roof, and there is a room.
//! Shoot a hole into it, or open a door to somewhere emptier, and the air streams there until both are alike.
//!
//! 1. [`register`] and [`run`]: call `run` on the server in each tick, best after everything that builds, breaks,
//!    or opens doors.
//! 2. [`air_at`] and [`air_around`] say how much there is to breathe: 1 is as on the ground, and 0 is nothing. The game says
//!    what that does to people, to fire and to sound.
//! 3. [`wind_at`] is the stream towards a hole. [`drag`] is what it does to somebody, and works on both sides, so
//!    that whoever is dragged along sees it at once. [`carry`] does it to loose things.
//! 4. A kind of part with a [`VentKind`] fills the room that it touches.
//!
//! Everything lets air through that is hollow, and doors that are open. All else keeps it in, also windows and slopes.

mod map;
mod stream;

pub use map::{Map, Rooms};
pub use stream::{carry, drag, wind_at};

use das_entity::{Entity, World, component};
use das_machines::{Air, Machine, Machines, PartKind, density};
use das_math::Vec3;
use das_place::Spot;
use map::{HOLE, OUTSIDE, TIGHT};
use std::collections::{BTreeMap, BTreeSet};

component! {
    /// One room of a machine. A list that belongs to it.
    pub struct Room: nearby {
        /// How much air is in it. 1 is as on the ground.
        air: f32 = 0.0,
        /// How many cells it has.
        cells: u32 = 0,
        /// Its first cell. No other room has it.
        x: i16 = 0,
        y: i16 = 0,
        z: i16 = 0,
        /// The box around it: its lowest cell, and the first one beyond it.
        low_x: i16 = 0,
        low_y: i16 = 0,
        low_z: i16 = 0,
        high_x: i16 = 0,
        high_y: i16 = 0,
        high_z: i16 = 0,
        spare: u16 = 0,
    }

    /// A cell where a part was, or an open door is, while air still streams through it. A list that belongs to a machine.
    pub struct Hole: nearby {
        x: i16 = 0,
        y: i16 = 0,
        z: i16 = 0,
        spare: u16 = 0,
    }

    /// A cell that keeps the air of a room in. A list that belongs to a machine, so that we know what was closed when
    /// something is gone.
    pub struct Wall {
        x: i16 = 0,
        y: i16 = 0,
        z: i16 = 0,
        spare: u16 = 0,
    }

    /// All holes that lie together, and what goes through them. A list that belongs to a machine.
    pub struct Leak: nearby {
        /// The middle, along the axes of the machine.
        at: Vec3 = Vec3::ZERO,
        /// Which way it goes.
        way: Vec3 = Vec3::ZERO,
        /// Cubic metres in a second, of air as on the ground.
        flow: f32 = 0.0,
        /// Square metres.
        area: f32 = 0.0,
        /// The room that it comes from: its place in the list of [`Room`]s, and one more. 0 is outside.
        room: u32 = 0,
    }

    /// Makes a kind of part a vent. Goes on the same entity as its `PartKind`.
    pub struct VentKind: nearby {
        /// Cubic metres in a second that come out of each, until the room is full.
        flow: f32 = 4.0,
    }
}

/// Call once where the game registers its components, after that of das_machines.
pub fn register(world: &mut World) {
    world.register_list::<Room>();
    world.register_list::<Hole>();
    world.register_list::<Wall>();
    world.register_list::<Leak>();
    world.register::<VentKind>();
    world.register_derived::<Rooms>();
}

/// How fast air leaves through a hole into nothing, in metres a second: cubic metres for each square metre.
const RUSHES: f32 = 199.0;
/// Less than this between two rooms counts as nothing, and then they are one.
const ALIKE: f32 = 0.01;

/// The air outside a machine, where it is now.
pub fn outside(world: &World, machine: Entity) -> f32 {
    let Some(spot) = world.get::<Spot>(machine) else { return 0.0 };
    let air = world.get::<Air>(spot.place);
    air.map_or(0.0, |air| density(air, spot.at.narrow()) / Air::default().density)
}

/// How much air there is at a point of a machine, along its axes.
pub fn air_at(world: &World, machine: Entity, at: Vec3) -> f32 {
    let Some(rooms) = world.derived_before::<Rooms>() else { return 0.0 };
    let Some(map) = rooms.of(machine) else { return outside(world, machine) };
    let own = world.list::<Room>(machine);
    let cell = map.cell_at(at);
    let of = |label: u16| match label {
        OUTSIDE => Some(outside(world, machine)),
        TIGHT | HOLE => None,
        room => own.get(usize::from(room) - 1).map(|room| room.air),
    };
    // Whoever stands in a hole or leans into a wall breathes what is next to it.
    let near = || map::around(cell).into_iter().filter_map(|cell| of(map.label(cell))).reduce(f32::max);
    of(map.label(cell)).or_else(near).unwrap_or(0.0)
}

/// How much air somebody has around them, wherever they are. `high` is how far their head is over their spot.
pub fn air_around(world: &World, who: Entity, high: f32) -> f32 {
    let Some(spot) = world.get::<Spot>(who) else { return 0.0 };
    let at = spot.at.narrow() + spot.turn.up() * high;
    if world.has::<Machine>(spot.place) {
        return air_at(world, spot.place, at);
    }
    world.get::<Air>(spot.place).map_or(0.0, |air| density(air, spot.at.narrow()) / Air::default().density)
}

/// Rooms and holes that lie together, while air goes from one to another.
struct Group {
    cells: Vec<[i32; 3]>,
    /// The rooms that it touches, with how many sides of cells face each, and which way they lie.
    touches: BTreeMap<u16, (u32, Vec3)>,
}

/// Lets the air of every machine stream for one tick. `quick` is how fast: 1 is as in reality, where a room of a hundred
/// cubic metres with a hole of one square metre is empty after two seconds.
pub fn run(world: &mut World, seconds: f32, quick: f32) {
    let old = world.derived::<Rooms>();
    let machines = world.refresh::<Machines>();
    let vents: BTreeMap<u16, f32> = world
        .view::<(&VentKind, &PartKind)>()
        .map(|(_, (vent, kind))| (kind.number as u16, vent.flow))
        .collect();
    let mut all: Vec<Entity> = world.view::<&Machine>().map(|(machine, _)| machine).collect();
    all.sort_unstable();
    for machine in all {
        let Some(built) = machines.of(machine) else { continue };
        let before = old.of(machine);
        let rooms: Vec<Room> = world.list::<Room>(machine).to_vec();
        let mut holes: BTreeSet<[i32; 3]> = world.list::<Hole>(machine).iter().map(Hole::cell).collect();
        let same = before.is_some_and(|map| map.is_of(built, &holes) && map.has(&rooms));
        if same && holes.is_empty() {
            blow_in(world, machine, before, (built, &machines), &vents, rooms, seconds);
            continue;
        }
        // What was tight and is open now is a hole at first.
        let tight = Map::tight(built, &machines);
        #[cfg(not(fault = "rooms_are_empty_at_once"))]
        holes.extend(world.list::<Wall>(machine).iter().map(|wall| [wall.x, wall.y, wall.z].map(i32::from)));
        holes.retain(|cell| tight.label(*cell) != TIGHT);
        let mut map = tight.clone().with(&holes);
        let out = outside(world, machine);
        // Holes between places that are alike are none, and joining two rooms may leave others inside one.
        let mut air = fill(&rooms, &map, out);
        while !holes.is_empty() {
            let count = holes.len();
            for group in groups(&map, &holes) {
                let airs = group.touches.keys().map(|room| of(&air, *room, out));
                let (low, high) =
                    airs.fold((f32::MAX, f32::MIN), |(low, high), air| (low.min(air), high.max(air)));
                if group.touches.len() < 2 || high - low < ALIKE {
                    group.cells.iter().for_each(|cell| _ = holes.remove(cell));
                }
            }
            if holes.len() == count {
                break;
            }
            let known: Vec<Room> = with_air(&map, &air);
            map = tight.clone().with(&holes);
            air = fill(&known, &map, out);
        }
        let mut leaks = Vec::new();
        for group in groups(&map, &holes) {
            leaks.push(stream(&group, &map, &mut air, out, seconds, quick));
        }
        let rooms = with_air(&map, &air);
        let list: Vec<Hole> = holes.iter().map(|cell| Hole::at(*cell)).collect();
        if world.list::<Hole>(machine) != list {
            world.list_set(machine, &list);
        }
        let walls = map.walls();
        if world.list::<Wall>(machine) != walls {
            world.list_set(machine, &walls);
        }
        if world.list::<Leak>(machine) != leaks {
            world.list_set(machine, &leaks);
        }
        blow_in(world, machine, Some(&map), (built, &machines), &vents, rooms, seconds);
    }
}

/// Lets vents fill what they touch, and writes the rooms down.
fn blow_in(
    world: &mut World,
    machine: Entity,
    map: Option<&Map>,
    (built, machines): (&das_machines::Built, &Machines),
    vents: &BTreeMap<u16, f32>,
    mut rooms: Vec<Room>,
    seconds: f32,
) {
    let Some(map) = map else { return };
    if !vents.is_empty() && rooms.iter().any(|room| room.air < 1.0) {
        let whole = built.cell_size() * built.cell_size() * built.cell_size();
        for part in built.parts() {
            let Some(flow) = vents.get(&part.kind) else { continue };
            for room in map.touching(built, machines, part) {
                let Some(room) = rooms.get_mut(usize::from(room) - 1) else { continue };
                let more = flow * seconds / (room.cells as f32 * whole);
                room.air = if room.air < 1.0 { (room.air + more).min(1.0) } else { room.air };
            }
        }
    }
    if world.list::<Room>(machine) != rooms {
        world.list_set(machine, &rooms);
    }
}

fn of(air: &[f32], room: u16, out: f32) -> f32 {
    if room == OUTSIDE { out } else { air.get(usize::from(room) - 1).copied().unwrap_or(out) }
}

fn with_air(map: &Map, air: &[f32]) -> Vec<Room> {
    map.rooms().iter().zip(air).map(|(room, air)| Room { air: *air, ..*room }).collect()
}

/// How much air each room of a map has, from the rooms that were there before. What was closed off from outside has the
/// air from there.
fn fill(before: &[Room], map: &Map, out: f32) -> Vec<f32> {
    let mut sums = vec![(0.0_f32, 0.0_f32); map.rooms().len()];
    for room in before {
        let label = map.label([room.x, room.y, room.z].map(i32::from));
        if let Some(sum) = usize::from(label).checked_sub(1).and_then(|i| sums.get_mut(i)) {
            sum.0 += room.air * room.cells as f32;
            sum.1 += room.cells as f32;
        }
    }
    let new = map.rooms().iter().zip(sums).map(|(new, (air, cells))| {
        if cells > 0.0 {
            // Where a part was or a door is open there is room for more, and no air comes with it.
            return air / cells.max(new.cells as f32);
        }
        // A piece of a room that was divided.
        let cell = [new.x, new.y, new.z];
        let holds = |room: &&Room| {
            let (low, high) = ([room.low_x, room.low_y, room.low_z], [room.high_x, room.high_y, room.high_z]);
            (0..3).all(|i| low[i] <= cell[i] && cell[i] < high[i])
        };
        before.iter().filter(holds).min_by_key(|room| room.cells).map_or(out, |room| room.air)
    });
    new.collect()
}

fn groups(map: &Map, holes: &BTreeSet<[i32; 3]>) -> Vec<Group> {
    let (mut left, mut out) = (holes.clone(), Vec::new());
    while let Some(first) = left.pop_first() {
        let mut group = Group { cells: vec![first], touches: BTreeMap::new() };
        let mut next = 0;
        while let Some(cell) = group.cells.get(next).copied() {
            next += 1;
            for other in map::around(cell) {
                if left.remove(&other) {
                    group.cells.push(other);
                }
                let label = map.label(other);
                if label != TIGHT && label != HOLE {
                    let way = Vec3::from_array(std::array::from_fn(|i| (other[i] - cell[i]) as f32));
                    let side = group.touches.entry(label).or_default();
                    *side = (side.0 + 1, side.1 + way);
                }
            }
        }
        out.push(group);
    }
    out
}

/// Moves air through one group of holes.
fn stream(group: &Group, map: &Map, air: &mut [f32], out: f32, seconds: f32, quick: f32) -> Leak {
    let cell = map.cell_size();
    let middle = group
        .cells
        .iter()
        .fold(Vec3::ZERO, |sum, at| sum + Vec3::from_array(at.map(|part| part as f32 + 0.5)));
    let mut leak = Leak { at: middle * (cell / group.cells.len() as f32), ..Leak::default() };
    let sides: Vec<(u16, u32, Vec3)> =
        group.touches.iter().map(|(room, (faces, way))| (*room, *faces, *way)).collect();
    let volume = |room: u16| {
        let cells = usize::from(room).checked_sub(1).and_then(|i| map.rooms().get(i)).map(|room| room.cells);
        cells.map_or(f32::INFINITY, |cells| cells as f32 * cell * cell * cell)
    };
    for (i, a) in sides.iter().enumerate() {
        for b in &sides[i + 1..] {
            let (from, to) = if of(air, a.0, out) >= of(air, b.0, out) { (a, b) } else { (b, a) };
            let (high, low) = (of(air, from.0, out), of(air, to.0, out));
            if high <= 0.0 || high <= low {
                continue;
            }
            let area = from.1.min(to.1) as f32 * cell * cell;
            // Below half of the pressure on the other side it goes as fast as sound, and no faster.
            let part = (low / high).max(0.5);
            let fast = RUSHES * quick * 2.0 * (part * (1.0 - part)).sqrt();
            // What makes both alike. One of them is always a room.
            let (one, other) = (1.0 / volume(from.0), 1.0 / volume(to.0));
            let most = (high - low) / (one + other);
            let moved = (area * high * fast * seconds).min(most);
            for (room, change) in [(from.0, -moved * one), (to.0, moved * other)] {
                if let Some(air) = usize::from(room).checked_sub(1).and_then(|i| air.get_mut(i)) {
                    *air = (*air + change).max(0.0);
                }
            }
            if moved / seconds.max(1e-6) > leak.flow {
                leak.room = from.0.into();
            }
            leak.flow += moved / seconds.max(1e-6);
            leak.area = leak.area.max(area);
            leak.way += to.2 - from.2;
        }
    }
    leak.way = leak.way.direction_or(Vec3::Y);
    leak
}

impl Hole {
    fn at(cell: [i32; 3]) -> Self {
        let [x, y, z] = cell.map(|part| part as i16);
        Self { x, y, z, spare: 0 }
    }

    pub fn cell(&self) -> [i32; 3] {
        [self.x, self.y, self.z].map(i32::from)
    }
}
