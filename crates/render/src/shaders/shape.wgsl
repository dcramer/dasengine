// Where every point of every shape goes: rounded boxes, and models with bones.

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<storage, read> items: array<Item>;
@group(0) @binding(2) var<storage, read> bones: array<mat3x4f>;
@group(0) @binding(3) var<storage, read> maps: array<mat4x4f>;

struct Point {
    @invariant @builtin(position) screen: vec4f,
    @location(0) at: vec3f,
    @location(1) facing: vec3f,
    @location(2) inside: vec3f,
    @location(3) inside_facing: vec3f,
    @location(4) color: vec3f,
    @location(5) @interpolate(flat) stuff: vec4f,   // roughness, metal, glow, material
    @location(6) @interpolate(flat) lines: f32,
    @location(7) steady: vec3f,
    @location(8) before: vec3f,
    @location(9) @interpolate(flat) kinds: vec4u,   // ground: its surfaces, and how much there is of each. A skin: the tint of its body
    @location(10) mix: vec4f,
    @location(11) @interpolate(flat) highlight: vec3f,
}

// Follow the shape's normal so that bumps in the material do not break up the rim.
fn highlighted(light: vec3f, p: Point, n: vec3f) -> vec3f {
    if (any(p.highlight > vec3f(0.0))) {
        let grazing = 1.0 - clamp(dot(n, -normalize(p.at)), 0.0, 1.0);
        return light + p.highlight * (0.006 + 1.35 * pow(grazing, 5.4));
    }
    return light;
}

// Two levels of one model share many flat sides. Where both are just as deep, painting could not tell which of them has a
// pixel, so the one that leaves is a hair nearer.
fn hair_nearer(fades: f32) -> f32 {
    return select(1.0, 1.000002, fades < 0.0);
}

struct BoxPoint {
    @location(0) facing: vec3f,
    @location(1) corner: vec3f,
    @location(6) which: vec2u,     // the item, and for shadows the map
}

struct ModelPoint {
    @location(0) at: vec3f,
    @location(1) facing: vec3f,
    @location(2) color: vec4f,
    @location(3) stuff: vec4f,     // roughness, metal, glow, material
    @location(4) bones: vec4u,
    @location(5) weights: vec4f,
    @location(6) which: vec2u,
    @location(10) uv: vec2f,       // where in its skin, as a part of UV_REACH
}

// Skins of imported models are the materials from here on, but for GROUND. A point can be this many skins from the corner.
const SKIN = 64;
// Materials in layers are those from here to SKIN.
const LAYERED = 22;
const UV_REACH = 4.0;

fn linear(color: vec3f) -> vec3f {
    return pow(color, vec3f(2.2));
}

fn stretched(item: Item, facing: vec3f, corner: vec3f) -> vec3f {
    let half = item.size.xyz * 0.5;
    let round = min(item.at.w, min(half.x, min(half.y, half.z)));
    return corner * (half - round) + facing * round;
}

fn finished(item: Item, inside: vec3f, facing: vec3f, moved: vec3f, moved_facing: vec3f, moved_before: vec3f, color: vec3f, stuff: vec4f) -> Point {
    var out: Point;
    let at = item.at.xyz + turned(item.turn, moved);
    out.screen = view.to_screen * vec4f(at, 1.0);
    out.at = at;
    out.facing = turned(item.turn, moved_facing);
    out.inside = inside;
    out.inside_facing = facing;
    out.color = color;
    out.stuff = stuff;
    out.lines = item.extra.y;
    out.highlight = item.highlight.rgb;
    out.steady = (view.to_screen_steady * vec4f(at, 1.0)).xyw;
    let before = item.before.xyz + turned(item.turn_before, moved_before);
    out.before = (view.to_screen_before * vec4f(before, 1.0)).xyw;
    out.kinds = vec4u(0u);
    out.mix = vec4f(0.0);
    return out;
}

@vertex
fn box_point(p: BoxPoint) -> Point {
    let item = items[p.which.x];
    let inside = stretched(item, p.facing, p.corner);
    let stuff = vec4f(item.size.w, item.color.w, item.extra.x, item.extra.z);
    return finished(item, inside + item.size.xyz * 0.5, p.facing, inside, p.facing, inside, linear(item.color.rgb), stuff);
}

// Where a point is in its skin, 1 if there is another skin for holes and glow, and how soft it is. Less than 0 is the
// material whose pattern lies on it from close by.
fn skin_place(uv: vec2f, more: f32, material: f32) -> vec4f {
    let number = more * 255.0;
    let follows = ((number > 252.5 && number < 254.5) || (number > 250.5 && number < 251.5)) && material >= f32(SKIN);
    // From 160 on it is the same on a fine picture, which a part of a number says. See `extra::CLOSE_ON_FINE`.
    let close = select(select(0.0, 159.75 - number, number > 159.5 && number < 200.0), 120.0 - number, number > 119.5 && number < 159.5);
    return vec4f(uv * UV_REACH, select(0.0, 1.0, follows), select(close, number / 100.0, number < 100.5));
}

// The tint of a body, for a point of a skin. Some of them keep their own colour, see `extra::KEEPS`, and so does the skin of
// people, up to `extra::SOFTEST`: a red coat does not make a red face.
fn skin_tint(tint: vec3f, more: f32) -> vec3f {
    let number = more * 255.0;
    let lives = number > 0.5 && number < 100.5;
    return select(tint, vec3f(1.0), lives || (number > 250.5 && number < 252.5));
}

fn bent(first: f32, p: ModelPoint) -> mat3x4f {
    if (first < 0.0) { return mat3x4f(1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0); }
    let b = u32(first);
    var m = bones[b + p.bones.x] * p.weights.x;
    if (p.weights.y > 0.0) { m += bones[b + p.bones.y] * p.weights.y; }
    if (p.weights.z > 0.0) { m += bones[b + p.bones.z] * p.weights.z; }
    if (p.weights.w > 0.0) { m += bones[b + p.bones.w] * p.weights.w; }
    return m;
}

@vertex
fn model_point(p: ModelPoint) -> Point {
    let item = items[p.which.x];
    if (p.stuff.w > 0.999) {
        // Ground. Its tint says where its middle is, so that surfaces go on from one piece to the next.
        let stuff = vec4f(p.stuff.xy, p.stuff.z * 8.0, GROUND);
        var out = finished(item, p.at + item.color.xyz, p.facing, p.at, p.facing, p.at, linear(p.color.rgb), stuff);
        out.kinds = p.bones;
        out.mix = p.weights;
        return out;
    }
    let now = bent(item.extra.w, p);
    let before = bent(item.before.w, p);
    let moved = vec4f(p.at, 1.0) * now * item.size.xyz;
    let facing = vec4f(p.facing, 0.0) * now;
    // A tint of white leaves the model's own colours. Its glow is scaled, so that lights can go out.
    let own = metal_and_material(p.stuff);
    let stuff = vec4f(p.stuff.x, own.x, p.stuff.z * 8.0 * item.extra.x, own.y);
    var out = finished(item, p.at * item.size.xyz, p.facing, moved, facing, vec4f(p.at, 1.0) * before * item.size.xyz, linear(p.color.rgb * item.color.rgb), stuff);
    let fades = item.extra.z;
    out.kinds.w = bitcast<u32>(fades);
    out.screen.z *= hair_nearer(fades);
    if (stuff.w >= f32(SKIN)) {
        out.mix = skin_place(p.uv, p.color.a, stuff.w);
        let tint = skin_tint(item.color.rgb, p.color.a);
        out.color = linear(p.color.rgb * tint);
        out.kinds = bitcast<vec4u>(vec4f(linear(tint), fades));
    } else if (stuff.w >= f32(LAYERED)) { out.mix.x = p.uv.x * UV_REACH; }
    return out;
}

@vertex
fn box_in_shadow(p: BoxPoint) -> @builtin(position) vec4f {
    let item = items[p.which.x];
    return maps[p.which.y] * vec4f(item.at.xyz + turned(item.turn, stretched(item, p.facing, p.corner)), 1.0);
}

@vertex
fn model_in_shadow(p: ModelPoint) -> @builtin(position) vec4f { return model_on_map(p); }

fn model_on_map(p: ModelPoint) -> vec4f {
    let item = items[p.which.x];
    let moved = vec4f(p.at, 1.0) * bent(item.extra.w, p) * item.size.xyz;
    return maps[p.which.y] * vec4f(item.at.xyz + turned(item.turn, moved), 1.0);
}

// ---- many copies of one model that stand still in their place ----

struct CopyPoint {
    @location(0) at: vec3f,
    @location(1) facing: vec3f,
    @location(2) color: vec4f,
    @location(3) stuff: vec4f,
    @location(4) bones: vec4u,
    @location(5) weights: vec4f,   // how much it bends in the wind, when, how high it stands (in 2 m), and if it is grass
    @location(6) place: vec4f,     // where it stands in its list, and how large it is
    @location(7) turn: vec4f,
    @location(8) tint: vec4f,      // w: how much the wind moves it
    @location(9) which: u32,       // the item of its list, and for shadows the map
    @location(10) uv: vec2f,
}

// How far the wind moves a point. Gusts run over the land, and every leaf trembles in its own time.
fn blown(at: vec3f, bends: f32, own: f32, seconds: f32) -> vec3f {
    let speed = length(view.wind.xyz);
    if (bends <= 0.0 || speed < 0.01) { return vec3f(0.0); }
    let way = view.wind.xyz / speed;
    let across = normalize(cross(way, vec3f(0.31, 0.83, 0.47)));
    let gust = sin(seconds * 0.7 + dot(at, vec3f(0.11, 0.09, 0.13))) * 0.5 + sin(seconds * 1.9 + dot(at, vec3f(0.37, 0.29, 0.31))) * 0.25;
    let tremble = seconds * (4.0 + own * 3.0) + own * 40.0;
    let strength = min(speed * 0.045, 0.8) * bends;
    return (way * (0.55 + gust) + across * sin(tremble) * 0.16 + cross(way, across) * cos(tremble * 0.83) * 0.12) * strength;
}

struct Stands { inside: vec3f, at: vec3f, before: vec3f }

fn standing(p: CopyPoint, item: Item) -> Stands {
    var inside = p.at * p.place.w;
    let q = normalize(p.turn);
    if (p.weights.w > 0.5) {
        // Grass sinks into the ground before it ends.
        let far = length(item.at.xyz + turned(item.turn, p.place.xyz + turned(q, inside)));
        let left = 1.0 - smoothstep(0.7, 1.0, far / max(f32(p.bones.x), 1.0));
        inside -= p.facing * (p.weights.z * 2.0 * p.place.w * (1.0 - left));
    }
    let local = p.place.xyz + turned(q, inside);
    let bends = p.weights.x * p.tint.w * p.place.w;
    let at = item.at.xyz + turned(item.turn, local) + blown(local, bends, p.weights.y, view.numbers.y);
    let before = item.before.xyz + turned(item.turn_before, local) + blown(local, bends, p.weights.y, view.wind.w);
    return Stands(inside, at, before);
}

@vertex
fn copy_point(p: CopyPoint) -> Point {
    let item = items[p.which & 0xFFFFFFu];
    let stands = standing(p, item);
    var out: Point;
    out.screen = view.to_screen * vec4f(stands.at, 1.0);
    out.at = stands.at;
    out.facing = turned(item.turn, turned(normalize(p.turn), p.facing));
    out.inside = stands.inside;
    out.inside_facing = p.facing;
    out.color = linear(p.color.rgb * p.tint.rgb);
    let own = metal_and_material(p.stuff);
    out.stuff = vec4f(p.stuff.x, own.x, p.stuff.z * 8.0, own.y);
    out.lines = 0.0;
    out.steady = (view.to_screen_steady * vec4f(stands.at, 1.0)).xyw;
    out.before = (view.to_screen_before * vec4f(stands.before, 1.0)).xyw;
    out.kinds = vec4u(0u);
    // For the eye there is no map. See `faded` in copies.rs.
    let part = f32((p.which >> 24u) & 127u) / 127.0;
    let fades = select(part, -part, (p.which >> 31u) == 1u);
    out.kinds.w = bitcast<u32>(fades);
    out.screen.z *= hair_nearer(fades);
    out.mix = vec4f(vec2f(p.bones.yz) / 255.0, p.weights.y, f32(p.bones.w));
    if (out.stuff.w >= f32(SKIN)) {
        out.mix = skin_place(p.uv, p.color.a, out.stuff.w);
        let tint = skin_tint(p.tint.rgb, p.color.a);
        out.color = linear(p.color.rgb * tint);
        out.kinds = bitcast<vec4u>(vec4f(linear(tint), fades));
    } else if (out.stuff.w >= f32(LAYERED)) { out.mix = vec4f(p.uv.x * UV_REACH, 0.0, 0.0, 0.0); }
    return out;
}

struct CopyShadow { @builtin(position) screen: vec4f, @location(0) twig: vec4f }

fn copy_on_map(p: CopyPoint) -> vec4f {
    return maps[p.which >> 24u] * vec4f(standing(p, items[p.which & 0xFFFFFFu]).at, 1.0);
}

@vertex
fn copy_in_shadow(p: CopyPoint) -> CopyShadow {
    return CopyShadow(copy_on_map(p), vec4f(vec2f(p.bones.yz) / 255.0, p.weights.y, f32(p.bones.w)));
}

// Broad leaves grow in all directions along a twig. Each cell of a grid has one, which may reach into the next.
fn leaf_on_twig(twig: vec4f, many: f32) -> f32 {
    let size = many + 1.0;
    let on = vec2f((twig.x - 0.5) * 0.86, twig.y) * size + vec2f(twig.z * 37.0, 0.0);
    let corner = floor(on - 0.5);
    var found = -1.0;
    for (var i = 0; i < 4; i++) {
        let cell = corner + vec2f(f32(i & 1), f32(i >> 1));
        let own = fract(sin(vec3f(dot(cell, vec2f(127.1, 311.7)), dot(cell, vec2f(269.5, 183.3)), dot(cell, vec2f(419.2, 371.9))) + twig.z * 9.0) * 43758.5453);
        let middle = cell + 0.25 + own.xy * 0.5;
        // Where that is on the twig, from its foot and from its middle line.
        let foot = middle.y / size;
        let aside = (middle.x - twig.z * 37.0) / size * 2.3;
        // Few leaves at the edges, so that no two twigs have the same outline.
        let edge = abs(aside) / (0.30 + 0.72 * sin(clamp(pow(max(foot, 0.0), 0.8), 0.0, 1.0) * 2.8));
        if (foot < 0.04 || foot > 0.97 || edge > 0.75 + own.z * 0.35) { continue; }
        // It points outwards and ahead.
        let way = normalize(vec2f(aside * 1.6 + (own.z - 0.5) * 1.1, 0.75 + own.x * 0.5));
        let off = on - middle;
        let along = dot(off, way) / 0.62;
        let across = abs(off.x * way.y - off.y * way.x) / 0.30;
        let part = along * 0.5 + 0.5;
        if (part <= 0.0 || part >= 1.0) { continue; }
        if (across < pow(4.0 * part * (1.0 - part), 0.8) * (1.15 - 0.5 * part)) { found = max(found, 1.0 + own.z * 40.0); }
    }
    if (found < 0.0 && abs(twig.x - 0.5) < 0.014 && twig.y < 0.85) { return 0.0; }
    return found;
}

// Four corners carry a whole twig with leaves on both sides, or for far trees a whole crown. Says which leaf of it a
// point is on, or less than 0 if one can see through there. `twig` is where on it, a number of its own, and what it is:
// 0 is solid, 1 to 63 is that many leaves, from 64 on needles, from 128 on a pine and from 192 on a round crown.
fn leaf_of(twig: vec4f) -> f32 {
    if (twig.w < 1.0) { return 0.0; }
    let many = twig.w % 64.0;
    let kind = floor(twig.w / 64.0);
    let x = abs(twig.x * 2.0 - 1.0);
    if (kind > 2.5) {
        let p = twig.xy * 2.0 - 1.0;
        let turned_xy = mat2x2f(0.8, 0.6, -0.6, 0.8) * twig.xy;
        let around = atan2(p.y, p.x);
        let edge = 1.0 - 0.10 * sin(around * 3.0 + twig.z * 40.0) - 0.07 * sin(around * 7.0 - twig.z * 60.0);
        let cell = floor(turned_xy * many);
        let own = fract(sin(vec2f(dot(cell, vec2f(127.1, 311.7)), dot(cell, vec2f(269.5, 183.3))) + twig.z * 9.0) * 43758.5453);
        let off = length(fract(turned_xy * many) - 0.3 - own * 0.4);
        let far = length(p) / edge;
        return select(-1.0, own.x * 9.0 + 1.0, far < 1.0 && off < mix(0.85, 0.42, far * far));
    }
    if (kind < 0.5) { return leaf_on_twig(twig, many); }
    if (x < 0.035 && twig.y < 0.93) { return 0.0; }
    let shift = twig.z + select(0.0, 0.5, twig.x < 0.5);
    let rise = select(select(0.32, 0.24, kind > 0.5), -0.07, kind > 1.5);
    let along = (twig.y * (1.0 + 0.45 / many) - x * rise) * many + shift;
    let which = floor(along);
    let foot = clamp((which + 0.5 - shift) / many, 0.0, 1.0);
    var long = 0.0;
    if (kind > 1.5) { long = (1.02 - foot) * (0.82 + 0.18 * sin(which * 2.4)); } else { long = 0.97 - 0.42 * foot; }
    let part = x / max(long, 0.05);
    if (part >= 1.0) { return -1.0; }
    var half = 0.23 * (1.0 - part * 0.6);
    if (kind > 1.5) { half = 0.40 * (1.0 - part * 0.55); }
    return select(-1.0, which + shift * 7.0 + 1.0, abs(fract(along) - 0.5) < half);
}

@fragment
fn twig_in_shadow(p: CopyShadow) {
    if (leaf_of(p.twig) < 0.0) { discard; }
}

// Fills one shadow map with "nothing here", because a pass can only clear all of them.
@vertex
fn wipe(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 1.0, 1.0);
}

// Colours and forms of surfaces, made when the game starts. See materials.wgsl.
@group(1) @binding(0) var tints: texture_2d_array<f32>;     // all colours, and after them all forms
@group(1) @binding(2) var again: sampler;
@group(1) @binding(3) var skins: texture_2d_array<f32>;     // a: roughness up to a half, and the same for metal above it
@group(1) @binding(4) var slopes: texture_2d_array<f32>;
@group(1) @binding(5) var<uniform> skins_ready: array<vec4f, 4028>;  // of each its layer and the finest size to show, and the same for its holes and glow. A layer below 0 is a small one

@group(1) @binding(7) var small_skins: texture_2d_array<f32>;  // the same as skins, but only from SMALL on
@group(1) @binding(8) var small_slopes: texture_2d_array<f32>;

// The form of a surface: its slope, how rough and how high it is.
fn form_at(uv: vec2f, layer: i32, dx: vec2f, dy: vec2f) -> vec4f {
    return textureSampleGrad(tints, again, uv, layer + i32(textureNumLayers(tints)) / 2, dx, dy);
}

// The widest size of a skin, and the first one that is always there.
const SKIN_WIDE = 1024.0;
const SMALL = 3.0;

fn small_layer(layer: f32) -> i32 { return i32(-0.5 - layer); }

fn skin_color(layer: f32, uv: vec2f, ux: vec2f, uy: vec2f) -> vec4f {
    if (layer < 0.0) { return textureSampleGrad(small_skins, again, uv, small_layer(layer), ux, uy); }
    return textureSampleGrad(skins, again, uv, i32(layer), ux, uy);
}

fn skin_color_at(layer: f32, uv: vec2f, size: f32) -> vec4f {
    if (layer < 0.0) { return textureSampleLevel(small_skins, again, uv, small_layer(layer), max(size - SMALL, 0.0)); }
    return textureSampleLevel(skins, again, uv, i32(layer), size);
}

// What age and weather do to a pattern. Written by write_layers in renderer.rs.
struct Layered {
    much: vec4f,        // pattern, worn, dirt, top
    under: vec4f,       // colour and roughness of what shows where it is worn
    dirt: vec4f,
    top: vec4f,         // w: its pattern
    more: vec4f,        // coat, sheen, soft, how many metres deep
    rest: vec4f,        // metal under it, roughness of the top
}
@group(1) @binding(6) var<uniform> layered: array<Layered, 42>;

// Where a pattern lies in the stack. A leaf has none.
fn layer_of(pattern: i32) -> i32 { return select(pattern - 1, pattern - 2, pattern > LEAF); }

// Metres before a surface repeats.
const REPEATS = 2.0;

struct Surface { tint: vec3f, n: vec3f, roughness: f32, metal: f32, dirt: f32, covered: f32 }

// Seen from three sides and blended, so that every shape gets a surface without anyone unrolling it.
// Which layer has clouds of light and dark in it, and which wear off to bare metal.
const CLOUDS = 2;
const PAINTED = 1;
const CHIPPED = 4;

const GROUND = 255.0;
const LEAF = 18;
const GRASS = 16u;
// The larger sizes of a surface: every 12.8 metres and every 81. Each is turned, or its rows would line up with those of the
// others and a hillside would look like wallpaper. Whole numbers over 256 have no seam between pieces.
const FURTHER = vec2f(24.0, 32.0) / 256.0;
const WIDEST = vec2f(6.0, 2.0) / 256.0;

struct Sides { tint: vec4f, form: vec4f, tilt: vec3f }

fn swung(p: vec2f, by: vec2f) -> vec2f { return vec2f(p.x * by.x - p.y * by.y, p.x * by.y + p.y * by.x); }

// `by` is how large the surface is and how it is turned: 1, 0 is as it was made.
fn from_sides(q: vec3f, dx: vec3f, dy: vec3f, share: vec3f, layer: i32, by: vec2f) -> Sides {
    // Slopes in the picture turn back with it.
    let back = normalize(vec2f(by.x, -by.y));
    var out = Sides(vec4f(0.0), vec4f(0.0), vec3f(0.0));
    if (share.x > 0.0) {
        out.tint += textureSampleGrad(tints, again, swung(q.zy, by), layer, swung(dx.zy, by), swung(dy.zy, by)) * share.x;
        let f = form_at(swung(q.zy, by), layer, swung(dx.zy, by), swung(dy.zy, by));
        out.form += f * share.x;
        let lean = swung(f.xy - 0.5, back);
        out.tilt += vec3f(0.0, lean.y, lean.x) * share.x;
    }
    if (share.y > 0.0) {
        out.tint += textureSampleGrad(tints, again, swung(q.xz, by), layer, swung(dx.xz, by), swung(dy.xz, by)) * share.y;
        let f = form_at(swung(q.xz, by), layer, swung(dx.xz, by), swung(dy.xz, by));
        out.form += f * share.y;
        let lean = swung(f.xy - 0.5, back);
        out.tilt += vec3f(lean.x, 0.0, lean.y) * share.y;
    }
    if (share.z > 0.0) {
        out.tint += textureSampleGrad(tints, again, swung(q.xy, by), layer, swung(dx.xy, by), swung(dy.xy, by)) * share.z;
        let f = form_at(swung(q.xy, by), layer, swung(dx.xy, by), swung(dy.xy, by));
        out.form += f * share.z;
        let lean = swung(f.xy - 0.5, back);
        out.tilt += vec3f(lean.x, lean.y, 0.0) * share.z;
    }
    return out;
}

// Up to four surfaces, each seen at three sizes. What stands higher shows first where they meet, so that sand lies
// between stones and not over them like fog. Everything here repeats after GROUND_REPEATS metres, as pieces do.
fn ground_surface(p: Point, n: vec3f, q: vec3f, dx: vec3f, dy: vec3f) -> Surface {
    let axis = normalize(p.inside_facing);
    var share = max(pow(abs(axis), vec3f(5.0)) - 0.02, vec3f(0.0));
    share /= share.x + share.y + share.z;
    var out = Surface(vec3f(1.0), n, p.stuff.x, p.stuff.y, 1.0, 0.0);
    // Two metres in a single pixel are only their mean.
    let small = max(length(dx), length(dy));
    let near = 1.0 - smoothstep(0.12, 0.35, small);
    // From where many of them are in view at once, a size gives way to the next before anybody can count them.
    let wide = 1.0 - smoothstep(0.02, 0.12, small * length(FURTHER));
    let widest = 1.0 - smoothstep(0.05, 0.3, small * length(WIDEST));
    if (widest <= 0.0) { return out; }
    var close_by: array<Sides, 4>;
    var further: array<Sides, 4>;
    var land: array<Sides, 4>;
    var high = vec4f(0.0);
    for (var i = 0; i < 4; i++) {
        if (p.mix[i] < 0.01) { continue; }
        let layer = layer_of(i32(p.kinds[i]));
        land[i] = from_sides(q, dx, dy, share, layer, WIDEST);
        high[i] = p.mix[i] + land[i].tint.a * 0.25;
        if (wide > 0.0) {
            further[i] = from_sides(q, dx, dy, share, layer, FURTHER);
            high[i] += (further[i].tint.a - 0.35) * 0.35 * wide;
        }
        if (near > 0.0) {
            close_by[i] = from_sides(q, dx, dy, share, layer, vec2f(1.0, 0.0));
            high[i] += (close_by[i].tint.a - 0.35) * 0.6 * near * min(p.mix[i] * 4.0, 1.0);
        }
    }
    let least = max(max(high.x, high.y), max(high.z, high.w)) - 0.18;
    var parts = max(high - least, vec4f(0.0)) * step(vec4f(0.01), p.mix);
    parts /= max(parts.x + parts.y + parts.z + parts.w, 1e-4);
    var tint = vec3f(0.0);
    var tilt = vec3f(0.0);
    var rough = 0.0;
    var open = 0.0;
    for (var i = 0; i < 4; i++) {
        if (parts[i] <= 0.0) { continue; }
        let far_tint = mix(vec4f(0.45), further[i].tint, wide);
        var one = mix(vec3f(1.0), far_tint.rgb * 2.0, 0.65) * mix(vec3f(1.0), land[i].tint.rgb * 2.0, 0.6 * widest);
        var bend = further[i].tilt * 0.9 * wide + land[i].tilt * 0.9 * widest;
        var own = (further[i].form.z - 0.5) * 0.5 * wide;
        var hollow = mix(1.0, min(far_tint.a * 2.0, 1.0), 0.4);
        if (near > 0.0) {
            one *= mix(vec3f(1.0), close_by[i].tint.rgb * 2.0, near);
            bend += close_by[i].tilt * near;
            own += (close_by[i].form.z - 0.5) * near;
            hollow *= mix(1.0, min(close_by[i].tint.a * 2.0, 1.0), near);
        }
        // Hardly any light gets down between blades. Further out they are not drawn, and the ground has the colour of their tips.
        let under = f32(p.kinds[i] == GRASS) * (1.0 - smoothstep(view.horizon.w * 0.5, view.horizon.w + 0.01, length(p.at)));
        one *= 1.0 - 0.68 * under;
        hollow *= 1.0 - 0.60 * under;
        tint += one * parts[i];
        tilt += bend * parts[i];
        rough += own * parts[i];
        open += hollow * parts[i];
    }
    out.tint = tint;
    out.dirt = open;
    out.roughness = clamp(p.stuff.x + rough * 1.2, 0.05, 1.0);
    let turn_axis = cross(axis, n);
    let c = dot(axis, n);
    var world = tilt * 2.0;
    world = world * c + cross(turn_axis, world) + turn_axis * dot(turn_axis, world) / max(1.0 + c, 1e-3);
    out.n = normalize(n - (world - n * dot(world, n)));
    return out;
}

// A number from 0 to 1 for each corner of a grid of cubes.
fn grit_at(c: vec3i) -> f32 {
    var h = u32(c.x) * 0x8da6b343u + u32(c.y) * 0xd8163841u + u32(c.z) * 0xcb1ab31fu;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    return f32((h ^ (h >> 13u)) & 0xffffu) / 65535.0;
}

// Smooth lumps between these, from -0.5 to 0.5, and in xyz which way they rise.
fn grit(p: vec3f) -> vec4f {
    let i = vec3i(floor(p));
    let f = p - floor(p);
    let u = f * f * (3.0 - 2.0 * f);
    let du = 6.0 * f * (1.0 - f);
    let a = grit_at(i);
    let b = grit_at(i + vec3i(1, 0, 0));
    let c = grit_at(i + vec3i(0, 1, 0));
    let d = grit_at(i + vec3i(1, 1, 0));
    let e = grit_at(i + vec3i(0, 0, 1));
    let g = grit_at(i + vec3i(1, 0, 1));
    let h = grit_at(i + vec3i(0, 1, 1));
    let k = grit_at(i + vec3i(1, 1, 1));
    let low = mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
    let high = mix(mix(e, g, u.x), mix(h, k, u.x), u.y);
    let x = mix(mix(b - a, d - c, u.y), mix(g - e, k - h, u.y), u.z) * du.x;
    let y = mix(mix(c - a, d - b, u.x), mix(h - e, k - g, u.x), u.z) * du.y;
    return vec4f(x, y, (high - low) * du.z, mix(low, high, u.z) - 0.5);
}

// Where the eye is so near that a skin's pixels get large, it goes on in finer grain: stains, pits and dust on paint and cloth,
// and fine scratches on bare metal. What is large has large pixels, so it starts with spots of a few centimetres. Every imported model has it. `reach` is how many of the skin's pixels lie in one of the screen's.
fn finer(skin: Surface, p: Point, n: vec3f, reach: f32, pixel: f32) -> Surface {
    var out = skin;
    let texel = pixel / max(reach, 1e-5);
    if (reach > 1.4) { return out; }
    var lean = vec3f(0.0);
    var tone = 0.0;
    for (var k = 0; k < 5; k++) {
        let size = array(0.036, 0.0135, 0.0048, 0.0019, 0.0008)[k];
        // What is as large as a hand is stains and rubbed spots more than it is dents.
        let dents = array(0.30, 0.55, 1.0, 1.0, 1.0)[k];
        // Not where the skin shows this by itself, and not where a pixel of the screen is as large.
        let much = smoothstep(size * 0.9, size * 0.3, pixel) * smoothstep(size * 0.12, size * 0.55, texel);
        if (much <= 0.0) { continue; }
        // Metal was ground and wiped along one way.
        let stretch = mix(vec3f(1.0), vec3f(1.0, 0.13, 1.0), skin.metal * f32(k > 2));
        let one = grit(p.inside / size * stretch + f32(k) * 17.3);
        lean += one.xyz * stretch * (much * dents);
        tone += one.w * much;
    }
    let axis = normalize(p.inside_facing);
    let flat_ = lean - axis * dot(lean, axis);
    let deep = mix(0.065, 0.035, skin.metal);
    out.n = normalize(skin.n - turned_from(axis, n, flat_) * deep);
    // Dust lies in the pits.
    out.tint *= clamp(1.0 + tone * mix(0.26, 0.14, skin.metal), 0.6, 1.4);
    out.roughness = clamp(skin.roughness * (1.0 - tone * 0.42), 0.05, 1.0);
    return out;
}

// An imported model has a picture for every point of its surface. Which way that picture lies on it follows from how both
// change across the screen, after Mikkelsen, "Bump mapping unparametrized surfaces on the GPU", 2010.
fn skin_surface(p: Point, n: vec3f, ux: vec2f, uy: vec2f, ax: vec3f, ay: vec3f) -> Surface {
    let ready = skins_ready[i32(p.stuff.w + 0.5) - SKIN];
    let finest = ready.y;
    let uv = p.mix.xy;
    if (finest > 8.5) { return Surface(vec3f(0.35), n, 0.8, 0.0, 1.0, 0.0); }
    var reach = mat2x2f(ux, uy);
    // Finer than what is there would show nothing.
    if (finest > 0.0) { reach = no_finer(ux, uy, exp2(finest) * 1.02 / SKIN_WIDE); }
    let color = skin_color(ready.x, uv, reach[0], reach[1]);
    var lean: vec2f;
    if (ready.x < 0.0) {
        lean = textureSampleGrad(small_slopes, again, uv, small_layer(ready.x), reach[0], reach[1]).xy;
    } else {
        lean = textureSampleGrad(slopes, again, uv, i32(ready.x), reach[0], reach[1]).xy;
    }
    let is_metal = color.a > 0.5;
    let rough = select(color.a, color.a - 128.0 / 255.0, is_metal) * 255.0 / 127.0;
    var out = Surface(color.rgb, n, clamp(p.stuff.x * rough, 0.05, 1.0), select(0.0, p.stuff.y, is_metal), 1.0, 0.0);
    // The colour of a team is on paint and cloth. Bare metal stays metal.
    if (is_metal) { out.tint /= max(bitcast<vec4f>(p.kinds).rgb, vec3f(0.004)); }
    // Along the picture's width, and down its height.
    let side = select(-1.0, 1.0, dot(cross(ax, ay), n) > 0.0);
    let across_y = cross(ay, n) * side;
    let across_x = cross(n, ax) * side;
    let t = across_y * ux.x + across_x * uy.x;
    let b = across_y * ux.y + across_x * uy.y;
    let long = max(dot(t, t), dot(b, b));
    if (long > 0.0) {
        let s = lean * 2.0 - 254.0 / 255.0;
        let high = sqrt(max(1.0 - dot(s, s), 0.02));
        out.n = normalize((t * s.x - b * s.y) * inverseSqrt(long) + n * high);
    }
    return out;
}

fn surface(p: Point, n: vec3f) -> Surface {
    // Slopes on the screen have to be asked for before anything branches.
    let q = p.inside / REPEATS;
    let dx = dpdx(q);
    let dy = dpdy(q);
    let ux = dpdx(p.mix.xy);
    let uy = dpdy(p.mix.xy);
    let ax = dpdx(p.at);
    let ay = dpdy(p.at);
    if (p.stuff.w == GROUND) { return ground_surface(p, n, q, dx, dy); }
    let layer = i32(p.stuff.w + 0.5);
    var skin = Surface(vec3f(1.0), n, 1.0, 0.0, 1.0, 0.0);
    let on_skin = layer >= SKIN;
    // How much of the pattern a skin needs on top of it: none, where its own picture has a point for every one on the screen.
    var soft = 1.0;
    if (on_skin) {
        skin = skin_surface(p, n, ux, uy, ax, ay);
        if (p.mix.w > -0.5) {
            let wide = SKIN_WIDE;
            skin = finer(skin, p, n, max(length(ux), length(uy)) * wide, max(length(ax), length(ay)));
        }
        // Where one pixel is as large as the pattern's stones, it would show nothing.
        if (fract(0.1 - p.mix.w) > 0.2) {
            // Sizes that were left out, or have not arrived, are no points.
            let points = SKIN_WIDE / exp2(skins_ready[layer - SKIN].y);
            soft = 1.0 - smoothstep(0.4, 1.0, max(length(ux), length(uy)) * points);
        }
        if (p.mix.w > -0.5 || max(length(dx), length(dy)) > 0.12 || soft <= 0.0) { return skin; }
    }
    let axis = normalize(p.inside_facing);
    var share = pow(abs(axis), vec3f(6.0));
    share /= share.x + share.y + share.z;
    // The pattern is asked for in one place only: a browser compiles every call by itself, and takes seconds for it.
    var number = select(layer, i32(0.5 - p.mix.w), on_skin);
    var place = q;
    var what: Layered;
    if (layer >= LAYERED && !on_skin) {
        what = layered[layer - LAYERED];
        number = i32(what.much.x);
        // Moved, or two sides that meet would show the same part of the pattern, as in a mirror.
        place = sunk(p, n, q + vec3f(0.0, 0.0, 0.37), dx, dy, share, layer_of(number), what.more.w);
    }
    let base = patterned(p, n, place, dx, dy, share, number);
    if (on_skin) { return up_close(skin, base, n, p.stuff.x, soft); }
    if (layer < LAYERED) { return base; }
    return with_layers(p, n, base, place, dx, dy, share, what);
}

// A pattern on top of what a skin shows. It has no colour of its own to add, only what is lighter and darker in it.
fn up_close(skin: Surface, pattern: Surface, n: vec3f, rough: f32, soft: f32) -> Surface {
    var out = skin;
    // On a skin it has to be stronger than alone, because the skin's own large forms draw the eye.
    let bright = dot(pattern.tint, vec3f(0.30, 0.59, 0.11));
    out.tint *= clamp(1.0 + (bright - 1.0) * 1.7 * soft, 0.25, 1.9);
    out.n = normalize(skin.n + (pattern.n - n) * 2.2 * soft);
    out.roughness = clamp(skin.roughness + (pattern.roughness - rough) * 0.6 * soft, 0.05, 1.0);
    out.dirt = mix(skin.dirt, min(skin.dirt, pattern.dirt), soft);
    return out;
}

fn turned_from(from_: vec3f, to: vec3f, v: vec3f) -> vec3f {
    let axis = cross(from_, to);
    let c = dot(from_, to);
    return v * c + cross(axis, v) + axis * dot(axis, v) / max(1.0 + c, 1e-3);
}

// Follows the eye into the pattern, so that near bricks hide their joints. What is dark in a pattern is deep.
fn sunk(p: Point, n: vec3f, q: vec3f, dx: vec3f, dy: vec3f, share: vec3f, layer: i32, deep: f32) -> vec3f {
    let small = max(length(dx), length(dy));
    // Further away it is less than a pixel.
    let left = 1.0 - smoothstep(0.002, 0.006, small);
    if (deep <= 0.0 || layer < 0 || left <= 0.0) { return q; }
    let axis = normalize(p.inside_facing);
    let way = turned_from(n, axis, normalize(p.at));
    let down = max(-dot(way, axis), 0.12);
    // Along the surface, in units of the pattern, for the whole depth.
    let slide = (way + axis * dot(way, axis)) / down * (deep * left / REPEATS);
    let steps = 14.0;
    var last = 0.0;
    var gone = 0.0;
    for (var i = 1.0; i <= steps; i += 1.0) {
        let here = 1.0 - height_from_sides(q + slide * (i / steps), dx, dy, share, layer);
        if (here < i / steps) {
            // Between the last step and this one, where the two lines cross.
            let before = last - (i - 1.0) / steps;
            let after = i / steps - here;
            gone = (i - 1.0 + before / max(before + after, 1e-4)) / steps;
            break;
        }
        last = here;
        gone = i / steps;
    }
    return q + slide * gone;
}

fn height_from_sides(q: vec3f, dx: vec3f, dy: vec3f, share: vec3f, layer: i32) -> f32 {
    var side = q.xy;
    var x = dx.xy;
    var y = dy.xy;
    if (share.x > 0.5) { side = q.zy; x = dx.zy; y = dy.zy; } else if (share.y > 0.5) { side = q.xz; x = dx.xz; y = dy.xz; }
    return min(textureSampleGrad(tints, again, side, layer, x, y).a * 2.0, 1.0);
}

// Clouds of light and dark at two sizes, from 0 to 1, for patches that do not repeat with the pattern.
fn patches(q: vec3f, dx: vec3f, dy: vec3f, share: vec3f, size: f32) -> f32 {
    let side = select(select(q.xy, q.xz, share.y > 0.5), q.zy, share.x > 0.5);
    let x = select(select(dx.xy, dx.xz, share.y > 0.5), dx.zy, share.x > 0.5);
    let y = select(select(dy.xy, dy.xz, share.y > 0.5), dy.zy, share.x > 0.5);
    let a = mat2x2f(0.8, 0.6, -0.6, 0.8) * size;
    let b = mat2x2f(-0.28, 0.96, -0.96, -0.28) * (size * 3.7);
    let wide = textureSampleGrad(tints, again, a * side, CLOUDS, a * x, a * y).r;
    let fine = textureSampleGrad(tints, again, b * side, CLOUDS, b * x, b * y).r;
    return clamp((wide * 0.6 + fine * 0.4) * 5.0 - 2.0, 0.0, 1.0);
}

fn with_layers(p: Point, n: vec3f, base: Surface, q: vec3f, dx: vec3f, dy: vec3f, share: vec3f, what: Layered) -> Surface {
    var out = base;
    let edge = clamp(p.mix.x, -1.0, 1.0);
    let patch_ = patches(q, dx, dy, share, 0.9);
    // What a point is multiplied with later. The layers have their own colour.
    let own = max(p.color, vec3f(0.004));
    if (what.much.y > 0.0) {
        let limit = 1.2 - what.much.y;
        let bare = smoothstep(limit, limit + 0.12, max(edge, 0.0) * 1.1 + (patch_ - 0.5) * 0.9);
        out.tint = mix(out.tint, what.under.rgb * (0.75 + patch_ * 0.5) / own, bare);
        out.roughness = mix(out.roughness, what.under.w, bare);
        out.metal = mix(out.metal, what.rest.x, bare);
        out.covered = bare;
    }
    if (what.much.z > 0.0) {
        let low = max(-edge, 0.0) * 1.3 + (1.0 - base.dirt) * 0.9 + smoothstep(0.55, 1.0, patch_) * 0.35;
        let dirty = clamp(low * what.much.z * 1.3, 0.0, 0.95);
        out.tint = mix(out.tint, what.dirt.rgb * (0.8 + patch_ * 0.4) / own, dirty);
        out.roughness = mix(out.roughness, what.dirt.w, dirty);
        out.metal *= 1.0 - dirty;
        out.covered = max(out.covered, dirty);
    }
    if (what.much.w > 0.0) {
        let up = dot(n, view.sky_up.xyz) + (patch_ - 0.5) * 0.5 - max(edge, 0.0) * 0.15 + max(-edge, 0.0) * 0.3 + (base.dirt - 0.7) * 0.25;
        let limit = 1.1 - what.much.w;
        let lies = smoothstep(limit, limit + 0.12, up);
        if (lies > 0.0) {
            // It lies on what faces up, so it is seen from above.
            let side = select(select(q.xy, q.xz, share.y > 0.5), q.zy, share.x > 0.5);
            let x = select(select(dx.xy, dx.xz, share.y > 0.5), dx.zy, share.x > 0.5);
            let y = select(select(dy.xy, dy.xz, share.y > 0.5), dy.zy, share.x > 0.5);
            let over = textureSampleGrad(tints, again, side, layer_of(i32(what.top.w)), x, y);
            let form = form_at(side, layer_of(i32(what.top.w)), x, y);
            let across = normalize(cross(n, view.sky_up.xyz + vec3f(0.013, 0.0, 0.017)));
            let bent = normalize(n - (across * (form.x - 0.5) + cross(n, across) * (form.y - 0.5)) * 1.4);
            out.tint = mix(out.tint, what.top.rgb * over.rgb * 2.0 / own, lies);
            out.roughness = mix(out.roughness, clamp(what.rest.y + (form.z - 0.5) * 1.2, 0.05, 1.0), lies);
            out.metal *= 1.0 - lies;
            // It fills what is under it.
            out.n = normalize(mix(out.n, bent, lies));
            out.dirt = mix(out.dirt, min(over.a * 2.0, 1.0), lies);
            out.covered = max(out.covered, lies);
        }
    }
    return out;
}

fn patterned(p: Point, n: vec3f, q: vec3f, dx: vec3f, dy: vec3f, share: vec3f, number: i32) -> Surface {
    var out = Surface(vec3f(1.0), n, p.stuff.x, p.stuff.y, 1.0, 0.0);
    if (number == 0 || number == LEAF) { return out; }
    let layer = layer_of(number) + 1;
    var tint = vec4f(0.0);
    var form = vec4f(0.0);
    var tilt = vec3f(0.0);
    if (share.x > 0.02) {
        tint += textureSampleGrad(tints, again, q.zy, layer - 1, dx.zy, dy.zy) * share.x;
        let f = form_at(q.zy, layer - 1, dx.zy, dy.zy);
        form += f * share.x;
        tilt += vec3f(0.0, f.y - 0.5, f.x - 0.5) * share.x;
    }
    if (share.y > 0.02) {
        tint += textureSampleGrad(tints, again, q.xz, layer - 1, dx.xz, dy.xz) * share.y;
        let f = form_at(q.xz, layer - 1, dx.xz, dy.xz);
        form += f * share.y;
        tilt += vec3f(f.x - 0.5, 0.0, f.y - 0.5) * share.y;
    }
    if (share.z > 0.02) {
        tint += textureSampleGrad(tints, again, q.xy, layer - 1, dx.xy, dy.xy) * share.z;
        let f = form_at(q.xy, layer - 1, dx.xy, dy.xy);
        form += f * share.z;
        tilt += vec3f(f.x - 0.5, f.y - 0.5, 0.0) * share.z;
    }
    out.tint = tint.rgb * 2.0;
    // The tilt is along the shape's own axes. Turn it the way the surface was turned.
    let a = normalize(p.inside_facing);
    let turn_axis = cross(a, n);
    let c = dot(a, n);
    var world = tilt * 2.0;
    world = world * c + cross(turn_axis, world) + turn_axis * dot(turn_axis, world) / max(1.0 + c, 1e-3);
    out.n = normalize(n - (world - n * dot(world, n)));
    out.roughness = clamp(p.stuff.x + (form.z - 0.5) * 1.2, 0.05, 1.0);
    // Where paint is worn off, metal shows.
    out.metal = mix(p.stuff.y, 1.0, clamp((form.w - 0.5) * 2.0, 0.0, 1.0));
    out.dirt = min(tint.a * 2.0, 1.0);

    // Surfaces repeat every few metres. Age does not: it comes in patches of another size, which hides that.
    let far_side = select(select(q.xy, q.xz, share.y > 0.5), q.zy, share.x > 0.5) + p.inside_facing.xz * 3.1;
    let step_x = select(select(dx.xy, dx.xz, share.y > 0.5), dx.zy, share.x > 0.5);
    let step_y = select(select(dy.xy, dy.xz, share.y > 0.5), dy.zy, share.x > 0.5);
    let turn = mat2x2f(0.139, 0.086, -0.086, 0.139);
    let wide = textureSampleGrad(tints, again, turn * far_side, CLOUDS, turn * step_x, turn * step_y).r * 5.0 - 2.0;
    let close_turn = mat2x2f(0.53, -0.37, 0.37, 0.53);
    let close_up = textureSampleGrad(tints, again, close_turn * far_side, CLOUDS, close_turn * step_x, close_turn * step_y).r * 5.0 - 2.0;
    let age = wide * 0.62 + close_up * 0.38;
    out.tint *= 0.80 + age * 0.40;
    if (number == PAINTED || number == CHIPPED) {
        let limit = select(0.60, 0.555, number == CHIPPED);
        let bare = smoothstep(limit, limit + 0.03, age + (tint.a - 0.45) * -0.12);
        let rim = smoothstep(limit - 0.05, limit, age) * (1.0 - bare);
        out.tint = mix(out.tint * (1.0 - rim * 0.35), vec3f(0.60, 0.50, 0.42) * (0.7 + close_up * 0.5), bare * 0.85);
        out.roughness = clamp(out.roughness + bare * 0.12, 0.05, 1.0);
        out.metal = max(out.metal, bare * 0.55);
    }
    return out;
}

struct First { @location(0) facing: vec4f, @location(1) moved: vec2f }

// First only depth, direction and movement. Later passes need them, and paint nothing that ends up hidden.
@fragment
fn first(p: Point) -> First {
    let n = surface(p, normalize(p.facing)).n;
    let now = p.steady.xy / p.steady.z;
    let before = p.before.xy / p.before.z;
    return First(vec4f(n, 1.0), (now - before) * vec2f(0.5, -0.5));
}

// The skin after a point's own says where it has holes and what glows: a is less than a half in a hole. Points without one
// have 0 in mix.z.
fn more_of(where_: vec3f, material: f32, ux: vec2f, uy: vec2f) -> vec4f {
    if (where_.z < 0.5) { return vec4f(0.0, 0.0, 0.0, 1.0); }
    let ready = skins_ready[i32(material + 0.5) - SKIN];
    let finest = ready.w;
    if (finest <= 0.0) { return skin_color(ready.z, where_.xy, ux, uy); }
    if (finest > 8.5) { return vec4f(0.0, 0.0, 0.0, 1.0); }
    let wide = SKIN_WIDE;
    let level = max(0.5 * log2(max(max(dot(ux, ux), dot(uy, uy)) * wide * wide, 1e-8)), finest);
    return skin_color_at(ready.z, where_.xy, level);
}

// Whether another mesh is there at this pixel, while one takes the place of the other. Both use the same grain, so together
// they leave no hole, and the smoothing of edges over time blends them.
fn makes_room(p: Point) -> bool {
    let part = bitcast<f32>(p.kinds.w);
    if (part == 0.0 || p.stuff.w == GROUND) { return false; }
    let even = grain(p.screen.xy, view.numbers.z);
    return select((even < -part), (even >= part), part > 0.0);
}

@fragment
fn first_cut(p: Point) -> First {
    let cover = more_of(p.mix.xyz, p.stuff.w, dpdx(p.mix.xy), dpdy(p.mix.xy)).a;
    let n = surface(p, normalize(p.facing)).n;
    if (cover < 0.5 || makes_room(p)) { discard; }
    let now = p.steady.xy / p.steady.z;
    let before = p.before.xy / p.before.z;
    return First(vec4f(n, 1.0), (now - before) * vec2f(0.5, -0.5));
}

struct CutShadow { @builtin(position) screen: vec4f, @location(0) where_: vec3f, @location(1) @interpolate(flat) material: f32 }

@vertex
fn cut_in_shadow(p: ModelPoint) -> CutShadow {
    let material = metal_and_material(p.stuff).y;
    return CutShadow(model_on_map(p), skin_place(p.uv, p.color.a, material).xyz, material);
}

@vertex
fn cut_copy_in_shadow(p: CopyPoint) -> CutShadow {
    let material = metal_and_material(p.stuff).y;
    return CutShadow(copy_on_map(p), skin_place(p.uv, p.color.a, material).xyz, material);
}

@fragment
fn holes_in_shadow(p: CutShadow) {
    if (more_of(p.where_, p.material, dpdx(p.where_.xy), dpdy(p.where_.xy)).a < 0.5) { discard; }
}

@fragment
fn first_twig(p: Point) -> First {
    if (leaf_of(p.mix) < 0.0 || makes_room(p)) { discard; }
    let n = normalize(p.facing);
    let now = p.steady.xy / p.steady.z;
    let before = p.before.xy / p.before.z;
    return First(vec4f(surface(p, n).n, 1.0), (now - before) * vec2f(0.5, -0.5));
}
