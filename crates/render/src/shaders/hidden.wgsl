// Finds what stands behind something else, before it is drawn. From the depth of what is large and simple comes a set of
// ever smaller pictures that say how far one can see at most in each part. Whatever is further away there is left out.

struct Sizes {
    full: vec2u,        // of the picture
    level: u32,         // for build: which one to make
    levels: u32,
    bodies: u32,
    copies: u32,
    runs: u32,          // of copies
    first_run: u32,     // where those of copies start among the orders
}

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<uniform> sizes: Sizes;
@group(0) @binding(2) var depth: texture_depth_2d;
@group(0) @binding(3) var<storage, read_write> furthest: array<f32>;

// Each level is half as wide as the one before, rounded up, and the first is half as wide as the picture.
fn size_at(level: u32) -> vec2u {
    let part = 1u << (level + 1u);
    return (sizes.full + part - 1u) / part;
}

fn start_at(level: u32) -> u32 {
    var start = 0u;
    for (var i = 0u; i < level; i++) {
        let size = size_at(i);
        start += size.x * size.y;
    }
    return start;
}

// Near is large and far is small, so the furthest of four is the smallest.
fn furthest_of(a: f32, b: f32, c: f32, d: f32) -> f32 {
    return min(min(a, b), min(c, d));
}

@compute @workgroup_size(8, 8)
fn first_level(@builtin(global_invocation_id) id: vec3u) {
    let size = size_at(0u);
    if (any(id.xy >= size)) { return; }
    let a = id.xy * 2u;
    let b = min(a + 1u, sizes.full - 1u);
    furthest[id.y * size.x + id.x] = furthest_of(textureLoad(depth, a, 0), textureLoad(depth, vec2u(b.x, a.y), 0), textureLoad(depth, vec2u(a.x, b.y), 0), textureLoad(depth, b, 0));
}

@compute @workgroup_size(8, 8)
fn next_level(@builtin(global_invocation_id) id: vec3u) {
    let size = size_at(sizes.level);
    if (any(id.xy >= size)) { return; }
    let before = size_at(sizes.level - 1u);
    let start = start_at(sizes.level - 1u);
    let a = id.xy * 2u;
    let b = min(a + 1u, before - 1u);
    let to = start + before.x * before.y;
    furthest[to + id.y * size.x + id.x] = furthest_of(furthest[start + a.y * before.x + a.x], furthest[start + a.y * before.x + b.x], furthest[start + b.y * before.x + a.x], furthest[start + b.y * before.x + b.x]);
}

// Whether all of a ball is behind something.
fn is_hidden(at: vec3f, reach: f32) -> bool {
    let ahead = dot(at, view.forward.xyz);
    let close = ahead - reach;
    // Whatever is around the eye is always drawn.
    if (close < 0.2) { return false; }
    let half = vec2f(length(view.right.xyz), length(view.up.xyz));
    let middle = vec2f(dot(at, view.right.xyz), -dot(at, view.up.xyz)) / (half * half);
    let low = middle - reach / half;
    let high = middle + reach / half;
    // Its box, as wide as its near and its far side can make it.
    let a = min(low / close, low / (ahead + reach));
    let b = max(high / close, high / (ahead + reach));
    let full = vec2f(sizes.full);
    // Every picture is moved by a part of a pixel.
    let first_pixel = clamp((a * 0.5 + 0.5) * full - 1.5, vec2f(0.0), full - 1.0);
    let last_pixel = clamp((b * 0.5 + 0.5) * full + 1.5, vec2f(0.0), full - 1.0);
    let wide = max(last_pixel.x - first_pixel.x, last_pixel.y - first_pixel.y);
    // So that it covers at most about four of them each way.
    let level = min(u32(max(ceil(log2(max(wide, 1.0) / 3.0)) - 1.0, 0.0)), sizes.levels - 1u);
    let size = size_at(level);
    let start = start_at(level);
    let first = vec2u(first_pixel) >> vec2u(level + 1u);
    let last = min(vec2u(last_pixel) >> vec2u(level + 1u), size - 1u);
    var far = 1.0;
    for (var y = first.y; y <= last.y; y++) {
        for (var x = first.x; x <= last.x; x++) { far = min(far, furthest[start + y * size.x + x]); }
    }
    return far > view.forward.w / close * 1.0001;
}

// ---- bodies ----

struct Asked {
    at: vec3f,
    reach: f32,
    which: vec2u,       // as the drawing wants it
    run: u32,
    spare: u32,
}

// How to draw a run: points, copies, the first point, and two that stay 0.
struct Order { points: u32, count: atomic<u32>, first: u32, base: i32, spare: u32 }

@group(0) @binding(4) var<storage, read> asked: array<Asked>;
@group(0) @binding(5) var<storage, read_write> orders: array<Order>;
@group(0) @binding(6) var<storage, read_write> seen: array<vec2u>;
@group(0) @binding(7) var<storage, read> firsts: array<vec2u>;     // for each run its first place in the list, and its reach

@compute @workgroup_size(64)
fn choose_bodies(@builtin(global_invocation_id) id: vec3u) {
    if (id.x >= sizes.bodies) { return; }
    let one = asked[id.x];
    if (is_hidden(one.at, one.reach)) { return; }
    let place = atomicAdd(&orders[one.run].count, 1u);
    seen[firsts[one.run].x + place] = one.which;
}

// ---- copies ----

struct Packed { at: vec3f, size: f32, turn: vec2u, tint: u32, item: u32 }

@group(0) @binding(8) var<storage, read> items: array<Item>;
@group(0) @binding(9) var<storage, read> copied: array<Packed>;
@group(0) @binding(10) var<storage, read_write> seen_copies: array<Packed>;

@compute @workgroup_size(64)
fn choose_copies(@builtin(global_invocation_id) id: vec3u) {
    if (id.x >= sizes.copies) { return; }
    // The run it belongs to: the last that starts no later.
    var low = sizes.first_run;
    var high = low + sizes.runs;
    while (high - low > 1u) {
        let half = (low + high) / 2u;
        if (firsts[half].x <= id.x) { low = half; } else { high = half; }
    }
    let one = copied[id.x];
    let item = items[one.item & 0xFFFFFFu];
    // The wind moves it a little.
    let reach = bitcast<f32>(firsts[low].y) * one.size * 1.05 + 0.1;
    if (is_hidden(item.at.xyz + turned(item.turn, one.at), reach)) { return; }
    let place = atomicAdd(&orders[low].count, 1u);
    seen_copies[firsts[low].x + place] = one;
}
