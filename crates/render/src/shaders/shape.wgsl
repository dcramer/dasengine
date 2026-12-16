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
    @location(9) @interpolate(flat) kinds: vec4u,   // only for ground: its surfaces, and how much there is of each
    @location(10) mix: vec4f,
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

// Skins of imported models are the materials from here to GROUND. A point can be this many skins from the corner.
const SKIN = 64;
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

// Where a point is in its skin, and 1 if there is another skin for holes and glow.
fn skin_place(uv: vec2f, more: f32, material: f32) -> vec4f {
    return vec4f(uv * UV_REACH, select(0.0, 1.0, more < 0.998 && material >= f32(SKIN)), 0.0);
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
    let stuff = vec4f(p.stuff.x, p.stuff.y, p.stuff.z * 8.0 * item.extra.x, round(p.stuff.w * 255.0));
    var out = finished(item, p.at * item.size.xyz, p.facing, moved, facing, vec4f(p.at, 1.0) * before * item.size.xyz, linear(p.color.rgb * item.color.rgb), stuff);
    if (stuff.w >= f32(SKIN)) { out.mix = skin_place(p.uv, p.color.a, stuff.w); }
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
    let item = items[p.which & 0xFFFFFFFu];
    let stands = standing(p, item);
    var out: Point;
    out.screen = view.to_screen * vec4f(stands.at, 1.0);
    out.at = stands.at;
    out.facing = turned(item.turn, turned(normalize(p.turn), p.facing));
    out.inside = stands.inside;
    out.inside_facing = p.facing;
    out.color = linear(p.color.rgb * p.tint.rgb);
    out.stuff = vec4f(p.stuff.xy, p.stuff.z * 8.0, round(p.stuff.w * 255.0));
    out.lines = 0.0;
    out.steady = (view.to_screen_steady * vec4f(stands.at, 1.0)).xyw;
    out.before = (view.to_screen_before * vec4f(stands.before, 1.0)).xyw;
    out.kinds = vec4u(0u);
    out.mix = vec4f(vec2f(p.bones.yz) / 255.0, p.weights.y, f32(p.bones.w));
    if (out.stuff.w >= f32(SKIN)) { out.mix = skin_place(p.uv, p.color.a, out.stuff.w); }
    return out;
}

struct CopyShadow { @builtin(position) screen: vec4f, @location(0) twig: vec4f }

fn copy_on_map(p: CopyPoint) -> vec4f {
    return maps[p.which >> 28u] * vec4f(standing(p, items[p.which & 0xFFFFFFFu]).at, 1.0);
}

@vertex
fn copy_in_shadow(p: CopyPoint) -> CopyShadow {
    return CopyShadow(copy_on_map(p), vec4f(vec2f(p.bones.yz) / 255.0, p.weights.y, f32(p.bones.w)));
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
    if (x < 0.035 && twig.y < 0.93) { return 0.0; }
    let shift = twig.z + select(0.0, 0.5, twig.x < 0.5);
    let rise = select(select(0.32, 0.24, kind > 0.5), -0.07, kind > 1.5);
    let along = (twig.y * (1.0 + 0.45 / many) - x * rise) * many + shift;
    let which = floor(along);
    let foot = clamp((which + 0.5 - shift) / many, 0.0, 1.0);
    var long = 0.30 + 0.68 * sin(pow(foot, 0.75) * 2.9);
    if (kind > 1.5) { long = (1.02 - foot) * (0.82 + 0.18 * sin(which * 2.4)); } else if (kind > 0.5) { long = 0.97 - 0.42 * foot; }
    let part = x / max(long, 0.05);
    if (part >= 1.0) { return -1.0; }
    var half = 0.52 * pow(4.0 * part * (1.0 - part) + 0.02, 0.62);
    if (kind > 1.5) { half = 0.40 * (1.0 - part * 0.55); } else if (kind > 0.5) { half = 0.23 * (1.0 - part * 0.6); }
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
@group(1) @binding(0) var tints: texture_2d_array<f32>;
@group(1) @binding(1) var forms: texture_2d_array<f32>;
@group(1) @binding(2) var again: sampler;
@group(1) @binding(3) var skins: texture_2d_array<f32>;     // a: roughness up to a half, and the same for metal above it
@group(1) @binding(4) var slopes: texture_2d_array<f32>;
@group(1) @binding(5) var<uniform> skins_ready: array<vec4f, 40>;   // the finest size of each that has arrived

// Metres before a surface repeats.
const REPEATS = 2.0;

struct Surface { tint: vec3f, n: vec3f, roughness: f32, metal: f32, dirt: f32 }

// Seen from three sides and blended, so that every shape gets a surface without anyone unrolling it.
// Which layer has clouds of light and dark in it, and which wear off to bare metal.
const CLOUDS = 2;
const PAINTED = 1;
const CHIPPED = 4;

const GROUND = 255.0;
const LEAF = 18;
const FURTHER = 5.0 / 32.0;

struct Sides { tint: vec4f, form: vec4f, tilt: vec3f }

fn from_sides(q: vec3f, dx: vec3f, dy: vec3f, share: vec3f, layer: i32) -> Sides {
    var out = Sides(vec4f(0.0), vec4f(0.0), vec3f(0.0));
    if (share.x > 0.0) {
        out.tint += textureSampleGrad(tints, again, q.zy, layer, dx.zy, dy.zy) * share.x;
        let f = textureSampleGrad(forms, again, q.zy, layer, dx.zy, dy.zy);
        out.form += f * share.x;
        out.tilt += vec3f(0.0, f.y - 0.5, f.x - 0.5) * share.x;
    }
    if (share.y > 0.0) {
        out.tint += textureSampleGrad(tints, again, q.xz, layer, dx.xz, dy.xz) * share.y;
        let f = textureSampleGrad(forms, again, q.xz, layer, dx.xz, dy.xz);
        out.form += f * share.y;
        out.tilt += vec3f(f.x - 0.5, 0.0, f.y - 0.5) * share.y;
    }
    if (share.z > 0.0) {
        out.tint += textureSampleGrad(tints, again, q.xy, layer, dx.xy, dy.xy) * share.z;
        let f = textureSampleGrad(forms, again, q.xy, layer, dx.xy, dy.xy);
        out.form += f * share.z;
        out.tilt += vec3f(f.x - 0.5, f.y - 0.5, 0.0) * share.z;
    }
    return out;
}

// Up to four surfaces, each seen at two sizes. What stands higher shows first where they meet, so that sand lies
// between stones and not over them like fog. Everything here repeats after 64 metres at the most, as pieces do.
fn ground_surface(p: Point, n: vec3f, q: vec3f, dx: vec3f, dy: vec3f) -> Surface {
    let axis = normalize(p.inside_facing);
    var share = max(pow(abs(axis), vec3f(5.0)) - 0.02, vec3f(0.0));
    share /= share.x + share.y + share.z;
    var out = Surface(vec3f(1.0), n, p.stuff.x, p.stuff.y, 1.0);
    // Two metres in a single pixel are only their mean.
    let small = max(length(dx), length(dy));
    let near = 1.0 - smoothstep(0.12, 0.35, small);
    let wide = 1.0 - smoothstep(0.12, 0.35, small * FURTHER);
    if (wide <= 0.0) { return out; }
    var close_by: array<Sides, 4>;
    var further: array<Sides, 4>;
    var high = vec4f(0.0);
    for (var i = 0; i < 4; i++) {
        if (p.mix[i] < 0.01) { continue; }
        let layer = i32(p.kinds[i]) - 1;
        // A whole number over 32 has no seam between pieces.
        further[i] = from_sides(q * FURTHER, dx * FURTHER, dy * FURTHER, share, layer);
        high[i] = p.mix[i] + further[i].tint.a * 0.35;
        if (near > 0.0) {
            close_by[i] = from_sides(q, dx, dy, share, layer);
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
        var one = mix(vec3f(1.0), far_tint.rgb * 2.0, 0.65);
        var bend = further[i].tilt * 0.9 * wide;
        var own = (further[i].form.z - 0.5) * 0.5 * wide;
        var hollow = mix(1.0, min(far_tint.a * 2.0, 1.0), 0.4);
        if (near > 0.0) {
            one *= mix(vec3f(1.0), close_by[i].tint.rgb * 2.0, near);
            bend += close_by[i].tilt * near;
            own += (close_by[i].form.z - 0.5) * near;
            hollow *= mix(1.0, min(close_by[i].tint.a * 2.0, 1.0), near);
        }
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

// An imported model has a picture for every point of its surface. Which way that picture lies on it follows from how both
// change across the screen, after Mikkelsen, "Bump mapping unparametrized surfaces on the GPU", 2010.
fn skin_surface(p: Point, n: vec3f, ux: vec2f, uy: vec2f, ax: vec3f, ay: vec3f) -> Surface {
    let layer = i32(p.stuff.w + 0.5) - SKIN;
    let finest = skins_ready[layer / 4][layer % 4];
    let uv = p.mix.xy;
    var color: vec4f;
    var lean: vec2f;
    if (finest <= 0.0) {
        color = textureSampleGrad(skins, again, uv, layer, ux, uy);
        lean = textureSampleGrad(slopes, again, uv, layer, ux, uy).xy;
    } else if (finest > 8.5) {
        return Surface(vec3f(0.35), n, 0.8, 0.0, 1.0);
    } else {
        let wide = f32(textureDimensions(skins).x);
        let level = max(0.5 * log2(max(max(dot(ux, ux), dot(uy, uy)) * wide * wide, 1e-8)), finest);
        color = textureSampleLevel(skins, again, uv, layer, level);
        lean = textureSampleLevel(slopes, again, uv, layer, level).xy;
    }
    let is_metal = color.a > 0.5;
    let rough = select(color.a, color.a - 128.0 / 255.0, is_metal) * 255.0 / 127.0;
    var out = Surface(color.rgb, n, clamp(p.stuff.x * rough, 0.05, 1.0), select(0.0, p.stuff.y, is_metal), 1.0);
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
    if (p.stuff.w > 254.0) { return ground_surface(p, n, q, dx, dy); }
    let layer = i32(p.stuff.w + 0.5);
    if (layer >= SKIN) { return skin_surface(p, n, ux, uy, ax, ay); }
    var out = Surface(vec3f(1.0), n, p.stuff.x, p.stuff.y, 1.0);
    if (layer == 0 || layer == LEAF) { return out; }
    let axis = normalize(p.inside_facing);
    var share = pow(abs(axis), vec3f(6.0));
    share /= share.x + share.y + share.z;
    var tint = vec4f(0.0);
    var form = vec4f(0.0);
    var tilt = vec3f(0.0);
    if (share.x > 0.02) {
        tint += textureSampleGrad(tints, again, q.zy, layer - 1, dx.zy, dy.zy) * share.x;
        let f = textureSampleGrad(forms, again, q.zy, layer - 1, dx.zy, dy.zy);
        form += f * share.x;
        tilt += vec3f(0.0, f.y - 0.5, f.x - 0.5) * share.x;
    }
    if (share.y > 0.02) {
        tint += textureSampleGrad(tints, again, q.xz, layer - 1, dx.xz, dy.xz) * share.y;
        let f = textureSampleGrad(forms, again, q.xz, layer - 1, dx.xz, dy.xz);
        form += f * share.y;
        tilt += vec3f(f.x - 0.5, 0.0, f.y - 0.5) * share.y;
    }
    if (share.z > 0.02) {
        tint += textureSampleGrad(tints, again, q.xy, layer - 1, dx.xy, dy.xy) * share.z;
        let f = textureSampleGrad(forms, again, q.xy, layer - 1, dx.xy, dy.xy);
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
    if (layer == PAINTED || layer == CHIPPED) {
        let limit = select(0.60, 0.555, layer == CHIPPED);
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
    let layer = i32(material + 0.5) - SKIN + 1;
    let finest = skins_ready[layer / 4][layer % 4];
    if (finest <= 0.0) { return textureSampleGrad(skins, again, where_.xy, layer, ux, uy); }
    if (finest > 8.5) { return vec4f(0.0, 0.0, 0.0, 1.0); }
    let wide = f32(textureDimensions(skins).x);
    let level = max(0.5 * log2(max(max(dot(ux, ux), dot(uy, uy)) * wide * wide, 1e-8)), finest);
    return textureSampleLevel(skins, again, where_.xy, layer, level);
}

@fragment
fn first_cut(p: Point) -> First {
    let cover = more_of(p.mix.xyz, p.stuff.w, dpdx(p.mix.xy), dpdy(p.mix.xy)).a;
    let n = surface(p, normalize(p.facing)).n;
    if (cover < 0.5) { discard; }
    let now = p.steady.xy / p.steady.z;
    let before = p.before.xy / p.before.z;
    return First(vec4f(n, 1.0), (now - before) * vec2f(0.5, -0.5));
}

struct CutShadow { @builtin(position) screen: vec4f, @location(0) where_: vec3f, @location(1) @interpolate(flat) material: f32 }

@vertex
fn cut_in_shadow(p: ModelPoint) -> CutShadow {
    let material = round(p.stuff.w * 255.0);
    return CutShadow(model_on_map(p), skin_place(p.uv, p.color.a, material).xyz, material);
}

@vertex
fn cut_copy_in_shadow(p: CopyPoint) -> CutShadow {
    let material = round(p.stuff.w * 255.0);
    return CutShadow(copy_on_map(p), skin_place(p.uv, p.color.a, material).xyz, material);
}

@fragment
fn holes_in_shadow(p: CutShadow) {
    if (more_of(p.where_, p.material, dpdx(p.where_.xy), dpdy(p.where_.xy)).a < 0.5) { discard; }
}

@fragment
fn first_twig(p: Point) -> First {
    if (leaf_of(p.mix) < 0.0) { discard; }
    let n = normalize(p.facing);
    let now = p.steady.xy / p.steady.z;
    let before = p.before.xy / p.before.z;
    return First(vec4f(surface(p, n).n, 1.0), (now - before) * vec2f(0.5, -0.5));
}
