// Makes the surfaces of the world when the game starts: what other games download, this one works out.
// Every surface repeats after 2 metres without a seam. Height comes first, and the rest follows from it.

const PI = 3.14159265;
@group(0) @binding(0) var tints: texture_storage_2d_array<rgba8unorm, write>;
@group(0) @binding(1) var forms: texture_storage_2d_array<rgba8unorm, write>;
@group(0) @binding(2) var<uniform> job: vec4u;          // which surface, how many pixels

fn mixed(n: u32) -> u32 {
    var x = n * 747796405u + 2891336453u;
    x = ((x >> ((x >> 28u) + 4u)) ^ x) * 277803737u;
    return (x >> 22u) ^ x;
}

fn dice(cell: vec2i, seed: u32) -> vec3f {
    let a = mixed((u32(cell.x) * 1619u) ^ mixed((u32(cell.y) * 31337u) ^ seed));
    let b = mixed(a);
    let c = mixed(b);
    return vec3f(f32(a), f32(b), f32(c)) / 4294967296.0;
}

fn wrapped(cell: vec2i, every: i32) -> vec2i {
    return ((cell % every) + every) % every;
}

// Soft noise that repeats after `every` cells.
fn noise(p: vec2f, every: i32, seed: u32) -> f32 {
    let q = p * f32(every);
    let i = vec2i(floor(q));
    let f = q - floor(q);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let a = dice(wrapped(i, every), seed).x;
    let b = dice(wrapped(i + vec2i(1, 0), every), seed).x;
    let c = dice(wrapped(i + vec2i(0, 1), every), seed).x;
    let d = dice(wrapped(i + vec2i(1, 1), every), seed).x;
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn layers(p: vec2f, every: i32, count: i32, seed: u32) -> f32 {
    var sum = 0.0;
    var part = 0.5;
    var size = every;
    for (var i = 0; i < count; i++) {
        sum += noise(p, size, seed + u32(i) * 17u) * part;
        part *= 0.5;
        size *= 2;
    }
    return sum;
}

// Distance to the nearest and the second nearest of points that are strewn about, and a number for the nearest.
fn stones(p: vec2f, every: i32, seed: u32) -> vec3f {
    let q = p * f32(every);
    let i = vec2i(floor(q));
    var best = vec3f(9.0, 9.0, 0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let cell = i + vec2i(x, y);
            let r = dice(wrapped(cell, every), seed);
            let far = length(vec2f(cell) + r.xy - q);
            if (far < best.x) { best = vec3f(far, best.x, r.z); } else if (far < best.y) { best.y = far; }
        }
    }
    return best;
}

// Lines across at steps of 1 / every. 0 on the line, 1 away from it.
fn seam(x: f32, every: f32, wide: f32) -> f32 {
    let q = abs(fract(x * every - 0.5) - 0.5) / every;
    return smoothstep(wide * 0.4, wide, q);
}

// Round heads of bolts, `every` to a side, near the corners of their squares.
fn bolts(p: vec2f, every: f32, off: f32, radius: f32) -> f32 {
    let q = fract(p * every) / every;
    let near = min(abs(q - off), abs(q - (1.0 / every - off)));
    return 1.0 - smoothstep(radius * 0.7, radius, length(near));
}

struct Made { height: f32, tint: vec3f, rough: f32, bare: f32, dirt: f32 }

fn scratches(p: vec2f, seed: u32) -> f32 {
    var worst = 0.0;
    for (var i = 0u; i < 3u; i++) {
        let bent = vec2f(p.x + noise(p, 4, seed + i) * 0.02, p.y);
        let way = select(bent, bent.yx, i == 1u);
        let line = noise(vec2f(way.x * 1.0, fract(way.y)), 128, seed + 7u * i);
        let where_ = smoothstep(0.62, 0.8, noise(p, 6, seed + 31u * i));
        worst = max(worst, smoothstep(0.86, 0.96, line) * where_);
    }
    return worst;
}

fn made(p: vec2f, which: u32) -> Made {
    var m = Made(0.5, vec3f(1.0), 0.0, 0.0, 1.0);
    let cloud = layers(p, 4, 5, 3u + which * 101u);
    let fine = layers(p, 32, 4, 5u + which * 77u);
    switch which {
        case 0u: {                                          // 1: painted wall panels
            let edge = seam(p.x, 2.0, 0.006) * seam(p.y, 1.0, 0.006) * seam(p.y + 0.31, 1.0, 0.003);
            let bolt = bolts(p, 2.0, 0.03, 0.007);
            let ribs = smoothstep(0.0, 0.01, abs(fract(p.y * 1.0 + 0.55) - 0.5) - 0.42);
            let worn = smoothstep(0.75, 0.95, cloud * 0.8 + (1.0 - edge) * 0.35 + scratches(p, 9u) * 0.4);
            m.height = 0.45 + 0.35 * edge + bolt * 0.14 + ribs * 0.06 - worn * 0.02 + fine * 0.015;
            let own = dice(vec2i(floor(p * vec2f(2.0, 1.0))), 4u).x;
            m.tint = vec3f(0.88 + own * 0.14) * (0.86 + cloud * 0.25) * mix(0.55, 1.0, edge);
            m.tint = mix(m.tint, vec3f(0.62, 0.55, 0.48), worn * 0.55);
            m.rough = (cloud - 0.5) * 0.35 - worn * 0.05 + (1.0 - edge) * 0.2;
            m.bare = worn * 0.75;
            m.dirt = mix(0.45, 1.0, edge) * (0.85 + cloud * 0.25);
        }
        case 1u: {                                          // 2: floor plates with a tread
            let edge = seam(p.x, 2.0, 0.008) * seam(p.y, 2.0, 0.008);
            let q = p * 16.0;
            let flip = (i32(floor(q.x)) + i32(floor(q.y))) % 2 == 0;
            let f = fract(q) - 0.5;
            let along = select(vec2f(f.x + f.y, f.x - f.y), vec2f(f.x - f.y, f.x + f.y), flip);
            let tread = 1.0 - smoothstep(0.7, 1.0, length(along / vec2f(0.42, 0.13)));
            let worn = smoothstep(0.42, 0.72, cloud);
            m.height = 0.42 + 0.2 * edge + tread * 0.11 * edge + bolts(p, 2.0, 0.035, 0.009) * 0.1 + fine * 0.02;
            m.tint = vec3f(0.80 + cloud * 0.32) * mix(0.5, 1.0, edge) * (1.0 - fine * 0.12);
            m.rough = 0.12 - worn * 0.30 - tread * worn * 0.2 + fine * 0.12;
            m.bare = tread * worn * 0.9;
            m.dirt = mix(0.4, 1.0, edge) * (0.8 + worn * 0.2);
        }
        case 2u: {                                          // 3: concrete
            let holes = smoothstep(0.12, 0.05, stones(p, 24, 8u).x) * smoothstep(0.5, 0.65, noise(p, 7, 3u));
            let form = seam(p.y, 1.0, 0.005) * seam(p.x, 0.5, 0.005);
            m.height = 0.5 + (cloud - 0.5) * 0.10 + fine * 0.05 - holes * 0.12 - (1.0 - form) * 0.06;
            m.tint = vec3f(0.80 + cloud * 0.4) * (1.0 - holes * 0.4) * mix(0.94, 1.0, form) * (1.0 - fine * 0.1);
            m.rough = 0.1 + (fine - 0.5) * 0.2;
            m.dirt = 1.0 - holes * 0.5;
        }
        case 3u: {                                          // 4: paint over metal, chipped
            let chips = stones(p, 20, 2u);
            let worn = smoothstep(0.66, 0.70, cloud * 0.8 + (chips.y - chips.x) * 0.18 + fine * 0.12);
            let lines = scratches(p, 5u);
            m.height = 0.5 - worn * 0.03 - lines * 0.02 + fine * 0.012;
            m.tint = mix(vec3f(0.9 + cloud * 0.18), vec3f(0.6, 0.56, 0.52), max(worn, lines * 0.6));
            m.rough = (cloud - 0.5) * 0.25 + worn * 0.05;
            m.bare = max(worn, lines * 0.7);
            m.dirt = 0.9 + cloud * 0.15;
        }
        case 4u: {                                          // 5: ice
            let big = stones(p + noise(p, 5, 1u) * 0.05, 5, 4u);
            let crack = smoothstep(0.0, 0.035, big.y - big.x);
            let small = stones(p, 17, 6u);
            m.height = 0.45 + (cloud - 0.5) * 0.35 + small.x * 0.05 - (1.0 - crack) * 0.05;
            m.tint = mix(vec3f(1.12, 1.16, 1.18), vec3f(0.62, 0.82, 0.95), smoothstep(0.35, 0.7, cloud + big.z * 0.2));
            m.tint *= mix(1.15, 1.0, crack);
            m.rough = (fine - 0.5) * 0.5 + (cloud - 0.5) * 0.4;
            m.dirt = 0.85 + cloud * 0.2;
        }
        case 5u: {                                          // 6: rock
            let big = stones(p + (cloud - 0.5) * 0.12, 6, 14u);
            let ridge = abs(layers(p, 5, 5, 21u) * 2.0 - 1.0);
            m.height = 0.3 + (big.y - big.x) * 0.25 + ridge * 0.35 + fine * 0.08;
            m.tint = vec3f(0.7 + ridge * 0.35 + big.z * 0.15) * mix(vec3f(1.0), vec3f(1.05, 0.98, 0.9), cloud);
            m.rough = 0.12 + (fine - 0.5) * 0.15;
            m.dirt = 0.55 + (big.y - big.x) * 0.6 + ridge * 0.2;
        }
        case 6u: {                                          // 7: shell of a creature
            let big = stones(p, 9, 41u);
            let small = stones(p, 40, 43u);
            let edge = smoothstep(0.0, 0.14, big.y - big.x);
            m.height = 0.35 + sqrt(edge) * 0.3 - big.x * 0.12 + small.x * 0.04;
            m.tint = mix(vec3f(0.35, 0.28, 0.25), vec3f(0.85 + big.z * 0.35), edge) * (0.9 + small.x * 0.25);
            m.rough = -0.12 + (1.0 - edge) * 0.35 + (fine - 0.5) * 0.15;
            m.dirt = 0.5 + edge * 0.5;
        }
        case 7u: {                                          // 8: flesh
            let folds = abs(layers(p + (cloud - 0.5) * 0.1, 7, 4, 51u) * 2.0 - 1.0);
            let veins = smoothstep(0.07, 0.0, abs(noise(p + (fine - 0.5) * 0.03, 8, 52u) - 0.5));
            m.height = 0.35 + folds * 0.35 + veins * 0.06 + stones(p, 60, 3u).x * 0.02;
            m.tint = mix(vec3f(0.65, 0.5, 0.5), vec3f(1.1, 1.0, 0.95), folds) * mix(vec3f(1.0), vec3f(0.75, 0.45, 0.6), veins * 0.7);
            m.rough = -0.18 + (fine - 0.5) * 0.25;
            m.dirt = 0.55 + folds * 0.5;
        }
        case 8u: {                                          // 9: strong cloth
            let q = p * 180.0;
            let weave = abs(sin(q.x * PI)) * abs(cos(q.y * PI * 0.5)) * 0.5 + abs(sin(q.y * PI)) * abs(cos(q.x * PI * 0.5)) * 0.5;
            let folds = layers(p, 5, 3, 61u);
            m.height = 0.4 + folds * 0.2 + weave * 0.05;
            m.tint = vec3f(0.78 + cloud * 0.3) * (0.8 + weave * 0.3);
            m.rough = 0.15;
            m.dirt = 0.8 + folds * 0.25;
        }
        case 9u: {                                          // 10: brushed metal
            let brush = layers(vec2f(p.x * 0.125, p.y), 64, 3, 71u) * 0.6 + noise(vec2f(fract(p.x * 0.5), p.y), 128, 72u) * 0.4;
            m.height = 0.5 + (brush - 0.5) * 0.03 + (cloud - 0.5) * 0.02;
            m.tint = vec3f(0.9 + brush * 0.12) * (0.9 + cloud * 0.2);
            m.rough = (brush - 0.5) * 0.3 + (cloud - 0.5) * 0.35;
            m.bare = 0.0;
            m.dirt = 0.95;
        }
        case 10u: {                                         // 11: grating
            let bars = smoothstep(0.010, 0.016, abs(fract(p.x * 12.0 - 0.5) - 0.5) / 12.0);
            let cross_ = smoothstep(0.008, 0.012, abs(fract(p.y * 5.0 - 0.5) - 0.5) / 5.0);
            let hole = bars * cross_;
            m.height = 0.7 - hole * 0.6;
            m.tint = vec3f(mix(1.0 + fine * 0.2, 0.05, hole));
            m.rough = (cloud - 0.5) * 0.4 + hole * 0.4;
            m.bare = (1.0 - hole) * 0.6;
            m.dirt = 1.0 - hole * 0.9;
        }
        case 12u: {                                         // 13: soil
            let clods = stones(p + (fine - 0.5) * 0.03, 22, 91u);
            let pebbles = stones(p, 34, 92u);
            let pebble = smoothstep(0.42, 0.24, pebbles.x + (fine - 0.5) * 0.3) * smoothstep(0.82, 0.9, pebbles.z) * smoothstep(0.4, 0.6, cloud);
            let crumbs = stones(p, 90, 93u);
            m.height = 0.35 + (cloud - 0.5) * 0.5 + (0.5 - clods.x) * 0.16 + pebble * 0.22 + (0.5 - crumbs.x) * 0.05;
            m.tint = vec3f(0.62 + cloud * 0.5 + (0.5 - clods.x) * 0.25) * (0.88 + fine * 0.24);
            m.tint = mix(m.tint, vec3f(0.92, 0.93, 0.95) * (0.3 + pebbles.y * 0.8), pebble * 0.6);
            m.rough = 0.1 - pebble * 0.25;
            m.dirt = 0.5 + (0.5 - clods.x) * 0.5 + cloud * 0.3 + pebble * 0.25;
        }
        case 13u: {                                         // 14: sand
            let bent = p + vec2f(noise(p, 3, 101u), noise(p, 3, 102u)) * 0.22;
            let wave = 0.5 + 0.5 * sin((bent.y * 9.0 + bent.x * 2.0) * 2.0 * PI);
            let small = 0.5 + 0.5 * sin((bent.y * 31.0 - bent.x * 5.0) * 2.0 * PI);
            let grains = stones(p, 128, 103u);
            m.height = 0.4 + pow(max(wave, 0.0), 1.6) * 0.16 + small * 0.03 * cloud + (cloud - 0.5) * 0.2 - grains.x * 0.03;
            m.tint = vec3f(0.86 + wave * 0.12 + (cloud - 0.5) * 0.2) * (0.93 + grains.z * 0.14);
            m.rough = 0.08 + (fine - 0.5) * 0.1;
            m.dirt = 0.72 + wave * 0.28;
        }
        case 14u: {                                         // 15: snow
            let soft = layers(p, 3, 4, 111u);
            let grains = stones(p, 110, 112u);
            m.height = 0.4 + (soft - 0.5) * 0.55 + (fine - 0.5) * 0.05;
            m.tint = vec3f(0.94 + (soft - 0.5) * 0.12 + grains.z * 0.05) * mix(vec3f(0.96, 0.98, 1.02), vec3f(1.0), soft);
            m.rough = -0.1 + grains.z * 0.25 - 0.1;
            m.dirt = 0.85 + (soft - 0.5) * 0.4;
        }
        case 15u: {                                         // 16: short grass and moss
            let tufts = stones(p + (fine - 0.5) * 0.04, 26, 121u);
            let blades = layers(vec2f(p.x + noise(p, 9, 122u) * 0.05, p.y * 0.5), 64, 3, 123u);
            let across = layers(vec2f(p.x * 0.5, p.y + noise(p, 9, 124u) * 0.05), 64, 3, 125u);
            let blade = max(blades, across);
            let bare = smoothstep(0.62, 0.72, cloud);
            m.height = 0.35 + (0.5 - tufts.x) * 0.30 + (blade - 0.5) * 0.35 + (cloud - 0.5) * 0.2 - bare * 0.1;
            m.tint = mix(vec3f(0.55, 0.62, 0.42), vec3f(1.25, 1.18, 0.85), smoothstep(0.35, 0.75, blade)) * (0.75 + tufts.z * 0.45);
            m.tint = mix(m.tint, vec3f(1.05, 0.82, 0.6) * (0.7 + fine * 0.5), bare * 0.7);
            m.rough = 0.05 + (blade - 0.5) * 0.3;
            m.dirt = 0.35 + blade * 0.7 + (0.5 - tufts.x) * 0.35;
        }
        case 16u: {                                         // 17: bark
            // Longer than wide, and still without a seam.
            let bent = p.x + (noise(p, 6, 131u) - 0.5) * 0.10;
            let ridges = abs(layers(vec2f(bent * 4.0, p.y), 5, 4, 132u) * 2.0 - 1.0);
            let plates = stones(vec2f(bent * 3.0, p.y), 6, 134u);
            let gap = smoothstep(0.0, 0.2, plates.y - plates.x);
            m.height = 0.2 + ridges * 0.35 + gap * 0.35 + fine * 0.08;
            m.tint = vec3f(0.55 + gap * 0.35 + ridges * 0.25) * (0.85 + cloud * 0.3);
            m.rough = 0.1;
            m.dirt = 0.35 + gap * 0.45 + ridges * 0.25;
        }
        case 17u: {                                         // 19: bricks
            // Eight rows in a metre, and every second one is moved by half a brick.
            let row = floor(p.y * 16.0);
            let along = p.x * 8.0 + select(0.0, 0.5, i32(row) % 2 == 1) + (noise(p, 9, 141u) - 0.5) * 0.05;
            let own = dice(vec2i(wrapped(vec2i(i32(floor(along)), 0), 8).x, i32(row)), 142u);
            let f = vec2f(fract(along), fract(p.y * 16.0));
            let gap = min(min(f.x, 1.0 - f.x) * 0.25, min(f.y, 1.0 - f.y) * 0.125) + (fine - 0.5) * 0.006;
            let brick = smoothstep(0.004, 0.011, gap);
            let pits = smoothstep(0.2, 0.05, stones(p, 60, 143u).x) * smoothstep(0.45, 0.6, cloud);
            m.height = 0.2 + brick * (0.55 + own.y * 0.12) - pits * 0.1 * brick + fine * 0.08;
            m.tint = mix(vec3f(1.05, 1.15, 1.2) * (0.8 + fine * 0.3), vec3f(0.7 + own.x * 0.45) * mix(vec3f(1.0), vec3f(0.85, 0.75, 0.8), own.z), brick);
            m.tint *= (0.85 + cloud * 0.3) * (1.0 - pits * 0.3);
            m.rough = 0.12 + (fine - 0.5) * 0.2;
            m.dirt = 0.32 + brick * 0.68 - pits * 0.25;
        }
        case 18u: {                                         // 20: paving stones
            let stone = stones(p + (cloud - 0.5) * 0.02, 13, 151u);
            let gap = stone.y - stone.x;
            let top = smoothstep(0.02, 0.32, gap);
            m.height = 0.15 + sqrt(top) * 0.6 + stone.z * 0.1 + fine * 0.1;
            m.tint = vec3f(0.65 + stone.z * 0.5) * (0.85 + cloud * 0.3) * mix(0.5, 1.0, top) * (0.92 + fine * 0.16);
            m.rough = 0.05 - top * 0.15 + (fine - 0.5) * 0.2;
            m.dirt = 0.25 + sqrt(top) * 0.75;
        }
        case 19u: {                                         // 21: boards
            let board = floor(p.x * 14.0);
            let own = dice(vec2i(i32(board), 3), 161u);
            let f = fract(p.x * 14.0);
            let end = seam(p.y + own.x, 1.0, 0.004);
            let gap = smoothstep(0.02, 0.06, min(f, 1.0 - f)) * end;
            let bent = vec2f(p.x + (noise(p, 5, 162u) - 0.5) * 0.03, fract(p.y * 0.125 + own.y));
            let grain_ = layers(bent, 64, 3, 163u);
            let rings = 0.5 + 0.5 * sin((f * 3.0 + noise(vec2f(bent.x, p.y), 6, 164u) * 5.0 + own.z * 9.0) * PI);
            m.height = 0.25 + gap * 0.55 + (grain_ - 0.5) * 0.18 + own.y * 0.05;
            m.tint = vec3f(0.72 + own.x * 0.35) * (0.72 + rings * 0.22 + grain_ * 0.35) * mix(0.35, 1.0, gap);
            m.rough = 0.05 + (grain_ - 0.5) * 0.35;
            m.dirt = 0.3 + gap * 0.7;
        }
        default: {                                          // 12: rubber and plastic
            let grains = stones(p, 90, 81u);
            m.height = 0.5 + grains.x * 0.04 + (cloud - 0.5) * 0.04;
            m.tint = vec3f(0.9 + cloud * 0.2);
            m.rough = (cloud - 0.5) * 0.2;
            m.dirt = 0.95;
        }
    }
    return m;
}

// How deep one unit of height is, as a part of the 2 metres.
const DEEP = 0.018;

// Height, roughness and bare metal of the surface that is being made. The recipes run once for each pixel, and
// the slopes come from here: working out four neighbours too takes a browser four seconds to compile.
@group(0) @binding(4) var<storage, read_write> made_: array<vec4f>;

@compute @workgroup_size(8, 8)
fn make(@builtin(global_invocation_id) id: vec3u) {
    let m = made((vec2f(id.xy) + 0.5) / f32(job.y), job.x);
    textureStore(tints, id.xy, job.x, vec4f(m.tint * 0.5, m.dirt * 0.5));
    made_[id.y * job.y + id.x] = vec4f(m.height, m.rough, m.bare, 0.0);
}

fn height_at(x: u32, y: u32) -> f32 {
    return made_[(y % job.y) * job.y + x % job.y].x;
}

@compute @workgroup_size(8, 8)
fn bend(@builtin(global_invocation_id) id: vec3u) {
    let last = job.y - 1u;
    let dx = height_at(id.x + 1u, id.y) - height_at(id.x + last, id.y);
    let dy = height_at(id.x, id.y + 1u) - height_at(id.x, id.y + last);
    let slope = clamp(vec2f(dx, dy) * DEEP * f32(job.y) / 2.0, vec2f(-1.0), vec2f(1.0));
    let m = made_[id.y * job.y + id.x];
    textureStore(forms, id.xy, job.x, vec4f(slope * 0.5 + 0.5, m.y / 1.2 + 0.5, m.z * 0.5 + 0.5));
}

@group(0) @binding(3) var above: texture_2d_array<f32>;

// Each smaller size is the mean of four.
@compute @workgroup_size(8, 8)
fn halve(@builtin(global_invocation_id) id: vec3u) {
    if (any(id.xy >= textureDimensions(tints))) { return; }
    var sum = vec4f(0.0);
    for (var i = 0u; i < 4u; i++) {
        sum += textureLoad(above, id.xy * 2u + vec2u(i & 1u, i >> 1u), job.x, 0);
    }
    textureStore(tints, id.xy, job.x, sum * 0.25);
}
