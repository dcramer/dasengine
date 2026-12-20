//! The station, as data. Only one half is written down. The other half is the same, turned around, so that
//! neither side has an advantage.

use das_game::{Shape, material, material::*};
use das_math::Vec3;

/// Metres in one cell of the plan.
const CELL: i32 = 2;
/// Cells from the middle to the edge.
const HALF: i32 = 27;
const WIDE: usize = (HALF * 2) as usize;
const WALL: f32 = 0.4;

pub struct Room {
    pub name: &'static str,
    /// Where ore comes out of the ground.
    pub well: [f32; 2],
    /// The box that lights the room, and which way it faces in quarter turns.
    pub power: [f32; 2],
}

/// By number, from 1.
pub const ROOMS: [Room; 9] = [
    Room { name: "Landing", well: [-35.0, 47.0], power: [-41.0, 51.6] },
    Room { name: "The Deep", well: [35.0, -47.0], power: [41.0, -51.6] },
    Room { name: "Drill Hall", well: [0.0, 0.0], power: [-6.0, 13.6] },
    Room { name: "Reactor", well: [-48.0, 0.0], power: [-36.0, 9.6] },
    Room { name: "Cold Store", well: [48.0, 0.0], power: [36.0, -9.6] },
    Room { name: "Workshop", well: [-7.0, 46.0], power: [5.0, 49.6] },
    Room { name: "Pumps", well: [7.0, -46.0], power: [-5.0, -49.6] },
    Room { name: "Crew Deck", well: [-46.0, -46.0], power: [-36.0, -49.6] },
    Room { name: "Ice Cave", well: [46.0, 46.0], power: [36.0, 49.6] },
];

/// Where the first core stands. The first heart is on the other side.
pub const CORE_AT: [f32; 2] = [-44.0, 44.0];

/// From one corner to the other in metres, how high, and the room it belongs to.
struct Open(i32, i32, i32, i32, f32, u32);

const OPEN: [Open; 24] = [
    Open(-52, 30, -30, 52, 6.0, 1),
    Open(-14, -14, 14, 14, 10.0, 3),
    Open(-52, -10, -32, 10, 6.0, 4),
    Open(-12, 32, 10, 50, 5.0, 6),
    Open(-50, -50, -30, -32, 4.4, 8),
    // Ways between the rooms.
    Open(-44, 10, -40, 30, 3.4, 4),
    Open(-30, 40, -12, 44, 3.4, 6),
    Open(-36, 22, -32, 30, 3.4, 3),
    Open(-36, 18, -10, 22, 3.4, 3),
    Open(-14, 14, -10, 18, 3.4, 3),
    Open(-32, -2, -14, 2, 3.4, 4),
    Open(-44, -32, -40, -10, 3.4, 8),
    Open(-30, -42, -10, -38, 3.4, 7),
    Open(-36, -32, -32, -22, 3.4, 8),
    Open(-36, -22, -10, -18, 3.4, 8),
    Open(-14, -18, -10, -14, 3.4, 8),
    Open(-2, 14, 2, 32, 3.4, 6),
    // Low ones, where only the small fit.
    Open(-38, -20, -36, -10, 1.2, 4),
    Open(-30, 34, -22, 36, 1.2, 1),
    Open(-24, 22, -22, 34, 1.2, 1),
    Open(-20, 22, -18, 40, 1.2, 6),
    Open(-24, 2, -22, 18, 1.2, 3),
    Open(-24, -18, -22, -2, 1.2, 8),
    Open(-20, -38, -18, -22, 1.2, 7),
];

fn turned_room(room: u32) -> u32 {
    [0, 2, 1, 3, 5, 4, 7, 6, 9, 8][room as usize]
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Cell {
    high: f32,
    room: u32,
}

const ROCK: Cell = Cell { high: 0.0, room: 0 };

fn cells() -> Vec<Cell> {
    let mut cells = vec![ROCK; WIDE * WIDE];
    let index = |at: i32| (at / CELL + HALF) as usize;
    for Open(x0, z0, x1, z1, high, room) in OPEN {
        for z in index(z0)..index(z1) {
            for x in index(x0)..index(x1) {
                for (at, room) in
                    [(z * WIDE + x, room), (WIDE * WIDE - 1 - (z * WIDE + x), turned_room(room))]
                {
                    if high > cells[at].high {
                        cells[at] = Cell { high, room };
                    }
                }
            }
        }
    }
    cells
}

/// Which parts are open, for a map on the screen: corners in metres and the room of each strip.
pub fn strips() -> Vec<([f32; 4], u32)> {
    let cells = cells();
    merged(|x, z| Some(cells[z * WIDE + x]).filter(|cell| cell.high > 1.5).map(|cell| cell.room))
}

/// The number of the room at a point, or 0 in solid rock.
pub fn room_at(x: f32, z: f32) -> u32 {
    let index = |at: f32| (at / CELL as f32).floor() as i32 + HALF;
    let (x, z) = (index(x), index(z));
    let inside = 0..HALF * 2;
    if !inside.contains(&x) || !inside.contains(&z) {
        return 0;
    }
    thread_local!(static CELLS: Vec<Cell> = cells());
    CELLS.with(|cells| cells[z as usize * WIDE + x as usize].room)
}

pub fn room_name(room: u32) -> &'static str {
    ROOMS.get((room as usize).wrapping_sub(1)).map_or("", |room| room.name)
}

/// Covers equal cells with as few rectangles as is easy.
fn merged<T: PartialEq + Copy>(of: impl Fn(usize, usize) -> Option<T>) -> Vec<([f32; 4], T)> {
    let mut done = vec![false; WIDE * WIDE];
    let mut out = Vec::new();
    for z in 0..WIDE {
        for x in 0..WIDE {
            let Some(kind) = of(x, z).filter(|_| !done[z * WIDE + x]) else { continue };
            let same = |x: usize, z: usize, done: &[bool]| of(x, z) == Some(kind) && !done[z * WIDE + x];
            let wide = (x..WIDE).take_while(|x| same(*x, z, &done)).count();
            let deep = (z..WIDE).take_while(|z| (x..x + wide).all(|x| same(x, *z, &done))).count();
            for z in z..z + deep {
                done[z * WIDE + x..z * WIDE + x + wide].fill(true);
            }
            let at = |cell: usize| ((cell as i32 - HALF) * CELL) as f32;
            out.push(([at(x), at(z), at(x + wide), at(z + deep)], kind));
        }
    }
    out
}

/// Something solid that never moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub at: Vec3,
    pub size: Vec3,
    pub look: Shape,
    /// One of `das_physics::form`.
    pub form: u32,
    pub room: u32,
    /// The model that players see instead of this box, or "" where the box itself is seen.
    pub model: &'static str,
}

/// A light in a ceiling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub at: Vec3,
    pub color: Vec3,
    pub bright: f32,
    pub reach: f32,
    pub room: u32,
    /// Broken ones hang there and are dark.
    pub works: bool,
}

fn look(color: [f32; 3], roughness: f32, metal: f32, material: u32) -> Shape {
    Shape { color: Vec3::from_array(color), roughness, metal, material, rounding: 0.0, ..Shape::default() }
}

/// What the walls, the floor and the ceiling of a room are made of.
fn looks(room: u32) -> [Shape; 3] {
    // Most of it is behind bays, which bring their own colour. What is left of the wall stays in the dark.
    let panels = |color: [f32; 3]| look(color.map(|part| part * 0.4), 0.5, 0.0, PANELS);
    // Every floor is what the work in its room needs, so one knows by the feet where one is.
    let floor = match room {
        // Poured and driven over for years.
        1 => look([0.34, 0.345, 0.35], 0.34, 0.0, CONCRETE),
        // Sealed, so that nothing gets in. It mirrors what glows above it.
        4 => look([0.085, 0.105, 0.105], 0.19, 0.0, PLAIN),
        5 => look([0.42, 0.46, 0.50], 0.30, 0.25, PLATES),
        6 => look([0.36, 0.33, 0.28], 0.38, 0.0, WORN),
        7 => look([0.20, 0.22, 0.24], 0.20, 0.0, CONCRETE),
        8 => look([0.24, 0.145, 0.085], 0.32, 0.0, WOOD),
        _ => look([0.30, 0.31, 0.33], 0.40, 0.25, PLATES),
    };
    let ceiling = look([0.17, 0.175, 0.19], 0.8, 0.0, CONCRETE);
    match room {
        2 | 9 => [
            look([0.58, 0.65, 0.69], 0.35, 0.0, ICE),
            look([0.53, 0.58, 0.62], 0.4, 0.0, ICE),
            look([0.57, 0.63, 0.68], 0.35, 0.0, material::ROCK),
        ],
        1 => [panels([0.65, 0.65, 0.63]), floor, ceiling],
        3 => [panels([0.60, 0.57, 0.50]), floor, ceiling],
        4 => [panels([0.53, 0.59, 0.58]), floor, ceiling],
        5 => [panels([0.62, 0.67, 0.70]), floor, ceiling],
        6 => [panels([0.67, 0.58, 0.45]), floor, ceiling],
        7 => [panels([0.47, 0.55, 0.61]), floor, ceiling],
        _ => [look([0.63, 0.60, 0.57], 0.7, 0.0, WORN), floor, ceiling],
    }
}

fn block(low: Vec3, high: Vec3, look: Shape, room: u32) -> Piece {
    Piece { at: (low + high) * 0.5, size: high - low, look, form: 0, room, model: "" }
}

/// Everything solid in the station.
pub fn pieces() -> Vec<Piece> {
    let cells = cells();
    let mut out = Vec::new();
    for ([x0, z0, x1, z1], cell) in merged(|x, z| Some(cells[z * WIDE + x]).filter(|cell| cell.high > 0.0)) {
        let [_, floor, ceiling] = looks(cell.room);
        out.push(block(Vec3::new(x0, -0.5, z0), Vec3::new(x1, 0.0, z1), floor, cell.room));
        let (low, high) = (Vec3::new(x0, cell.high, z0), Vec3::new(x1, cell.high + WALL, z1));
        out.push(block(low, high, ceiling, cell.room));
    }
    walls(&cells, &mut out);
    let mut half = Vec::new();
    furniture(&mut half);
    for piece in half {
        out.push(piece);
        let at = Vec3::new(-piece.at.x, piece.at.y, -piece.at.z);
        let room = turned_room(piece.room);
        out.push(Piece { at, room, model: frozen(piece.model, room), ..piece });
    }
    // The drill over the well in the middle.
    let steel = look([0.69, 0.59, 0.37], 0.35, 0.0, WORN);
    out.push(Piece {
        at: Vec3::new(0.0, 7.2, 0.0),
        size: Vec3::new(2.6, 5.6, 2.6),
        look: Shape { rounding: 0.3, ..steel },
        form: das_physics::form::BOX,
        room: 3,
        model: "drill",
    });
    out
}

/// A part of the plan where the height changes, all along in the same way.
struct Edge {
    /// Towards what is lower.
    out: (i32, i32),
    /// The line between both, and where it begins and ends on that, in metres.
    face: f32,
    ends: [f32; 2],
    /// The same without what another wall takes at a corner.
    trimmed: [f32; 2],
    here: Cell,
    there: f32,
}

fn edges(cells: &[Cell]) -> Vec<Edge> {
    let at = |x: i32, z: i32| {
        let inside = (0..WIDE as i32).contains(&x) && (0..WIDE as i32).contains(&z);
        if inside { cells[z as usize * WIDE + x as usize] } else { ROCK }
    };
    let mut out = Vec::new();
    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        for line in 0..WIDE as i32 {
            let mut along = 0;
            while along < WIDE as i32 {
                let cell = |along: i32| if dx != 0 { (line, along) } else { (along, line) };
                let pair = |along: i32| {
                    let (x, z) = cell(along);
                    (at(x, z), at(x + dx, z + dz).high)
                };
                let (here, there) = pair(along);
                if here.high <= there {
                    along += 1;
                    continue;
                }
                let start = along;
                while along < WIDE as i32 && pair(along) == (here, there) {
                    along += 1;
                }
                let metres = |cell: i32| ((cell - HALF) * CELL) as f32;
                // Where another wall goes around the same corner, the higher one keeps it. Two in one place would
                // flicker.
                let gives_way = |last: i32, beyond: i32| {
                    let (x, z) = cell(last);
                    let across = at(x + dx, z + dz).high;
                    let (x, z) = cell(beyond);
                    let corner = at(x + dx, z + dz).high;
                    corner > across && (corner > here.high || (corner == here.high && dx != 0))
                };
                let trim = |yes: bool| if yes { WALL } else { 0.0 };
                let ends = [metres(start), metres(along)];
                let trimmed = [
                    ends[0] + trim(gives_way(start, start - 1)),
                    ends[1] - trim(gives_way(along - 1, along)),
                ];
                let face = metres(line + i32::from(dx + dz > 0));
                out.push(Edge { out: (dx, dz), face, ends, trimmed, here, there });
            }
        }
    }
    out
}

/// A wall wherever the height changes from one cell to the next.
fn walls(cells: &[Cell], out: &mut Vec<Piece>) {
    for Edge { out: (dx, dz), face, trimmed: [from, to], here, there, .. } in edges(cells) {
        // Above a lower way in, its ceiling is already there.
        let there = if there > 0.0 { there + WALL } else { 0.0 };
        if to - from < 0.01 || here.high - there < 0.01 {
            continue;
        }
        let (near, far) = if dx + dz > 0 { (face, face + WALL) } else { (face - WALL, face) };
        let (low, high) = if dx != 0 {
            (Vec3::new(near, there, from), Vec3::new(far, here.high, to))
        } else {
            (Vec3::new(from, there, near), Vec3::new(to, here.high, far))
        };
        out.push(block(low, high, looks(here.room)[0], here.room));
    }
}

/// A model that is only for the eye. It stops nobody.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dress {
    pub model: &'static str,
    /// Where its foot is, or what it hangs from.
    pub at: Vec3,
    /// Quarter turns to the left. At 0 its front looks to -Z.
    pub quarters: u8,
    pub room: u32,
    /// Hangs up there, where an overseer looks through.
    pub hangs: bool,
}

/// Every model in the station that does not move: those that stand for a solid piece, and what walls and ceilings carry.
/// Low enough to touch is only what is flat against a wall.
pub fn dress() -> Vec<Dress> {
    let mut out = Vec::new();
    for (index, piece) in pieces().into_iter().enumerate().filter(|(_, piece)| !piece.model.is_empty()) {
        let own = MODELS.iter().find(|(name, _)| *name == piece.model).map_or([0.0; 3], |(_, size)| *size);
        let round = (own[0] - own[2]).abs() < 0.01;
        // What is as wide as deep looks another way each time.
        let quarters = match (round, (own[0] - piece.size.x).abs() < 0.01) {
            (true, _) => (index * 7 % 4) as u8,
            (false, true) => 0,
            (false, false) => 1,
        };
        let at = piece.at - Vec3::Y * (piece.size.y * 0.5);
        out.push(Dress { model: piece.model, at, quarters, room: piece.room, hangs: false });
    }
    let cells = cells();
    for edge in edges(&cells) {
        on_wall(&cells, &edge, &mut out);
    }
    for piece in pieces() {
        on_thin_wall(&piece, &mut out);
    }
    for Mark { model, room, at: [x, z], quarters, .. } in MARKS {
        out.push(Dress { model, at: Vec3::new(x, 0.0, z), quarters, room, hangs: false });
    }
    for light in lights() {
        let at = light.at + Vec3::Y * 0.25;
        out.push(Dress { model: "lamp", at, quarters: 0, room: light.room, hangs: true });
    }
    for Open(x0, z0, x1, z1, high, room) in OPEN {
        if high < 2.0 {
            continue;
        }
        let mut half = Vec::new();
        on_ceiling([x0 as f32, z0 as f32, x1 as f32, z1 as f32], high, room, &mut half);
        for dress in half {
            out.push(dress);
            // The hall in the middle is its own other half.
            if room != 3 || high < 5.0 || dress.model == "duct" {
                let at = Vec3::new(-dress.at.x, dress.at.y, -dress.at.z);
                out.push(Dress { at, room: turned_room(room), quarters: (dress.quarters + 2) % 4, ..dress });
            }
        }
    }
    // Nobody built anything in the ice.
    out.retain(|dress| {
        !is_ice(dress.room)
            || ["lamp", "gate", "hatch", "berg", "lump", "column", "icicles", "crystals"]
                .contains(&dress.model)
            || ["sign", "ice-"].iter().any(|start| dress.model.starts_with(start))
    });
    out
}

/// How high the bays along a wall are, and what goes on top of them. See `client/art/walls.py`.
const BAY: f32 = 2.75;
/// How thick walls within a room are.
const THIN: f32 = 0.2;
const UPPER: f32 = 1.5;

/// What the bays along the walls of a room are, in turn. Every room has something that no other has as much of.
fn bays(room: u32, hall: bool) -> &'static [&'static str] {
    if !hall {
        return &["bay", "bay", "bay-light", "bay", "bay-pipes", "bay", "bay-light", "bay-vent"];
    }
    match room {
        1 => &["bay-lockers", "bay", "bay-light", "bay-bottles", "bay", "bay-screen", "bay-light"],
        3 => &["bay-pipes", "bay", "bay-light", "bay-vent", "bay", "bay-screen", "bay-light"],
        4 => &["bay-screen", "bay-pipes", "bay-light", "bay", "bay-pipes"],
        5 => &["bay-bottles", "bay-bottles", "bay-light", "bay", "bay-vent"],
        6 => &["bay-lockers", "bay", "bay-light", "bay-screen", "bay-bottles", "bay", "bay-light"],
        7 => &["bay-vent", "bay-pipes", "bay-light", "bay-pipes", "bay-screen"],
        _ => &["bay-lockers", "bay-light", "bay-lockers", "bay", "bay-screen", "bay-light", "bay"],
    }
}

/// Of all ways out of the room at a point, the one that leads most towards the middle of the station.
pub fn way_out(x: f32, z: f32) -> Option<Vec3> {
    static GATES: std::sync::LazyLock<Vec<(u32, Vec3)>> = std::sync::LazyLock::new(|| {
        let gates = dress().into_iter().filter(|dress| dress.model == "gate");
        gates.map(|gate| (gate.room, gate.at)).collect()
    });
    let room = room_at(x, z);
    let here = GATES.iter().filter(|(of, _)| *of == room).map(|(_, at)| *at);
    here.min_by(|a, b| a.length().total_cmp(&b.length()))
}

/// Something large against a wall of a room, by which people know where they are. See `client/art/marks.py`.
struct Mark {
    model: &'static str,
    room: u32,
    /// The middle of its foot, on the wall.
    at: [f32; 2],
    quarters: u8,
    wide: f32,
}

const MARKS: [Mark; 6] = [
    Mark { model: "door-bay", room: 1, at: [-52.0, 41.0], quarters: 3, wide: 6.0 },
    Mark { model: "reactor", room: 4, at: [-52.0, 0.0], quarters: 3, wide: 6.0 },
    Mark { model: "cryo", room: 5, at: [52.0, 0.0], quarters: 1, wide: 6.0 },
    Mark { model: "press", room: 6, at: [-7.0, 50.0], quarters: 0, wide: 5.0 },
    Mark { model: "pump-wheel", room: 7, at: [7.0, -50.0], quarters: 2, wide: 5.0 },
    Mark { model: "window", room: 8, at: [-50.0, -45.0], quarters: 3, wide: 5.0 },
];

/// The signs over the ways, by the room that a way leads to.
const SIGNS: [&str; 9] =
    ["sign-1", "sign-2", "sign-3", "sign-4", "sign-5", "sign-6", "sign-7", "sign-8", "sign-9"];

/// Follows a way from its first cell to the nearest hall that is not the one it began in.
fn leads_to(cells: &[Cell], x: f32, z: f32, from: u32) -> Option<u32> {
    let cell = |at: f32| (at.div_euclid(CELL as f32) as i32 + HALF) as usize;
    let mut seen = vec![false; cells.len()];
    let mut next = std::collections::VecDeque::from([cell(z) * WIDE + cell(x)]);
    while let Some(at) = next.pop_front() {
        let here = *cells.get(at)?;
        if here.high < 2.0 || std::mem::replace(&mut seen[at], true) {
            continue;
        }
        if here.high > 4.0 {
            if here.room != from {
                return Some(here.room);
            }
            continue;
        }
        next.extend([at - 1, at + 1, at - WIDE, at + WIDE]);
    }
    None
}

fn on_wall(cells: &[Cell], edge: &Edge, out: &mut Vec<Dress>) {
    let Edge { out: (dx, dz), face, ends: [from, to], here, there, .. } = *edge;
    let quarters = match (dx, dz) {
        (0, 1) => 0,
        (1, 0) => 1,
        (0, -1) => 2,
        _ => 3,
    };
    let mut put = |model: &'static str, along: f32, high: f32, hangs: bool| {
        let at = if dx != 0 { Vec3::new(face, high, along) } else { Vec3::new(along, high, face) };
        out.push(Dress { model, at, quarters, room: here.room, hangs });
    };
    let long = to - from;
    if there > 0.0 {
        let middle = (from + to) * 0.5;
        // It needs room above the way, which another way of the same height does not have.
        if there > 3.0 && (long - 4.0).abs() < 0.01 && here.high > 4.0 {
            put("gate", middle, 0.0, false);
            let (x, z) = if dx != 0 { (face + dx as f32, middle) } else { (middle, face + dz as f32) };
            if let Some(room) = leads_to(cells, x, z, here.room) {
                // On the front of what goes over the way.
                put(SIGNS[room as usize - 1], middle, 3.66, true);
                if let Some(sign) = out.last_mut() {
                    sign.at -= Vec3::new(dx as f32, 0.0, dz as f32) * 0.26;
                }
            }
        } else if there < 1.5 && (long - 2.0).abs() < 0.01 {
            put("hatch", middle, 0.0, false);
        }
        return;
    }
    if here.high < 2.0 {
        return;
    }
    for part in 0..(long / 2.0).round() as i32 {
        let along = from + 1.0 + part as f32 * 2.0;
        let (x, z) = if dx != 0 { (face, along) } else { (along, face) };
        let near = |[at, to]: [f32; 2]| (at - x).abs().max((to - z).abs()) < 1.7;
        let covered = |mark: &Mark| {
            let [at, to] = mark.at;
            (at - x).abs().max((to - z).abs()) < mark.wide * 0.5 + 0.5
        };
        if MARKS.iter().any(covered) {
            // Something larger stands here.
            continue;
        }
        if is_ice(here.room) {
            if !ROOMS.iter().any(|room| near(room.power)) {
                in_ice(here.high, along + face * 3.0, |model, high, hangs| put(model, along, high, hangs));
            }
            continue;
        }
        if ROOMS.iter().any(|room| near(room.power)) {
            // The box with the switches stands here.
            put("skirting", along, 0.0, false);
        } else {
            let hall = here.high > 4.0;
            let kinds = bays(here.room, hall);
            // Counted from the middle of the map, so that both halves get the same.
            put(kinds[(along.abs() / 2.0) as usize % kinds.len()], along, 0.0, false);
            for level in 0..((here.high - BAY - 1.0) / UPPER).max(0.0) as i32 {
                put("upper", along, BAY + level as f32 * UPPER, true);
            }
        }
        if here.high < 4.0 {
            put(if dx + dz > 0 { "pipes" } else { "tray" }, along, here.high - 0.08, true);
        } else {
            put("tray", along, here.high - 0.38, true);
            // Banners hang on the others.
            if dx != 0 {
                put("pipes", along, here.high - 0.95, true);
            }
        }
    }
}

/// Two metres of a wall of ice. `number` makes neighbours differ.
fn in_ice(high: f32, number: f32, mut put: impl FnMut(&'static str, f32, bool)) {
    let number = (number.abs() * 0.5) as usize;
    put(["ice-1", "ice-3", "ice-2", "ice-4", "ice-2", "ice-1", "ice-4", "ice-3"][number % 8], 0.0, false);
    if high > 5.0 {
        put("ice-top", 4.3, true);
    }
    if !number.is_multiple_of(3) {
        put("icicles", high - 0.02, true);
    }
    if number % 5 == 2 {
        put("crystals", 0.0, false);
    }
}

/// Covers both sides of a thin wall that stands in a room.
fn on_thin_wall(piece: &Piece, out: &mut Vec<Dress>) {
    let Vec3 { x: wide, y: high, z: deep } = piece.size;
    // Only what the furniture brings: walls of the rooms have a side each already.
    if (wide.min(deep) - THIN).abs() > 0.01 || high < 4.0 || wide.max(deep) < 4.0 {
        return;
    }
    let along_x = wide > deep;
    let count = (wide.max(deep) / 2.0).floor() as i32;
    for part in 0..count {
        let along = (part as f32 - (count - 1) as f32 * 0.5) * 2.0;
        for (side, quarters) in [(-1.0, if along_x { 0 } else { 1 }), (1.0, if along_x { 2 } else { 3 })] {
            let off = side * THIN * 0.5;
            let foot = piece.at - Vec3::Y * (high * 0.5);
            let foot = foot + if along_x { Vec3::new(along, 0.0, off) } else { Vec3::new(off, 0.0, along) };
            let mut put = |model: &'static str, up: f32, hangs: bool| {
                out.push(Dress { model, at: foot + Vec3::Y * up, quarters, room: piece.room, hangs });
            };
            if is_ice(piece.room) {
                in_ice(high, along * 2.0 + side * 3.0 + foot.x, put);
            } else {
                let kinds = bays(piece.room, true);
                // Counted so that the other half gets the same.
                let number = part + if side * foot.x > 0.0 { 2 } else { 4 };
                put(kinds[number as usize % kinds.len()], 0.0, false);
                put("upper", BAY, true);
            }
        }
    }
}

/// Beams across the shorter way, on both sides of each row of lamps, and in halls a duct under them.
fn on_ceiling([x0, z0, x1, z1]: [f32; 4], high: f32, room: u32, out: &mut Vec<Dress>) {
    let (wide, deep) = (x1 - x0, z1 - z0);
    let along_x = wide <= deep;
    let (across, long) = if along_x { (wide, deep) } else { (deep, wide) };
    let rows = |long: f32| (long / lamps_apart(high)).round().max(1.0);
    let place = |a: f32, b: f32| if along_x { (x0 + a, z0 + b) } else { (x0 + b, z0 + a) };
    let mut put = |model: &'static str, (x, z): (f32, f32), y: f32, turned: bool| {
        out.push(Dress { model, at: Vec3::new(x, y, z), quarters: u8::from(turned), room, hangs: true });
    };
    let apart = long / rows(long);
    for row in 0..rows(long) as i32 {
        for side in [-0.33, 0.33] {
            let b = apart * (row as f32 + 0.5 + side);
            for part in 0..(across / 2.0).round() as i32 {
                put("beam", place(1.0 + part as f32 * 2.0, b), high, !along_x);
            }
        }
    }
    if high > 4.0 && rows(across) > 1.0 {
        let a = across / rows(across);
        for part in 0..(long / 2.0).round() as i32 {
            put("duct", place(a, 1.0 + part as f32 * 2.0), high - 0.36, along_x);
        }
    }
}

/// The models of what stands about, and how large each is. See `client/art/rooms.py`.
const MODELS: [(&str, [f32; 3]); 17] = [
    ("drill", [2.6, 5.6, 2.6]),
    ("container", [1.8, 1.8, 1.8]),
    ("tall", [1.8, 2.4, 1.8]),
    ("low", [1.8, 1.2, 1.8]),
    ("case", [1.2, 1.2, 1.2]),
    ("stand", [1.6, 1.0, 1.6]),
    ("pillar", [1.2, 6.0, 1.2]),
    ("tank", [3.0, 4.6, 3.0]),
    ("barrier", [0.6, 1.1, 5.0]),
    ("bench", [5.0, 1.0, 1.4]),
    ("shelf", [1.0, 2.6, 5.0]),
    ("cabinet", [1.4, 2.2, 3.2]),
    ("counter", [1.0, 1.1, 3.0]),
    ("rib", [0.6, 3.4, 0.9]),
    // What stands in the ice in place of the same boxes.
    ("berg", [1.8, 1.8, 1.8]),
    ("lump", [1.2, 1.2, 1.2]),
    ("column", [1.2, 6.0, 1.2]),
];

/// Nobody built anything in the ice, so blocks of it lie there.
fn frozen(model: &'static str, room: u32) -> &'static str {
    match model {
        _ if !is_ice(room) => model,
        "container" => "berg",
        "case" => "lump",
        "pillar" => "column",
        _ => model,
    }
}

fn is_ice(room: u32) -> bool {
    matches!(room, 2 | 9)
}

/// How high the solid box of a model is, if it stands for one.
pub fn pieces_height(model: &str) -> Option<f32> {
    MODELS.iter().find(|(name, _)| *name == model).map(|(_, size)| size[1])
}

/// What stands about, in one half.
fn furniture(out: &mut Vec<Piece>) {
    let crate_ = Shape { rounding: 0.04, ..look([0.55, 0.50, 0.39], 0.6, 0.0, WORN) };
    let blue = Shape { rounding: 0.04, ..look([0.37, 0.47, 0.55], 0.5, 0.0, PANELS) };
    let dark = Shape { rounding: 0.02, ..look([0.44, 0.45, 0.47], 0.4, 0.9, BRUSHED) };
    let warn = Shape { rounding: 0.02, ..look([0.74, 0.61, 0.24], 0.5, 0.0, WORN) };
    let mut put = |room: u32, x: f32, y: f32, z: f32, size: [f32; 3], look: Shape| {
        let model = MODELS.iter().find(|(_, own)| *own == size || [own[2], own[1], own[0]] == size);
        let size = Vec3::from_array(size);
        let at = Vec3::new(x, y + size.y / 2.0, z);
        out.push(Piece { at, size, look, form: 0, room, model: model.map_or("", |(name, _)| name) });
    };
    // Landing.
    for (x, z) in [(-46.0, 35.0), (-36.0, 35.0), (-49.0, 40.0)] {
        put(1, x, 0.0, z, [1.8, 1.8, 1.8], crate_);
    }
    put(1, -45.6, 1.8, 35.2, [1.2, 1.2, 1.2], blue);
    put(1, -31.0, 0.0, 46.0, [1.2, 6.0, 1.2], dark);
    // The upper way through the hall, with stairs, a bridge and rails.
    put(3, -12.0, 3.6, 2.0, [4.0, 0.2, 20.0], dark);
    for step in 0..19 {
        let high = 0.2 * (step + 1) as f32;
        put(3, -9.0, high - 0.2, -13.0 + 0.35 * step as f32, [2.0, 0.2, 0.36], dark);
    }
    put(3, -9.0, 3.6, -5.5, [2.0, 0.2, 2.2], dark);
    put(3, -4.7, 3.6, 8.0, [10.6, 0.2, 2.4], dark);
    put(3, -10.0, 4.75, 1.0, [0.06, 0.06, 11.0], warn);
    for z in [-4.0, 1.0, 6.0] {
        put(3, -10.0, 3.8, z, [0.06, 0.95, 0.06], warn);
    }
    for (x, z, high) in [(-6.0, 3.4, 1.2), (-4.0, -9.5, 2.4), (-6.2, -4.0, 1.2), (4.8, -5.2, 1.2)] {
        put(3, x, 0.0, z, [1.8, high, 1.8], if high > 2.0 { blue } else { crate_ });
    }
    // Reactor: two tall tanks and a low wall.
    for z in [-5.5, 5.5] {
        put(
            4,
            -42.0,
            0.0,
            z,
            [3.0, 4.6, 3.0],
            Shape { rounding: 0.5, ..look([0.58, 0.65, 0.62], 0.3, 0.9, BRUSHED) },
        );
    }
    put(4, -37.5, 0.0, 0.0, [0.6, 1.1, 5.0], warn);
    // Workshop: benches and shelves.
    put(6, 0.0, 0.0, 41.0, [5.0, 1.0, 1.4], crate_);
    put(6, 6.5, 0.0, 38.5, [1.0, 2.6, 5.0], blue);
    put(6, -8.5, 0.0, 36.0, [1.4, 2.2, 3.2], dark);
    put(6, 3.6, 1.0, 45.6, [1.2, 1.2, 1.2], crate_);
    put(6, 3.6, 0.0, 45.6, [1.6, 1.0, 1.6], blue);
    // Crew deck: thin walls make small rooms.
    let thin = look([0.67, 0.63, 0.58], 0.7, 0.0, PANELS);
    put(8, -40.0, 0.0, -45.5, [0.2, 4.4, 9.0], thin);
    put(8, -46.5, 0.0, -39.0, [7.0, 4.4, 0.2], thin);
    put(8, -33.0, 0.0, -44.0, [6.0, 4.4, 0.2], thin);
    put(8, -36.4, 0.0, -36.0, [1.0, 1.1, 3.0], blue);
    // Ribs in the long ways, which give some cover.
    for (room, x, z) in [(4, -43.7, 20.0), (4, -40.3, 20.0), (8, -43.7, -21.0), (8, -40.3, -21.0)] {
        put(room, x, 0.0, z, [0.6, 3.4, 0.9], dark);
    }
    for (room, x, z) in
        [(6, -21.0, 40.3), (6, -21.0, 43.7), (7, -20.0, -41.7), (4, -23.0, -1.7), (3, -28.0, 21.7)]
    {
        put(room, x, 0.0, z, [0.9, 3.4, 0.6], dark);
    }
}

/// A banner that hangs from the middle of its upper edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hanging {
    pub at: Vec3,
    /// Quarter turns to the left. At 0 its front looks to +Z.
    pub quarters: u8,
    pub wide: f32,
    pub long: f32,
    /// Whose half of the station it hangs in.
    pub side: u8,
}

/// Every banner. They are only for the eye, and stop nobody.
pub fn hangings() -> Vec<Hanging> {
    // In the landing on both long walls, and from the bridge in the hall, low enough to brush past them.
    let half = [
        (-47.0, 5.3, 51.68, 2, 1.5, 3.2),
        (-41.0, 5.3, 51.68, 2, 1.5, 3.2),
        (-35.0, 5.3, 51.68, 2, 1.5, 3.2),
        (-7.6, 3.58, 9.1, 0, 1.3, 2.1),
        (-4.7, 3.58, 9.1, 0, 1.3, 2.1),
        (-1.8, 3.58, 9.1, 0, 1.3, 2.1),
    ];
    let one = |(x, y, z, quarters, wide, long)| {
        let here = Hanging { at: Vec3::new(x, y, z), quarters, wide, long, side: 1 };
        [here, Hanging { at: Vec3::new(-x, y, -z), quarters: quarters + 2, side: 2, ..here }]
    };
    half.into_iter().flat_map(one).collect()
}

/// Metres between the lamps of a ceiling, about.
fn lamps_apart(high: f32) -> f32 {
    if high > 4.0 { 9.0 } else { 8.0 }
}

/// Which lamps of a ceiling still work. The station is old: about half of them do, with dark between them. Every room has
/// one, and the two halves of the map have the same.
fn still_works(room: u32, i: i32, j: i32, hall: bool) -> bool {
    match room {
        // The drill has light on it, and the corners of its hall have none.
        3 if hall => (i == 1) != (j == 1) || (i, j) == (1, 1),
        // Where the cores and the hearts stand, the lamp over them works, and the one at the way out.
        1 => (i, j) != (0, 0) && (i, j) != (1, 1),
        _ if hall => (i + j) % 2 == room as i32 % 2,
        // In the ways every second one.
        _ => (i + j) % 2 == 0,
    }
}

/// Every lamp in a ceiling.
pub fn lights() -> Vec<Light> {
    let mut out = Vec::new();
    for Open(x0, z0, x1, z1, high, room) in OPEN {
        if high < 2.0 {
            continue;
        }
        let (wide, deep) = ((x1 - x0) as f32, (z1 - z0) as f32);
        let hall = high > 4.0;
        let apart = lamps_apart(high);
        let count = |long: f32| ((long / apart).round() as i32).max(1);
        for i in 0..count(wide) {
            for j in 0..count(deep) {
                let part = |i: i32, count: i32| (i as f32 + 0.5) / count as f32;
                let (x, z) =
                    (x0 as f32 + wide * part(i, count(wide)), z0 as f32 + deep * part(j, count(deep)));
                let light = |at: Vec3, room: u32| Light {
                    at,
                    color: match room {
                        2 | 9 => Vec3::new(0.55, 0.80, 1.0),
                        4 => Vec3::new(0.75, 1.0, 0.85),
                        6 | 8 => Vec3::new(1.0, 0.78, 0.52),
                        3 => Vec3::new(1.0, 0.86, 0.66),
                        _ => Vec3::new(0.92, 0.96, 1.0),
                    },
                    // Pale floors throw back more of it.
                    bright: match (hall, room) {
                        (true, 1 | 2 | 9) => 180.0,
                        (true, _) => 120.0 + high * 26.0,
                        _ => 80.0,
                    },
                    reach: if hall { 12.0 + high } else { 11.0 },
                    room,
                    works: still_works(room, i, j, hall),
                };
                let at = Vec3::new(x, high - 0.25, z);
                out.push(light(at, room));
                if room != 3 || high < 5.0 {
                    out.push(light(Vec3::new(-x, at.y, -z), turned_room(room)));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_of_floors(cells: &[Cell]) -> usize {
        merged(|x, z| Some(cells[z * WIDE + x]).filter(|cell| cell.high > 0.0)).len() * 2
    }

    #[test]
    fn models_are_where_they_belong_and_in_nobodys_way() {
        let all = dress();
        let count = |model: &str| all.iter().filter(|dress| dress.model == model).count();
        for (name, _) in MODELS {
            assert!(count(name) > 0, "nothing in the map is as large as the model {name}");
        }
        println!("{} models, {} gates and {} hatches", all.len(), count("gate"), count("hatch"));
        assert!(count("gate") >= 20 && count("hatch") >= 14, "{} and {}", count("gate"), count("hatch"));
        for dress in &all {
            assert!(!dress.hangs || dress.at.y > 2.4, "{dress:?} hangs in people's way");
            // One of the other half stands opposite, whatever it is.
            let there = Vec3::new(-dress.at.x, dress.at.y, -dress.at.z);
            let same = |other: &&Dress| other.at.distance(there) < 0.01 && other.model != "duct";
            // Large things are not the same in both halves, and the drill hangs in the middle.
            if MARKS.iter().any(|mark| mark.model == dress.model) || dress.model == "drill" {
                continue;
            }
            let ice = is_ice(turned_room(dress.room)) || is_ice(dress.room);
            assert!(ice || dress.hangs || all.iter().find(same).is_some(), "{dress:?} is only on one side");
        }
    }

    #[test]
    fn the_station_is_closed_and_fair() {
        let cells = cells();
        for (index, cell) in cells.iter().enumerate() {
            assert_eq!(cell.high, cells[cells.len() - 1 - index].high);
        }
        // From the first room you can walk to every other, upright.
        let mut seen = vec![false; cells.len()];
        let mut open = vec![
            (CORE_AT[1] as i32 / CELL + HALF) as usize * WIDE + (CORE_AT[0] as i32 / CELL + HALF) as usize,
        ];
        while let Some(at) = open.pop() {
            if !std::mem::replace(&mut seen[at], true) {
                let near = [at - 1, at + 1, at - WIDE, at + WIDE];
                open.extend(near.into_iter().filter(|at| cells[*at].high > 1.9));
            }
        }
        for (index, room) in ROOMS.iter().enumerate() {
            for [x, z] in [room.well, room.power] {
                assert_eq!(room_at(x, z), index as u32 + 1, "{} has something in {x}, {z}", room.name);
            }
            let cell = |at: f32| (at as i32 / CELL + HALF) as usize;
            assert!(seen[cell(room.well[1]) * WIDE + cell(room.well[0])], "no way to {}", room.name);
        }
        let mut shell = Vec::new();
        walls(&cells, &mut shell);
        let inner = shell.len();
        shell.extend(pieces().into_iter().take(count_of_floors(&cells)));
        for (index, a) in shell.iter().enumerate().take(inner) {
            for b in &shell[index + 1..] {
                let apart = (a.at - b.at).abs() - (a.size + b.size) * 0.5;
                let shared = apart.to_array().into_iter().fold(f32::MIN, f32::max);
                assert!(shared > -0.01, "two pieces are in one place and would flicker: {a:?} and {b:?}");
            }
        }
        for turned in [1.0, -1.0] {
            let [x, z] = CORE_AT;
            let out = way_out(x * turned, z * turned).expect("a room with a core has a way out");
            assert_eq!((out.x * turned, out.z * turned), (-34.0, 30.0));
        }
        let all = pieces();
        println!("{} pieces, {} lights", all.len(), lights().len());
        assert!(all.iter().all(|piece| piece.size.to_array().into_iter().all(|size| size > 0.01)));
        assert!(all.len() < 600, "{}", all.len());
    }
}
