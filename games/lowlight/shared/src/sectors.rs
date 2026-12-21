//! The sectors around the wheel: what each looks like from above, what stands in it, and its light. No two are of one kind, and
//! no half of the station mirrors the other.

use crate::map::{
    ARC, BLUE, COLD, Fixture, Form, Light, RED, RING, SODIUM, TEAL, WARM, WHITE, polar, quarters_of,
};
use Form::{Arc, Round, Way};
use das_math::Vec3;

pub const DOCKS: u32 = 10;
pub const GARDENS: u32 = 11;
pub const SMELTER: u32 = 12;
pub const INFIRMARY: u32 = 13;
pub const OBSERVATORY: u32 = 14;
pub const FREIGHT: u32 = 15;
pub const BREACH: u32 = 16;

/// The light over the beds in the gardens.
const GROW: [f32; 3] = [1.0, 0.22, 0.72];
/// Molten metal.
const MELT: [f32; 3] = [1.0, 0.36, 0.07];

/// A way that bends around the axis, as straight pieces that reach a little into each other.
fn curve(far: f32, wide: f32, from: f32, to: f32, parts: i32, room: u32) -> Vec<(Form, f32, u32)> {
    let each = (to - from) / parts as f32;
    let more = (0.7 / far).to_degrees() * each.signum();
    let one = |i: i32| {
        let from = from + each * i as f32;
        (Way(polar(far, from - more), polar(far, from + each + more), wide), 3.4, room)
    };
    (0..parts).map(one).collect()
}

/// Every part of the outer sectors: its form, how high it is, and its room.
pub(crate) fn open() -> Vec<(Form, f32, u32)> {
    let way = |from: [f32; 2], to: [f32; 2], room: u32| (Way(from, to, 4.0), 3.4, room);
    let low = |from: [f32; 2], to: [f32; 2], room: u32| (Way(from, to, 2.0), 1.2, room);
    let mut all = vec![
        (Arc(64.0, 98.0, 132.0, 164.0), 13.0, DOCKS),
        (Arc(62.0, 84.0, 186.0, 222.0), 7.0, GARDENS),
        (Arc(46.0, 74.0, 76.0, 104.0), 11.0, SMELTER),
        (Arc(60.0, 82.0, 232.0, 256.0), 4.8, INFIRMARY),
        (Round([78.0, 4.0], 13.0, 16), 9.0, OBSERVATORY),
        (Arc(64.0, 92.0, 28.0, 54.0), 9.0, FREIGHT),
        (Round([58.0, -62.0], 13.0, 16), 9.0, BREACH),
        (Round([74.0, -55.0], 8.0, 12), 8.9, BREACH),
        (Round([46.0, -72.0], 7.0, 10), 8.7, BREACH),
        // Out of the wheel.
        way(polar(56.6, 137.0), polar(64.4, 137.0), DOCKS),
        way(polar(56.6, 148.0), polar(64.4, 148.0), DOCKS),
        way([-56.8, 5.5], polar(66.0, 162.5), DOCKS),
        way([-57.0, -5.2], polar(64.0, 190.0), GARDENS),
        way(polar(36.6, 206.0), polar(62.5, 206.0), GARDENS),
        way(polar(36.6, 243.0), polar(60.5, 243.0), INFIRMARY),
        way(polar(53.6, 254.0), polar(60.4, 254.0), INFIRMARY),
        way(polar(36.6, 82.0), polar(46.4, 82.0), SMELTER),
        way(polar(36.6, 98.5), polar(46.4, 98.5), SMELTER),
        way(polar(61.2, 43.5), polar(64.6, 43.5), FREIGHT),
        way([53.4, 3.6], [65.7, 4.0], OBSERVATORY),
        way([43.4, -48.7], [48.8, -53.7], BREACH),
        // From sector to sector, around the outside.
        way([78.0, 16.2], [71.2, 40.4], FREIGHT),
        (Way([78.4, -8.2], [84.6, -29.0], 5.0), 3.8, OBSERVATORY),
        (Way([84.6, -25.4], [75.4, -47.8], 5.0), 3.8, OBSERVATORY),
        // Only for the small.
        low(polar(82.0, 163.7), polar(80.0, 186.3), GARDENS),
        // With a bend, so that both ends come out straight.
        low(polar(53.0, 281.3), polar(57.4, 281.3), 7),
        low(polar(57.2, 281.3), [41.6, -68.8], 7),
        low([50.2, -10.6], [70.6, -48.2], 5),
        // Not beside a hall that goes the same way, or it saves nobody a walk.
        low([68.0, 13.0], [45.7, 31.8], 9),
    ];
    all.extend(curve(48.4, 3.6, 103.6, 118.4, 2, SMELTER));
    all.extend(curve(69.0, 4.0, 53.6, 76.4, 4, FREIGHT));
    all.extend(curve(70.0, 4.0, 103.6, 132.4, 5, DOCKS));
    all.extend(curve(70.0, 4.0, 221.6, 232.4, 2, INFIRMARY));
    all
}

/// Turned as if a wall of the wheel were behind it.
fn out_at(angle: f32) -> f32 {
    let [x, z] = polar(1.0, angle);
    quarters_of(Vec3::new(x, 0.0, z))
}

/// What stands in them: the room, the model, the middle of its foot, how high that is, and its quarter turns.
pub(crate) fn things() -> Vec<(u32, &'static str, [f32; 2], f32, f32)> {
    let mut out = Vec::new();
    let mut put = |room: u32, model: &'static str, far: f32, angle: f32, y: f32, turn: f32| {
        out.push((room, model, polar(far, angle), y, out_at(angle) + turn));
    };
    // Forum: seats around the well that broke through its floor, and two trees that outlived everybody.
    for angle in [34.0, 98.0, 158.0, 222.0, 292.0] {
        put(3, "forum-seat", 5.6, angle, 0.0, 0.0);
    }
    put(3, "tree", 7.4, 66.0, 0.0, 0.3);
    put(3, "tree", 7.6, 128.0, 0.0, 1.4);
    // Laboratory: benches, glass with somebody in it, and the cell that did not hold.
    put(5, "cell", 49.6, -1.6, 0.0, 3.0);
    for (far, angle, turn) in [(50.6, 7.6, 0.06), (45.6, 5.6, 1.0), (49.8, -9.4, 0.1)] {
        put(5, "lab-bench", far, angle, 0.0, turn);
    }
    for (far, angle) in [(52.8, -11.6), (52.8, -7.4)] {
        put(5, "tube", far, angle, 0.0, 0.0);
    }
    // Cafeteria: the counter where the food came out, machines for drinks, and tables that nobody has cleared.
    put(8, "servery", 26.6, 224.0, 0.0, 3.0);
    put(8, "dispenser", 26.8, 232.4, 0.0, 3.0);
    put(8, "dispenser", 26.8, 235.2, 0.0, 3.0);
    for (far, angle, turn) in
        [(22.6, 214.0, 0.0), (22.4, 224.6, 0.06), (18.9, 211.4, 1.0), (24.4, 247.0, 0.1)]
    {
        put(8, "mess-table", far, angle, 0.0, turn);
    }
    // Docks: a ship before the great window with what came out of it, and the last one's freight.
    put(DOCKS, "shuttle", 84.0, 142.0, 0.0, 0.18);
    for (far, angle, y, turn, model) in [
        (76.0, 139.0, 0.0, 0.3, "container"),
        (74.4, 140.6, 0.0, 0.1, "tall"),
        (76.2, 139.1, 1.8, 0.7, "case"),
        (74.0, 145.4, 0.0, 0.8, "low"),
        (92.0, 134.6, 0.0, 0.0, "freight"),
        (92.0, 134.6, 2.8, 0.04, "freight"),
        (85.6, 134.8, 0.0, 0.06, "freight"),
        (67.0, 142.4, 0.0, 1.0, "shelf"),
        (94.6, 154.0, 0.0, 0.4, "container"),
        (93.0, 153.2, 0.0, 0.2, "low"),
        (88.6, 162.4, 0.0, 0.3, "tall"),
        (70.0, 134.4, 0.0, 0.5, "container"),
    ] {
        put(DOCKS, model, far, angle, y, turn);
    }
    put(DOCKS, "barrier", 69.0, 152.6, 0.0, 1.2);
    put(DOCKS, "barrier", 69.4, 145.6, 0.0, 0.8);
    // Gardens: rows of beds along the bend, with trees that nobody has cut for months.
    for (far, angle, turn) in [
        (67.0, 193.0, 1.0),
        (67.4, 199.6, 1.0),
        (67.0, 212.6, 1.04),
        (73.6, 190.6, 0.98),
        (73.0, 197.6, 1.0),
        (73.4, 211.0, 1.0),
        (79.2, 194.0, 1.0),
        (79.6, 200.6, 1.0),
        (79.0, 208.4, 1.0),
        (79.4, 215.0, 0.96),
    ] {
        put(GARDENS, "planter", far, angle, 0.0, turn);
    }
    for (far, angle) in [(70.2, 188.6), (69.4, 208.6), (77.0, 219.6), (82.0, 204.4)] {
        put(GARDENS, "tree", far, angle, 0.0, angle * 0.1);
    }
    // Smelter: two crucibles, one of them still hot, and belts towards them.
    put(SMELTER, "crucible", 67.0, 84.0, 0.0, 0.0);
    put(SMELTER, "crucible", 67.0, 97.0, 0.0, 0.5);
    for (far, angle, turn) in [(60.6, 79.4, 0.1), (59.4, 97.4, 0.95), (52.6, 97.4, 0.02)] {
        put(SMELTER, "conveyor", far, angle, 0.0, turn);
    }
    for (far, angle, turn) in [(49.0, 88.6, 0.9), (49.2, 91.4, 1.1), (71.0, 90.6, 0.3), (56.0, 102.0, 0.1)] {
        put(SMELTER, "ingots", far, angle, 0.0, turn);
    }
    put(SMELTER, "ingots", 49.1, 90.0, 1.1, 1.0);
    put(SMELTER, "pillar", 60.0, 86.6, 0.0, 0.0);
    put(SMELTER, "pillar", 54.6, 93.6, 0.0, 0.0);
    put(SMELTER, "cabinet", 72.0, 78.0, 0.0, 0.0);
    // Infirmary: beds in rows, the ring that looked into people, and what they kept in glass.
    for (far, angle, turn) in [
        (63.0, 234.4, 0.0),
        (63.0, 237.4, 0.05),
        (63.2, 247.4, -0.2),
        (79.6, 236.4, 2.0),
        (79.6, 239.0, 2.1),
        (79.4, 243.6, 1.7),
    ] {
        put(INFIRMARY, "bed", far, angle, 0.0, turn);
    }
    put(INFIRMARY, "scanner", 68.6, 246.2, 0.0, 0.7);
    for (far, angle) in [(80.0, 247.4), (80.0, 249.4), (80.0, 251.4), (70.6, 235.6), (67.0, 253.6)] {
        put(INFIRMARY, "tube", far, angle, 0.0, 0.0);
    }
    put(INFIRMARY, "counter", 71.0, 243.6, 0.0, 0.1);
    put(INFIRMARY, "cabinet", 77.6, 233.6, 0.0, 1.0);
    // Freight: a maze, two high.
    for (far, angle, y, turn) in [
        (68.0, 34.0, 0.0, 1.0),
        (72.4, 34.6, 0.0, 1.02),
        (72.4, 34.6, 2.8, 1.0),
        (84.0, 33.0, 0.0, 0.0),
        (84.0, 33.0, 2.8, 0.06),
        (88.0, 37.6, 0.0, 1.0),
        (82.4, 40.6, 0.0, 0.0),
        (69.0, 48.6, 0.0, 0.0),
        (69.0, 48.6, 2.8, 0.03),
        (75.6, 46.4, 0.0, 1.0),
        (76.2, 51.4, 0.0, 0.05),
        (88.6, 50.6, 0.0, 1.0),
        (88.6, 50.6, 2.8, 1.04),
        (87.6, 44.6, 0.0, 0.0),
    ] {
        put(FREIGHT, "freight", far, angle, y, turn);
    }
    put(FREIGHT, "container", 79.4, 46.6, 0.0, 0.3);
    put(FREIGHT, "low", 73.0, 40.6, 0.0, 0.6);
    put(FREIGHT, "case", 80.0, 35.0, 0.0, 0.2);
    // Observatory: the instrument in the middle, and seats where people watched the rings.
    let dome = |x: f32, z: f32| [78.0 + x, 4.0 + z];
    out.push((OBSERVATORY, "telescope", dome(0.0, 0.0), 0.0, 0.3));
    for (x, z, turn) in [(-3.4, -7.4, 2.2), (4.6, 6.4, 0.4)] {
        out.push((OBSERVATORY, "seats", dome(x, z), 0.0, turn));
    }
    out.push((OBSERVATORY, "cabinet", dome(-8.6, -4.0), 0.0, 3.2));
    // The Breach: ice came through the hull here, and never stopped growing.
    for (model, x, z, turn) in [
        ("container", 52.6, -56.6, 0.3),
        ("container", 54.0, -57.4, 0.8),
        ("case", 63.4, -56.0, 0.2),
        ("container", 66.6, -66.4, 0.6),
        ("container", 65.4, -68.0, 0.1),
        ("pillar", 56.0, -67.6, 0.2),
        ("pillar", 64.8, -60.4, 0.7),
        ("container", 76.6, -58.6, 0.4),
        ("case", 71.6, -51.6, 0.9),
        ("container", 48.4, -75.0, 0.5),
        ("case", 44.0, -69.6, 0.1),
    ] {
        out.push((BREACH, model, [x, z], 0.0, turn));
    }
    out
}

/// The light in them.
pub(crate) fn lights(
    out: &mut Vec<Light>,
    one: &impl Fn(u32, Fixture, [f32; 3], [f32; 3], [f32; 3], f32, f32) -> Light,
) {
    use Fixture::{Cable, Ceiling, Crack, Flood};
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
        one(room, Ceiling, [x, high - 0.25, z], [x, 0.0, z], color, bright, cone)
    };
    let warns = |room: u32, far: f32, angle: f32, high: f32, color, backup: bool| {
        let [x, z] = polar(far, angle);
        let lamp = one(room, Fixture::Beacon, [x, high, z], [x + 6.0, high - 1.2, z], color, 150.0, 30.0);
        Light { reach: 17.0, backup, ..lamp }
    };
    let hangs = |room: u32, far: f32, angle: f32, high: f32, long: f32, color, bright: f32, swing: f32| {
        let [x, z] = polar(far, angle);
        Light { swing, ..one(room, Cable(long), [x, high - 0.05, z], [x, 0.0, z], color, bright, 52.0) }
    };
    out.extend([
        // Docks: hard white on the ship, sodium at the ways in, and the glow of the planet through the great window.
        Light { own: true, ..flood(DOCKS, (72.0, 135.0, 11.5), (84.0, 142.0, 1.0), WHITE, 3400.0, 24.0) },
        Light { own: true, ..over(DOCKS, 76.0, 146.5, 13.0, WHITE, 1500.0, 19.0) },
        // Along the way that the ship came in.
        warns(DOCKS, 95.6, 143.0, 1.2, BLUE, false),
        Light { own: true, ..flood(DOCKS, (78.0, 162.8, 8.5), (79.0, 154.0, 0.0), SODIUM, 1300.0, 26.0) },
        Light { own: true, ..flood(DOCKS, (96.0, 151.0, 0.5), (86.0, 144.0, 3.0), BLUE, 700.0, 36.0) },
        over(DOCKS, 68.0, 148.0, 13.0, SODIUM, 700.0, 17.0),
        Light { flicker: 0.6, ..over(DOCKS, 90.0, 136.0, 13.0, WHITE, 620.0, 16.0) },
        warns(DOCKS, 96.6, 135.0, 6.5, SODIUM, false),
        warns(DOCKS, 65.0, 140.0, 6.5, RED, true),
        // Gardens: magenta over the beds that still have power, and moonlight from the glass above.
        Light { own: true, ..hangs(GARDENS, 73.0, 197.6, 7.0, 3.4, GROW, 230.0, 0.0) },
        hangs(GARDENS, 67.0, 193.0, 7.0, 3.4, GROW, 210.0, 0.0),
        hangs(GARDENS, 79.0, 208.4, 7.0, 3.4, GROW, 230.0, 3.0),
        Light { flicker: 0.8, ..hangs(GARDENS, 73.4, 211.0, 7.0, 3.4, GROW, 210.0, 0.0) },
        flood(GARDENS, (62.8, 216.0, 0.5), (72.0, 215.0, 4.0), TEAL, 190.0, 40.0),
        flood(GARDENS, (83.0, 190.0, 0.5), (75.0, 192.0, 3.6), BLUE, 190.0, 40.0),
        // Shafts of the ringlight through broken panes, and green from what has begun to shine by itself.
        one(GARDENS, Crack, [-75.0, 6.9, -20.0], [-73.6, 0.0, -20.8], COLD, 620.0, 13.0),
        one(GARDENS, Crack, [-66.0, 6.9, -37.0], [-64.6, 0.0, -36.2], COLD, 540.0, 13.0),
        flood(GARDENS, (72.4, 203.6, 0.3), (73.0, 206.0, 3.0), [0.20, 1.0, 0.55], 120.0, 56.0),
        flood(GARDENS, (81.6, 199.0, 0.3), (78.0, 197.0, 3.0), [0.20, 1.0, 0.55], 110.0, 56.0),
        warns(GARDENS, 62.8, 202.0, 4.6, RED, true),
        // Laboratory: green out of the cell, and a lamp that somebody left on over each bench.
        flood(5, (48.4, 7.4, 3.6), (50.6, 7.6, 0.9), WARM, 420.0, 40.0),
        flood(5, (47.8, -8.6, 3.6), (49.8, -9.4, 0.9), COLD, 380.0, 40.0),
        flood(5, (49.6, -1.6, 0.8), (47.0, -1.0, 2.6), [0.20, 1.0, 0.55], 170.0, 56.0),
        // Smelter: the melt lights everything from below.
        Light { own: true, ..flood(SMELTER, (67.0, 84.0, 6.2), (67.4, 84.5, 11.0), MELT, 900.0, 62.0) },
        Light { own: true, ..flood(SMELTER, (63.4, 84.0, 0.9), (54.0, 86.0, 1.0), MELT, 520.0, 46.0) },
        flood(SMELTER, (47.0, 78.0, 9.5), (56.0, 84.0, 0.0), SODIUM, 1100.0, 22.0),
        Light { flicker: 0.5, ..over(SMELTER, 53.0, 96.0, 11.0, SODIUM, 520.0, 18.0) },
        flood(SMELTER, (73.0, 100.0, 0.6), (67.0, 97.0, 4.0), BLUE, 260.0, 36.0),
        warns(SMELTER, 46.8, 90.0, 6.0, SODIUM, false),
        warns(SMELTER, 73.0, 90.0, 6.0, RED, true),
        // Infirmary: clean white that has begun to fail, and green from the glass.
        Light { own: true, ..over(INFIRMARY, 66.0, 237.0, 4.8, WHITE, 230.0, 38.0) },
        Light { flicker: 0.9, ..over(INFIRMARY, 77.0, 240.0, 4.8, WHITE, 230.0, 36.0) },
        over(INFIRMARY, 64.0, 249.0, 4.8, WHITE, 210.0, 34.0),
        Light { own: true, ..flood(INFIRMARY, (80.6, 249.4, 0.4), (74.0, 247.6, 2.4), TEAL, 260.0, 50.0) },
        flood(INFIRMARY, (68.6, 246.2, 3.0), (68.6, 246.4, 0.0), COLD, 120.0, 50.0),
        warns(INFIRMARY, 60.8, 239.0, 3.8, RED, true),
        // Freight: sodium high up, with black gaps between the stacks.
        Light { own: true, ..over(FREIGHT, 77.0, 39.6, 9.0, SODIUM, 640.0, 24.0) },
        flood(FREIGHT, (65.0, 52.6, 8.0), (76.0, 48.0, 0.0), SODIUM, 900.0, 20.0),
        Light { flicker: 0.7, ..over(FREIGHT, 86.0, 47.0, 9.0, WHITE, 420.0, 20.0) },
        flood(FREIGHT, (91.0, 36.0, 0.5), (84.0, 37.0, 4.0), BLUE, 240.0, 38.0),
        warns(FREIGHT, 64.8, 32.0, 5.4, SODIUM, false),
        warns(FREIGHT, 91.0, 49.0, 5.4, RED, true),
        // Observatory: almost nothing. The sky is the lamp.
        Light { own: true, ..one(OBSERVATORY, Flood, [80.6, 0.4, 6.4], [78.0, 4.6, 4.0], WARM, 130.0, 40.0) },
        one(OBSERVATORY, Flood, [70.6, 0.5, -3.0], [78.0, 3.0, 3.0], BLUE, 200.0, 36.0),
        {
            // Low over the way in, on a cable from wherever the ceiling is.
            let high = crate::map::high_at(66.8, 3.9);
            one(OBSERVATORY, Cable(high - 3.2), [66.8, high - 0.05, 3.9], [66.8, 0.0, 3.9], WARM, 90.0, 40.0)
        },
        // The Breach: cold shafts through the torn hull.
        one(BREACH, Crack, [58.0, 8.9, -58.0], [58.6, 0.0, -60.0], COLD, 760.0, 15.0),
        one(BREACH, Crack, [74.0, 8.8, -55.0], [73.4, 0.0, -54.2], COLD, 420.0, 15.0),
        one(BREACH, Flood, [66.8, 0.5, -70.0], [58.0, 3.6, -64.0], BLUE, 330.0, 40.0),
        one(BREACH, Flood, [42.0, 0.5, -74.6], [48.0, 3.0, -70.0], TEAL, 170.0, 44.0),
        // Something sparks where the hull tore.
        Light {
            flicker: 1.0,
            ..one(BREACH, Flood, [50.0, 3.4, -53.4], [55.0, 0.4, -58.0], ARC, 210.0, 46.0)
        },
        // Where the ring opens into the new ways.
        over(RING, 34.0, 98.5, 5.0, SODIUM, 170.0, 26.0),
        over(RING, 34.0, 243.0, 5.0, WHITE, 170.0, 26.0),
    ]);
}
