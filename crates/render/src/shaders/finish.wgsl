// From light to a picture: shade in corners, steady edges, glow, brightness and colour.

@group(0) @binding(0) var<uniform> view: View;

struct Full { @builtin(position) screen: vec4f, @location(0) uv: vec2f }

@vertex
fn full(@builtin(vertex_index) i: u32) -> Full {
    let corner = vec2f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0);
    return Full(vec4f(corner, 0.0, 1.0), corner * vec2f(0.5, -0.5) + 0.5);
}

// ---- shade: how much of the space around each point is open ----

@group(1) @binding(0) var depths: texture_depth_2d;
@group(1) @binding(1) var facings: texture_2d<f32>;

fn point_at(uv: vec2f, size: vec2f) -> vec3f {
    let q = vec2i(clamp(uv, vec2f(0.0), vec2f(0.9999)) * size);
    let far = view.forward.w / max(textureLoad(depths, q, 0), 1e-7);
    let xy = uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0);
    return (view.forward.xyz + view.right.xyz * xy.x + view.up.xyz * xy.y) * far;
}

const SHADE_REACH = 0.9;

@fragment
fn find_shade(p: Full) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(depths));
    let at = point_at(p.uv, size);
    let far = dot(at, view.forward.xyz);
    if (far > 150.0) { return vec4f(1.0, far, 0.0, 0.0); }
    let n = textureLoad(facings, vec2i(p.uv * size), 0).xyz;
    let v = -normalize(at);
    let noise = grain(p.screen.xy, view.numbers.z);
    let other = fract(noise * 7.77 + 0.31);
    let tall = length(view.up.xyz);
    let reach = clamp(SHADE_REACH / (far * tall * 2.0), 3.0 / size.y, 0.25);
    var open = 0.0;
    for (var slice = 0; slice < 2; slice++) {
        let around = (f32(slice) + noise) * PI / 2.0;
        let way = vec2f(cos(around), sin(around));
        let on_screen = way * reach * vec2f(size.y / size.x, 1.0);
        let along = normalize(view.right.xyz) * way.x - normalize(view.up.xyz) * way.y;
        let out = along - v * dot(along, v);
        let axis = normalize(cross(out, v));
        let in_slice = n - axis * dot(n, axis);
        let long = max(length(in_slice), 1e-3);
        let up_part = clamp(dot(in_slice, v) / long, 0.0, 1.0);
        let lean = sign(dot(out, in_slice)) * acos(up_part);
        // How high things stand on each side, as a cosine. Nothing is below the surface itself.
        let lowest = vec2f(cos(lean + PI / 2.0), cos(lean - PI / 2.0));
        var highest = lowest;
        for (var step = 0; step < 5; step++) {
            let t = (f32(step) + other) / 5.0;
            let off = on_screen * max(t * t, 1.5 / size.y / reach);
            for (var side = 0; side < 2; side++) {
                let there = point_at(p.uv + off * select(-1.0, 1.0, side == 0), size) - at;
                let apart = length(there);
                let near = clamp(1.6 - 1.6 * apart / SHADE_REACH, 0.0, 1.0);
                highest[side] = max(highest[side], mix(lowest[side], dot(there, v) / max(apart, 1e-4), near));
            }
        }
        let h0 = -acos(clamp(highest.y, -1.0, 1.0));
        let h1 = acos(clamp(highest.x, -1.0, 1.0));
        let sine = sin(lean);
        open += long * ((up_part + 2.0 * h0 * sine - cos(2.0 * h0 - lean)) + (up_part + 2.0 * h1 * sine - cos(2.0 * h1 - lean))) / 4.0;
    }
    return vec4f(clamp(open / 2.0, 0.0, 1.0), far, 0.0, 0.0);
}

@group(1) @binding(2) var rough_shade: texture_2d<f32>;

@fragment
fn smooth_shade(p: Full) -> @location(0) vec4f {
    let size = vec2i(textureDimensions(rough_shade));
    let q = vec2i(p.screen.xy);
    let own = textureLoad(rough_shade, q, 0);
    var sum = 0.0;
    var total = 0.0;
    for (var y = -2; y <= 2; y++) {
        for (var x = -2; x <= 2; x++) {
            let there = textureLoad(rough_shade, clamp(q + vec2i(x, y), vec2i(0), size - 1), 0);
            let weight = exp(-abs(there.g - own.g) / (0.02 * own.g + 0.01)) + 1e-4;
            sum += there.r * weight;
            total += weight;
        }
    }
    let open = sum / total;
    return vec4f(mix(open, open * open, 0.35), own.g, 0.0, 0.0);
}

// ---- steady: mixes many pictures into one ----

@group(1) @binding(3) var picture: texture_2d<f32>;
@group(1) @binding(4) var last: texture_2d<f32>;
@group(1) @binding(5) var moved: texture_2d<f32>;
@group(1) @binding(6) var smooth_: sampler;

fn squeezed(c: vec3f) -> vec3f { return c / (1.0 + bright(c)); }
fn opened(c: vec3f) -> vec3f { return c / max(1.0 - bright(c), 1e-3); }

fn sharp_sample(uv: vec2f, size: vec2f) -> vec3f {
    // Five samples that together act like a sharp filter, so that old pictures do not blur.
    let p = uv * size;
    let c = floor(p - 0.5) + 0.5;
    let f = p - c;
    let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
    let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
    let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
    let w3 = f * f * (-0.5 + 0.5 * f);
    let w12 = w1 + w2;
    let t0 = (c - 1.0) / size;
    let t3 = (c + 2.0) / size;
    let t12 = (c + w2 / w12) / size;
    var sum = textureSampleLevel(last, smooth_, t12, 0.0).rgb * w12.x * w12.y;
    sum += textureSampleLevel(last, smooth_, vec2f(t12.x, t0.y), 0.0).rgb * w12.x * w0.y;
    sum += textureSampleLevel(last, smooth_, vec2f(t0.x, t12.y), 0.0).rgb * w0.x * w12.y;
    sum += textureSampleLevel(last, smooth_, vec2f(t3.x, t12.y), 0.0).rgb * w3.x * w12.y;
    sum += textureSampleLevel(last, smooth_, vec2f(t12.x, t3.y), 0.0).rgb * w12.x * w3.y;
    let all_ = w12.x * w12.y + w12.x * w0.y + w0.x * w12.y + w3.x * w12.y + w12.x * w3.y;
    return max(sum / all_, vec3f(0.0));
}

@fragment
fn steady(p: Full) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(picture));
    let q = vec2i(p.screen.xy);
    let limit = vec2i(size) - 1;
    var nearest = 0.0;
    var origin = q;
    var low = vec3f(1e9);
    var high = vec3f(-1e9);
    var mean = vec3f(0.0);
    var square = vec3f(0.0);
    let here = textureLoad(picture, q, 0);
    let own = squeezed(here.rgb);
    // Falling drops are never twice in the same place.
    let brief = clamp((1.0 - here.a) * 4.0, 0.0, 1.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let there = clamp(q + vec2i(x, y), vec2i(0), limit);
            let depth = textureLoad(depths, there, 0);
            if (depth > nearest) { nearest = depth; origin = there; }
            let c = squeezed(textureLoad(picture, there, 0).rgb);
            low = min(low, c);
            high = max(high, c);
            mean += c;
            square += c * c;
        }
    }
    mean /= 9.0;
    let spread = sqrt(max(square / 9.0 - mean * mean, vec3f(0.0)));
    low = max(low, mean - spread * 1.35);
    high = min(high, mean + spread * 1.35);
    var way = textureLoad(moved, origin, 0).xy;
    if (nearest <= 0.0) {
        // The sky moves when the eye turns, or the sky itself.
        let xy = p.uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0);
        let far = (view.forward.xyz + view.right.xyz * xy.x + view.up.xyz * xy.y) * 1e4;
        let old = view.to_screen_before * (view.to_before * vec4f(sky_before(far), 1.0));
        way = p.uv - (old.xy / old.w * vec2f(0.5, -0.5) + 0.5);
    }
    let old_uv = p.uv - way;
    if (any(old_uv < vec2f(0.0)) || any(old_uv > vec2f(1.0)) || view.numbers.z < 2.0) {
        return vec4f(opened(own), 1.0);
    }
    let old = clamp(squeezed(sharp_sample(old_uv, size)), low, high);
    let quick = clamp(length(way * size) / 24.0, 0.0, 1.0);
    return vec4f(opened(mix(old, own, max(mix(0.07, 0.18, quick), brief))), 1.0);
}

// ---- glow around what is bright ----

@fragment
fn glow_down(p: Full) -> @location(0) vec4f {
    let step = 1.0 / vec2f(textureDimensions(picture));
    var sum = textureSampleLevel(picture, smooth_, p.uv, 0.0).rgb * 4.0;
    for (var i = 0; i < 4; i++) {
        let corner = vec2f(f32(i & 1), f32(i >> 1)) * 2.0 - 1.0;
        sum += textureSampleLevel(picture, smooth_, p.uv + corner * step, 0.0).rgb;
    }
    return vec4f(min(sum / 8.0, vec3f(80.0)), 1.0);
}

@fragment
fn glow_up(p: Full) -> @location(0) vec4f {
    let step = 1.0 / vec2f(textureDimensions(picture));
    var sum = vec3f(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let weight = f32((2 - abs(x)) * (2 - abs(y))) / 16.0;
            sum += textureSampleLevel(picture, smooth_, p.uv + vec2f(f32(x), f32(y)) * step, 0.0).rgb * weight;
        }
    }
    return vec4f(sum, 1.0);
}

// ---- brightness, as an eye gets used to the light ----

@group(1) @binding(7) var<storage, read_write> eye: array<f32, 4>;
@group(1) @binding(8) var<uniform> look: Look;

// What the eye brings the picture towards. Darker than the middle grey of the curve, or day has no shadows and night no black.
const AIM = 0.115;

@compute @workgroup_size(1)
fn get_used(@builtin(global_invocation_id) id: vec3u) {
    let size = vec2i(textureDimensions(picture));
    var sum = 0.0;
    var total = 0.0;
    for (var y = 0; y < size.y; y++) {
        for (var x = 0; x < size.x; x++) {
            let part = (vec2f(f32(x), f32(y)) + 0.5) / vec2f(size) - 0.5;
            let weight = 1.0 - dot(part, part) * 1.4;
            sum += log2(bright(textureLoad(picture, vec2i(x, y), 0).rgb) + 1e-4) * weight;
            total += weight;
        }
    }
    let mean = clamp(exp2(sum / total), look.eye.x, look.eye.y);
    // Only part of the way, so that a dark room still looks dark.
    let wanted = pow(AIM / mean, look.eye.w);
    let old = eye[0];
    let pace = 1.0 - exp(-look.eye.z * select(1.2, 3.0, wanted < old));
    eye[0] = select(mix(old, wanted, pace), wanted, old <= 0.0);
}

@group(1) @binding(9) var<storage, read> eye_now: array<f32, 4>;
@group(1) @binding(10) var glow: texture_2d<f32>;
@group(1) @binding(11) var levels: texture_3d<f32>;

fn as_seen(color: vec3f) -> vec3f {
    // Bright colours fade towards white, as they do in a camera.
    let fit_in = mat3x3f(0.59719, 0.07600, 0.02840, 0.35458, 0.90834, 0.13383, 0.04823, 0.01566, 0.83777);
    let fit_out = mat3x3f(1.60475, -0.10208, -0.00327, -0.53108, 1.10813, -0.07276, -0.07367, -0.00605, 1.07602);
    var c = fit_in * color;
    c = (c * (c + 0.0245786) - 0.000090537) / (c * (0.983729 * c + 0.4329510) + 0.238081);
    return clamp(fit_out * c, vec3f(0.0), vec3f(1.0));
}

// Random for every pixel of every picture.
fn scattered(pixel: vec2u, picture_number: u32) -> f32 {
    var n = pixel.x * 1664525u + pixel.y * 22695477u + picture_number * 1013904223u;
    n = ((n >> ((n >> 28u) + 4u)) ^ n) * 277803737u;
    return f32((n >> 22u) ^ n) / 4294967295.0;
}

// How bright it is on the screen, as a colour. Each step is about a third of what the eye tells apart.
fn heat(light: f32) -> vec3f {
    let level = pow(clamp(light, 0.0, 1.0), 1.0 / 2.2) * 255.0;
    if (level < 8.0) { return vec3f(0.02, 0.0, 0.05); }
    if (level < 28.0) { return vec3f(0.02, 0.05, 0.45); }
    if (level < 70.0) { return vec3f(0.0, 0.30, 0.45); }
    if (level < 140.0) { return vec3f(0.05, 0.45, 0.08); }
    if (level < 210.0) { return vec3f(0.75, 0.60, 0.05); }
    if (level < 240.0) { return vec3f(0.90, 0.25, 0.02); }
    return vec3f(0.90, 0.01, 0.02);
}

@fragment
fn develop(p: Full) -> @location(0) vec4f {
    // All before this is the right way round, so that pictures from before still fit.
    let uv = vec2f(select(p.uv.x, 1.0 - p.uv.x, look.way.x > 0.5), p.uv.y);
    let step = 1.0 / vec2f(textureDimensions(picture));
    var color = textureSampleLevel(picture, smooth_, uv, 0.0).rgb;
    // Sharper, but never past what is around it.
    let a = textureSampleLevel(picture, smooth_, uv + vec2f(step.x, 0.0), 0.0).rgb;
    let b = textureSampleLevel(picture, smooth_, uv - vec2f(step.x, 0.0), 0.0).rgb;
    let c = textureSampleLevel(picture, smooth_, uv + vec2f(0.0, step.y), 0.0).rgb;
    let d = textureSampleLevel(picture, smooth_, uv - vec2f(0.0, step.y), 0.0).rgb;
    let low = min(color, min(min(a, b), min(c, d)));
    let high = max(color, max(max(a, b), max(c, d)));
    color = clamp(color + (color * 4.0 - a - b - c - d) * look.extra.w, low, high);
    color = mix(color, textureSampleLevel(glow, smooth_, uv, 0.0).rgb, look.extra.x);
    let off = uv - 0.5;
    let corner = dot(off, off) * 2.0;
    color *= eye_now[0] * (1.0 - look.extra.y * corner * corner * 1.6 - look.extra.y * corner * 0.3);
    if (look.light.w > 0.0) {
        // How bright it is around here, among what is about as bright. That moves part of the way to the middle, and what
        // is lighter or darker than its surroundings stays so.
        let level = level_of(bright(color));
        let around = textureSampleLevel(levels, smooth_, vec3f(uv, level), 0.0).xy;
        let mean = select(level, around.x / around.y, around.y > 1e-4);
        let steps = (level_of(AIM) - mean) * (LEVEL_HIGH - LEVEL_LOW) * look.light.w;
        color *= exp2(clamp(steps, -2.5, 2.0));
    }
    color = max(mix(vec3f(bright(color)), color, look.color.w), vec3f(0.0)) * look.color.rgb;
    // Around a middle grey, which stays as it is.
    color *= pow(max(bright(color), 1e-5) / 0.18, look.dark.w - 1.0);
    var out = as_seen(color);
    let light = sqrt(bright(out));
    out *= mix(look.dark.rgb, vec3f(1.0), smoothstep(0.0, 0.55, light)) * mix(vec3f(1.0), look.light.rgb, smoothstep(0.45, 1.0, light));
    out = mix(out, look.edge.rgb, clamp(look.edge.w * smoothstep(0.1, 0.9, corner), 0.0, 1.0));
    if (view.ground.w == 1.0) { return vec4f(heat(bright(out)), 1.0); }
    // A little grain also hides steps between close colours.
    // It has no pattern, and is as strong to the eye in the dark as in the light.
    let noise = scattered(vec2u(p.screen.xy), u32(view.numbers.z)) + scattered(vec2u(p.screen.xy), u32(view.numbers.z) + 77u) - 1.0;
    let strength = look.extra.z * (sqrt(max(bright(out), 0.0)) + 0.02);
    return vec4f(max(out + noise * strength, vec3f(0.0)), 1.0);
}
