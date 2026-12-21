// Works out the sky. Two maps depend only on the air and stay until that changes. The rest is new in every picture.

@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var thin_out: texture_storage_2d<rgba16float, write>;
@group(1) @binding(1) var spread_out: texture_storage_2d<rgba16float, write>;
@group(1) @binding(2) var dome_out: texture_storage_2d<rgba16float, write>;
@group(1) @binding(3) var far_out: texture_storage_3d<rgba16float, write>;
@group(1) @binding(4) var<storage, read_write> sides_out: array<vec4f, 8>;
@group(1) @binding(5) var thin_map: texture_2d<f32>;
@group(1) @binding(6) var spread_map: texture_2d<f32>;
@group(1) @binding(7) var dome_in: texture_2d<f32>;
@group(1) @binding(8) var smooth_air: sampler;
@group(1) @binding(9) var cloud_dome: texture_2d<f32>;

// How much of a light gets through, for each height and direction.
@compute @workgroup_size(8, 8)
fn find_thin(@builtin(global_invocation_id) id: vec3u) {
    let size = textureDimensions(thin_out);
    if (any(id.xy >= size)) { return; }
    let spot = vec2f(id.xy) / vec2f(size - 1u);
    let top = view.air_eye.y;
    let radius = view.world.w;
    let whole = sqrt(top * (2.0 * radius + top));
    let level = spot.y * whole;
    let height = level * level / (radius + sqrt(radius * radius + level * level));
    let far = top - height + spot.x * (level + whole - top + height);
    let rise = select((whole * whole - level * level - far * far) / (2.0 * (radius + height) * max(far, 1e-4)), 1.0, far < 1e-3);
    var sum = vec3f(0.0);
    let steps = 32;
    for (var i = 0; i < steps; i++) {
        let thick = thick_at(height_on(height, clamp(rise, -1.0, 1.0), (f32(i) + 0.5) / f32(steps) * far));
        sum += (thick.rgb + thick.w) * far / f32(steps);
    }
    textureStore(thin_out, id.xy, vec4f(exp(-sum), 1.0));
}

// Light that was scattered more than once, as if it went on forever and evenly. After Hillaire, "A Scalable and
// Production Ready Sky and Atmosphere Rendering Technique", 2020.
@compute @workgroup_size(8, 8)
fn find_spread(@builtin(global_invocation_id) id: vec3u) {
    let size = textureDimensions(spread_out);
    if (any(id.xy >= size)) { return; }
    let spot = vec2f(id.xy) / vec2f(size - 1u);
    let sun_rise = spot.x * 2.0 - 1.0;
    let height = clamp(spot.y, 0.002, 0.999) * view.air_eye.y;
    let sun_way = vec3f(sqrt(max(1.0 - sun_rise * sun_rise, 0.0)), sun_rise, 0.0);
    var twice = vec3f(0.0);
    var again = vec3f(0.0);
    let ways = 48;
    for (var i = 0; i < ways; i++) {
        // Spread evenly over a ball.
        let rise = 1.0 - 2.0 * (f32(i) + 0.5) / f32(ways);
        let around = f32(i) * 2.39996323;
        let flat = sqrt(1.0 - rise * rise);
        let c = dot(vec3f(flat * cos(around), rise, flat * sin(around)), sun_way);
        let ground = to_ground(height, rise);
        let end = select(to_top(height, rise), ground, ground >= 0.0);
        var clear = vec3f(1.0);
        let steps = 14;
        for (var k = 0; k < steps; k++) {
            let far = (f32(k) + 0.4) / f32(steps) * end;
            let long = end / f32(steps);
            let h = height_on(height, rise, far);
            let up_sun = ((view.world.w + height) * sun_rise + far * c) / (view.world.w + h);
            let thick = thick_at(h);
            let sends = thick.rgb + view.air_dust.rgb * thick.w;
            let all = max(thick.rgb + thick.w, vec3f(1e-9));
            let passes = exp(-all * long);
            let part = clear * (1.0 - passes) / all;
            twice += part * sends * 0.25 * sun_left(h, up_sun);
            again += part * sends;
            clear *= passes;
        }
        if (ground >= 0.0) {
            let up_sun = ((view.world.w + height) * sun_rise + ground * c) / view.world.w;
            twice += clear * view.ground.rgb * sun_left(0.0, up_sun) * max(up_sun, 0.0);
        }
    }
    let many = f32(ways);
    textureStore(spread_out, id.xy, vec4f(twice / many / (1.0 - min(again / many, vec3f(0.95))), 1.0));
}

// The whole sky as seen from the eye: from the sun to the side away from it, and from below to above.
@compute @workgroup_size(8, 8)
fn find_dome(@builtin(global_invocation_id) id: vec3u) {
    let size = textureDimensions(dome_out);
    if (any(id.xy >= size)) { return; }
    let height = view.air_eye.x;
    let low = horizon_low(height);
    let half = f32(size.y) * 0.5;
    let above = f32(id.y) + 0.5 > half;
    let part = abs(f32(id.y) + 0.5 - half) - 0.5;
    let share = part / (half - 1.0);
    let lift = low + select(-(PI * 0.5 + low), PI * 0.5 - low, above) * max(share * share, 1e-6);
    let around = f32(id.x) / f32(size.x - 1u) * PI;
    let sun_rise = dot(eye_up(), view.sun.xyz);
    let rise = sin(lift);
    let c = cos(lift) * cos(around) * sqrt(max(1.0 - sun_rise * sun_rise, 0.0)) + rise * sun_rise;
    let haze = through_all(height, rise, sun_rise, clamp(c, -1.0, 1.0), 1e9, 28, 0.4);
    // What is behind the air: the light of all stars, and whatever a game puts there.
    let night = mix(view.horizon.rgb, view.above.rgb, sqrt(clamp(rise, 0.0, 1.0))) * view.sun_color.w * haze.clear;
    textureStore(dome_out, id.xy, vec4f(min(haze.light + night, vec3f(1000.0)), 1.0));
}

// The air between the eye and everything in view.
@compute @workgroup_size(8, 8)
fn fill_far(@builtin(global_invocation_id) id: vec3u) {
    let size = textureDimensions(far_out);
    if (any(id.xy >= size.xy)) { return; }
    let uv = (vec2f(id.xy) + 0.5) / vec2f(size.xy);
    let ahead = normalize(view.forward.xyz + view.right.xyz * (uv.x * 2.0 - 1.0) + view.up.xyz * (1.0 - uv.y * 2.0));
    let up = eye_up();
    let rise = dot(ahead, up);
    let sun_rise = dot(view.sun.xyz, up);
    let c = dot(ahead, view.sun.xyz);
    let height = min(view.air_eye.x, view.air_eye.y);
    var haze = Haze(vec3f(0.0), vec3f(1.0));
    var before = 0.0;
    for (var z = 0u; z < size.z; z++) {
        let part = (f32(z) + 0.5) / f32(size.z);
        let now = part * part * view.air_eye.z;
        haze = add_piece(haze, height, rise, sun_rise, c, (before + now) * 0.5, now - before);
        before = now;
        textureStore(far_out, vec3u(id.xy, z), vec4f(haze.light, dot(haze.clear, vec3f(1.0 / 3.0))));
    }
}

// What falls on a surface that faces up, down, towards the sun, away from it, and across.
@compute @workgroup_size(1)
fn find_sides() {
    let size = vec2f(textureDimensions(dome_in));
    let half = size.y * 0.5;
    let low = horizon_low(view.air_eye.x);
    var sums = array<vec3f, 6>();
    // The clouds are lit by this. With themselves in it they would make each other brighter and brighter.
    var bare = array<vec3f, 2>();
    var totals = array<f32, 6>();
    for (var y = 0; y < 24; y++) {
        let rise = 1.0 - 2.0 * (f32(y) + 0.5) / 24.0;
        let lift = asin(rise) - low;
        let share = sqrt(clamp(select(-lift / (PI * 0.5 + low), lift / (PI * 0.5 - low), lift >= 0.0), 0.0, 1.0));
        let row = select(half - 0.5 - share * (half - 1.0), half + 0.5 + share * (half - 1.0), lift >= 0.0) / size.y;
        let flat = sqrt(1.0 - rise * rise);
        for (var x = 0; x < 32; x++) {
            // The far half of the sky is the mirror of this one, but its clouds are not.
            let around = (f32(x) + 0.5) / 16.0;
            var found = textureSampleLevel(dome_in, smooth_air, vec2f(min(around, 2.0 - around), row), 0.0).rgb;
            let way = vec3f(rise, flat * cos(around * PI), flat * sin(around * PI));
            bare[select(1, 0, rise > 0.0)] += found * abs(rise);
            if (has_clouds()) {
                let clouds = textureSampleLevel(cloud_dome, smooth_air, vec2f(around * 0.5, row * CLOUD_ROWS / size.y), 0.0);
                found = found * clouds.a + clouds.rgb;
            }
            for (var i = 0; i < 6; i++) {
                let axis = way[i / 2] * select(1.0, -1.0, (i & 1) == 1);
                let weight = select(max(axis, 0.0), abs(axis) * 0.5, i >= 4);
                sums[i] += found * weight;
                totals[i] += weight;
            }
        }
    }
    for (var i = 0; i < 6; i++) { sides_out[i] = vec4f(sums[i] / max(totals[i], 1e-4), 1.0); }
    for (var i = 0; i < 2; i++) { sides_out[6 + i] = vec4f(bare[i] / max(totals[i], 1e-4), 1.0); }
}
