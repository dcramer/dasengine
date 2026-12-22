// Shadows and lamps. Needs `view`, `lamps`, `near_lamps`, `lamp_maps`, `sun_maps` and `compare`.

const TILE = 256.0;
const TILES = 16.0;
const FINE_LAMPS = 40.0;
const LAMP_NEAR = 0.05;

// Which of the six maps of a lamp a direction falls in, and where.
fn cube_face(d: vec3f) -> vec4f {
    let a = abs(d);
    if (a.x >= a.y && a.x >= a.z) {
        return select(vec4f(1.0, -d.z, d.y, a.x), vec4f(0.0, d.z, d.y, a.x), d.x > 0.0);
    } else if (a.y >= a.z) {
        return select(vec4f(3.0, -d.x, d.z, a.y), vec4f(2.0, d.x, d.z, a.y), d.y > 0.0);
    }
    return select(vec4f(5.0, d.x, d.y, a.z), vec4f(4.0, -d.x, d.y, a.z), d.z > 0.0);
}

fn lamp_reaching(lamp: Lamp, at: vec3f, n: vec3f, noise: f32, taps: i32) -> f32 {
    if (lamp.color.w < 0.0) { return 1.0; }
    // See `Aim` and `Lamps::plan` in lamps.rs.
    let narrow = lamp.aim.w > 0.0;
    var face = vec4f(0.0);
    // The first ones have large maps, and all others small ones beside those. See `corner_of` in lamps.rs.
    let small = lamp.color.w - FINE_LAMPS;
    let tile = select(TILE, TILE * 0.5, small >= 0.0);
    var side = tile;
    // Off the surface by about a pixel of the map.
    let d = at + n * select(0.035, 0.06, small >= 0.0) - lamp.at.xyz;
    if (narrow) {
        let right = normalize(cross(lamp.aim.xyz, select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(lamp.aim.y) > 0.9)));
        face = vec4f(0.0, vec2f(dot(d, right), dot(d, cross(right, lamp.aim.xyz))) / lamp.aim.w, dot(d, lamp.aim.xyz));
        side = tile * 2.0;
    } else {
        face = cube_face(d);
    }
    let depth = face.w;
    if (depth < LAMP_NEAR * 2.0) { return 1.0; }
    let far = lamp.at.w;
    let z = (far - far * LAMP_NEAR / depth) / (far - LAMP_NEAR) - 0.0006 / depth;
    let number = select(lamp.color.w, small, small >= 0.0);
    let across = select(5.0, 10.0, small >= 0.0);
    let slot = vec2f(number % across, floor(number / across)) * vec2f(3.0, 2.0);
    let corner = (slot + vec2f(face.x % 3.0, floor(face.x / 3.0))) * tile + vec2f(select(0.0, TILE * TILES, small >= 0.0), 0.0);
    let middle = (vec2f(face.y, -face.z) / depth * 0.5 + 0.5) * side;
    // Lamps are not points, so shadows are softer further away from what casts them. A fixed softness is close.
    var lit = 0.0;
    for (var i = 0; i < taps; i++) {
        let around = (f32(i) + noise) * 2.39996323;
        let out = sqrt((f32(i) + 0.5) / f32(taps)) * 2.2;
        let p = clamp(middle + vec2f(cos(around), sin(around)) * out, vec2f(0.75), vec2f(side - 0.75));
        lit += textureSampleCompareLevel(lamp_maps, compare, (corner + p) / (TILE * TILES * vec2f(2.0, 1.0)), z);
    }
    return lit / f32(taps);
}

fn sun_reaching(at: vec3f, n: vec3f, noise: f32, taps: i32) -> f32 {
    if (view.sun.w <= 0.0) { return 0.0; }
    // How far off the surface each map is asked, about one of its pixels.
    var off = array<f32, 4>(0.03, 0.09, 0.15, 1.6);
    for (var map = 0u; map < 4u; map++) {
        let p = view.sun_maps[map] * vec4f(at + n * off[map], 1.0);
        let uv = p.xy * vec2f(0.5, -0.5) + 0.5;
        // Each map goes over into the next, or there would be a line on the ground.
        let edge = 0.01 + 0.05 * noise;
        if (any(uv < vec2f(edge)) || any(uv > vec2f(1.0 - edge)) || p.z > 1.0) { continue; }
        var lit = 0.0;
        for (var i = 0; i < taps; i++) {
            let around = (f32(i) + noise) * 2.39996323;
            let out = sqrt((f32(i) + 0.5) / f32(taps)) * (2.4 / f32(1u + map)) / 2048.0;
            lit += textureSampleCompareLevel(sun_shadows, compare, uv + vec2f(cos(around), sin(around)) * out, map, p.z);
        }
        return lit / f32(taps);
    }
    return 1.0;
}

// How much of a lamp's light arrives in the open, and from where.
fn lamp_at(lamp: Lamp, at: vec3f) -> vec4f {
    let to = lamp.at.xyz - at;
    let far2 = dot(to, to);
    let reach = lamp.at.w;
    if (far2 >= reach * reach) { return vec4f(0.0); }
    let way = to / sqrt(max(far2, 1e-5));
    let part = far2 / (reach * reach);
    let fade = max(1.0 - part * part, 0.0);
    let cone = beam(lamp, dot(-way, lamp.way.xyz));
    // What throws light one way has a mirror behind it, as wide as a hand or a plate. So close by it is no point, and a wall
    // right in front of a torch is not burnt white.
    let wide = select(0.0, 0.25, lamp.way.w > -1.5);
    return vec4f(way, cone * fade * fade / max(far2 + wide + lamp.more.z * lamp.more.z + lamp.more.w * lamp.more.w, 0.04));
}

// A beam that somebody looks along is as useful on a floor as on a wall. A floor is dark, and its light falls flat on it. It
// is worked out for every point, so it does not matter what the middle of the beam falls on.
fn on_floors(lamp: Lamp, n: vec3f, straight: f32) -> f32 {
    if (lamp.more.w <= 0.0) { return 1.0; }
    let floor_ = smoothstep(0.6, 0.9, dot(n, view.sky_up.xyz));
    return mix(1.0, 2.6 / max(straight, 0.35), floor_);
}
