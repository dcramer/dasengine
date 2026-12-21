// The sky, and what the air does to light on its way. Everything here was worked out by sky.wgsl.

@group(0) @binding(5) var<uniform> sides: array<vec4f, 8>;   // light from each side: up, down, sunward, away, across twice, and up and down without clouds
@group(0) @binding(6) var thin_map: texture_2d<f32>;
@group(0) @binding(7) var spread_map: texture_2d<f32>;
@group(0) @binding(8) var domes: texture_2d_array<f32>;   // the sky without clouds, and its clouds, which only have CLOUD_ROWS
@group(0) @binding(9) var far_air: texture_3d<f32>;
@group(0) @binding(10) var smooth_air: sampler;
@group(0) @binding(11) var cloud_map: texture_2d<f32>;
@group(0) @binding(13) var around_again: sampler;

fn dome_at(direction: vec3f) -> vec3f {
    let up = eye_up();
    let rise = clamp(dot(direction, up), -1.0, 1.0);
    let low = horizon_low(view.air_eye.x);
    let lift = asin(rise) - low;
    let part = sqrt(clamp(select(-lift / (PI * 0.5 + low), lift / (PI * 0.5 - low), lift >= 0.0), 0.0, 1.0));
    let level = direction - up * rise;
    let around = acos(clamp(dot(level, eye_sunward()) / max(length(level), 1e-5), -1.0, 1.0)) / PI;
    let size = vec2f(textureDimensions(domes));
    // Two halves, which must not mix along the horizon.
    let half = size.y * 0.5;
    let y = 0.5 + part * (half - 1.0);
    let row = select(half - y, half + y, lift >= 0.0);
    return textureSampleLevel(domes, smooth_air, vec2f((around * (size.x - 1.0) + 0.5) / size.x, row / size.y), 0, 0.0).rgb;
}

// The clouds in a direction, coarsely: their light, and how much of what is behind them is left.
fn clouds_at(direction: vec3f) -> vec4f {
    if (!has_clouds()) { return vec4f(0.0, 0.0, 0.0, 1.0); }
    let up = eye_up();
    let rise = clamp(dot(direction, up), -1.0, 1.0);
    let low = horizon_low(view.air_eye.x);
    let lift = asin(rise) - low;
    let part = sqrt(clamp(select(-lift / (PI * 0.5 + low), lift / (PI * 0.5 - low), lift >= 0.0), 0.0, 1.0));
    let sunward = eye_sunward();
    let around = atan2(dot(direction, cross(up, sunward)), dot(direction, sunward) + 1e-6) / (2.0 * PI);
    let half = CLOUD_ROWS * 0.5;
    let y = 0.5 + part * (half - 1.0);
    return textureSampleLevel(domes, around_again, vec2f(around, select(half - y, half + y, lift >= 0.0) / f32(textureDimensions(domes).y)), 1, 0.0);
}

// The sky without its clouds.
fn bare_sky(direction: vec3f) -> vec3f {
    if (has_air()) { return dome_at(direction); }
    return sky_at(direction, 0.0);
}

fn side_at(direction: vec3f) -> vec3f {
    let up = eye_up();
    let sunward = eye_sunward();
    let d = vec3f(dot(direction, up), dot(direction, sunward), dot(direction, cross(up, sunward)));
    let share = d * d;
    return select(sides[1].rgb, sides[0].rgb, d.x > 0.0) * share.x + select(sides[3].rgb, sides[2].rgb, d.y > 0.0) * share.y + sides[4].rgb * share.z;
}

// The light that comes from a direction. `blur` of 1 is what falls on a surface that faces it.
fn sky_at(direction: vec3f, blur: f32) -> vec3f {
    if (has_air()) {
        if (blur >= 0.5) { return side_at(direction); }
        let clouds = clouds_at(direction);
        let seen = dome_at(direction) * clouds.a + clouds.rgb;
        if (blur <= 0.1) { return seen; }
        return mix(seen, side_at(direction), (blur - 0.1) / 0.4);
    }
    let height = dot(direction, view.sky_up.xyz);
    let sky = mix(view.horizon.rgb, view.above.rgb, pow(clamp(height, 0.0, 1.0), 0.5));
    let soft = 0.02 + blur * 0.6;
    return mix(view.ground.rgb, sky, smoothstep(-soft, soft, height)) * view.sun_color.w;
}

// The sun's light at a point, before anything there stands in its way.
fn sun_light(at: vec3f) -> vec3f {
    return sun_in_air(at) * under_sea(at) * cloud_shade(at);
}

// How much of the sun's light the clouds leave.
fn cloud_shade(at: vec3f) -> f32 {
    if (!has_clouds() || above_clouds(at)) { return 1.0; }
    let axes = cloud_axes();
    let d = at - view.cloud_map.xyz;
    let uv = vec2f(dot(d, axes[0]), dot(d, axes[1])) / view.cloud_map.w * 0.5 + 0.5;
    if (any(uv <= vec2f(0.0)) || any(uv >= vec2f(1.0))) { return 1.0 - view.cloud_look.x * 0.8; }
    let found = textureSampleLevel(cloud_map, smooth_air, uv, 0.0).xyz;
    let deep = clamp((-dot(d, view.sun.xyz) - found.x) * found.y, 0.0, found.z);
    // Some light gets through even thick ones, after going many ways.
    return mix(exp(-deep), exp(-deep * 0.2), 0.12);
}

// Water takes light, and its waves gather what is left in bright lines.
fn under_sea(at: vec3f) -> vec3f {
    if (view.sea.z == 0.0) { return vec3f(1.0); }
    let far = max(length(at), 1e-4);
    let r = view.sea.y + view.sea.x;
    let up = view.sea_up.xyz;
    let more = (2.0 * r * dot(at / far, up) + far) * far;
    let deep = -(view.sea.x + more / (sqrt(max(r * r + more, 0.0)) + r));
    if (deep <= 0.0) { return vec3f(1.0); }
    let left = exp(-view.sea_absorbs.rgb * deep * 1.15);
    if (deep > 14.0 || far > 60.0) { return left; }
    // Along two directions across the sun's.
    let place = at + view.anchor.xyz + view.sun.xyz * deep;
    let side = normalize(cross(view.sun.xyz, select(vec3f(1.0, 0.0, 0.0), vec3f(0.0, 0.0, 1.0), abs(view.sun.x) > 0.7)));
    let p = vec2f(dot(place, side), dot(place, cross(side, view.sun.xyz))) * 2.4;
    let time = view.numbers.y * 0.7;
    var q = p;
    var sum = 0.0;
    for (var i = 1; i < 4; i++) {
        let t = time * (1.0 - 0.6 / f32(i));
        q = p + vec2f(cos(t - q.x) + sin(t + q.y), sin(t - q.y) + cos(t + q.x));
        sum += 1.0 / length(vec2f(p.x * 0.0 + 1.6 * sin(q.x + t), 1.6 * cos(q.y + t)) + 0.12);
    }
    let lines = clamp(pow(sum / 3.0, 1.6) * 0.55, 0.35, 3.0);
    let strength = smoothstep(0.0, 0.5, deep) * (1.0 - smoothstep(5.0, 14.0, deep)) * (1.0 - smoothstep(30.0, 60.0, far));
    return left * mix(1.0, lines, strength);
}

fn sun_in_air(at: vec3f) -> vec3f {
    let sun = view.sun_color.rgb * view.sun.w;
    if (!has_air()) { return sun; }
    let up = eye_up();
    let far = max(length(at), 1e-4);
    let height = height_on(view.air_eye.x, dot(at / far, up), far);
    let rise = ((view.world.w + view.air_eye.x) * dot(up, view.sun.xyz) + dot(at, view.sun.xyz)) / (view.world.w + height);
    return sun * sun_left(height, rise);
}

// What far air does to the light from a point.
fn through_far(color: vec3f, uv: vec2f, far: f32) -> vec3f {
    if (!has_air()) { return color; }
    let ahead = normalize(view.forward.xyz + view.right.xyz * (uv.x * 2.0 - 1.0) + view.up.xyz * (1.0 - uv.y * 2.0));
    if (view.air_eye.x > view.air_eye.y) {
        let up = eye_up();
        let haze = through_all(view.air_eye.x, dot(ahead, up), dot(view.sun.xyz, up), dot(ahead, view.sun.xyz), far, 10, 0.5);
        // The ground of the map is not the ground that is there.
        return color * max(haze.clear, vec3f(0.0)) + haze.light;
    }
    let depth = f32(textureDimensions(far_air).z);
    let slice = sqrt(clamp(far / view.air_eye.z, 0.0, 1.0));
    let there = textureSampleLevel(far_air, smooth_air, vec3f(uv, slice), 0.0);
    let near = clamp(slice * depth * 2.0, 0.0, 1.0);
    return color * mix(1.0, there.a, near * near) + there.rgb * near * near;
}
