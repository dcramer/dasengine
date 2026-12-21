// What the light needs to know about clouds before anything is painted: their shadows, and how the whole sky looks.

@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var cloud_noise: texture_3d<f32>;
@group(1) @binding(1) var around_again: sampler;
@group(1) @binding(2) var thin_map: texture_2d<f32>;
@group(1) @binding(3) var spread_map: texture_2d<f32>;
@group(1) @binding(4) var smooth_air: sampler;
@group(1) @binding(5) var<uniform> sides: array<vec4f, 8>;
@group(1) @binding(6) var out: texture_storage_2d<rgba16float, write>;

// Along the sun: where clouds begin, how much a metre of them takes there, and all that they take. With these three a
// shadow is right below the clouds, in them and above them. After Hillaire, "Physically Based Sky, Atmosphere and Cloud
// Rendering in Frostbite", 2016.
@compute @workgroup_size(8, 8)
fn find_shadows(@builtin(global_invocation_id) id: vec3u) {
    let size = textureDimensions(out);
    if (any(id.xy >= size)) { return; }
    let axes = cloud_axes();
    let q = ((vec2f(id.xy) + 0.5) / vec2f(size) * 2.0 - 1.0) * view.cloud_map.w;
    let middle = view.cloud_map.xyz + axes[0] * q.x + axes[1] * q.y;
    let sun = view.sun.xyz;
    let up = eye_up();
    let far = max(length(middle), 1e-3);
    let height = height_on(view.air_eye.x, dot(middle / far, up), far);
    let level = view.world.w + height;
    let rise = clamp(((view.world.w + view.air_eye.x) * dot(up, sun) + dot(middle, sun)) / max(level, 1e-3), -1.0, 1.0);
    // The ray starts above everything, on the side of the sun, and ends below the clouds.
    let high = crossings(height, rise, view.cloud.y);
    if (high.x > high.y) { textureStore(out, id.xy, vec4f(0.0)); return; }
    let low = crossings(height, rise, view.cloud.x);
    let start = high.y;
    let end = select(high.x, low.y, low.y >= low.x);
    let steps = 14;
    let long = (start - end) / f32(steps);
    var deep = 0.0;
    var from_sun = 0.0;
    var weight = 0.0;
    for (var i = 0; i < steps; i++) {
        let t = start - (f32(i) + 0.5) * long;
        let part = cloud_part(middle + sun * t, height_on(height, rise, t), false) * view.cloud.z * long;
        if (part > 0.0 && weight == 0.0) { from_sun = f32(i) * long; }
        if (part > 0.0) { weight = f32(i + 1) * long; }
        deep += part;
    }
    if (deep <= 0.0) { from_sun = (start - end) * 0.5; }
    let thick = max(weight - from_sun, long);
    textureStore(out, id.xy, vec4f(from_sun - start, deep / thick, deep, 1.0));
}

// The clouds of the whole sky around the eye, coarsely.
@compute @workgroup_size(8, 8)
fn find_cloud_dome(@builtin(global_invocation_id) id: vec3u) {
    let size = vec2u(textureDimensions(out).x, u32(CLOUD_ROWS));
    if (any(id.xy >= size)) { return; }
    let up = eye_up();
    let low = horizon_low(view.air_eye.x);
    let half = f32(size.y) * 0.5;
    let above = f32(id.y) + 0.5 > half;
    let share = (abs(f32(id.y) + 0.5 - half) - 0.5) / (half - 1.0);
    let lift = low + select(-(PI * 0.5 + low), PI * 0.5 - low, above) * max(share * share, 1e-6);
    let around = (f32(id.x) + 0.5) / f32(size.x) * 2.0 * PI;
    let sunward = eye_sunward();
    let ahead = up * sin(lift) + (sunward * cos(around) + cross(up, sunward) * sin(around)) * cos(lift);
    let noise = grain(vec2f(id.xy), 0.0);
    let found = clouds_along(ahead, 1e9, noise, 16, sides[6].rgb, sides[7].rgb);
    var light = found.light;
    if (found.clear < 0.999) {
        let haze = through_all(view.air_eye.x, sin(lift), dot(view.sun.xyz, up), dot(ahead, view.sun.xyz), found.far, 6, 0.5);
        light = light * haze.clear + haze.light * (1.0 - found.clear);
    }
    textureStore(out, id.xy, vec4f(min(light, vec3f(1000.0)), found.clear));
}
