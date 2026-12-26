// What a lens and a shutter do to a picture: what is not in focus gets soft, and what moves leaves a trace.
// And how bright each part of it is, so that a bright sky and a dark room can both be seen.

@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var depths: texture_depth_2d;
@group(1) @binding(1) var picture: texture_2d<f32>;
@group(1) @binding(2) var moved: texture_2d<f32>;
@group(1) @binding(3) var fastest: texture_2d<f32>;
@group(1) @binding(4) var smooth_: sampler;
@group(1) @binding(5) var<uniform> look: Look;

struct Full { @builtin(position) screen: vec4f, @location(0) uv: vec2f }

@vertex
fn full(@builtin(vertex_index) i: u32) -> Full {
    let corner = vec2f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0);
    return Full(vec4f(corner, 0.0, 1.0), corner * vec2f(0.5, -0.5) + 0.5);
}

fn far_at(q: vec2i) -> f32 {
    return view.forward.w / max(textureLoad(depths, q, 0), 1e-7);
}

// ---- focus ----

// The largest that a point can get, as a part of the picture's height.
const SOFTEST = 0.02;
const FOCUS_LOOKS = 64;

// How large a point at this distance gets. Less than 0 for what is in front of what is sharp.
fn softness(far: f32) -> f32 {
    return clamp(look.lens.y * (1.0 - look.lens.x / far), -SOFTEST, SOFTEST);
}

@fragment
fn focus(p: Full) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(picture));
    let limit = vec2i(size) - 1;
    let q = vec2i(p.screen.xy);
    let pixel = 1.0 / size.y;
    let far = far_at(q);
    let its_own = softness(far);
    let own = abs(its_own);
    // Something soft in front can be seen through at its edges, so it does not count as what is behind.
    let in_front = its_own < -pixel;
    let color = textureLoad(picture, q, 0).rgb;
    // What a point gives to each pixel gets less the larger it is.
    let share = SOFTEST * SOFTEST / f32(FOCUS_LOOKS);
    let first = share / max(own * own, share);
    var before_all = select(0.0, first, in_front);
    var before = color * before_all;
    var behind_all = select(first, 1e-4, in_front);
    var behind = color * behind_all;
    for (var i = 0; i < FOCUS_LOOKS; i++) {
        let out = sqrt((f32(i) + 0.5) / f32(FOCUS_LOOKS)) * SOFTEST;
        let around = f32(i) * 2.39996323;
        let uv = p.uv + vec2f(cos(around) * size.y / size.x, sin(around)) * out;
        let there = clamp(vec2i(uv * size), vec2i(0), limit);
        let its_far = far_at(there);
        let its_soft = softness(its_far);
        let c = min(textureLoad(picture, there, 0).rgb, vec3f(60.0));
        if (its_soft < 0.0 && its_far < far * select(0.97, 1.05, in_front)) {
            // Something soft in front of this reaches over it.
            let reach = smoothstep(-pixel, pixel, -its_soft - out) * share / max(its_soft * its_soft, share);
            before += c * reach;
            before_all += reach;
        } else {
            // What is behind cannot reach over the edge of what is in front of it.
            var soft = select(abs(its_soft), min(abs(its_soft), own), its_far > far);
            if (in_front) { soft = own; }
            let reach = smoothstep(-pixel, pixel, soft - out) * share / max(soft * soft, share);
            behind += c * reach;
            behind_all += reach;
        }
    }
    let over = clamp(before_all, 0.0, 1.0);
    return vec4f(mix(behind / behind_all, before / max(before_all, 1e-4), over), 1.0);
}

// ---- movement ----

const TILE = 16;
const TRACE_LOOKS = 12;
// The longest trace, as a part of the picture's height.
const LONGEST = 0.045;

// How far this point of the picture came in the time that the shutter is open.
fn trace_at(q: vec2i, size: vec2f) -> vec2f {
    var way = textureLoad(moved, q, 0).xy;
    if (textureLoad(depths, q, 0) <= 0.0) {
        // The sky moves when the eye turns, or the sky itself.
        let xy = (vec2f(q) + 0.5) / size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0);
        let far = (view.forward.xyz + view.right.xyz * xy.x + view.up.xyz * xy.y) * 1e4;
        let old = view.to_screen_before * (view.to_before * vec4f(sky_before(far), 1.0));
        way = (vec2f(q) + 0.5) / size - (old.xy / old.w * vec2f(0.5, -0.5) + 0.5);
    }
    // In parts of the height both ways, so that a trace is as long along the picture as across it.
    let even = way * vec2f(size.x / size.y, 1.0) * look.lens.z;
    return even * min(1.0, LONGEST / max(length(even), 1e-6));
}

// The fastest thing in each tile and those around it, because a trace reaches over what is beside it.
@fragment
fn find_fastest(p: Full) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(moved));
    let limit = vec2i(size) - 1;
    let corner = vec2i(p.screen.xy) * TILE;
    var most = vec2f(0.0);
    for (var y = -4; y < 8; y++) {
        for (var x = -4; x < 8; x++) {
            let way = trace_at(clamp(corner + vec2i(x, y) * 4 + 2, vec2i(0), limit), size);
            if (dot(way, way) > dot(most, most)) { most = way; }
        }
    }
    return vec4f(most, 0.0, 0.0);
}

@fragment
fn trace(p: Full) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(picture));
    let limit = vec2i(size) - 1;
    let q = vec2i(p.screen.xy);
    let color = textureLoad(picture, q, 0).rgb;
    let noise = grain(p.screen.xy, view.numbers.z);
    // Seams between tiles would show, so their edges are strewn.
    let strewn = vec2i((vec2f(noise, fract(noise * 7.77 + 0.31)) - 0.5) * f32(TILE) * 0.9);
    let tiles = vec2i(textureDimensions(fastest)) - 1;
    let way = textureLoad(fastest, clamp((q + strewn) / TILE, vec2i(0), tiles), 0).xy;
    let long = length(way) * size.y;
    if (long < 1.0) { return vec4f(color, 1.0); }
    let far = far_at(q);
    let own = length(trace_at(q, size)) * size.y;
    var sum = color / max(own, 1.0);
    var total = 1.0 / max(own, 1.0);
    for (var i = 0; i < TRACE_LOOKS; i++) {
        let part = (f32(i) + noise) / f32(TRACE_LOOKS) - 0.5;
        let there = clamp(vec2i((p.uv + way * vec2f(size.y / size.x, 1.0) * part) * size), vec2i(0), limit);
        let off = abs(part) * long;
        let its_far = far_at(there);
        let its = length(trace_at(there, size)) * size.y;
        // After McGuire et al., "A Reconstruction Filter for Plausible Motion Blur", 2012.
        let before = clamp(1.0 + (far - its_far) / (0.02 * far + 0.02), 0.0, 1.0);
        let behind = clamp(1.0 + (its_far - far) / (0.02 * far + 0.02), 0.0, 1.0);
        let weight = before * clamp(1.0 - off / max(its, 0.5), 0.0, 1.0) / max(its, 1.0)
            + behind * clamp(1.0 - off / max(own, 0.5), 0.0, 1.0) / max(own, 1.0);
        sum += min(textureLoad(picture, there, 0).rgb, vec3f(60.0)) * weight;
        total += weight;
    }
    return vec4f(sum / total, 1.0);
}

// Draw only on the inside of the visible outline. Touching parts with the same highlight
// share one silhouette, whatever their normals or distances.
@group(1) @binding(9) var silhouettes: texture_2d<f32>;

@fragment
fn rim(p: Full) -> @location(0) vec4f {
    let q = vec2i(p.screen.xy);
    let color = textureLoad(picture, q, 0);
    let own = textureLoad(silhouettes, q, 0);
    if (own.a > 0.0) {
        let limit = vec2i(textureDimensions(silhouettes)) - 1;
        for (var i = 0; i < 4; i++) {
            let corner = vec2i(i & 1, i >> 1) * 2 - 1;
            let side = vec2i(corner.x + corner.y, corner.x - corner.y);
            let a = textureLoad(silhouettes, clamp(q + corner, vec2i(0), limit), 0);
            let b = textureLoad(silhouettes, clamp(q + side, vec2i(0), limit), 0);
            if (any(a != own) || any(b != own)) {
                return vec4f(color.rgb + own.rgb, 1.0);
            }
        }
    }
    return color;
}

// For a large disc, average neighbouring pixels first. Otherwise individual bright
// points can slip between samples or leave a pattern of sharp copies.
@fragment
fn halve(p: Full) -> @location(0) vec4f {
    return textureSampleLevel(picture, smooth_, p.uv, 0.0);
}

@fragment
fn blur(p: Full) -> @location(0) vec4f {
    let radius = look.lens.w * vec2f(view.up.w / view.right.w, 1.0);
    // Four rings of equal width. Their areas are in the ratio 1:3:5:7, so
    // 4, 12, 20 and 28 samples at the middle of each ring have equal weight.
    var sum = vec3f(0.0);
    for (var ring = 0; ring < 4; ring++) {
        let count = 4 + 8 * ring;
        let r = (f32(ring) + 0.5) * 0.25;
        for (var i = 0; i < count; i++) {
            let angle = (f32(i) + 0.5) * (2.0 * PI / f32(count));
            let uv = p.uv + radius * r * vec2f(cos(angle), sin(angle));
            sum += textureSampleLevel(picture, smooth_, uv, 0.0).rgb;
        }
    }
    return vec4f(sum / 64.0, 1.0);
}

// ---- how bright each part is ----

// A block over the picture: across, down, and from dark to bright. Each piece holds the mean of what is there and has
// that brightness, so the edge of a window does not shine into the wall. After Chen, Paris and Durand, "Real-time
// Edge-Aware Image Processing with the Bilateral Grid", 2007.
const LEVELS = vec3i(32, 18, 16);

@group(1) @binding(6) var levels_out: texture_storage_3d<rgba16float, write>;
@group(1) @binding(7) var levels_in: texture_3d<f32>;
@group(1) @binding(8) var<storage, read> eye_now: array<f32, 4>;

@compute @workgroup_size(4, 3)
fn find_levels(@builtin(global_invocation_id) id: vec3u) {
    let size = vec2f(textureDimensions(picture));
    var sums: array<vec2f, 16>;
    for (var y = 0; y < 12; y++) {
        for (var x = 0; x < 12; x++) {
            let uv = (vec2f(id.xy) + (vec2f(f32(x), f32(y)) + 0.5) / 12.0) / vec2f(LEVELS.xy);
            let light = bright(textureLoad(picture, vec2i(uv * size), 0).rgb) * eye_now[0];
            let level = level_of(light);
            sums[clamp(i32(level * f32(LEVELS.z)), 0, LEVELS.z - 1)] += vec2f(level, 1.0) / 144.0;
        }
    }
    for (var z = 0; z < LEVELS.z; z++) {
        textureStore(levels_out, vec3i(vec2i(id.xy), z), vec4f(sums[z], 0.0, 0.0));
    }
}

@compute @workgroup_size(4, 3, 4)
fn smooth_levels(@builtin(global_invocation_id) id: vec3u) {
    var sum = vec2f(0.0);
    for (var z = -2; z <= 2; z++) {
        for (var y = -2; y <= 2; y++) {
            for (var x = -2; x <= 2; x++) {
                let off = vec3i(x, y, z);
                let there = clamp(vec3i(id) + off, vec3i(0), LEVELS - 1);
                sum += textureLoad(levels_in, there, 0).xy * exp(-0.4 * f32(dot(off, off)));
            }
        }
    }
    textureStore(levels_out, id, vec4f(sum, 0.0, 0.0));
}
