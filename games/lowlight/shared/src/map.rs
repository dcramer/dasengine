//! The station, as data. No room is like another, and no half like the other: people find their way by what they see.
//! That it is fair all the same is measured: `cargo das ask map`, and `matches_are_fair` in the server's tests.

use das_game::{Shape, material, material::*};
use das_math::{Vec3, atan2, cos, sin};
use std::sync::LazyLock;

const WALL: f32 = 0.4;

pub struct Room {
    pub name: &'static str,
    /// Where ore comes out of the ground.
    pub well: [f32; 2],
    /// The box that lights the room, before a wall, and how that is turned, as in [`Dress`].
    pub power: [f32; 2],
    pub faces: f32,
}

/// By number, from 1.
pub const ROOMS: [Room; 16] = [
    Room { name: "Landing", well: [-28.80, 37.00], power: [-24.76, 45.72], faces: 0.6889 },
    Room { name: "The Deep", well: [26.90, -47.20], power: [37.51, -29.98], faces: 0.1429 },
    Room { name: "Forum", well: [0.0, 0.0], power: [-3.85, 11.83], faces: 3.8 },
    Room { name: "Reactor", well: [-45.0, 4.6], power: [-51.47, 8.64], faces: 3.8571 },
    Room { name: "Laboratory", well: [45.75, -4.81], power: [48.61, -11.71], faces: 2.1556 },
    Room { name: "Workshop", well: [-4.78, 22.50], power: [-10.16, 21.75], faces: 2.7111 },
    Room { name: "Pumps", well: [-3.21, -45.89], power: [5.6, -53.3], faces: 1.9333 },
    Room { name: "Cafeteria", well: [-12.3, -18.24], power: [-21.58, -10.5], faces: 3.7222 },
    Room { name: "Ice Cave", well: [40.60, 42.40], power: [42.63, 44.02], faces: 0.3333 },
    Room { name: "Docks", well: [-85.89, 32.97], power: [-60.50, 66.63], faces: 0.5333 },
    Room { name: "Gardens", well: [-66.69, -29.69], power: [-59.69, -53.26], faces: 1.5333 },
    Room { name: "Smelter", well: [0.00, 62.00], power: [-15.61, 64.13], faces: 2.8444 },
    Room { name: "Infirmary", well: [-37.00, -64.09], power: [-18.75, -73.65], faces: 1.1556 },
    Room { name: "Observatory", well: [82.95, -0.95], power: [86.75, 12.75], faces: 0.5000 },
    Room { name: "Freight", well: [57.29, 61.43], power: [59.87, 32.24], faces: 1.6889 },
    Room { name: "The Breach", well: [52.27, -66.02], power: [62.74, -73.44], faces: 1.7500 },
];

/// The way around the station. It has no well, and power of its own.
pub const RING: u32 = 17;
/// One more than the highest number of a room.
pub const NUMBERS: usize = 18;

/// Where a side begins: its room, its core or heart, and the supplies or the womb beside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Home {
    pub room: u32,
    pub at: [f32; 2],
    pub beside: [f32; 2],
    /// From where one sees it well, for the picture behind the title.
    pub eye: [f32; 3],
}

/// Two homes that are fair together. Each match begins at one of these, and nobody knows at which before they have looked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start {
    pub wardens: Home,
    pub brood: Home,
}

impl Start {
    pub fn home(&self, side: u32) -> Home {
        if side == crate::BROOD { self.brood } else { self.wardens }
    }
}

const fn home(room: u32, at: [f32; 2], beside: [f32; 2], eye: [f32; 3]) -> Home {
    Home { room, at, beside, eye }
}

/// The first is for tests and quick matches: both homes are in the wheel, near each other. Matches begin at the others. Who
/// knows their own home still has two places to look for the other one.
pub const STARTS: [Start; 16] = [
    Start {
        wardens: home(1, [-34.04, 35.25], [-33.51, 29.13], [-25.4, 2.5, 34.4]),
        brood: home(2, [37.0, -41.5], [42.4, -37.0], [28.4, 1.1, -35.4]),
    },
    Start {
        wardens: home(10, [-72.5, 33.81], [-65.6, 27.17], [-64.38, 2.6, 20.3]),
        brood: home(16, [60.0, -61.0], [73.5, -55.0], [50.6, 1.3, -55.6]),
    },
    Start {
        wardens: home(10, [-72.5, 33.81], [-65.6, 27.17], [-64.38, 2.6, 20.3]),
        brood: home(14, [86.4, 4.6], [72.0, 11.6], [74.0, 1.5, -5.6]),
    },
    Start {
        wardens: home(15, [60.26, 47.93], [50.46, 47.06], [50.57, 2.4, 43.19]),
        brood: home(13, [-27.35, -67.68], [-33.99, -56.57], [-37.41, 1.6, -61.28]),
    },
    Start {
        wardens: home(15, [60.26, 47.93], [50.46, 47.06], [50.57, 2.4, 43.19]),
        brood: home(11, [-55.53, -42.61], [-70.58, -32.02], [-61.75, 1.6, -30.79]),
    },
    Start {
        wardens: home(12, [6.82, 55.58], [0.0, 52.0], [-4.66, 2.6, 48.38]),
        brood: home(16, [60.0, -61.0], [73.5, -55.0], [50.6, 1.3, -55.6]),
    },
    Start {
        wardens: home(12, [6.82, 55.58], [0.0, 52.0], [-4.66, 2.6, 48.38]),
        brood: home(13, [-27.35, -67.68], [-33.99, -56.57], [-37.41, 1.6, -61.28]),
    },
    Start {
        wardens: home(12, [6.82, 55.58], [0.0, 52.0], [-4.66, 2.6, 48.38]),
        brood: home(11, [-55.53, -42.61], [-70.58, -32.02], [-61.75, 1.6, -30.79]),
    },
    Start {
        wardens: home(1, [-34.04, 35.25], [-33.51, 29.13], [-25.4, 2.5, 34.4]),
        brood: home(14, [86.4, 4.6], [72.0, 11.6], [74.0, 1.5, -5.6]),
    },
    Start {
        wardens: home(1, [-34.04, 35.25], [-33.51, 29.13], [-25.4, 2.5, 34.4]),
        brood: home(16, [60.0, -61.0], [73.5, -55.0], [50.6, 1.3, -55.6]),
    },
    // Closer together, for few players.
    Start {
        wardens: home(10, [-72.5, 33.81], [-65.6, 27.17], [-64.38, 2.6, 20.3]),
        brood: home(13, [-27.35, -67.68], [-33.99, -56.57], [-37.41, 1.6, -61.28]),
    },
    Start {
        wardens: home(1, [-34.04, 35.25], [-33.51, 29.13], [-25.4, 2.5, 34.4]),
        brood: home(13, [-27.35, -67.68], [-33.99, -56.57], [-37.41, 1.6, -61.28]),
    },
    Start {
        wardens: home(12, [6.82, 55.58], [0.0, 52.0], [-4.66, 2.6, 48.38]),
        brood: home(14, [86.4, 4.6], [72.0, 11.6], [74.0, 1.5, -5.6]),
    },
    Start {
        wardens: home(12, [6.82, 55.58], [0.0, 52.0], [-4.66, 2.6, 48.38]),
        brood: home(2, [37.0, -41.5], [42.4, -37.0], [28.4, 1.1, -35.4]),
    },
    Start {
        wardens: home(15, [60.26, 47.93], [50.46, 47.06], [50.57, 2.4, 43.19]),
        brood: home(2, [37.0, -41.5], [42.4, -37.0], [28.4, 1.1, -35.4]),
    },
    Start {
        wardens: home(1, [-34.04, 35.25], [-33.51, 29.13], [-25.4, 2.5, 34.4]),
        brood: home(2, [37.0, -41.5], [42.4, -37.0], [28.4, 1.1, -35.4]),
    },
];

/// The starts whose homes are near enough for a few players on each side.
const NEAR: [usize; 7] = [7, 8, 10, 11, 12, 13, 15];

/// The starts that a match may have.
pub fn starts(near: bool) -> impl Iterator<Item = &'static Start> {
    STARTS.iter().enumerate().skip(1).filter(move |(i, _)| !near || NEAR.contains(i)).map(|(_, start)| start)
}

/// Where the other side may have begun, as far as one can tell from one's own home. `near` is for a match of few.
pub fn may_be_at(side: u32, room: u32, near: bool) -> Vec<Home> {
    let mut all: Vec<Home> = Vec::new();
    let own = |start: &&Start| start.home(side).room == room;
    for start in starts(near).filter(own) {
        let other = start.home(if side == crate::BROOD { crate::WARDENS } else { crate::BROOD });
        if !all.contains(&other) {
            all.push(other);
        }
    }
    // One place alone would be no riddle.
    if near && all.len() < 2 { may_be_at(side, room, false) } else { all }
}

impl Home {
    /// How far its main building is turned, in quarters of a circle, so that its front is to those who come in.
    pub fn faces(&self) -> f32 {
        let quarter = core::f32::consts::FRAC_PI_2;
        (atan2(self.at[0] - self.eye[0], self.at[1] - self.eye[2]) / quarter).round() * quarter
    }
}

/// The home of a side in a room.
pub fn home_in(side: u32, room: u32) -> Option<Home> {
    STARTS.iter().map(|start| start.home(side)).find(|home| home.room == room)
}

/// Which of [`STARTS`] this is.
pub fn start(number: u32) -> &'static Start {
    &STARTS[number as usize % STARTS.len()]
}

/// What a part of the station looks like from above. Points are metres from its axis. Angles are in degrees, from +X towards
/// +Z.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Form {
    /// Straight, from the middle of one end to that of the other, and how wide.
    Way([f32; 2], [f32; 2], f32),
    /// Around the axis: the inner and the outer radius, and from which angle to which.
    Arc(f32, f32, f32, f32),
    /// The middle, the radius, and how many sides it has.
    Round([f32; 2], f32, u8),
}
use Form::{Arc, Round, Way};

struct Open {
    form: Form,
    high: f32,
    room: u32,
}

/// A point so many metres from the axis, at an angle.
pub(crate) fn polar(far: f32, angle: f32) -> [f32; 2] {
    let angle = angle.to_radians();
    [far * cos(angle), far * sin(angle)]
}

/// The station is a wheel that turns. One side of it has run into ice, and there the ring is broken.
fn open() -> Vec<Open> {
    let open = |form: Form, high: f32, room: u32| Open { form, high, room };
    // Straight out from the axis, a little into what it joins.
    let spoke = |from: f32, to: f32, angle: f32, room: u32| {
        open(Way(polar(from - 0.4, angle), polar(to + 0.4, angle), 4.0), 3.4, room)
    };
    let low = |from: [f32; 2], to: [f32; 2], room: u32| open(Way(from, to, 2.0), 1.2, room);
    // A spoke with a bend: out at one angle, across, and on at another. Nobody sees or shoots from the ring to the hub.
    let bent = |from: f32, to: f32, room: u32| {
        let on = if to > from { 4.0 } else { -4.0 };
        [
            open(Way(polar(12.4, from), polar(23.4, from), 4.0), 3.4, room),
            open(Way(polar(21.6, from - on), polar(21.6, to + on), 4.0), 3.4, room),
            open(Way(polar(19.8, to), polar(31.4, to), 4.0), 3.4, room),
        ]
    };
    let mut all = vec![
        // The rooms.
        open(Round([0.0, 0.0], 13.0, 20), 10.0, 3),
        open(Arc(31.0, 37.0, 66.0, 390.0), 5.0, RING),
        open(Arc(40.0, 57.0, 118.0, 152.0), 8.0, 1),
        open(Round([-49.5, 0.0], 9.5, 14), 9.0, 4),
        open(Arc(40.0, 54.0, 252.0, 284.0), 6.0, 7),
        open(Arc(40.0, 54.0, -14.0, 14.0), 4.6, 5),
        open(Arc(17.0, 28.4, 76.0, 116.0), 5.0, 6),
        open(Arc(17.0, 28.4, 205.0, 250.0), 4.4, 8),
        open(Round([35.0, -41.0], 12.0, 14), 7.0, 2),
        open(Round([48.0, -32.0], 8.0, 12), 6.0, 2),
        open(Round([22.0, -47.5], 6.4, 10), 5.0, 2),
        open(Round([27.0, 23.0], 9.0, 12), 6.4, 9),
        open(Round([18.0, 34.0], 8.0, 12), 6.0, 9),
        open(Round([38.0, 36.0], 10.0, 12), 7.0, 9),
        // Spokes.
        open(Way(polar(12.4, 272.0), polar(31.4, 272.0), 6.0), 5.4, 7),
        spoke(12.8, 31.0, 27.0, 5),
        open(Way(polar(12.4, 56.0), [18.2, 26.6], 4.0), 3.4, 9),
        // Short ways from the ring and the hub into the rooms.
        spoke(37.0, 40.0, 124.0, 1),
        spoke(37.0, 40.0, 146.0, 1),
        open(Way([-36.6, 0.0], [-40.8, 0.0], 4.0), 3.4, 4),
        spoke(37.0, 40.0, 257.0, 7),
        spoke(37.0, 40.0, 279.0, 7),
        spoke(37.0, 40.0, 5.0, 5),
        spoke(28.4, 31.0, 84.0, 6),
        spoke(28.4, 31.0, 109.0, 6),
        spoke(12.8, 17.0, 88.0, 6),
        spoke(28.4, 31.0, 213.0, 8),
        spoke(28.4, 31.0, 242.0, 8),
        spoke(12.8, 17.0, 226.0, 8),
        open(Way(polar(36.6, 318.0), [30.6, -30.6], 4.0), 3.4, 2),
        open(Way([47.2, -24.8], polar(46.0, -13.6), 4.0), 3.4, 5),
        open(Way([16.4, -47.0], polar(46.0, 283.6), 4.0), 3.4, 7),
        // Low ones, where only the small fit.
        low(polar(22.0, 115.6), polar(21.6, 133.0), 6),
        low(polar(22.4, 188.0), polar(22.4, 205.4), 8),
        low(polar(23.0, 249.6), polar(23.0, 265.0), 8),
        low(polar(53.4, 151.6), [-48.0, 9.0], 4),
        low(polar(48.0, 13.6), [40.9, 28.3], 9),
        low(polar(25.0, 76.4), [12.0, 25.2], 6),
        low([11.9, 24.9], [14.1, 28.8], 6),
        // Beside the blast door, out of the den.
        low(polar(36.6, 308.0), [26.9, -33.0], 2),
    ];
    all.extend(crate::sectors::open().into_iter().map(|(form, high, room)| open(form, high, room)));
    all.extend(bent(152.0, 134.0, 3));
    all.extend(bent(170.0, 189.0, 4));
    all.extend(bent(307.0, 327.0, 5));
    all
}

/// A door in the mouth of a way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Doorway {
    /// The middle of its threshold.
    pub at: Vec3,
    /// Quarter turns to the left. At 0 its front looks to -Z.
    pub quarters: f32,
    pub wide: f32,
    pub high: f32,
    /// Whose power moves it.
    pub room: u32,
    /// The hall behind it. See [`joined`].
    pub space: usize,
}

/// The doors that are worth holding: both of the wardens' own room, three around the hub, and one for each other room that
/// people built. Every other way is open.
pub fn doors() -> Vec<Doorway> {
    let mut seen = [0; NUMBERS];
    let mut all = doorways().to_vec();
    all.retain(|door| {
        let number = seen[door.room as usize];
        seen[door.room as usize] += 1;
        match door.room {
            // Where the wardens may begin, both are worth shutting.
            1 | 10 | 12 | 15 => number < 2,
            3 => number % 3 == 0,
            RING => false,
            _ => number == 0,
        }
    });
    all
}

/// The door that people shut before they left The Deep to the ice. Only a cutting torch opens it, and then for good.
pub fn blast_door() -> Doorway {
    let [x, z] = polar(37.0, 318.0);
    let at = Vec3::new(x, 0.0, z);
    let all = doorways().iter().copied();
    all.min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at))).expect("the station has doorways")
}

/// Every way between rooms could have a door at the end where people built something. Those that are long have two.
pub fn doorways() -> &'static [Doorway] {
    static ALL: LazyLock<Vec<Doorway>> = LazyLock::new(find_doorways);
    &ALL
}

fn find_doorways() -> Vec<Doorway> {
    let mut out = Vec::new();
    for (index, space) in spaces().iter().enumerate() {
        let Way(from, to, wide) = space.form else { continue };
        if wide < 3.0 {
            continue;
        }
        let (_, long, _) = line(from, to);
        let mut ends = Vec::new();
        for (end, other) in [(from, to), (to, from)] {
            let (way, ..) = line(end, other);
            let at = |far: f32| Vec3::new(end[0], 0.0, end[1]) + way * far;
            let room_of = |at: Vec3| space_at(at.x, at.z).filter(|here| here.high > space.high + 0.5);
            let Some(room) = room_of(at(0.0)).filter(|room| !is_ice(room.room)) else { continue };
            let face =
                (0..(long / 0.05) as i32).map(|i| at(i as f32 * 0.05)).find(|at| room_of(*at).is_none());
            let Some(face) = face else { continue };
            // In the middle of the wall, where its leaves go when it opens.
            let at = face + way * (WALL * 0.5);
            let power = if room.room == RING { space.room } else { room.room };
            let power = if is_ice(power) { RING } else { power };
            let quarters = quarters_of(way);
            ends.push((
                room.room == RING,
                Doorway { at, quarters, wide, high: space.high, room: power, space: index },
            ));
        }
        // A short one only has the door of its room, not that of the ring as well.
        ends.sort_by_key(|(ring, _)| *ring);
        if long < 8.0 {
            ends.truncate(1);
        }
        out.extend(ends.into_iter().map(|(_, door)| door));
    }
    out
}

/// Where there is glass in the outer wall: the radius of the wall, and from which angle to which.
const WINDOWS: [[f32; 3]; 11] = [
    // The great door of the docks, and the glass of the outer sectors.
    [98.0, 136.0, 152.0],
    [84.0, 188.0, 219.0],
    [82.0, 234.0, 252.0],
    [92.0, 31.0, 41.0],
    [37.0, 155.0, 172.0],
    [37.0, 189.0, 212.0],
    [37.0, 219.0, 248.0],
    [37.0, 290.0, 311.0],
    [37.0, 327.0, 342.0],
    [57.0, 126.0, 144.0],
    [54.0, 5.0, 11.0],
];

/// One part of the station, worked out.
struct Space {
    corners: Vec<[f32; 2]>,
    high: f32,
    room: u32,
    form: Form,
    low: [f32; 2],
    top: [f32; 2],
}

/// How many flat walls an arc has.
fn sides(radius: f32, angle: f32) -> i32 {
    let long = if radius < 20.0 { 2.03 } else { 4.06 };
    ((radius * angle.to_radians() / long).round() as i32).max(1)
}

/// From one point towards another: the direction, how far it is, and what is to the right of it.
fn line(from: [f32; 2], to: [f32; 2]) -> (Vec3, f32, Vec3) {
    let apart = Vec3::new(to[0] - from[0], 0.0, to[1] - from[1]);
    let way = apart.direction_or(Vec3::X);
    (way, apart.length(), Vec3::new(-way.z, 0.0, way.x))
}

impl Space {
    fn of(open: Open) -> Self {
        let Open { form, high, room } = open;
        let corners = match form {
            Way(from, to, wide) => {
                let (_, _, side) = line(from, to);
                let at = |[x, z]: [f32; 2], part: f32| [x + side.x * part, z + side.z * part];
                let half = wide * 0.5;
                vec![at(from, -half), at(to, -half), at(to, half), at(from, half)]
            }
            Arc(inner, outer, from, to) => {
                let around = |radius: f32, from: f32, to: f32| {
                    let count = sides(radius, (to - from).abs());
                    (0..=count).map(move |i| polar(radius, from + (to - from) * i as f32 / count as f32))
                };
                around(outer, from, to).chain(around(inner, to, from)).collect()
            }
            Round([x, z], radius, count) => {
                let each = 360.0 / f32::from(count);
                let corner = |i: u8| {
                    let [dx, dz] = polar(radius, (f32::from(i) + 0.5) * each);
                    [x + dx, z + dz]
                };
                (0..count).map(corner).collect()
            }
        };
        let (mut low, mut top) = ([f32::MAX; 2], [f32::MIN; 2]);
        for corner in &corners {
            for i in 0..2 {
                (low[i], top[i]) = (low[i].min(corner[i]), top[i].max(corner[i]));
            }
        }
        Self { corners, high, room, form, low, top }
    }

    fn holds(&self, x: f32, z: f32) -> bool {
        if x < self.low[0] || x > self.top[0] || z < self.low[1] || z > self.top[1] {
            return false;
        }
        let count = self.corners.len();
        let crosses = |i: &usize| {
            let ([x0, z0], [x1, z1]) = (self.corners[*i], self.corners[(*i + 1) % count]);
            (z0 > z) != (z1 > z) && x < (x1 - x0) * (z - z0) / (z1 - z0) + x0
        };
        (0..count).filter(crosses).count() % 2 == 1
    }

    /// Boxes that cover it: the middle, the size and the turn of each.
    fn covers(&self) -> Vec<([f32; 2], [f32; 2], f32)> {
        match self.form {
            Way(from, to, wide) => {
                let (way, long, _) = line(from, to);
                let middle = [(from[0] + to[0]) * 0.5, (from[1] + to[1]) * 0.5];
                vec![(middle, [wide, long], quarters_of(way))]
            }
            Arc(inner, outer, from, to) => {
                let count = sides(outer, to - from);
                let half = (to - from) / count as f32 * 0.5;
                let low = inner * cos(half.to_radians());
                let one = |i: i32| {
                    let angle = from + half * (2 * i + 1) as f32;
                    let [x, z] = polar(1.0, angle);
                    let wide = 2.0 * outer * sin(half.to_radians());
                    (
                        polar((low + outer) * 0.5, angle),
                        [wide, outer - low],
                        quarters_of(Vec3::new(x, 0.0, z)),
                    )
                };
                (0..count).map(one).collect()
            }
            Round([x, z], radius, _) => {
                let count = (radius / 0.75).ceil() as i32;
                let each = radius * 2.0 / count as f32;
                let one = |i: i32| {
                    let (a, b) = (i as f32 * each - radius, (i + 1) as f32 * each - radius);
                    let near = if a * b <= 0.0 { 0.0 } else { a.abs().min(b.abs()) };
                    let half = (radius * radius - near * near).max(0.0).sqrt();
                    ([x, z + (a + b) * 0.5], [half * 2.0, each], 0.0)
                };
                (0..count).map(one).collect()
            }
        }
    }

    fn is_way(&self) -> bool {
        self.high < 4.0
    }

    /// What covers it from above. A way begins inside of the room that it leaves, but its ceiling only at the wall.
    fn roofs(&self) -> Vec<([f32; 2], [f32; 2], f32)> {
        /// How wide a strip is that ends where the wall is, how exactly that is found, and how much neighbours may differ.
        const LANE: f32 = 0.2;
        const STEP: f32 = 0.05;
        const SAME: f32 = 0.11;
        let Way(from, to, wide) = self.form else { return self.covers() };
        if !self.is_way() {
            return self.covers();
        }
        let (way, long, side) = line(from, to);
        let steps = (long / STEP).round() as i32;
        let lanes = (wide / LANE).round() as i32;
        let across = |lane: f32| (lane / lanes as f32 - 0.5) * wide;
        // The parts of a lane over which no room is.
        let parts = |lane: i32| {
            let mut parts: Vec<[f32; 2]> = Vec::new();
            for i in 0..steps {
                let far = (i as f32 + 0.5) * long / steps as f32;
                // Its corners too, or a wall at a slant would let them through.
                // And a little further, so that it ends inside of the wall and not on the face of it.
                let room = [0.0, 0.5, 1.0].iter().any(|part| {
                    [-0.07, 0.0, 0.07].iter().any(|more| {
                        let off = way * (far + more) + side * across(lane as f32 + part);
                        let at = Vec3::new(from[0], 0.0, from[1]) + off;
                        space_at(at.x, at.z).is_some_and(|here| here.high > self.high + 0.5)
                    })
                });
                if room {
                    continue;
                }
                let (start, end) = (i as f32 * long / steps as f32, (i + 1) as f32 * long / steps as f32);
                match parts.last_mut() {
                    Some(last) if (last[1] - start).abs() < 0.001 => last[1] = end,
                    _ => parts.push([start, end]),
                }
            }
            parts
        };
        let all: Vec<_> = (0..lanes).map(parts).collect();
        let (mut out, mut first) = (Vec::new(), 0);
        while first < all.len() {
            let same = |other: &Vec<[f32; 2]>| {
                other.len() == all[first].len()
                    && other
                        .iter()
                        .flatten()
                        .zip(all[first].iter().flatten())
                        .all(|(a, b)| (a - b).abs() < SAME)
            };
            let next = (first..all.len()).find(|lane| !same(&all[*lane])).unwrap_or(all.len());
            let (left, right) = (across(first as f32), across(next as f32));
            for i in 0..all[first].len() {
                let lanes = all[first..next].iter().map(|parts| parts[i]);
                // None of them reaches into the room.
                let [start, end] =
                    lanes.fold([0.0, long], |all, one| [all[0].max(one[0]), all[1].min(one[1])]);
                let at = way * ((start + end) * 0.5) + side * ((left + right) * 0.5);
                out.push(([from[0] + at.x, from[1] + at.z], [right - left, end - start], quarters_of(way)));
            }
            first = next;
        }
        out
    }
}

/// How something against a wall is turned if the wall lies in this direction. See [`Dress`].
pub(crate) fn quarters_of(out: Vec3) -> f32 {
    (atan2(out.x, out.z) / std::f32::consts::FRAC_PI_2).rem_euclid(4.0)
}

fn spaces() -> &'static [Space] {
    static SPACES: LazyLock<Vec<Space>> = LazyLock::new(|| open().into_iter().map(Space::of).collect());
    &SPACES
}

/// The highest part of the station at a point.
fn space_at(x: f32, z: f32) -> Option<&'static Space> {
    spaces().iter().filter(|space| space.holds(x, z)).max_by(|a, b| a.high.total_cmp(&b.high))
}

/// Which parts are open, for a map on the screen: the middle and the size in metres, the turn in degrees, and the room.
pub fn strips() -> Vec<([f32; 4], f32, u32)> {
    let open = spaces().iter().filter(|space| space.high > 1.5);
    let one = |space: &'static Space| {
        let covers = space.covers().into_iter();
        covers.map(|([x, z], [wide, deep], quarters)| ([x, z, wide, deep], quarters * 90.0, space.room))
    };
    open.flat_map(one).collect()
}

/// The number of the room at a point, or 0 where there is none.
pub fn room_at(x: f32, z: f32) -> u32 {
    space_at(x, z).map_or(0, |space| space.room)
}

/// How high the ceiling is over a point on the floor.
pub fn high_at(x: f32, z: f32) -> f32 {
    space_at(x, z).map_or(3.0, |space| space.high)
}

pub fn room_name(room: u32) -> &'static str {
    if room == RING {
        return "The Ring";
    }
    ROOMS.get((room as usize).wrapping_sub(1)).map_or("", |room| room.name)
}

/// Something solid that never moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub at: Vec3,
    /// In quarter turns to the left.
    pub quarters: f32,
    pub size: Vec3,
    pub look: Shape,
    /// One of `das_physics::form`.
    pub form: u32,
    pub room: u32,
    /// The model that players see instead of this box, or "" where the box itself is seen.
    pub model: &'static str,
}

/// What a light looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fixture {
    /// In a housing in the ceiling.
    Ceiling,
    /// A plate under a cable, so many metres below the ceiling.
    Cable(f32),
    /// On a stand or a wall, and points at something.
    Flood,
    /// A warning light that goes round.
    Beacon,
    /// Nothing to see but the light: a crack in the ice.
    Crack,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub at: Vec3,
    pub way: Vec3,
    pub fixture: Fixture,
    pub color: Vec3,
    pub bright: f32,
    pub reach: f32,
    /// In degrees, as in `das_game::Lamp`.
    pub cone: f32,
    pub flicker: f32,
    pub swing: f32,
    pub room: u32,
    /// Broken ones hang there and are dark.
    pub works: bool,
    /// It hangs on the supply of the ring too, so it still glows faintly while its room has no power.
    pub own: bool,
    /// Runs on a battery, only while the room has no power.
    pub backup: bool,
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
        // Painted steel with the marks of ships, wet earth, slag, and tiles that somebody still mopped.
        10 => look([0.27, 0.285, 0.30], 0.30, 0.15, PLATES),
        11 => look([0.15, 0.13, 0.10], 0.36, 0.0, WORN),
        12 => look([0.17, 0.15, 0.14], 0.42, 0.3, PLATES),
        13 => look([0.62, 0.66, 0.67], 0.16, 0.0, PLAIN),
        14 => look([0.10, 0.075, 0.055], 0.14, 0.0, WOOD),
        15 => look([0.30, 0.29, 0.27], 0.36, 0.0, CONCRETE),
        RING => look([0.13, 0.14, 0.155], 0.24, 0.0, PLATES),
        _ => look([0.30, 0.31, 0.33], 0.40, 0.25, PLATES),
    };
    let ceiling = look([0.17, 0.175, 0.19], 0.8, 0.0, CONCRETE);
    match room {
        2 | 9 | 16 => [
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
        10 => [panels([0.58, 0.60, 0.63]), floor, ceiling],
        11 => [panels([0.48, 0.58, 0.48]), floor, ceiling],
        12 => [panels([0.52, 0.42, 0.35]), floor, ceiling],
        13 => [panels([0.74, 0.77, 0.78]), floor, ceiling],
        14 => [panels([0.36, 0.38, 0.46]), floor, ceiling],
        15 => [panels([0.60, 0.55, 0.42]), floor, ceiling],
        RING => [panels([0.66, 0.67, 0.68]), floor, ceiling],
        _ => [look([0.63, 0.60, 0.57], 0.7, 0.0, WORN), floor, ceiling],
    }
}

fn box_of(at: Vec3, quarters: f32, size: Vec3, look: Shape, room: u32) -> Piece {
    Piece { at, quarters, size, look, form: 0, room, model: "" }
}

/// One of [`MODELS`] at the axis, as a room has it, and how large it is.
pub(crate) fn thing(model: &str, room: u32) -> (Piece, Vec3) {
    // Of what people have built, nothing but blocks of ice lies in the ice.
    let model = match model {
        "low" | "tall" | "freight" if is_ice(room) => "container",
        "barrier" if is_ice(room) => "case",
        _ => model,
    };
    let (model, size) = *MODELS.iter().find(|(name, _)| *name == model).expect("a model that is known");
    let size = Vec3::from_array(size);
    let look = look([0.40, 0.41, 0.43], 0.5, 0.2, PANELS);
    (Piece { at: Vec3::ZERO, quarters: 0.0, size, look, form: 0, room, model: frozen(model, room) }, size)
}

/// A straight way that people can walk through.
#[derive(Clone, Copy, Debug)]
pub struct Hall {
    /// Its number, for [`joined`].
    pub space: usize,
    pub middle: Vec3,
    pub way: Vec3,
    pub long: f32,
    pub wide: f32,
    pub quarters: f32,
    pub room: u32,
}

/// Halls that are long enough for something to lie in them.
pub fn halls() -> Vec<Hall> {
    let one = |(space, it): (usize, &Space)| {
        let Way(from, to, wide) = it.form else { return None };
        let (way, long, _) = line(from, to);
        let middle = Vec3::new((from[0] + to[0]) * 0.5, 0.0, (from[1] + to[1]) * 0.5);
        let hall = Hall { space, middle, way, long, wide, quarters: quarters_of(way), room: it.room };
        (it.high > 2.0 && long > 8.0 && !is_ice(it.room)).then_some(hall)
    };
    spaces().iter().enumerate().filter_map(one).collect()
}

/// Whether people can still get everywhere if these halls are closed.
pub fn joined(closed: &[usize]) -> bool {
    /// Which parts lie in each other.
    static NEXT: LazyLock<Vec<Vec<usize>>> = LazyLock::new(|| {
        let points = |space: &Space| -> Vec<[f32; 2]> {
            match space.form {
                Way(from, to, _) => vec![from, to, [(from[0] + to[0]) * 0.5, (from[1] + to[1]) * 0.5]],
                Round([x, z], radius, _) => {
                    let on = |i: i32| {
                        let [a, b] = polar(radius * 0.93, i as f32 * 15.0);
                        [x + a, z + b]
                    };
                    (0..24).map(on).collect()
                }
                Arc(..) => Vec::new(),
            }
        };
        let walks = |space: &Space| space.high > 2.0;
        let mut next = vec![Vec::new(); spaces().len()];
        for (a, one) in spaces().iter().enumerate().filter(|(_, space)| walks(space)) {
            for (b, other) in spaces().iter().enumerate().filter(|(b, space)| *b != a && walks(space)) {
                if points(one).iter().any(|[x, z]| other.holds(*x, *z)) {
                    next[a].push(b);
                    next[b].push(a);
                }
            }
        }
        next
    });
    let walks = |index: usize| spaces()[index].high > 2.0 && !closed.contains(&index);
    let mut seen = vec![false; spaces().len()];
    let mut open: Vec<usize> = (0..seen.len()).find(|index| walks(*index)).into_iter().collect();
    while let Some(index) = open.pop() {
        if !std::mem::replace(&mut seen[index], true) {
            open.extend(NEXT[index].iter().copied().filter(|other| walks(*other)));
        }
    }
    (0..seen.len()).all(|index| seen[index] || !walks(index))
}

/// Any point in a room, not in the ways to it.
pub(crate) fn somewhere(room: u32, random: &mut das_math::Random) -> Vec3 {
    let covers: Vec<_> = spaces()
        .iter()
        .filter(|space| space.room == room && !space.is_way())
        .flat_map(|space| space.covers())
        .collect();
    let (at, [wide, deep], quarters) = covers[random.below(covers.len() as u32) as usize];
    let own = Vec3::new(random.between(-0.5, 0.5) * wide, 0.0, random.between(-0.5, 0.5) * deep);
    Vec3::new(at[0], 0.0, at[1])
        + das_math::Quat::around(Vec3::Y, quarters * std::f32::consts::FRAC_PI_2).turn(own)
}

/// Everything solid in the station, as it is in tests. See [`crate::litter`] for what is another in each match.
pub fn pieces() -> Vec<Piece> {
    let mut out = Vec::new();
    for (index, space) in spaces().iter().enumerate() {
        let [_, floor, mut ceiling] = looks(space.room);
        if GLAZED.contains(&space.room) && !space.is_way() {
            ceiling = Shape { clear: 0.95, ..look([0.80, 0.90, 0.92], 0.03, 0.0, PLAIN) };
        }
        for (part, ([x, z], [wide, deep], quarters)) in space.covers().into_iter().enumerate() {
            // Neighbours lie over each other. A millimetre apart, neither flickers. Rooms win over ways.
            let below = 0.001 * (part % 2) as f32
                + if space.is_way() { 0.003 + 0.002 * (index % 4) as f32 } else { 0.0 };
            let at = Vec3::new(x, -0.25 - below, z);
            out.push(box_of(at, quarters, Vec3::new(wide, 0.5, deep), floor, space.room));
        }
        for (part, ([x, z], [wide, deep], quarters)) in space.roofs().into_iter().enumerate() {
            let below = 0.001 * (part % 2) as f32
                + if space.is_way() { 0.003 + 0.002 * (index % 4) as f32 } else { 0.0 };
            let at = Vec3::new(x, space.high + WALL * 0.5 + below, z);
            out.push(box_of(at, quarters, Vec3::new(wide, WALL, deep), ceiling, space.room));
        }
    }
    for edge in edges() {
        edge.build(&mut out);
    }
    furniture(&mut out);
    // The ring of lamps and screens over the middle of the forum.
    let steel = look([0.69, 0.59, 0.37], 0.35, 0.0, WORN);
    out.push(Piece {
        at: Vec3::new(0.0, 7.8, 0.0),
        quarters: 0.0,
        size: Vec3::new(2.6, 2.8, 2.6),
        look: Shape { rounding: 0.3, ..steel },
        form: das_physics::form::BOX,
        room: 3,
        model: "halo",
    });
    out
}

/// A part of the outline of a space, behind which it is lower or solid.
struct Edge {
    from: [f32; 2],
    to: [f32; 2],
    /// Away from the space.
    out: Vec3,
    high: f32,
    room: u32,
    /// How high it is behind it. 0 for nothing.
    there: f32,
    /// Whether it ends where the outline turns, on both sides.
    turns: [bool; 2],
    glass: bool,
}

/// The room that is a dome of glass.
const DOME: u32 = 14;
/// Those with glass in place of a ceiling.
const GLAZED: [u32; 2] = [11, DOME];

/// Whether a box with switches stands before the wall here.
fn power(x: f32, z: f32) -> bool {
    ROOMS.iter().any(|room| (room.power[0] - x).hypot(room.power[1] - z) < 1.5)
}

/// How far a window is from the floor, and from the ceiling.
const SILL: f32 = 0.8;
const HEAD: f32 = 0.7;

fn edges() -> Vec<Edge> {
    const STEP: f32 = 0.1;
    let mut out = Vec::new();
    for space in spaces() {
        let count = space.corners.len();
        for i in 0..count {
            let (from, to) = (space.corners[i], space.corners[(i + 1) % count]);
            let (way, long, side) = line(from, to);
            let point = |far: f32, off: Vec3| [from[0] + way.x * far + off.x, from[1] + way.z * far + off.z];
            let [x, z] = point(long * 0.5, side * 0.05);
            let away = if space.holds(x, z) { side * -1.0 } else { side };
            // Solid, lower or as high, a step at a time.
            let steps = (long / STEP).round().max(1.0) as i32;
            let there = |step: i32| {
                // All the way through the wall, or a slanting way leaves a gap beside it.
                let high = |deep: f32| {
                    let [x, z] = point((step as f32 + 0.5) * long / steps as f32, away * deep);
                    space_at(x, z).map_or(0.0, |other| other.high)
                };
                high(0.02).min(high(WALL * 0.5)).min(high(WALL - 0.02))
            };
            let mut step = 0;
            while step < steps {
                let (start, height) = (step, there(step));
                while step < steps && there(step) == height {
                    step += 1;
                }
                if height >= space.high {
                    continue;
                }
                let at = |step: i32| point(step as f32 * long / steps as f32, Vec3::ZERO);
                let [x, z] = point(long * 0.5, Vec3::ZERO);
                let angle = atan2(z, x).to_degrees().rem_euclid(360.0);
                let glass = WINDOWS.iter().any(|[radius, from, to]| {
                    (x.hypot(z) - radius).abs() < 0.3 && (*from..*to).contains(&angle)
                });
                out.push(Edge {
                    from: at(start),
                    to: at(step),
                    out: away,
                    high: space.high,
                    room: space.room,
                    there: height,
                    turns: [start == 0, step == steps],
                    glass: (glass || space.room == DOME && !power(x, z))
                        && height == 0.0
                        && start == 0
                        && step == steps,
                });
            }
        }
    }
    out
}

impl Edge {
    fn middle(&self) -> Vec3 {
        Vec3::new((self.from[0] + self.to[0]) * 0.5, 0.0, (self.from[1] + self.to[1]) * 0.5)
    }

    fn long(&self) -> f32 {
        line(self.from, self.to).1
    }

    fn build(&self, out: &mut Vec<Piece>) {
        // Above a lower way in, it hides where the ceiling of that begins, which is a little further in and lower.
        let there = if self.there > 0.0 { self.there + 0.02 } else { 0.0 };
        if self.long() < 0.05 || self.high - there < 0.01 {
            return;
        }
        let quarters = quarters_of(self.out);
        // Walls reach a little further around a corner, where nobody sees it.
        let (way, ..) = line(self.from, self.to);
        let more = self.turns.map(|turns| if turns { 0.12 } else { 0.0 });
        let middle = self.middle() + way * ((more[1] - more[0]) * 0.5) + self.out * (WALL * 0.5);
        let long = self.long() + more[0] + more[1];
        let wall = looks(self.room)[0];
        let mut put = |low: f32, high: f32, along: f32, long: f32, thick: f32, look: Shape| {
            let at = middle + way * along + Vec3::Y * ((low + high) * 0.5);
            out.push(box_of(at, quarters, Vec3::new(long, high - low, thick), look, self.room));
        };
        if !self.glass {
            put(there, self.high, 0.0, long, WALL, wall);
            return;
        }
        let frame = look([0.10, 0.105, 0.115], 0.4, 0.8, BRUSHED);
        put(0.0, SILL, 0.0, long, WALL, frame);
        put(self.high - HEAD, self.high, 0.0, long, WALL, frame);
        for side in [-0.5, 0.5] {
            put(SILL, self.high - HEAD, side * long, 0.26, WALL * 1.2, frame);
        }
        let glass = Shape { clear: 0.94, ..look([0.80, 0.90, 0.92], 0.03, 0.0, PLAIN) };
        put(SILL, self.high - HEAD, 0.0, long - 0.26, 0.05, glass);
    }
}

/// A model that is only for the eye. It stops nobody.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dress {
    pub model: &'static str,
    /// Where its foot is, or what it hangs from.
    pub at: Vec3,
    /// Quarter turns to the left. At 0 its front looks to -Z.
    pub quarters: f32,
    pub room: u32,
    /// Hangs up there, where an overseer looks through.
    pub hangs: bool,
}

/// Every model in the station that does not move: those that stand for a solid piece, and what walls and ceilings carry.
/// Low enough to touch is only what is flat against a wall.
pub fn dress(litter: u32) -> Vec<Dress> {
    let mut out = Vec::new();
    for (index, piece) in
        crate::litter::pieces(litter).into_iter().enumerate().filter(|(_, piece)| !piece.model.is_empty())
    {
        let own = MODELS.iter().find(|(name, _)| *name == piece.model).map_or([0.0; 3], |(_, size)| *size);
        let round = (own[0] - own[2]).abs() < 0.01;
        // What is as wide as deep looks another way each time.
        let quarters = match (round, (own[0] - piece.size.x).abs() < 0.01) {
            (true, _) => (index * 7 % 4) as f32,
            (false, true) => 0.0,
            (false, false) => 1.0,
        } + piece.quarters;
        let at = piece.at - Vec3::Y * (piece.size.y * 0.5);
        let model = variant(piece.model, index);
        out.push(Dress { model, at, quarters, room: piece.room, hangs: false });
    }
    for edge in edges() {
        on_wall(&edge, &mut out);
    }
    for mouth in mouths() {
        let quarters = quarters_of(mouth.out);
        out.push(Dress { model: "hatch", at: mouth.at, quarters, room: mouth.room, hangs: false });
    }
    for space in spaces() {
        on_ends(space, &mut out);
        on_ceiling(space, &mut out);
        over_and_under_ice(space, &mut out);
        in_vent(space, &mut out);
    }
    worn_out(litter, &mut out);
    greenery(&mut out);
    for piece in pieces() {
        on_thin_wall(&piece, &mut out);
    }
    for Mark { model, room, at: [x, z], quarters, .. } in MARKS {
        out.push(Dress { model, at: Vec3::new(x, 0.0, z), quarters, room, hangs: false });
    }
    for light in lights() {
        if light.fixture == Fixture::Ceiling {
            let at = light.at + Vec3::Y * 0.25;
            out.push(Dress { model: "lamp", at, quarters: 0.0, room: light.room, hangs: true });
        }
    }
    for other in crate::uses::uses(litter) {
        let own = SIGNS[other.room as usize - 1];
        out.iter_mut().filter(|dress| dress.model == own).for_each(|dress| dress.model = other.sign);
    }
    // Nobody built anything in the ice.
    out.retain(|dress| {
        !is_ice(dress.room)
            || ["lamp", "gate", "hatch", "berg", "berg-2", "lump", "column", "icicles", "crystals"]
                .contains(&dress.model)
            || ["sign", "ice-", "duct-"].iter().any(|start| dress.model.starts_with(start))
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
        10 => &[
            "bay-lockers",
            "bay-vent",
            "bay-light",
            "bay-bottles",
            "bay-screen",
            "bay",
            "bay-light",
            "bay-pipes",
        ],
        11 => &["bay-pipes", "bay-light", "bay-vent", "bay-pipes", "bay-bottles", "bay-light"],
        12 => &["bay-vent", "bay-pipes", "bay", "bay-light", "bay-pipes", "bay-vent"],
        13 => &["bay-screen", "bay-light", "bay-bottles", "bay-screen", "bay-light", "bay-lockers"],
        14 => &["bay-screen", "bay-light"],
        15 => &["bay", "bay-vent", "bay-light", "bay", "bay-lockers"],
        RING => &["bay", "bay-vent", "bay", "bay-pipes", "bay", "bay", "bay-light", "bay"],
        _ => &["bay-lockers", "bay-light", "bay-lockers", "bay", "bay-screen", "bay-light", "bay"],
    }
}

/// Of all ways out of the room at a point, the one that leads most towards the middle of the station.
pub fn way_out(x: f32, z: f32) -> Option<Vec3> {
    static GATES: LazyLock<Vec<(u32, Vec3)>> = LazyLock::new(|| {
        let gates = dress(0).into_iter().filter(|dress| dress.model == "gate");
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
    quarters: f32,
    wide: f32,
}

const MARKS: [Mark; 6] = [
    Mark { model: "door-bay", room: 1, at: [-42.82, 22.77], quarters: 2.3111, wide: 6.0 },
    Mark { model: "reactor", room: 4, at: [-58.76, 0.0], quarters: 3.0, wide: 6.0 },
    Mark { model: "cryo", room: 5, at: [53.93, -2.83], quarters: 1.0333, wide: 6.0 },
    Mark { model: "press", room: 6, at: [-2.97, 28.24], quarters: 3.9333, wide: 5.0 },
    Mark { model: "pump-wheel", room: 7, at: [-1.88, -53.97], quarters: 2.0222, wide: 5.0 },
    Mark { model: "window", room: 8, at: [-19.73, -20.43], quarters: 2.4889, wide: 5.0 },
];

/// A thing on the floor of a room or on another thing, so far from the axis, at an angle, so high, and turned as if a wall of
/// the wheel were behind it.
pub(crate) fn stands(model: &str, room: u32, [far, angle, y, turn]: [f32; 4]) -> Piece {
    let (piece, _) = thing(model, room);
    let ([x, z], [a, b]) = (polar(far, angle), polar(1.0, angle));
    let at = Vec3::new(x, y + piece.size.y * 0.5, z);
    Piece { at, quarters: quarters_of(Vec3::new(a, 0.0, b)) + turn, room, ..piece }
}

/// The signs over the ways, by the room that a way leads to.
const SIGNS: [&str; 16] = [
    "sign-1", "sign-2", "sign-3", "sign-4", "sign-5", "sign-6", "sign-7", "sign-8", "sign-9", "sign-10",
    "sign-11", "sign-12", "sign-13", "sign-14", "sign-15", "sign-16",
];

/// The nearest room at the other end of a way, that is not the one it began in.
fn leads_to(way: &Space, from: u32) -> Option<u32> {
    let touches = |a: &Space, b: &Space| {
        let ends = |a: &Space| match a.form {
            Way(from, to, _) => vec![from, to],
            _ => Vec::new(),
        };
        ends(a).into_iter().any(|[x, z]| b.holds(x, z)) || ends(b).into_iter().any(|[x, z]| a.holds(x, z))
    };
    let mut seen: Vec<&Space> = vec![way];
    let mut next = std::collections::VecDeque::from([way]);
    while let Some(here) = next.pop_front() {
        // First a room, and the ring only if there is none.
        let near = spaces().iter().filter(|other| other.high > 2.0 && touches(here, other));
        let mut near: Vec<&Space> =
            near.filter(|other| !seen.iter().any(|one| std::ptr::eq(*one, *other))).collect();
        near.sort_by_key(|other| other.room == RING);
        for other in near {
            if !other.is_way() && other.room != from && other.room != RING {
                return Some(other.room);
            }
            seen.push(other);
            if other.is_way() {
                next.push_back(other);
            }
        }
    }
    None
}

/// Where a low way comes out of a wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mouth {
    /// Its middle, on the wall.
    pub at: Vec3,
    /// Out of the room. The way itself may go on at a slant.
    pub out: Vec3,
    pub wide: f32,
    pub room: u32,
}

/// Every one in the station.
pub fn mouths() -> &'static [Mouth] {
    static ALL: LazyLock<Vec<Mouth>> = LazyLock::new(|| {
        let mut all: Vec<Mouth> = Vec::new();
        for edge in edges().iter().filter(|edge| edge.high > 2.0 && edge.there > 0.0 && edge.there < 2.0) {
            let one = Mouth { at: edge.middle(), out: edge.out, wide: edge.long(), room: edge.room };
            // A wall that turns in the middle of one has two parts of it.
            let near = |other: &&mut Mouth| {
                other.room == one.room && other.at.distance(one.at) < (other.wide + one.wide) * 0.5 + 0.5
            };
            if let Some(other) = all.iter_mut().find(near) {
                let wide = other.wide + one.wide;
                other.at = (other.at * other.wide + one.at * one.wide) * (1.0 / wide);
                other.out = (other.out * other.wide + one.out * one.wide).direction_or(one.out);
                other.wide = wide;
            } else {
                all.push(one);
            }
        }
        all
    });
    &ALL
}

/// Gates and signs where a way begins. Hatches are where a low one does.
fn on_ends(space: &Space, out: &mut Vec<Dress>) {
    let Way(from, to, wide) = space.form else { return };
    if !space.is_way() {
        return;
    }
    for (end, other) in [(from, to), (to, from)] {
        let (way, long, _) = line(end, other);
        // From inside the room to its wall.
        let at = |far: f32| Vec3::new(end[0], 0.0, end[1]) + way * far;
        let room_of = |at: Vec3| space_at(at.x, at.z).filter(|here| here.high > space.high + 0.5);
        let Some(room) = room_of(at(0.0)) else { continue };
        let steps = (long / 0.05) as i32;
        let Some(face) = (0..steps).map(|i| at(i as f32 * 0.05)).find(|at| room_of(*at).is_none()) else {
            continue;
        };
        let quarters = quarters_of(way);
        let mut put = |model: &'static str, at: Vec3, hangs: bool| {
            out.push(Dress { model, at, quarters, room: room.room, hangs });
        };
        if wide > 3.0 && room.high > 4.0 {
            put("gate", face, false);
            if let Some(to) = leads_to(space, room.room) {
                // On the front of what goes over the way.
                put(SIGNS[to as usize - 1], face + Vec3::Y * 3.66 - way * 0.26, true);
            }
        }
    }
}

/// A shelf under the glass, a blind over it and a strut before it.
fn on_window(edge: &Edge, out: &mut Vec<Dress>) {
    let quarters = quarters_of(edge.out);
    let (way, long, _) = line(edge.from, edge.to);
    let mut put = |model: &'static str, along: f32, up: f32, hangs: bool| {
        let at = edge.middle() + way * along + Vec3::Y * up;
        out.push(Dress { model, at, quarters, room: edge.room, hangs });
    };
    for side in [-0.25, 0.25] {
        put("sill", side * long, 0.0, false);
        put("shutter", side * long, edge.high, true);
    }
    let glass = edge.high - SILL - HEAD;
    for level in 0..(glass / 3.4).round() as i32 {
        put("mullion", 0.5 * long, SILL + level as f32 * 3.2, false);
    }
}

/// Whether a point is inside of a piece.
fn in_box(piece: &Piece, at: Vec3) -> bool {
    let turn = das_math::Quat::around(Vec3::Y, piece.quarters * std::f32::consts::FRAC_PI_2);
    let off = at - piece.at;
    let along = |axis: Vec3, size: f32| off.dot(turn.turn(axis)).abs() < size * 0.5;
    along(Vec3::X, piece.size.x) && along(Vec3::Y, piece.size.y) && along(Vec3::Z, piece.size.z)
}

fn on_wall(edge: &Edge, out: &mut Vec<Dress>) {
    if edge.glass {
        return on_window(edge, out);
    }
    let (high, room) = (edge.high, edge.room);
    if high < 2.0 || (edge.there > 0.0 && !is_ice(room)) {
        return;
    }
    let quarters = quarters_of(edge.out);
    let (way, long, _) = line(edge.from, edge.to);
    // A wall that comes in at a slant takes something of the end of this one.
    let free = |far: f32| {
        static WALLS: LazyLock<Vec<Piece>> = LazyLock::new(|| {
            let mut all = Vec::new();
            edges().iter().for_each(|edge| edge.build(&mut all));
            all
        });
        let foot = edge.middle() + way * far + Vec3::Y * 1.6;
        !WALLS.iter().any(|wall| [0.12, 0.24, 0.36].iter().any(|off| in_box(wall, foot - edge.out * *off)))
    };
    // The longest part with nothing before it.
    let steps = (long / 0.05).ceil() as i32;
    let far = |i: i32| ((i as f32 / steps as f32) - 0.5) * long;
    let (mut start, mut end) = (0.0, 0.0);
    let mut first = 0;
    for i in 0..=steps {
        if i == steps || !free(far(i) + 0.5 * long / steps as f32) {
            if far(i) - far(first) > end - start {
                (start, end) = (far(first), far(i));
            }
            first = i + 1;
        }
    }
    if is_ice(room) {
        (start, end) = (-long * 0.5, long * 0.5);
    }
    let (long, off) = ((end - start).max(0.0), (start + end) * 0.5);
    let mut count = (long / 1.99).floor() as i32;
    if is_ice(room) && long > 0.4 {
        // Ice may reach past its end. What it leaves bare is a plain wall.
        count = (long / 2.2).ceil() as i32;
    }
    let each = long / count.max(1) as f32;
    let each = if is_ice(room) { each } else { each.max(2.0) };
    for part in 0..count {
        let foot = edge.middle() + way * (off + (part as f32 - (count - 1) as f32 * 0.5) * each);
        let near = |[x, z]: [f32; 2], far: f32| (foot.x - x).hypot(foot.z - z) < far;
        let mut put = |model: &'static str, up: f32, hangs: bool| {
            out.push(Dress { model, at: foot + Vec3::Y * up, quarters, room, hangs });
        };
        if MARKS.iter().any(|mark| near(mark.at, mark.wide * 0.5 + 0.5)) {
            // Something larger stands here.
            continue;
        }
        let power = power(foot.x, foot.z);
        // The same number for the same spot, whatever is changed elsewhere.
        let number = (foot.x * 7.3 + foot.z * 3.1).abs();
        if is_ice(room) {
            // Over a way in, and over the box with the switches, it begins further up.
            let from = if edge.there > 0.0 { edge.there } else { 2.5 };
            if edge.there > 0.0 || power {
                over_ice(from, high, &mut put);
                continue;
            }
            // What stands there is wider than its part of the wall. It makes room for a low way in, or nobody finds that.
            let mut foot = foot;
            let mut fits = true;
            for mouth in mouths().iter().filter(|mouth| mouth.room == room) {
                let (off, need) = (foot - mouth.at, mouth.wide * 0.5 + 1.25);
                let along = off.dot(way);
                if off.length() < need && along.abs() < need {
                    let more = need - along.abs();
                    fits &= more < 0.9;
                    foot += way * more.copysign(along);
                }
            }
            if fits {
                let put = |model: &'static str, up: f32, hangs: bool| {
                    out.push(Dress { model, at: foot + Vec3::Y * up, quarters, room, hangs });
                };
                in_ice(high, number, put);
            }
            continue;
        }
        if power {
            // The box with the switches stands here.
            put("skirting", 0.0, false);
        } else {
            let kinds = bays(room, high > 4.0);
            let turn = atan2(foot.z, foot.x) * foot.x.hypot(foot.z) * 0.5;
            put(kinds[(turn.round() as i32 + part).rem_euclid(kinds.len() as i32) as usize], 0.0, false);
            for level in 0..((high - BAY - 1.0) / UPPER).max(0.0) as i32 {
                put("upper", BAY + level as f32 * UPPER, true);
            }
        }
        if high < 4.0 {
            put(if way.x + way.z > 0.0 { "pipes" } else { "tray" }, high - 0.08, true);
        } else {
            put("tray", high - 0.38, true);
        }
    }
}

/// Ice on a wall from a height up to the ceiling.
fn over_ice(from: f32, high: f32, put: &mut impl FnMut(&'static str, f32, bool)) {
    /// How high one is. They reach a little over each other.
    const TOP: f32 = 1.8;
    let mut up = from;
    while up < high - 0.4 {
        // What is over a low way in is no higher than people.
        put("ice-top", up, up > 2.4);
        up += TOP;
    }
}

/// Two metres of a wall of ice. `number` makes neighbours differ.
fn in_ice(high: f32, number: f32, mut put: impl FnMut(&'static str, f32, bool)) {
    let number = (number.abs() * 0.5) as usize;
    put(["ice-1", "ice-3", "ice-2", "ice-4", "ice-2", "ice-1", "ice-4", "ice-3"][number % 8], 0.0, false);
    over_ice(4.3, high, &mut put);
    if !number.is_multiple_of(3) {
        put("icicles", high - 0.02, true);
    }
    if number % 5 == 2 {
        put("crystals", 0.0, false);
    } else {
        put("ice-drift", 0.0, false);
    }
}

/// Covers both sides of a thin wall that stands in a room.
fn on_thin_wall(piece: &Piece, out: &mut Vec<Dress>) {
    let Vec3 { x: wide, y: high, z: deep } = piece.size;
    // Only what the furniture brings: walls of the rooms have a side each already.
    if (wide.min(deep) - THIN).abs() > 0.01 || high < 4.0 || wide.max(deep) < 4.0 || piece.quarters != 0.0 {
        return;
    }
    let along_x = wide > deep;
    let count = (wide.max(deep) / 2.0).floor() as i32;
    for part in 0..count {
        let along = (part as f32 - (count - 1) as f32 * 0.5) * 2.0;
        for (side, quarters) in
            [(-1.0, if along_x { 0.0 } else { 1.0 }), (1.0, if along_x { 2.0 } else { 3.0 })]
        {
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
                let number = part + if side > 0.0 { 2 } else { 4 };
                put(kinds[number as usize % kinds.len()], 0.0, false);
                put("upper", BAY, true);
            }
        }
    }
}

/// Beams across the ceiling: from wall to wall over a way, out from the axis in an arc, and side by side in a round room.
fn on_ceiling(space: &Space, out: &mut Vec<Dress>) {
    let (high, room) = (space.high, space.room);
    if high < 2.0 {
        return;
    }
    // From wall to wall, wherever those are. Where a way opens into another there is none, and no beam either.
    let mut row = |middle: Vec3, along: Vec3, long: f32| {
        const STEP: f32 = 0.05;
        let open = |far: f32| {
            let at = middle + along * far;
            space_at(at.x, at.z).is_some_and(|here| here.high > high - 0.1)
        };
        let reach = |side: f32| (0..).map(|i| i as f32 * STEP).find(|far| !open(far * side)).unwrap_or(0.0);
        let (back, ahead) = (reach(-1.0), reach(1.0));
        let whole = back + ahead;
        if whole < 1.6 || whole > long + 1.2 {
            return;
        }
        let count = ((whole - 0.12) / 2.0).ceil().max(1.0) as i32;
        let quarters = quarters_of(Vec3::new(-along.z, 0.0, along.x));
        for part in 0..count {
            // They lie over each other a little, so that both ends are at a wall.
            let far =
                if count == 1 { whole * 0.5 } else { 1.0 + (whole - 2.0) * part as f32 / (count - 1) as f32 };
            let up = high + 0.004 * (part % 2) as f32;
            let at = middle + along * (far - back) + Vec3::Y * up;
            out.push(Dress { model: "beam", at, quarters, room, hangs: true });
        }
    };
    match space.form {
        Way(from, to, wide) => {
            let (way, long, side) = line(from, to);
            let count = (long / 3.6).floor() as i32;
            for i in 0..count {
                let far = long * (i as f32 + 0.5) / count as f32;
                row(Vec3::new(from[0], 0.0, from[1]) + way * far, side, wide);
            }
        }
        Arc(inner, outer, from, to) => {
            let count = sides(outer, to - from);
            // Not where the lamps hang.
            for i in 1..count {
                let [x, z] = polar(1.0, from + (to - from) * i as f32 / count as f32);
                let along = Vec3::new(x, 0.0, z);
                row(along * ((inner + outer) * 0.5), along, outer - inner);
            }
        }
        Round([x, z], radius, _) => {
            let count = (radius * 2.0 / 4.2).floor() as i32;
            for i in 0..count {
                let off = (i as f32 - (count - 1) as f32 * 0.5) * 4.2;
                let long = 2.0 * (radius * radius - off * off).max(0.0).sqrt();
                row(Vec3::new(x, 0.0, z + off), Vec3::X, long);
            }
        }
    }
}

/// Lines a low way from the wall of one room to that of the other.
fn in_vent(space: &Space, out: &mut Vec<Dress>) {
    /// How long one piece is. See `client/art/ducts.py`.
    const LONG: f32 = 2.0;
    let Way(from, to, _) = space.form else { return };
    if space.high >= 2.0 {
        return;
    }
    let (way, long, _) = line(from, to);
    let at = |far: f32| Vec3::new(from[0], 0.0, from[1]) + way * far;
    // Its ends reach into the rooms.
    let side = Vec3::new(-way.z, 0.0, way.x);
    let inside = |far: &f32| {
        let spots = [-0.95, 0.0, 0.95].map(|off| at(*far) + side * off);
        spots.iter().all(|at| space_at(at.x, at.z).is_none_or(|here| here.high < 2.0))
    };
    let steps = (long / 0.05) as i32;
    let mut spots = (0..=steps).map(|i| i as f32 * 0.05).filter(inside);
    let Some(first) = spots.next() else { return };
    let last = spots.next_back().unwrap_or(first);
    let count = ((last - first) / LONG).ceil().max(1.0) as i32;
    let each = (last - first) / count as f32;
    for i in 0..count {
        // The brood has grown through two of three, but never the same way twice.
        let number = (from[0].abs() * 3.0) as i32 + i;
        let model = if number % 3 == 0 { "duct-1" } else { "duct-2" };
        let turned = if number % 2 == 0 { way } else { -way };
        let at = at(first + (i as f32 + 0.5) * each);
        out.push(Dress { model, at, quarters: quarters_of(turned), room: space.room, hangs: false });
    }
}

/// The ice above and below a cave. Its ceiling and its floor are flat boxes, and nothing in nature is.
fn over_and_under_ice(space: &Space, out: &mut Vec<Dress>) {
    /// Metres from one to the next. The models are wider, so that they grow into each other.
    const STEP: f32 = 2.8;
    if !is_ice(space.room) || space.high < 2.0 {
        return;
    }
    // Each spot once, though the boxes under it lie over each other.
    let mut spots = std::collections::BTreeSet::new();
    for ([x, z], [wide, deep], quarters) in space.covers() {
        let turn = das_math::Quat::around(Vec3::Y, quarters * std::f32::consts::FRAC_PI_2);
        let count = |long: f32| (long / STEP).ceil().max(1.0) as i32;
        for i in 0..count(wide) {
            for k in 0..count(deep) {
                let part = |i: i32, long: f32| ((i as f32 + 0.5) / count(long) as f32 - 0.5) * long;
                let at = Vec3::new(x, 0.0, z) + turn.turn(Vec3::new(part(i, wide), 0.0, part(k, deep)));
                spots.insert([(at.x / STEP).round() as i32, (at.z / STEP).round() as i32]);
            }
        }
    }
    for [x, z] in spots {
        let at = Vec3::new(x as f32 * STEP, 0.0, z as f32 * STEP);
        if !is_ice(room_at(at.x, at.z)) {
            // It would come through the wall into the next room.
            continue;
        }
        // No two neighbours lie alike, and it is the same in every match.
        let number = (x * 7 + z * 13).unsigned_abs();
        let quarters = (number % 4) as f32 + 0.06 * ((number % 5) as f32 - 2.0);
        let mut put = |model, up: f32, hangs| {
            out.push(Dress { model, at: at + Vec3::Y * up, quarters, room: space.room, hangs });
        };
        // Something higher may lie over this one.
        let high = space_at(at.x, at.z).map_or(space.high, |here| here.high);
        put(if number.is_multiple_of(3) { "ice-roof-1" } else { "ice-roof-2" }, high, true);
        if !number.is_multiple_of(4) {
            put("ice-plates", 0.0, false);
        }
    }
}

/// The models of what stands about, and how large each is. See `client/art/rooms.py`.
const MODELS: [(&str, [f32; 3]); 36] = [
    // See `client/art/mess.py`.
    ("mess-table", [2.9, 1.0, 1.6]),
    // See `client/art/ducts.py`.
    ("step", [2.0, 0.2, 0.36]),
    ("servery", [3.4, 2.2, 1.0]),
    ("dispenser", [1.1, 2.1, 0.86]),
    ("halo", [2.6, 2.8, 2.6]),
    // See `client/art/halls.py`.
    ("forum-seat", [4.3, 0.95, 1.4]),
    ("lab-bench", [3.6, 1.5, 0.9]),
    ("cell", [2.3, 2.8, 2.3]),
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
    // The outer sectors. See `client/art/sectors.py`.
    ("shuttle", [6.0, 4.0, 13.0]),
    ("planter", [1.6, 2.6, 6.0]),
    ("tree", [2.4, 6.0, 2.4]),
    ("crucible", [4.0, 5.6, 4.0]),
    ("conveyor", [1.6, 1.3, 7.0]),
    ("ingots", [1.6, 1.1, 2.4]),
    ("bed", [1.1, 1.3, 2.4]),
    ("scanner", [2.6, 2.8, 3.4]),
    ("tube", [1.4, 3.0, 1.4]),
    ("telescope", [3.4, 5.2, 3.4]),
    ("seats", [3.6, 1.0, 1.0]),
    ("freight", [2.6, 2.8, 6.4]),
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
    matches!(room, 2 | 9 | 16)
}

/// Several models stand for the same box, or a store would be full of twins.
fn variant(model: &'static str, index: usize) -> &'static str {
    let of = |all: &[&'static str]| all[(index * 7 + index / 3) % all.len()];
    match model {
        "container" => of(&["container", "container-2", "container-3"]),
        "case" => of(&["case", "case-2"]),
        "berg" => of(&["berg", "berg-2"]),
        _ => model,
    }
}

/// Nobody has mended anything for a long time: cables and sheets hang from ceilings, and things lie on floors. All of it is flat or
/// high enough that nobody has to walk around it.
fn worn_out(litter: u32, out: &mut Vec<Dress>) {
    const HANGS: [&str; 3] = ["hangs-1", "hangs-2", "hangs-3"];
    const LIES: [&str; 3] = ["mess-1", "mess-2", "mess-3"];
    let mut random = das_math::Random::for_each_of(84, u64::from(litter), 0);
    let beams: Vec<(Vec3, f32, u32)> = out
        .iter()
        .filter(|dress| dress.model == "beam")
        .map(|dress| (dress.at, dress.quarters, dress.room))
        .collect();
    let stands: Vec<Vec3> =
        out.iter().filter(|dress| pieces_height(dress.model).is_some()).map(|it| it.at).collect();
    for (at, quarters, room) in beams {
        let one = |all: [&'static str; 3], random: &mut das_math::Random| all[random.below(3) as usize];
        if random.chance(0.17) {
            let at = at - Vec3::Y * 0.12;
            let quarters =
                quarters + random.between(-0.25, 0.25) + if random.chance(0.4) { 1.0 } else { 0.0 };
            out.push(Dress { model: one(HANGS, &mut random), at, quarters, room, hangs: true });
        }
        let off = Vec3::new(random.between(-1.4, 1.4), 0.0, random.between(-1.4, 1.4));
        let floor = Vec3::new(at.x, 0.0, at.z) + off;
        let free = stands.iter().all(|other| other.distance(floor) > 2.2);
        if random.chance(0.11) && free && room_at(floor.x, floor.z) == room {
            let quarters = random.between(0.0, 4.0);
            out.push(Dress { model: one(LIES, &mut random), at: floor, quarters, room, hangs: false });
        }
    }
}

/// The greenhouse has been left to itself: vines hang from the glass, and ferns grow out of the floor. Nobody is stopped by leaves,
/// but whoever stands in them is hard to see.
fn greenery(out: &mut Vec<Dress>) {
    let room = crate::sectors::GARDENS;
    for (far, angle, turn) in [
        (65.4, 189.6, 1.0),
        (70.4, 193.6, 1.1),
        (76.4, 196.8, 0.9),
        (70.2, 201.6, 1.0),
        (76.0, 206.4, 1.2),
        (81.0, 211.6, 1.0),
        (70.0, 214.4, 0.8),
        (66.0, 206.4, 0.1),
        (80.6, 189.8, 1.0),
        (75.8, 217.0, 0.2),
    ] {
        let [x, z] = polar(far, angle);
        let quarters = quarters_of(Vec3::new(x, 0.0, z)) + turn;
        out.push(Dress { model: "canopy", at: Vec3::new(x, 6.94, z), quarters, room, hangs: true });
    }
    for (far, angle) in [
        (64.0, 188.0),
        (64.4, 197.0),
        (63.8, 203.0),
        (70.6, 196.6),
        (71.0, 205.0),
        (76.6, 193.0),
        (76.4, 203.4),
        (82.4, 197.4),
        (82.0, 209.6),
        (74.6, 214.4),
        (68.6, 217.8),
        (80.4, 219.6),
        (63.6, 213.4),
        (82.6, 187.6),
    ] {
        let [x, z] = polar(far, angle);
        out.push(Dress {
            model: "fern",
            at: Vec3::new(x, 0.0, z),
            quarters: angle * 0.7,
            room,
            hangs: false,
        });
    }
}

/// The low ways, where only the small fit: from where to where.
pub fn vents() -> Vec<[[f32; 2]; 2]> {
    let low = open().into_iter().filter(|open| open.high < 2.0);
    low.filter_map(|open| if let Way(from, to, _) = open.form { Some([from, to]) } else { None }).collect()
}

/// How high the solid box of a model is, if it stands for one.
pub fn pieces_height(model: &str) -> Option<f32> {
    // `container-2` stands for the same box as `container`.
    let plain = model.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('-');
    let own = |name: &str| MODELS.iter().find(|(other, _)| *other == name).map(|(_, size)| size[1]);
    own(model).or_else(|| own(plain))
}

/// What stands about.
fn furniture(out: &mut Vec<Piece>) {
    for (room, model, [x, z], y, quarters) in crate::sectors::things() {
        let (model, size) = *MODELS.iter().find(|(name, _)| *name == model).expect("a model that is known");
        let size = Vec3::from_array(size);
        let at = Vec3::new(x, y + size.y / 2.0, z);
        // Seen only where the model has not arrived yet.
        let look = look([0.40, 0.41, 0.43], 0.5, 0.2, PANELS);
        out.push(Piece { at, quarters, size, look, form: 0, room, model: frozen(model, room) });
    }
    let crate_ = Shape { rounding: 0.04, ..look([0.55, 0.50, 0.39], 0.6, 0.0, WORN) };
    let blue = Shape { rounding: 0.04, ..look([0.37, 0.47, 0.55], 0.5, 0.0, PANELS) };
    let dark = Shape { rounding: 0.02, ..look([0.44, 0.45, 0.47], 0.4, 0.9, BRUSHED) };
    let warn = Shape { rounding: 0.02, ..look([0.74, 0.61, 0.24], 0.5, 0.0, WORN) };
    let vat = Shape { rounding: 0.5, ..look([0.58, 0.65, 0.62], 0.3, 0.9, BRUSHED) };
    const STEP: [f32; 3] = [2.0, 0.2, 0.36];
    const BOX: [f32; 3] = [1.8, 1.8, 1.8];
    const LOW: [f32; 3] = [1.8, 1.2, 1.8];
    const CASE: [f32; 3] = [1.2, 1.2, 1.2];
    const PILLAR: [f32; 3] = [1.2, 6.0, 1.2];
    const BARRIER: [f32; 3] = [0.6, 1.1, 5.0];
    const SHELF: [f32; 3] = [1.0, 2.6, 5.0];
    const CABINET: [f32; 3] = [1.4, 2.2, 3.2];
    const BENCH: [f32; 3] = [5.0, 1.0, 1.4];
    const VAT: [f32; 3] = [3.0, 4.6, 3.0];
    const RIB: [f32; 3] = [0.6, 3.4, 0.9];
    // The room, the middle of its foot, how it is turned in quarters, and how large it is.
    let mut put = |room: u32, [x, z]: [f32; 2], y: f32, quarters: f32, size: [f32; 3], look: Shape| {
        let model = MODELS.iter().find(|(_, own)| *own == size || [own[2], own[1], own[0]] == size);
        let model = frozen(model.map_or("", |(name, _)| name), room);
        let size = Vec3::from_array(size);
        let at = Vec3::new(x, y + size.y / 2.0, z);
        out.push(Piece { at, quarters, size, look, form: 0, room, model });
    };
    // Turned as if a wall of the wheel were behind it.
    let out_at = |angle: f32| {
        let [x, z] = polar(1.0, angle);
        quarters_of(Vec3::new(x, 0.0, z))
    };
    // Landing: freight that was dropped and never sorted, and a barricade towards the ways in.
    for (far, angle, y, turn, size, look) in [
        (54.6, 121.6, 0.0, 0.16, BOX, blue),
        (52.4, 121.0, 0.0, 0.05, BOX, crate_),
        (52.6, 121.2, 1.8, 0.40, CASE, crate_),
        (43.0, 131.6, 0.0, 0.70, BOX, crate_),
        (42.4, 137.4, 0.0, 0.15, BOX, blue),
        (45.4, 132.6, 0.0, 0.30, LOW, crate_),
        (54.4, 147.6, 0.0, 0.45, BOX, crate_),
        (53.0, 149.6, 0.0, 0.12, LOW, crate_),
    ] {
        put(1, polar(far, angle), y, out_at(angle) + turn, size, look);
    }
    put(1, polar(45.6, 126.4), 0.0, out_at(126.0) + 0.80, BARRIER, warn);
    put(1, polar(45.4, 142.6), 0.0, out_at(142.0) + 1.20, BARRIER, warn);
    put(1, polar(50.5, 142.0), 0.0, 0.3, PILLAR, dark);
    // The Deep: ice has come down in the middle, and the way around it is narrow on one side.
    for (x, z, turn, size) in [
        (31.6, -37.8, 0.20, BOX),
        (33.2, -36.8, 0.75, BOX),
        (30.4, -39.6, 0.50, CASE),
        (40.8, -36.6, 0.30, BOX),
        (47.8, -34.6, 0.60, CASE),
        (24.6, -44.4, 0.10, CASE),
    ] {
        put(2, [x, z], 0.0, turn, size, crate_);
    }
    put(2, [32.6, -47.6], 0.0, 0.3, PILLAR, dark);
    put(2, [42.6, -42.8], 0.0, 0.6, PILLAR, dark);
    // The forum: a gallery around more than half of it, stairs at both ends, and a bridge past its middle.
    let (first, last, count) = (GALLERY[0], GALLERY[1], 11);
    let each = (last - first) / count as f32;
    let joints = [176.0, 300.0];
    for i in 0..count {
        let angle = first + each * (i as f32 + 0.5);
        let below = 0.001 * (i % 2) as f32;
        put(3, polar(11.25, angle), 3.6 - below, out_at(angle), [4.24, 0.2, 3.2], dark);
        if joints.iter().any(|joint: &f32| (joint - angle).abs() < each * 0.5) {
            continue;
        }
        put(3, polar(9.68, angle), 4.72, out_at(angle), [3.22, 0.06, 0.06], warn);
        put(3, polar(9.68, angle - each * 0.5), 3.8, out_at(angle), [0.06, 0.95, 0.06], warn);
    }
    let (from, to) = (polar(9.9, joints[0]), polar(9.9, joints[1]));
    let (way, long, side) = line(from, to);
    let middle = [(from[0] + to[0]) * 0.5, (from[1] + to[1]) * 0.5];
    put(3, middle, 3.598, quarters_of(way), [2.4, 0.2, long + 0.8], dark);
    for off in [-1.14, 1.14] {
        let at = |far: f32| [middle[0] + side.x * off + way.x * far, middle[1] + side.z * off + way.z * far];
        put(3, at(0.0), 4.72, quarters_of(way), [0.06, 0.06, long - 1.6], warn);
        for far in [-0.44, -0.15, 0.15, 0.44] {
            put(3, at(far * long), 3.8, quarters_of(way), [0.06, 0.95, 0.06], warn);
        }
    }
    for (angle, turns) in [(first, -1.0), (last, 1.0)] {
        let [x, z] = polar(1.0, angle);
        // Along the wall, and a little towards the middle.
        let way = Vec3::new(-z, 0.0, x) * (turns * 0.97) - Vec3::new(x, 0.0, z) * 0.24;
        let [x, z] = polar(10.8, angle);
        for step in 0..19 {
            let far = 0.35 * step as f32 + 0.1;
            let at = [x + way.x * far, z + way.z * far];
            put(3, at, 0.2 * (18 - step) as f32, quarters_of(way), STEP, dark);
        }
    }
    for (x, z, turn, size, look) in
        [(-3.6, 8.0, 0.35, BOX, blue), (-8.8, -5.4, 0.25, BOX, blue), (2.0, -9.6, 0.62, CASE, crate_)]
    {
        put(3, [x, z], 0.0, turn, size, look);
    }
    put(3, [7.6, 1.2], 0.0, 0.12, BARRIER, warn);
    // Reactor: vats in a ring that is open towards the way in.
    for (x, z) in [(-53.0, -4.6), (-47.4, -5.8), (-52.6, 5.0)] {
        put(4, [x, z], 0.0, 0.0, VAT, vat);
    }
    put(4, [-45.4, -1.6], 0.0, 0.10, BARRIER, warn);
    put(4, [-46.8, 7.0], 0.0, 1.30, CABINET, dark);
    // Laboratory: what the benches and the cell in `sectors` leave room for.
    for (far, angle, turn) in [(44.4, -8.0, 0.0), (43.4, 10.2, 0.94)] {
        put(5, polar(far, angle), 0.0, out_at(angle) + turn, SHELF, blue);
    }
    for (far, angle, turn, size) in [(43.4, -2.6, 0.2, LOW), (52.4, 11.8, 0.1, BOX)] {
        put(5, polar(far, angle), 0.0, turn, size, crate_);
    }
    // Workshop: benches under the lamps, and shelves that stand in the way.
    put(6, polar(20.0, 96.0), 0.0, out_at(96.0) + 0.10, BENCH, crate_);
    put(6, polar(25.0, 99.0), 0.0, out_at(99.0) + 0.92, BENCH, crate_);
    put(6, polar(24.4, 80.6), 0.0, out_at(80.0) + 0.14, SHELF, blue);
    put(6, polar(20.6, 110.4), 0.0, out_at(110.0) + 0.1, SHELF, blue);
    put(6, polar(26.6, 90.6), 0.0, out_at(90.0) + 1.0, CABINET, dark);
    put(6, polar(20.2, 82.0), 0.0, 0.30, [1.6, 1.0, 1.6], blue);
    put(6, polar(20.2, 82.0), 1.0, 0.10, CASE, crate_);
    // Pumps: vats and low walls along the water.
    put(7, polar(50.6, 259.0), 0.0, 0.0, VAT, vat);
    put(7, polar(44.6, 270.4), 0.0, 0.0, VAT, vat);
    put(7, polar(43.6, 262.6), 0.0, out_at(262.0) + 0.72, BARRIER, warn);
    put(7, polar(49.6, 278.6), 0.0, out_at(278.0) + 0.25, CABINET, dark);
    put(7, polar(46.0, 274.6), 0.0, 0.4, LOW, crate_);
    // Ice cave: blocks that broke off the ring.
    for (x, z, turn, size) in [
        (30.6, 27.6, 0.3, BOX),
        (29.2, 28.8, 0.8, BOX),
        (22.4, 27.0, 0.1, CASE),
        (43.6, 31.6, 0.5, BOX),
        (34.6, 41.4, 0.6, BOX),
        (16.4, 36.8, 0.2, BOX),
        (41.6, 42.4, 0.2, CASE),
    ] {
        put(9, [x, z], 0.0, turn, size, crate_);
    }
    put(9, [34.0, 33.4], 0.0, 0.2, PILLAR, dark);
    put(9, [24.6, 19.6], 0.0, 0.7, PILLAR, dark);
    // The ring: ribs that stand into it, now on one side and now on the other, and what people left.
    for (far, angle) in [
        (31.6, 74.0),
        (36.4, 92.0),
        (31.6, 101.0),
        (36.4, 115.0),
        (31.6, 142.0),
        (31.6, 152.0),
        (31.6, 166.0),
        (31.6, 197.0),
        (31.6, 204.0),
        (31.6, 226.0),
        (31.6, 251.0),
        (36.4, 266.0),
        (31.6, 286.0),
        (31.6, 304.0),
        (31.6, 330.0),
        (36.4, 347.0),
        (31.6, 356.0),
        (36.4, 376.0),
    ] {
        put(RING, polar(far, angle), 0.0, out_at(angle), RIB, dark);
    }
    for (far, angle, turn, size, look) in [
        (32.4, 70.0, 0.3, BOX, crate_),
        (34.6, 97.0, 0.2, LOW, crate_),
        (35.6, 131.0, 0.8, BOX, blue),
        (33.0, 158.0, 0.1, LOW, crate_),
        (34.0, 196.0, 0.4, CASE, crate_),
        (32.6, 219.0, 0.1, BOX, blue),
        (35.0, 236.0, 0.7, LOW, crate_),
        (32.6, 294.0, 0.2, BOX, crate_),
        (34.8, 335.0, 0.5, CASE, crate_),
        (32.6, 350.0, 0.2, BOX, blue),
        (35.6, 384.0, 0.6, BOX, crate_),
    ] {
        put(RING, polar(far, angle), 0.0, out_at(angle) + turn, size, look);
    }
    for (angle, turn) in [(87.0, 0.3), (182.6, 0.0), (244.0, 1.1), (312.0, 0.8)] {
        put(RING, polar(34.0, angle), 0.0, out_at(angle) + turn, BARRIER, warn);
    }
}

/// Where the gallery in the forum begins and ends, in degrees.
const GALLERY: [f32; 2] = [134.0, 340.0];

/// Something that never stops coming out of the walls: the kind of specks, from where, which way, and how much.
#[derive(Clone, Copy, Debug)]
pub struct Leak {
    pub kind: &'static str,
    pub at: Vec3,
    pub way: Vec3,
    pub power: f32,
}

/// Pipes that leak, and cables that burn.
pub fn leaks() -> Vec<Leak> {
    let leak = |kind, (far, angle, y): (f32, f32, f32), (to, at, high): (f32, f32, f32), power| {
        let ([x, z], [a, b]) = (polar(far, angle), polar(to, at));
        let at = Vec3::new(x, y, z);
        Leak { kind, at, way: (Vec3::new(a, high, b) - at).direction_or(Vec3::Y), power }
    };
    vec![
        leak("leak", (36.6, 92.6, 3.2), (34.0, 94.0, 1.0), 1.0),
        leak("leak", (31.4, 150.0, 0.5), (34.0, 151.0, 2.2), 0.8),
        leak("leak", (31.4, 206.0, 3.6), (34.0, 204.0, 1.2), 1.0),
        leak("leak", (31.4, 262.0, 0.4), (34.0, 262.0, 2.6), 1.0),
        leak("leak", (31.4, 341.0, 3.4), (34.0, 341.0, 1.6), 1.0),
        leak("leak", (53.4, 264.0, 0.6), (48.0, 266.0, 3.0), 1.3),
        leak("leak", (41.0, 255.0, 3.4), (45.0, 257.0, 2.0), 1.0),
        leak("leak", (12.4, 196.0, 0.5), (8.0, 200.0, 3.0), 1.2),
        leak("leak", (47.0, 169.8, 0.4), (46.0, 174.0, 2.6), 1.2),
        leak("leak", (56.0, 121.0, 4.4), (52.0, 124.0, 2.0), 1.2),
        // Around the middle, from the ring that was torn open, and where the workshop burned.
        leak("embers", (1.2, 40.0, 0.4), (0.4, 40.0, 5.0), 0.5),
        leak("embers", (36.4, 66.6, 3.6), (34.0, 70.0, 1.0), 0.25),
        leak("embers", (28.0, 79.0, 2.0), (26.0, 81.0, 1.0), 0.3),
    ]
}

/// A banner that hangs from the middle of its upper edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hanging {
    pub at: Vec3,
    /// Quarter turns to the left. At 0 its front looks to +Z.
    pub quarters: f32,
    pub wide: f32,
    pub long: f32,
    /// Whose half of the station it hangs in.
    pub side: u8,
}

/// Every banner. They are only for the eye, and stop nobody.
pub fn hangings() -> Vec<Hanging> {
    let one = |far: f32, angle: f32, high: f32, long: f32, side: u8| {
        let [x, z] = polar(1.0, angle);
        // With its back to the wall, or to the gallery that it hangs from.
        let quarters = quarters_of(Vec3::new(-x, 0.0, -z));
        Hanging { at: Vec3::new(x * far, high, z * far), quarters, wide: 1.4, long, side }
    };
    vec![
        one(40.4, 130.0, 7.4, 4.0, 1),
        one(40.4, 135.0, 7.4, 4.0, 1),
        one(40.4, 140.0, 7.4, 4.0, 1),
        one(9.56, 152.0, 3.58, 2.0, 1),
        one(9.56, 208.0, 3.58, 2.0, 1),
        one(9.56, 246.0, 3.58, 2.0, 1),
    ]
}

pub(crate) const WHITE: [f32; 3] = [0.80, 0.90, 1.0];
pub(crate) const SODIUM: [f32; 3] = [1.0, 0.54, 0.18];
pub(crate) const WARM: [f32; 3] = [1.0, 0.74, 0.46];
pub(crate) const RED: [f32; 3] = [1.0, 0.09, 0.03];
pub(crate) const TEAL: [f32; 3] = [0.24, 1.0, 0.70];
pub(crate) const BLUE: [f32; 3] = [0.26, 0.50, 1.0];
pub(crate) const COLD: [f32; 3] = [0.50, 0.80, 1.0];
pub(crate) const ARC: [f32; 3] = [0.66, 0.84, 1.0];

/// Every light. Each room has two colours that fight each other, one strong pool to stand in, something bright behind
/// something dark, and corners with nothing.
pub fn lights() -> Vec<Light> {
    let mut out = Vec::new();
    let one =
        |room: u32, fixture: Fixture, at: [f32; 3], to: [f32; 3], color: [f32; 3], bright: f32, cone: f32| {
            let (at, to) = (Vec3::from_array(at), Vec3::from_array(to));
            let far = at.distance(to);
            Light {
                at,
                way: (to - at).direction_or(-Vec3::Y),
                fixture,
                color: Vec3::from_array(color),
                bright,
                reach: (far * 2.2).clamp(9.0, 26.0),
                cone,
                flicker: 0.0,
                swing: 0.0,
                room,
                works: true,
                own: false,
                backup: false,
            }
        };
    let down = |room: u32, x: f32, z: f32, high: f32, color: [f32; 3], bright: f32, cone: f32| {
        // At the ceiling that is there, whatever was meant.
        let high = space_at(x, z).map_or(high, |here| here.high);
        one(room, Fixture::Ceiling, [x, high - 0.25, z], [x, 0.0, z], color, bright, cone)
    };
    let hung = |room: u32, x: f32, z: f32, high: f32, long: f32, bright: f32, swing: f32| {
        let lamp = one(room, Fixture::Cable(long), [x, high - 0.05, z], [x, 0.0, z], WARM, bright, 52.0);
        Light { swing, ..lamp }
    };
    let beacon = |room: u32, at: [f32; 3], color: [f32; 3], backup: bool| {
        // Straight ahead, a little down.
        let lamp = one(room, Fixture::Beacon, at, [at[0] + 6.0, at[1] - 1.2, at[2]], color, 150.0, 30.0);
        Light { reach: 17.0, backup, ..lamp }
    };
    use Fixture::{Crack, Flood};
    // From a point of the wheel at some height, to another.
    let flood = |room: u32,
                 (far, angle, y): (f32, f32, f32),
                 (to, at, high): (f32, f32, f32),
                 color,
                 bright,
                 cone| {
        let ([x, z], [a, b]) = (polar(far, angle), polar(to, at));
        one(room, Flood, [x, y, z], [a, high, b], color, bright, cone)
    };
    let over = |room: u32, far: f32, angle: f32, high: f32, color, bright, cone| {
        let [x, z] = polar(far, angle);
        down(room, x, z, high, color, bright, cone)
    };
    let hangs = |room: u32, far: f32, angle: f32, high: f32, long: f32, bright: f32, swing: f32| {
        let [x, z] = polar(far, angle);
        hung(room, x, z, high, long, bright, swing)
    };
    let warns = |room: u32, far: f32, angle: f32, high: f32, color, backup: bool| {
        let [x, z] = polar(far, angle);
        beacon(room, [x, high, z], color, backup)
    };
    out.extend([
        // Landing: white over the core, sodium at the ways in, blue behind the freight.
        over(1, 49.0, 134.0, 8.0, WHITE, 520.0, 30.0),
        Light { own: true, ..over(1, 47.0, 125.0, 8.0, SODIUM, 420.0, 24.0) },
        Light { flicker: 0.7, ..over(1, 44.6, 147.0, 8.0, WHITE, 380.0, 22.0) },
        flood(1, (41.0, 119.6, 5.8), (48.0, 124.0, 0.0), SODIUM, 420.0, 26.0),
        flood(1, (56.0, 150.6, 0.5), (50.0, 143.0, 3.0), BLUE, 240.0, 38.0),
        warns(1, 56.4, 124.0, 5.4, SODIUM, false),
        // The Deep: light falls through cracks, and comes up blue out of the ice.
        one(2, Crack, [29.5, 6.9, -44.4], [30.2, 0.0, -43.6], COLD, 560.0, 15.0),
        one(2, Crack, [48.0, 5.9, -31.0], [47.0, 0.0, -32.0], COLD, 420.0, 14.0),
        one(2, Flood, [44.8, 0.5, -46.0], [36.0, 3.4, -44.0], BLUE, 300.0, 40.0),
        one(2, Flood, [17.6, 0.5, -48.6], [24.0, 3.0, -46.0], BLUE, 150.0, 44.0),
        // The forum: what is left of its warm light on the seats, cold light from across that throws long shadows, and one lamp
        // that swings.
        Light { own: true, ..flood(3, (9.0, 40.0, 9.2), (0.8, 40.0, 0.0), WARM, 1500.0, 24.0) },
        flood(3, (10.0, 216.0, 9.2), (0.0, 0.0, 1.0), SODIUM, 1300.0, 19.0),
        Light { own: true, ..flood(3, (12.6, 358.0, 7.4), (3.0, 180.0, 0.0), BLUE, 1500.0, 24.0) },
        hangs(3, 6.6, 104.0, 10.0, 5.2, 170.0, 10.0),
        Light { flicker: 0.6, ..over(3, 11.2, 318.0, 10.0, WHITE, 380.0, 20.0) },
        over(3, 11.2, 168.0, 10.0, SODIUM, 330.0, 20.0),
        // Reactor: teal from below, sodium across it.
        Light { own: true, ..one(4, Flood, [-49.6, 0.4, 0.4], [-52.6, 5.0, -4.2], TEAL, 190.0, 44.0) },
        one(4, Flood, [-49.8, 0.4, 7.6], [-52.4, 5.6, 4.6], TEAL, 170.0, 40.0),
        down(4, -49.5, 0.0, 9.0, TEAL, 560.0, 20.0),
        one(4, Flood, [-44.0, 7.2, 6.6], [-48.0, 0.0, -2.0], SODIUM, 560.0, 21.0),
        Light { flicker: 0.5, ..down(4, -44.6, -5.4, 9.0, WHITE, 380.0, 17.0) },
        // Cold store: cold rows, half of them failing, and warm light in the door.
        Light { own: true, ..over(5, 47.0, -2.0, 4.6, COLD, 330.0, 40.0) },
        Light { flicker: 0.8, ..over(5, 46.6, -9.0, 4.6, COLD, 260.0, 36.0) },
        over(5, 46.6, 10.0, 4.6, COLD, 220.0, 34.0),
        flood(5, (40.4, 8.4, 3.9), (46.0, 3.0, 0.0), SODIUM, 260.0, 26.0),
        flood(5, (53.6, -8.0, 0.4), (47.0, -9.0, 2.6), BLUE, 120.0, 44.0),
        // Workshop: lamps over the benches, and something that still sparks.
        Light { own: true, ..hangs(6, 20.0, 96.0, 5.0, 1.7, 170.0, 4.0) },
        hangs(6, 25.0, 99.0, 5.0, 1.7, 170.0, 7.0),
        Light { own: true, ..over(6, 23.0, 87.0, 5.0, WHITE, 180.0, 27.0) },
        Light { flicker: 1.0, ..flood(6, (28.0, 79.0, 2.4), (24.0, 84.0, 0.4), ARC, 190.0, 52.0) },
        over(6, 26.4, 110.0, 5.0, SODIUM, 170.0, 30.0),
        // Pumps: blue off the water, sodium at the ways in.
        Light { own: true, ..over(7, 46.0, 266.0, 6.0, COLD, 330.0, 24.0) },
        flood(7, (53.4, 281.0, 0.5), (47.0, 271.0, 3.6), BLUE, 260.0, 36.0),
        flood(7, (41.0, 268.0, 0.5), (44.6, 270.4, 4.0), TEAL, 130.0, 40.0),
        over(7, 43.0, 256.6, 6.0, SODIUM, 280.0, 27.0),
        // The wide spoke: light from its far end, which makes everybody in it a shadow, and pools of sodium before it.
        Light { own: true, ..flood(7, (30.6, 274.0, 4.6), (14.0, 271.0, 0.4), COLD, 620.0, 20.0) },
        Light { own: true, ..over(7, 17.0, 272.0, 5.4, SODIUM, 300.0, 28.0) },
        Light { flicker: 0.6, ..over(7, 24.0, 272.0, 5.4, SODIUM, 260.0, 26.0) },
        // Cafeteria: lamps as at home over the tables, and one that is about to fail.
        Light { own: true, ..hangs(8, 22.0, 236.0, 4.4, 1.2, 110.0, 2.0) },
        Light { own: true, ..hangs(8, 22.6, 213.0, 4.4, 1.2, 110.0, 0.0) },
        Light { own: true, flicker: 0.9, ..over(8, 21.0, 227.0, 4.4, WHITE, 110.0, 34.0) },
        flood(8, (27.8, 229.0, 3.4), (20.0, 230.0, 0.0), BLUE, 260.0, 24.0),
        // Ice cave: shafts like pillars, and blue below.
        one(9, Crack, [39.0, 6.9, 37.0], [39.6, 0.0, 36.0], COLD, 560.0, 15.0),
        one(9, Crack, [26.0, 6.3, 23.0], [26.6, 0.0, 24.0], COLD, 330.0, 13.0),
        one(9, Flood, [45.6, 0.5, 40.0], [37.0, 3.4, 35.0], BLUE, 280.0, 38.0),
        one(9, Crack, [18.0, 5.9, 34.0], [18.4, 0.0, 33.0], COLD, 260.0, 16.0),
        // The ring is dark but for what falls in from outside, and a few lamps that still have power.
        over(RING, 34.0, 84.0, 5.0, WHITE, 190.0, 28.0),
        Light { flicker: 0.7, ..over(RING, 34.0, 104.0, 5.0, WHITE, 170.0, 26.0) },
        over(RING, 34.0, 124.0, 5.0, SODIUM, 200.0, 28.0),
        over(RING, 34.0, 146.0, 5.0, SODIUM, 200.0, 26.0),
        over(RING, 34.0, 179.0, 5.0, TEAL, 190.0, 28.0),
        over(RING, 34.0, 214.0, 5.0, WARM, 300.0, 32.0),
        Light { flicker: 0.5, ..over(RING, 34.0, 257.0, 5.0, COLD, 190.0, 28.0) },
        over(RING, 34.0, 280.0, 5.0, COLD, 190.0, 26.0),
        over(RING, 34.0, 318.0, 5.0, WHITE, 190.0, 26.0),
        Light { flicker: 0.8, ..over(RING, 34.0, 350.0, 5.0, WHITE, 170.0, 28.0) },
        over(RING, 34.0, 366.0, 5.0, SODIUM, 200.0, 28.0),
        over(9, 34.0, 60.0, 5.0, TEAL, 210.0, 28.0),
        // Behind the rows of the cold store, so that they stand as shapes before it.
        flood(5, (45.0, 9.0, 0.6), (50.0, 5.0, 2.6), COLD, 210.0, 36.0),
        warns(RING, 36.7, 76.0, 3.8, RED, false),
        warns(RING, 36.7, 379.0, 3.8, RED, false),
        // Without power these begin to turn.
        warns(3, 12.7, 122.0, 6.4, RED, true),
        warns(3, 12.7, 296.0, 7.0, RED, true),
        beacon(4, [-49.5, 6.0, -8.8], RED, true),
        warns(5, 40.6, -12.0, 3.7, RED, true),
        warns(6, 17.5, 103.0, 4.0, RED, true),
        warns(7, 53.2, 256.0, 4.6, RED, true),
        warns(8, 27.8, 210.0, 3.5, RED, true),
    ]);
    crate::sectors::lights(&mut out, &one);
    // Low lamps between the ribs show the bend of the ring from far away: cold where the wardens are, blue towards the ice.
    for (i, angle) in [
        76.0_f32, 90.0, 112.0, 138.0, 158.0, 172.0, 196.0, 222.0, 236.0, 262.0, 292.0, 306.0, 326.0, 340.0,
        358.0, 374.0,
    ]
    .into_iter()
    .enumerate()
    {
        let color = match angle {
            100.0..190.0 => SODIUM,
            190.0..250.0 => WARM,
            _ => BLUE,
        };
        let near = if i % 3 == 0 { 36.4 } else { 31.5 };
        let across = if i % 3 == 0 { 31.0 } else { 37.0 };
        out.push(Light {
            flicker: if i % 5 == 2 { 0.5 } else { 0.0 },
            ..flood(RING, (near, angle, 0.45), (across, angle + 5.0, 2.6), color, 85.0, 46.0)
        });
    }
    // One lamp in each bend of a spoke, on a battery, so that one sees whoever waits behind it.
    for (room, angle, color) in [(3, 143.0, SODIUM), (4, 179.5, TEAL), (5, 317.0, WHITE)] {
        out.push(Light { own: true, ..over(room, 21.6, angle, 3.4, color, 120.0, 46.0) });
    }
    // In the ways there is a lamp every eight metres. Every second one is broken, and some are about to be.
    for (index, space) in spaces().iter().enumerate() {
        let Way(from, to, _) = space.form else { continue };
        if space.high < 2.0 {
            continue;
        }
        let (way, long, _) = line(from, to);
        // The ends lie in the rooms.
        let count = ((long - 1.0) / 8.0).round().max(1.0) as i32;
        for i in 0..count {
            let far = 0.5 + (long - 1.0) * (i as f32 + 0.5) / count as f32;
            let color = match space.room {
                2 | 9 | 14 | 16 => COLD,
                3 | 6 | 12 | 15 => SODIUM,
                4 => TEAL,
                5 | 10 | 13 => WHITE,
                _ => WARM,
            };
            // Not where another ceiling begins.
            let same = [-0.5, 0.5].iter().all(|off| {
                let at = |side: f32, ahead: f32| {
                    high_at(from[0] + way.x * far + side, from[1] + way.z * far + ahead)
                };
                at(*off, 0.0) == at(0.0, 0.0) && at(0.0, *off) == at(0.0, 0.0)
            });
            if !same {
                continue;
            }
            let number = index + i as usize;
            out.push(Light {
                works: number.is_multiple_of(2),
                flicker: if number.is_multiple_of(6) { 0.6 } else { 0.0 },
                ..down(
                    space.room,
                    from[0] + way.x * far,
                    from[1] + way.z * far,
                    space.high,
                    color,
                    95.0,
                    36.0,
                )
            });
        }
    }
    // What power is worth: the lamps that people worked under. They hang over what somebody comes for, the well and the box
    // of the power, and between the two.
    for (index, place) in ROOMS.iter().enumerate() {
        let room = index as u32 + 1;
        // The ice has no ceiling to hang one from, and the forum has its great ring of light.
        if is_ice(room) || room == 3 {
            continue;
        }
        let ([a, b], [c, d]) = (place.well, place.power);
        // Not right at the wall, where the box is.
        let (c, d) = (c + (a - c) * 0.2, d + (b - d) * 0.2);
        for (x, z) in [(a, b), ((a + c) * 0.5, (b + d) * 0.5), (c, d)] {
            let high = high_at(x, z);
            let near = |other: &Light| other.at.distance(Vec3::new(x, high - 0.25, z)) < 2.5;
            if !out.iter().any(|other| other.fixture == Fixture::Ceiling && near(other)) {
                out.push(down(room, x, z, high, WHITE, (11.0 * high * high).min(560.0), 50.0));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_blast_door_is_in_the_mouth_of_the_way_to_the_deep() {
        let door = blast_door();
        let [x, z] = polar(37.0, 318.0);
        assert!(door.at.distance(Vec3::new(x, 0.0, z)) < 2.0, "{door:?}");
        assert!(doors().iter().all(|other| other.at.distance(door.at) > 3.0));
    }
    use das_math::Quat;

    #[test]
    fn models_are_where_they_belong_and_in_nobodys_way() {
        let all = dress(0);
        let count = |model: &str| all.iter().filter(|dress| dress.model == model).count();
        for (name, _) in MODELS {
            assert!(count(name) > 0, "nothing in the map is as large as the model {name}");
        }
        let signs = all.iter().filter(|dress| dress.model.starts_with("sign")).count();
        println!(
            "{} models, {} gates, {} hatches and {signs} signs",
            all.len(),
            count("gate"),
            count("hatch")
        );
        assert!(count("gate") >= 30 && count("hatch") >= 11 && signs >= 24, "too few ways in");
        for dress in &all {
            assert!(!dress.hangs || dress.at.y > 2.4, "{dress:?} hangs in people's way");
        }
        // Whatever stands about stands in its own room, and leaves the ways in free.
        let gates: Vec<_> = all.iter().filter(|dress| dress.model == "gate").collect();
        let mut wrong = Vec::new();
        for piece in pieces().iter().filter(|piece| !piece.model.is_empty() && piece.model != "halo") {
            let turn = Quat::around(Vec3::Y, piece.quarters * std::f32::consts::FRAC_PI_2);
            for (x, z) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
                let corner = piece.at + turn.turn(Vec3::new(piece.size.x * x, 0.0, piece.size.z * z));
                if room_at(corner.x, corner.z) == 0 {
                    wrong.push(format!("a {} sticks in a wall: {:?}", piece.model, piece.at));
                }
                if let Some(gate) =
                    gates.iter().find(|gate| gate.at.distance(corner.along_plane(Vec3::Y)) < 1.3)
                {
                    wrong.push(format!(
                        "a {} at {:?} stands in the gate at {:?}",
                        piece.model, piece.at, gate.at
                    ));
                }
            }
        }
        wrong.dedup();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Whatever a side begins with has room, and nobody can tell from their own home where the others are.
    #[test]
    fn homes_have_room_and_give_nothing_away() {
        for number in 1..12 {
            let all = crate::litter::pieces(number);
            let inside = |x: f32, y: f32, z: f32, more: f32| {
                all.iter().find(|piece| {
                    let turn = Quat::around(Vec3::Y, piece.quarters * std::f32::consts::FRAC_PI_2);
                    let own = turn.inverse().turn(Vec3::new(x, y, z) - piece.at);
                    let half = piece.size * 0.5;
                    own.x.abs() <= half.x + more && own.y.abs() <= half.y && own.z.abs() <= half.z + more
                })
            };
            let mut wrong = Vec::new();
            for (index, start) in STARTS.iter().enumerate().skip(1) {
                for (side, home) in [(crate::WARDENS, start.wardens), (crate::BROOD, start.brood)] {
                    let well = ROOMS[home.room as usize - 1].well;
                    for (what, [x, z], wide) in
                        [("home", home.at, 1.9), ("second", home.beside, 1.0), ("well", well, 1.4)]
                    {
                        if room_at(x, z) != home.room {
                            wrong.push(format!("the {what} of {side} in start {index} is not in its room"));
                        }
                        if let Some(piece) = inside(x, 0.6, z, wide) {
                            wrong.push(format!(
                                "the {what} of {side} in start {index} stands in {} at {:?}",
                                piece.model, piece.at
                            ));
                        }
                    }
                    let [x, y, z] = home.eye;
                    if room_at(x, z) != home.room || inside(x, y, z, 1.0).is_some() {
                        wrong.push(format!("the eye of {side} in start {index} is in something"));
                    }
                    let apart = [(home.at, well), (home.beside, well), (home.at, home.beside)];
                    if apart.iter().any(|([a, b], [x, z])| (a - x).hypot(b - z) < 4.5) {
                        wrong.push(format!(
                            "the buildings of {side} in start {index} are too near each other"
                        ));
                    }
                    for near in [false, true] {
                        let known =
                            near && !NEAR.contains(&index) || may_be_at(side, home.room, near).len() > 1;
                        assert!(known, "start {index}");
                    }
                }
            }
            for room in ROOMS.iter().skip(9) {
                if let Some(piece) = inside(room.well[0], 0.6, room.well[1], 1.3) {
                    wrong.push(format!("the well of {} is in {} at {:?}", room.name, piece.model, piece.at));
                }
            }
            wrong.dedup();
            assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        }
    }

    #[test]
    fn the_station_is_closed() {
        for (index, room) in ROOMS.iter().enumerate() {
            for [x, z] in [room.well, room.power] {
                assert_eq!(room_at(x, z), index as u32 + 1, "{} has something in {x}, {z}", room.name);
            }
        }
        // Along every outline there is a wall wherever nothing is behind it: look out from every point inside.
        let all = pieces();
        let solid = |x: f32, y: f32, z: f32| {
            all.iter().any(|piece| {
                let turn = Quat::around(Vec3::Y, piece.quarters * std::f32::consts::FRAC_PI_2);
                let own = turn.inverse().turn(Vec3::new(x, y, z) - piece.at);
                let half = piece.size * 0.5;
                own.x.abs() <= half.x && own.y.abs() <= half.y && own.z.abs() <= half.z
            })
        };
        let mut looked = 0;
        for space in spaces() {
            let count = space.corners.len();
            for i in 0..count {
                let (from, to) = (space.corners[i], space.corners[(i + 1) % count]);
                let (way, long, side) = line(from, to);
                for step in 0..(long / 0.5) as i32 {
                    let far = 0.25 + step as f32 * 0.5;
                    let [x, z] = [from[0] + way.x * far, from[1] + way.z * far];
                    let away =
                        if space.holds(x + side.x * 0.05, z + side.z * 0.05) { side * -1.0 } else { side };
                    // The middle of the wall, where glass is too.
                    let (x, z) = (x + away.x * 0.2, z + away.z * 0.2);
                    for y in [0.4, space.high * 0.5, space.high - 0.2] {
                        let open = space_at(x, z).is_some_and(|there| there.high > y);
                        looked += 1;
                        assert!(
                            open || solid(x, y, z),
                            "a hole at {x:.1} {y:.1} {z:.1} in room {}",
                            space.room
                        );
                    }
                }
            }
        }
        for [x, z] in STARTS.iter().flat_map(|start| [start.wardens.at, start.brood.at]) {
            assert!(way_out(x, z).is_some(), "a room with a core has a way out");
        }
        let lights = lights();
        for light in &lights {
            assert_eq!(room_at(light.at.x, light.at.z), light.room, "a light is in a wall: {light:?}");
        }
        println!("{} pieces, {} lights, {looked} points looked at", all.len(), lights.len());
        assert!(all.iter().all(|piece| piece.size.to_array().into_iter().all(|size| size > 0.01)));
        assert!(all.len() < 3000, "{}", all.len());
    }

    /// Every single thing in many matches, and not only what somebody happened to walk past. See `lowlight.fits`.
    #[test]
    fn everything_fits_where_it_is() {
        for mouth in mouths() {
            assert!(
                mouth.wide > 1.65,
                "{mouth:?} is half closed by a wall. Let the way end further from corners"
            );
        }
        use das_placing::{FitRules, Here, Thing, told};
        let rules = FitRules::read(include_str!("../lowlight.fits")).unwrap();
        let mut told_all = std::collections::BTreeSet::new();
        for litter in 0..12 {
            let (all, solid) = (dress(litter), crate::litter::pieces(litter));
            let turned = |quarters: f32| Quat::around(Vec3::Y, quarters * std::f32::consts::FRAC_PI_2);
            let beam = Vec3::new(2.0, 0.4, 0.3);
            let mut things: Vec<Thing> = all
                .iter()
                .map(|dress| Thing {
                    name: dress.model,
                    at: dress.at,
                    turn: turned(dress.quarters),
                    size: beam,
                })
                .collect();
            // Those are boxes, and no models.
            let roofs = solid.iter().filter(|piece| {
                let low = piece.at.y - WALL * 0.5;
                piece.model.is_empty() && (piece.size.y - WALL).abs() < 0.001 && (1.0..3.6).contains(&low)
            });
            things.extend(roofs.map(|piece| Thing {
                name: "roof",
                at: piece.at,
                turn: turned(piece.quarters),
                size: piece.size,
            }));
            // Beams end at each other too.
            let beams: Vec<(usize, Piece)> = (things.iter().enumerate())
                .filter(|(_, thing)| thing.name == "beam")
                .map(|(i, thing)| {
                    let mut piece =
                        box_of(thing.at - Vec3::Y * 0.2, all[i].quarters, beam, Shape::default(), 0);
                    piece.size.x += 0.2;
                    (i, piece)
                })
                .collect();
            let near = |piece: &Piece, at: Vec3| piece.at.distance(at) < piece.size.length() * 0.5 + 0.1;
            // Which of them are anywhere near each part of the map.
            let mut parts = std::collections::HashMap::<[i32; 2], Vec<&Piece>>::new();
            for piece in &solid {
                let far = piece.size.length() * 0.5 + 0.1;
                let part = |v: f32| (v / 4.0).floor() as i32;
                for x in part(piece.at.x - far)..=part(piece.at.x + far) {
                    for z in part(piece.at.z - far)..=part(piece.at.z + far) {
                        parts.entry([x, z]).or_default().push(piece);
                    }
                }
            }
            let here = |thing: usize, at: Vec3| {
                let part = parts.get(&[(at.x / 4.0).floor() as i32, (at.z / 4.0).floor() as i32]);
                // Crates before a panel are as it should be. A wall is not.
                let panel = things[thing].name.starts_with("bay");
                let own =
                    |piece: &Piece| piece.at.distance(things[thing].at) < 0.3 && !piece.model.is_empty();
                let wall = part.into_iter().flatten().any(|piece| {
                    (!panel || piece.model.is_empty()) && !own(piece) && near(piece, at) && in_box(piece, at)
                });
                let is_beam = things[thing].name == "beam";
                if wall
                    || is_beam
                        && beams.iter().any(|(i, piece)| *i != thing && near(piece, at) && in_box(piece, at))
                {
                    return Here::Solid;
                }
                // Those have no box of their own, but nobody sees through them.
                let hides = |dress: &&Dress| {
                    let size = match dress.model {
                        "ice-1" | "ice-2" | "ice-3" | "ice-4" => Vec3::new(2.5, 4.6, 0.7),
                        mark if MARKS.iter().any(|own| own.model == mark) => Vec3::new(6.0, 4.4, 0.5),
                        _ => return false,
                    };
                    let mut piece = box_of(dress.at, dress.quarters, size, Shape::default(), 0);
                    piece.at += turned(dress.quarters).turn(Vec3::new(0.0, size.y * 0.5, size.z * -0.5));
                    near(&piece, at) && in_box(&piece, at)
                };
                if things[thing].name == "hatch" && all.iter().find(hides).is_some() {
                    return Here::Solid;
                }
                let open = space_at(at.x, at.z).is_some_and(|space| (0.0..space.high).contains(&at.y));
                if open { Here::Air } else { Here::Outside }
            };
            let wrong = rules.check(&things, here);
            if litter == 0 {
                println!("{} things", things.len());
            }
            for one in wrong.iter().filter(|_| litter == 0).take(25) {
                println!("{} at {:?}: {}", one.name, one.at, one.what);
            }
            told_all.extend(told(&wrong).lines().map(str::to_owned));
        }
        let told_all: Vec<_> = told_all.into_iter().collect();
        assert!(told_all.is_empty(), "\n{}", told_all.join("\n"));
    }
}
