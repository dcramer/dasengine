// Air around a round world: how much there is at each height, and what it does to sunlight.
// Needs `view`, `thin_map`, `spread_map` and `smooth_air`.
//
// Heights are above the ground and not from the middle, because on a large world the difference of two distances from
// the middle is far too rough. `rise` is the cosine between a ray and up where it starts.

// How many rows the map of the sky's clouds has. See CLOUD_DOME in renderer.rs.
const CLOUD_ROWS = 64.0;

fn has_air() -> bool { return view.world.w > 0.0; }

// How high a ray is after `far` metres.
fn height_on(height: f32, rise: f32, far: f32) -> f32 {
    let r = view.world.w + height;
    let more = (2.0 * r * rise + far) * far;
    return height + more / (sqrt(max(r * r + more, 0.0)) + r);
}

// Metres to the end of the air, for a ray that starts in it.
fn to_top(height: f32, rise: f32) -> f32 {
    let b = (view.world.w + height) * rise;
    let c = (height - view.air_eye.y) * (2.0 * view.world.w + height + view.air_eye.y);
    let root = sqrt(max(b * b - c, 0.0));
    return select(root - b, -c / max(b + root, 1e-6), b > 0.0);
}

// Metres to the ground, or -1.
fn to_ground(height: f32, rise: f32) -> f32 {
    let b = (view.world.w + height) * rise;
    let c = height * (2.0 * view.world.w + height);
    let square = b * b - c;
    if (b >= 0.0 || square < 0.0) { return -1.0; }
    return max(c / (sqrt(square) - b), 0.0);
}

// Where the map of thinning keeps a ray. It is finest where the ray is almost level.
fn thin_spot(height: f32, rise: f32) -> vec2f {
    let top = view.air_eye.y;
    let h = clamp(height, 0.0, top);
    let whole = sqrt(top * (2.0 * view.world.w + top));
    let level = sqrt(h * (2.0 * view.world.w + h));
    let least = top - h;
    let spot = vec2f((to_top(h, rise) - least) / max(level + whole - least, 1e-3), level / whole);
    let size = vec2f(textureDimensions(thin_map));
    return (clamp(spot, vec2f(0.0), vec2f(1.0)) * (size - 1.0) + 0.5) / size;
}

// What is left of the sun's light at a height, with `rise` towards the sun. Nothing in the world's own shadow.
fn sun_left(height: f32, rise: f32) -> vec3f {
    let h = max(height, 0.0);
    let edge = -sqrt(h * (2.0 * view.world.w + h)) / (view.world.w + h);
    let seen = smoothstep(-0.012, 0.008, rise - edge);
    if (seen <= 0.0) { return vec3f(0.0); }
    if (h >= view.air_eye.y) {
        // From outside it can still go through the air at the world's edge.
        let b = (view.world.w + h) * rise;
        let c = (h - view.air_eye.y) * (2.0 * view.world.w + h + view.air_eye.y);
        if (b >= 0.0 || b * b < c) { return vec3f(seen); }
        let into = -b - sqrt(b * b - c);
        let r = view.world.w + view.air_eye.y;
        return textureSampleLevel(thin_map, smooth_air, thin_spot(view.air_eye.y, (into + b) / r), 0.0).rgb * seen;
    }
    return textureSampleLevel(thin_map, smooth_air, thin_spot(h, rise), 0.0).rgb * seen;
}

// Light that was scattered more than once, which comes from everywhere.
fn spread_at(height: f32, rise: f32) -> vec3f {
    let size = vec2f(textureDimensions(spread_map));
    let spot = clamp(vec2f(rise * 0.5 + 0.5, height / view.air_eye.y), vec2f(0.0), vec2f(1.0));
    return textureSampleLevel(spread_map, smooth_air, (spot * (size - 1.0) + 0.5) / size, 0.0).rgb;
}

// How much of the light one metre scatters: air in the first three, dust in the last.
fn thick_at(height: f32) -> vec4f {
    let h = max(height, 0.0);
    return vec4f(view.air_blue.rgb * exp(-h * view.air_blue.w), view.air_dust.w * exp(-h * view.air_eye.w));
}

struct Haze { light: vec3f, clear: vec3f }

// One piece of a ray through the air. `c` is the cosine between the ray and the sun.
fn add_piece(haze: Haze, height: f32, rise: f32, sun_rise: f32, c: f32, far: f32, long: f32) -> Haze {
    let r = view.world.w + height;
    let h = height_on(height, rise, far);
    let up_sun = (r * sun_rise + far * c) / (view.world.w + h);
    let thick = thick_at(h);
    let dust = view.air_dust.rgb * thick.w;
    let all = thick.rgb + vec3f(thick.w);
    let g = 0.78;
    let forward = 0.25 * (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * c, 1.5);
    let sun = view.sun_color.rgb * view.sun.w;
    let found = sun * ((thick.rgb * 0.1875 * (1.0 + c * c) + dust * forward) * sun_left(h, up_sun) + (thick.rgb + dust) * spread_at(h, up_sun));
    let passes = exp(-all * long);
    let light = haze.light + haze.clear * found * (1.0 - passes) / max(all, vec3f(1e-9));
    return Haze(light, haze.clear * passes);
}

// The light that the ground itself sends up, where a ray ends on it.
fn ground_light(height: f32, rise: f32, sun_rise: f32, c: f32, far: f32) -> vec3f {
    let up_sun = ((view.world.w + height) * sun_rise + far * c) / view.world.w;
    let sun = view.sun_color.rgb * view.sun.w;
    let left = sun_left(0.0, up_sun);
    // About half of what the air took from the sun comes down as well.
    return view.ground.rgb * sun * (left * max(up_sun, 0.0) + 0.5 * (1.0 - left) * smoothstep(-0.15, 0.5, up_sun) * 0.6);
}

// A whole ray to the ground, the end of the air or `until`. It may start outside.
fn through_all(height: f32, rise: f32, sun_rise: f32, c: f32, until: f32, steps: i32, noise: f32) -> Haze {
    var haze = Haze(vec3f(0.0), vec3f(1.0));
    var start = 0.0;
    var end = 0.0;
    if (height > view.air_eye.y) {
        let b = (view.world.w + height) * rise;
        let c1 = (height - view.air_eye.y) * (2.0 * view.world.w + height + view.air_eye.y);
        let square = b * b - c1;
        if (b >= 0.0 || square <= 0.0) { return haze; }
        start = c1 / (sqrt(square) - b);
        end = sqrt(square) - b;
    } else {
        end = to_top(height, rise);
    }
    let ground = to_ground(height, rise);
    if (ground >= 0.0) { end = min(end, ground); }
    end = min(end, until);
    if (end <= start) { return haze; }
    // Shorter pieces where the ray starts, if that is in the air, because that is where it is thickest.
    let inside = start == 0.0;
    var before = 0.0;
    for (var i = 0; i < steps; i++) {
        let part = f32(i + 1) / f32(steps);
        let now = select(part, part * part, inside);
        let long = (now - before) * (end - start);
        haze = add_piece(haze, height, rise, sun_rise, c, start + before * (end - start) + long * noise, long);
        before = now;
    }
    if (ground >= 0.0 && ground <= until) {
        haze.light += haze.clear * ground_light(height, rise, sun_rise, c, ground);
        haze.clear = vec3f(0.0);
    }
    return haze;
}

// The eye's own up, and the level direction towards the sun.
fn eye_up() -> vec3f { return -normalize(view.world.xyz); }
fn eye_sunward() -> vec3f {
    let up = eye_up();
    let level = view.sun.xyz - up * dot(up, view.sun.xyz);
    let other = cross(up, select(vec3f(1.0, 0.0, 0.0), vec3f(0.0, 0.0, 1.0), abs(up.x) > 0.7));
    return normalize(select(level, other, dot(level, level) < 1e-6));
}

// The elevation of the horizon, which is 0 or less.
fn horizon_low(height: f32) -> f32 {
    let h = max(height, 0.0);
    return -atan2(sqrt(h * (2.0 * view.world.w + h)), view.world.w);
}

fn has_clouds() -> bool { return view.cloud_look.z > 0.0; }

// Clouds do nothing to what is above them, such as the next planet.
fn above_clouds(at: vec3f) -> bool {
    return has_clouds() && length(at - view.world.xyz) - view.world.w > view.cloud.y;
}

// The two directions across the sun's, for the map of the clouds' shadows.
fn cloud_axes() -> mat2x3f {
    let sun = view.sun.xyz;
    let across = normalize(cross(sun, select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(sun.y) > 0.9)));
    return mat2x3f(across, cross(across, sun));
}
