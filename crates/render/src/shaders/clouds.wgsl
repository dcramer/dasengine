// Clouds as the eye sees them, at half size. Each picture looks along each ray at slightly other points, and mixes that
// with what the last one found.

@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var cloud_noise: texture_3d<f32>;
@group(1) @binding(2) var depths: texture_depth_2d;
@group(1) @binding(3) var light_before: texture_2d<f32>;
@group(1) @binding(4) var far_before: texture_2d<f32>;

struct Full { @builtin(position) screen: vec4f, @location(0) uv: vec2f }

@vertex
fn full(@builtin(vertex_index) i: u32) -> Full {
    let corner = vec2f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0);
    return Full(vec4f(corner, 0.0, 1.0), corner * vec2f(0.5, -0.5) + 0.5);
}

const NOTHING = 60000.0;

fn way_of(uv: vec2f) -> vec3f {
    return view.forward.xyz + view.right.xyz * (uv.x * 2.0 - 1.0) + view.up.xyz * (1.0 - uv.y * 2.0);
}

// Metres to whatever is solid there.
fn solid_at(q: vec2i, way: vec3f) -> f32 {
    let depth = textureLoad(depths, clamp(q, vec2i(0), vec2i(textureDimensions(depths)) - 1), 0);
    return select(min(view.forward.w / max(depth, 1e-7) * length(way), NOTHING), NOTHING, depth <= 0.0);
}

struct Found { @location(0) light: vec4f, @location(1) far: vec4f }

@fragment
fn find_clouds(p: Full) -> Found {
    let way = way_of(p.uv);
    let ahead = normalize(way);
    let solid = solid_at(vec2i(p.screen.xy) * 2 + 1, way);
    let parts = in_clouds(view.air_eye.x, dot(ahead, eye_up()), solid);
    if (parts.w <= parts.x) { return Found(vec4f(0.0, 0.0, 0.0, 1.0), vec4f(NOTHING, solid, 0.0, 0.0)); }
    let noise = grain(p.screen.xy, view.numbers.z);
    let found = clouds_along(ahead, solid, noise, 40, sides[6].rgb, sides[7].rgb);
    var light = found.light;
    if (found.clear < 0.999) {
        let hides = 1.0 - found.clear;
        light = through_far(light / hides, p.uv, found.far) * hides;
    }
    var now = vec4f(min(light, vec3f(1000.0)), found.clear);
    let old = view.to_screen_before * (view.to_before * vec4f(ahead * found.far, 1.0));
    let old_uv = old.xy / old.w * vec2f(0.5, -0.5) + 0.5;
    if (view.numbers.z > 1.0 && old.w > 0.0 && all(old_uv > vec2f(0.0)) && all(old_uv < vec2f(1.0))) {
        let was = textureSampleLevel(far_before, smooth_air, old_uv, 0.0).y;
        // Something solid that was not there before, or is no longer.
        let same = abs(was - solid) < 0.15 * min(was, solid) + 2.0;
        if (same) { now = mix(now, textureSampleLevel(light_before, smooth_air, old_uv, 0.0), 0.92); }
    }
    return Found(now, vec4f(found.far, solid, 0.0, 0.0));
}

@group(1) @binding(5) var half_light: texture_2d<f32>;
@group(1) @binding(6) var half_far: texture_2d<f32>;

// Lays them over the picture. Of the four nearest, those count that end at the same thing as this pixel.
@fragment
fn add_clouds(p: Full) -> @location(0) vec4f {
    let solid = solid_at(vec2i(p.screen.xy), way_of(p.uv));
    let size = vec2f(textureDimensions(half_light));
    let q = p.uv * size - 0.5;
    let base = floor(q);
    let part = q - base;
    var sum = vec4f(0.0);
    var total = 0.0;
    for (var i = 0; i < 4; i++) {
        let corner = vec2f(f32(i & 1), f32(i >> 1));
        let there = clamp(vec2i(base + corner), vec2i(0), vec2i(size) - 1);
        let near = mix(1.0 - part, part, corner);
        let ends = textureLoad(half_far, there, 0).y;
        let weight = (near.x * near.y + 0.003) * (exp(-abs(ends - solid) / (0.06 * min(ends, solid) + 1.0)) + 1e-4);
        sum += textureLoad(half_light, there, 0) * weight;
        total += weight;
    }
    return sum / total;
}
