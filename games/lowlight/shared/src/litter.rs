//! What lies about in the station, another way in each match: freight that slid somewhere, halls that it closed or made
//! narrow, pipes that leak, cables that spark, and fires. All of it follows from one number, `Match::litter`, so the server
//! only has to send that. The number says nothing about where a side lives.

use crate::{
    map::{self, Hall, Leak, Piece, STARTS},
    uses,
};
use das_math::{Quat, Random, Vec3};
use das_placing::{Placed, PlacingRules, Spot};

/// Things that people left. They may lie elsewhere in another match, or be gone.
const LOOSE: [&str; 12] = [
    "container",
    "tall",
    "low",
    "case",
    "barrier",
    "cabinet",
    "berg",
    "lump",
    "ingots",
    "seats",
    "freight",
    "bed",
];

/// Something that hurts whoever stands in it, of both sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hazard {
    pub kind: Danger,
    pub at: Vec3,
    pub room: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Danger {
    /// A torn cable. It sparks for a while, and then it is still.
    Cable,
    /// It burns all the time.
    Fire,
}

impl Hazard {
    /// How near it hurts, in metres.
    pub const NEAR: f32 = 1.5;
    /// It never takes the last health of anybody. That is up to the other side.
    pub const LEAVES: f32 = 25.0;

    /// Whether it hurts at a tick. A cable sparks for two seconds of every five.
    pub fn is_on(&self, tick: u32) -> bool {
        self.kind == Danger::Fire || (tick + self.at.x.abs() as u32 * 37) % 300 < 120
    }

    /// Harm in a second.
    pub fn harm(&self) -> f32 {
        if self.kind == Danger::Fire { 16.0 } else { 28.0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Litter {
    pub pieces: Vec<Piece>,
    pub leaks: Vec<Leak>,
    pub hazards: Vec<Hazard>,
    /// Which parts of the station are closed by it. See [`map::joined`].
    pub closed: Vec<usize>,
    /// Which rule could not be kept. Then things lie as the map has them, for an ordinary match is better than none.
    pub wrong: Option<String>,
}

/// Whether a match can move it: it stands on the floor, and nothing stands on it.
fn is_loose(piece: &Piece, all: &[Piece]) -> bool {
    let top = piece.at.y + piece.size.y * 0.5;
    LOOSE.contains(&piece.model)
        && piece.at.y - piece.size.y * 0.5 < 0.05
        && !all.iter().any(|other| {
            let foot = other.at.y - other.size.y * 0.5;
            !other.model.is_empty()
                && (foot - top).abs() < 0.1
                && (other.at - piece.at).along_plane(Vec3::Y).length() < 2.0
        })
}

/// Everything solid that is the same in each match, what people left, and what belongs to one use of a room.
fn parted() -> &'static [Vec<Piece>; 3] {
    static PARTED: std::sync::LazyLock<[Vec<Piece>; 3]> = std::sync::LazyLock::new(|| {
        let all = map::pieces();
        let mut parts = [Vec::new(), Vec::new(), Vec::new()];
        for piece in &all {
            let part = match piece {
                piece if is_loose(piece, &all) => 1,
                piece if uses::varies(piece.room) && !piece.model.is_empty() => 2,
                _ => 0,
            };
            parts[part].push(*piece);
        }
        parts
    });
    &PARTED
}

pub fn fixed() -> &'static [Piece] {
    &parted()[0]
}

/// How far a point is from a box, over the ground.
fn off(piece: &Piece, at: Vec3) -> f32 {
    let own =
        Quat::around(Vec3::Y, piece.quarters * std::f32::consts::FRAC_PI_2).inverse().turn(at - piece.at);
    (own.x.abs() - piece.size.x * 0.5).max(0.0).hypot((own.z.abs() - piece.size.z * 0.5).max(0.0))
}

/// How much free floor there is around a point: up to the next wall or thing that is not lower than a step.
fn free(at: Vec3, others: &[Piece]) -> f32 {
    /// What stands on the floor. Most of the station is walls that go higher, floors and ceilings.
    static STANDS: std::sync::LazyLock<Vec<Piece>> =
        std::sync::LazyLock::new(|| fixed().iter().filter(|piece| stands(piece)).copied().collect());
    fn stands(piece: &Piece) -> bool {
        let half = piece.size.y * 0.5;
        piece.at.y - half < 2.2 && piece.at.y + half > 0.25
    }
    let near = |piece: &&Piece| piece.at.distance(at) < 8.0 + piece.size.length() * 0.5;
    STANDS.iter().chain(others).filter(near).map(|piece| off(piece, at)).fold(f32::MAX, f32::min)
}

/// Where nothing may lie: homes, wells, the boxes with switches, doors, and what comes out of a vent.
fn keeps_clear(at: Vec3) -> bool {
    let near = |[x, z]: [f32; 2], far: f32| (at.x - x).hypot(at.z - z) < far;
    STARTS
        .iter()
        .flat_map(|start| [start.wardens, start.brood])
        .any(|home| near(home.at, 6.5) || near(home.beside, 5.0) || near([home.eye[0], home.eye[2]], 5.0))
        || map::ROOMS.iter().any(|room| near(room.well, 5.0) || near(room.power, 3.5))
        || map::doorways().iter().any(|door| near([door.at.x, door.at.z], 3.6))
        || map::mouths().iter().any(|mouth| near([mouth.at.x, mouth.at.z], 3.4))
}

fn put(model: &str, at: Vec3, quarters: f32, room: u32) -> Piece {
    let (piece, _) = map::thing(model, room);
    Piece { at: at + Vec3::Y * (piece.size.y * 0.5), quarters, room, ..piece }
}

/// The rules for what lies where.
static RULES: std::sync::LazyLock<PlacingRules> = std::sync::LazyLock::new(|| {
    PlacingRules::read(include_str!("../lowlight.rules"))
        .unwrap_or_else(|error| panic!("lowlight.rules, {error}"))
});

/// What the rules call a room: its name in small letters, without an article, such as `ice-cave`.
pub fn tag(room: u32) -> String {
    map::room_name(room).to_lowercase().trim_start_matches("the ").replace(' ', "-")
}

/// Where something could lie: any number of points on the floor of each room, and points beside walls.
fn spots(others: &[Piece], halls: &[Hall], random: &mut Random) -> Vec<Spot> {
    let mut out = Vec::new();
    for (index, hall) in halls.iter().enumerate() {
        for part in [-0.2, 0.0, 0.2] {
            let at = hall.middle + hall.way * part * hall.long;
            if keeps_clear(at) {
                continue;
            }
            let long = if hall.long > 9.0 { "long" } else { "short" };
            let mut spot = Spot::new(at, &["hall", long]);
            spot.number = index as u32;
            out.push(spot);
            let across =
                Vec3::new(-hall.way.z, 0.0, hall.way.x) * if random.chance(0.5) { 1.0 } else { -1.0 };
            let mut spot = Spot::new(at + across * (hall.wide * 0.5 - 0.5), &["side", "hall"]);
            spot.number = hall.room;
            out.push(spot);
        }
    }
    // Rooms have spots by their size.
    for room in 1..=map::ROOMS.len() as u32 {
        let name = tag(room);
        for _ in 0..110 {
            let at = map::somewhere(room, random);
            if keeps_clear(at) {
                continue;
            }
            let around = free(at, others);
            let kind = match around {
                0.35..1.4 => "side",
                2.9..4.6 => "floor",
                4.6.. => "wide",
                _ => continue,
            };
            let mut spot = Spot::new(at, &[kind, &name]);
            if kind == "wide" {
                spot.tags.push("floor".to_owned());
            }
            spot.number = room;
            out.push(spot);
        }
    }
    out
}

/// What lies about in the match with this number. 0 is what the map itself has, for tests.
pub fn litter(number: u32) -> Litter {
    let [_, loose, own] = parted();
    if number == 0 {
        return Litter {
            pieces: [loose.as_slice(), own.as_slice()].concat(),
            leaks: map::leaks(),
            ..Litter::default()
        };
    }
    let mut random = Random::for_each_of(83, u64::from(number), 0);
    let mut out = Litter::default();
    out.pieces.extend(loose.iter().filter(|piece| random.chance(0.6) && !in_the_way(piece)));
    out.pieces.extend(own);
    for other in uses::uses(number) {
        out.pieces.retain(|piece| piece.room != other.room);
        out.pieces.extend(other.pieces().iter().filter(|piece| !in_the_way(piece)));
    }
    // Whatever goes wrong with the rest, these stay.
    let stands = out.pieces.clone();
    let halls = map::halls();
    let spots = spots(&out.pieces, &halls, &mut random);
    let hall_of = |spot: &Spot| &halls[spot.number as usize];
    let allows = |placed: &Placed| {
        // Only halls can close anything, and each has one thing at most.
        let Some(last) =
            placed.all.last().map(|it| &spots[it.spot]).filter(|last| last.has("long") || last.has("short"))
        else {
            return true;
        };
        let closed: Vec<usize> = placed.of("closed-hall").map(|spot| hall_of(spot).space).collect();
        let there = placed.of("closed-hall").chain(placed.of("narrow-hall"));
        there.filter(|spot| spot.number == last.number).count() < 2 && map::joined(&closed)
    };
    let placed = match RULES.solve(u64::from(number), &spots, &allows) {
        Ok(placed) => placed,
        Err(error) => {
            return Litter { pieces: stands, leaks: map::leaks(), wrong: Some(error), ..Litter::default() };
        }
    };
    for spot in placed.of("closed-hall") {
        let hall = hall_of(spot);
        out.closed.push(hall.space);
        out.pieces.push(put("freight", spot.at, hall.quarters + 1.0, hall.room));
    }
    for spot in placed.of("narrow-hall") {
        let hall = hall_of(spot);
        let model = ["container", "low", "tall", "case"][random.below(4) as usize];
        let wide = map::thing(model, hall.room).0.size.x;
        let across = Vec3::new(-hall.way.z, 0.0, hall.way.x) * if random.chance(0.5) { 1.0 } else { -1.0 };
        let at = spot.at + across * ((hall.wide - wide) * 0.5);
        out.pieces.push(put(model, at, hall.quarters + random.between(-0.04, 0.04), hall.room));
    }
    for (name, models) in [
        ("container", &["freight"][..]),
        ("crate", &["container", "low", "tall", "case"]),
        ("barrier", &["barrier"]),
    ] {
        for spot in placed.of(name) {
            let model = models[random.below(models.len() as u32) as usize];
            out.pieces.push(put(model, spot.at, random.between(0.0, 4.0), spot.number));
        }
    }
    for (name, kind) in [("cable", Danger::Cable), ("fire", Danger::Fire)] {
        out.hazards.extend(placed.of(name).map(|spot| Hazard { kind, at: spot.at, room: spot.number }));
    }
    for (index, leak) in map::leaks().into_iter().enumerate() {
        // What burns around the drill always does.
        if index == 10 || random.chance(0.6) {
            out.leaks.push(leak);
        }
    }
    out
}

/// Whether something would stand where a side may live, or before a vent.
fn in_the_way(piece: &Piece) -> bool {
    let near = |[x, z]: [f32; 2], far: f32| off(piece, Vec3::new(x, 0.0, z)) < far;
    let homes = STARTS.iter().skip(1).flat_map(|start| [start.wardens, start.brood]);
    homes
        .into_iter()
        .any(|home| near(home.at, 3.4) || near(home.beside, 2.4) || near([home.eye[0], home.eye[2]], 1.6))
        || map::ROOMS.iter().any(|room| near(room.well, 2.2))
        || map::mouths().iter().any(|mouth| near([mouth.at.x, mouth.at.z], 1.8))
}

/// Everything solid in the match with this number.
pub fn pieces(number: u32) -> Vec<Piece> {
    fixed().iter().copied().chain(litter(number).pieces).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_room_has_another_use_in_another_match_and_nothing_in_its_way() {
        for other in &uses::USES {
            assert!((1..9).any(|number| uses::name(other.room, number) == other.name));
            assert!((1..9).any(|number| uses::name(other.room, number) == map::room_name(other.room)));
            for piece in other.pieces() {
                let what = format!("{} at {:?} in {}", piece.model, piece.at, other.name);
                assert!(!in_the_way(&piece), "{what} is where somebody lives, or on a well");
                assert_eq!(map::room_at(piece.at.x, piece.at.z), other.room, "{what} is not in the room");
                let near = |[x, z]: [f32; 2]| off(&piece, Vec3::new(x, 0.0, z));
                assert!(map::ROOMS.iter().all(|room| near(room.power) > 0.9), "{what} covers a power box");
                let door = map::doorways().iter().find(|door| near([door.at.x, door.at.z]) < 1.2);
                assert!(door.is_none(), "{what} blocks {door:?}");
                // Corners are not in a wall.
                let turn = Quat::around(Vec3::Y, piece.quarters * std::f32::consts::FRAC_PI_2);
                for (x, z) in [(-0.5, -0.5), (-0.5, 0.5), (0.5, -0.5), (0.5, 0.5)] {
                    let at = piece.at + turn.turn(Vec3::new(x * piece.size.x, 0.0, z * piece.size.z));
                    assert_eq!(map::room_at(at.x, at.z), other.room, "{what} stands in a wall");
                }
                // And no two are in each other.
                for next in other
                    .pieces()
                    .iter()
                    .filter(|next| **next != piece && next.at.y - next.size.y * 0.5 < 0.1)
                {
                    assert!(
                        piece.at.y > 1.8 || off(next, piece.at) > piece.size.x.min(piece.size.z) * 0.5,
                        "{what} is in {}",
                        next.model
                    );
                }
            }
        }
    }

    #[test]
    fn it_lies_elsewhere_each_time_and_closes_nobody_in() {
        let (mut seen, mut wrong) = (Vec::new(), Vec::new());
        for number in 1..150 {
            let new = litter(number);
            wrong.extend(new.wrong.clone());
            if new.wrong.is_some() {
                continue;
            }
            assert!(map::joined(&new.closed) && !new.closed.is_empty(), "{number}: {:?}", new.closed);
            assert!((5..=8).contains(&new.hazards.len()), "{number}: {} hazards", new.hazards.len());
            assert!((37..150).contains(&new.pieces.len()), "{number}: {} things", new.pieces.len());
            assert!(new.pieces.iter().all(|piece| !piece.model.is_empty()));
            // The same number is the same match.
            assert_eq!(new.pieces, litter(number).pieces);
            seen.push(new.closed);
        }
        assert!(wrong.is_empty(), "{} of 149 matches: {wrong:#?}", wrong.len());
        seen.sort();
        seen.dedup();
        assert!(seen.len() > 30, "only {} kinds of closed halls", seen.len());
        assert_eq!(pieces(0).len(), map::pieces().len());
    }
}
