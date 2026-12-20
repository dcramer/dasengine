// Paints what the first pass found to be visible, and then what can be seen through.

const AIR_REACH = 70.0;

fn lines_at(q: vec3f, pixel: vec3f, facing: vec3f) -> f32 {
    let near = abs(fract(q - 0.5) - 0.5) / max(pixel * 1.2, vec3f(1e-5));
    let use_axis = vec3f(1.0) - step(vec3f(0.7), abs(facing));
    let strength = (1.0 - min(near, vec3f(1.0))) * use_axis * (1.0 - smoothstep(vec3f(0.2), vec3f(0.6), pixel));
    return max(strength.x, max(strength.y, strength.z));
}

struct Painted {
    @location(0) light: vec4f,
    @location(1) mirrors: vec4f,   // a: how many metres a ray went, or 0. See `Apart`
    @location(2) part: vec4f,      // how much of that reaches the eye, and how rough the mirror is
}

@fragment
fn paint(p: Point) -> Painted {
    is_apart = true;
    let glow = more_of(p.mix.xyz, p.stuff.w, dpdx(p.mix.xy), dpdy(p.mix.xy));
    let glow_known = p.mix.z > 0.5 && p.stuff.w < 254.0;
    let pixel = fwidth(p.inside);
    let plain_n = normalize(p.facing);
    var s = surface(p, plain_n);
    let size = vec2f(view.right.w, view.up.w);
    let uv = p.screen.xy / size;
    if (i32(p.stuff.w + 0.5) == LEAF) {
        // Leaves shine as if they were the skin of a round crown, so some would face away from the eye that sees them.
        let v = -normalize(p.at);
        s.n = normalize(s.n + v * max(0.35 - dot(s.n, v), 0.0));
        shine = 0.3;
    }
    var color = p.color * s.tint;
    if (i32(p.stuff.w + 0.5) == LEAF && p.mix.w > 0.0) {
        // No two leaves are the same, and each has a line along its middle.
        color *= 0.78 + 0.44 * fract(sin(leaf_of(p.mix) * 12.9898 + p.mix.z * 78.233) * 43758.5453);
    }
    if (p.lines > 0.0) {
        color *= 1.0 - 0.5 * lines_at(p.inside / p.lines, pixel / p.lines, p.inside_facing);
    }
    // The shade was worked out at half size. Its nearest neighbours in depth know best.
    let far = length(p.at);
    let open = open_at(uv, dot(p.at, view.forward.xyz)) * s.dirt;
    let noise = grain(p.screen.xy, view.numbers.z);
    if (has_rain()) {
        let leaf = i32(p.stuff.w + 0.5) == LEAF;
        let wet = wetted(p.at, plain_n, s.n, color, s.roughness, s.metal, max(pixel.x, max(pixel.y, pixel.z)), noise, select(1.0, 0.0, leaf));
        color = wet.color;
        s.n = wet.n;
        s.roughness = wet.roughness;
    }
    // A little roughness for what is too small to see, or it would sparkle.
    let bend = max(dot(dpdx_n(s.n), dpdx_n(s.n)), dot(dpdy_n(s.n), dpdy_n(s.n)));
    let roughness = clamp(sqrt(s.roughness * s.roughness + min(bend * 0.5, 0.2)), 0.05, 1.0);
    let kind = i32(p.stuff.w + 0.5);
    var more = vec4f(0.0);
    if (kind >= LAYERED && kind < SKIN) { more = layered[kind - LAYERED].more * (1.0 - s.covered); }
    if (kind >= SKIN && f32(kind) < GROUND) { more.z = max(p.mix.w, 0.0); }
    coat = more.x;
    softness = more.z;
    if (kind == LEAF) { thin = vec3f(1.25, 1.15, 0.45) * 0.55; }
    var light = lit(p.at, s.n, plain_n, color, s.metal, roughness, uv, noise, open);
    let rim = 1.0 - max(dot(s.n, -p.at / max(far, 1e-4)), 0.0);
    let fuzz = 1.0 + more.y * 2.5 * rim * rim * rim;
    light *= fuzz;
    if ((kind == LEAF || more.z > 0.0) && view.sun.w > 0.0) {
        let straight = dot(s.n, view.sun.xyz);
        // A leaf with the sun behind it glows in a warmer green.
        var through = thin * max(-straight, 0.0) + vec3f(1.25, 1.15, 0.45) * (0.1 * pow(max(dot(p.at / max(far, 1e-4), view.sun.xyz), 0.0), 8.0));
        if (kind != LEAF) {
            // Light goes in where the sun shines and comes out a little further on, and mostly red does.
            through = come_through(straight);
        }
        light += color * through * sun_light(p.at) * sun_reaching(p.at, plain_n * select(1.0, -1.0, kind == LEAF), noise, 4) * open;
    }
    light += select(color, glow.rgb, p.stuff.w >= f32(SKIN) && glow_known) * p.stuff.z;
    // What is mirrored gets through the same air, but the light of the air itself counts once.
    let own_air = through_air(vec3f(0.0), uv, far);
    let through = through_air(vec3f(1.0), uv, far) - own_air;
    let part = max(apart.part * fuzz * through, vec3f(0.0));
    return Painted(vec4f(min(light * through + own_air, vec3f(1000.0)), 1.0), vec4f(min(apart.seen, vec3f(100.0)), apart.followed), vec4f(part, roughness));
}

// Glass: what is behind it, and over that what it mirrors, its own dust and the light of lamps on it.
@fragment
fn paint_clear(p: Point) -> @location(0) vec4f {
    let plain_n = normalize(p.facing);
    let s = surface(p, plain_n);
    let uv = p.screen.xy / vec2f(view.right.w, view.up.w);
    let far = length(p.at);
    let mirror = max(mirror_strength(vec3f(0.04), s.roughness, max(dot(s.n, -p.at / max(far, 1e-4)), 1e-3)).x, 0.0);
    let hides = 1.0 - clamp(-p.lines, 0.0, 1.0) * (1.0 - clamp(mirror, 0.0, 1.0));
    let color = p.color * s.tint;
    let dust = color * (1.0 + p.lines);
    let light = lit(p.at, s.n, plain_n, dust, 0.0, s.roughness, uv, grain(p.screen.xy, view.numbers.z), 1.0) + color * p.stuff.z;
    let slice = sqrt(clamp(far / AIR_REACH, 0.0, 1.0));
    let there = textureSampleLevel(air, smooth_, vec3f(uv, slice), 0.0);
    return vec4f(min(light * there.a + there.rgb * hides, vec3f(1000.0)), hides);
}

fn dpdx_n(n: vec3f) -> vec3f { return dpdx(n); }
fn dpdy_n(n: vec3f) -> vec3f { return dpdy(n); }

fn open_at(uv: vec2f, depth: f32) -> f32 {
    let size = vec2f(textureDimensions(shade));
    let q = uv * size - 0.5;
    let base = floor(q);
    let part = q - base;
    var sum = 0.0;
    var total = 1e-4;
    for (var i = 0; i < 4; i++) {
        let corner = vec2f(f32(i & 1), f32(i >> 1));
        let found = textureLoad(shade, clamp(vec2i(base + corner), vec2i(0), vec2i(size) - 1), 0);
        let near = mix(1.0 - part, part, corner);
        let weight = (near.x * near.y + 0.01) * exp(-abs(found.g - depth) / (0.04 * depth + 0.02));
        sum += found.r * weight;
        total += weight;
    }
    return (sum + 1e-4) / total;
}

struct Behind { @builtin(position) screen: vec4f, @location(0) direction: vec3f }

@vertex
fn cover(@builtin(vertex_index) i: u32) -> Behind {
    let corner = vec2f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0);
    return Behind(vec4f(corner, 0.0, 1.0), view.forward.xyz + view.right.xyz * corner.x + view.up.xyz * corner.y);
}

// Smooth noise from 0 to 1.
fn cloudy(p: vec3f) -> f32 {
    let cell = vec3i(floor(p));
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    var sum = 0.0;
    for (var i = 0; i < 8; i++) {
        let corner = vec3i(i & 1, (i >> 1) & 1, i >> 2);
        let at = cell + corner + 4096;
        var seed = mixed(u32(at.x)) ^ mixed(u32(at.y) * 7u) ^ mixed(u32(at.z) * 13u);
        let near = select(1.0 - s, s, corner == vec3i(1));
        sum += chance(&seed) * near.x * near.y * near.z;
    }
    return sum;
}

// A world in the sky. The last number is how much it hides what is behind it.
fn globe_at(direction: vec3f) -> vec4f {
    let wide = view.globe.w;
    let along = dot(direction, view.globe.xyz);
    let inner = along * along - 1.0 + wide * wide;
    // Its air reaches a little further.
    let off = sqrt(max(1.0 - along * along, 0.0)) / wide;
    if (along <= 0.0 || off > 1.12) { return vec4f(0.0); }
    let sun = view.sun.xyz;
    let sun_color = view.sun_color.rgb;
    if (inner <= 0.0) {
        let side = normalize(direction - view.globe.xyz * along);
        let thin = exp(-(off - 1.0) * 38.0) * smoothstep(1.12, 1.04, off);
        return vec4f(view.globe_air.rgb * sun_color * thin * smoothstep(-0.35, 0.6, dot(side, sun)) * 1.3, 0.0);
    }
    let n = (direction * (along - sqrt(inner)) - view.globe.xyz) / wide;
    let back = vec4f(-view.sky_turn.xyz, view.sky_turn.w);
    let q = turned(back, n);
    let slow = cloudy(q * vec3f(3.0, 3.0, 3.0) + 7.0);
    let fine = cloudy(q * 11.0 + slow * 2.0) * 0.55 + cloudy(q * 27.0 + slow * 3.0) * 0.30 + cloudy(q * 63.0) * 0.15;
    // Bands bend where storms are.
    let band = cloudy(vec3f(2.0, q.y * 13.0 + (slow - 0.5) * 1.6 + (fine - 0.5) * 0.7, 5.0));
    let streak = cloudy(vec3f(q.x * 6.0, q.y * 46.0 + fine * 2.0, q.z * 6.0));
    let gas = mix(0.45, 1.35, band) * mix(0.8, 1.15, streak);
    let land = mix(0.35, 1.4, smoothstep(0.35, 0.68, fine * 0.6 + slow * 0.4));
    var color = view.globe_color.rgb * mix(land, gas, view.globe_color.w);
    color = mix(color, vec3f(bright(color)) * vec3f(1.05, 0.92, 0.8), 0.45 * streak * view.globe_color.w);
    let day = smoothstep(-0.08, 0.35, dot(n, sun)) * max(dot(n, sun) * 0.8 + 0.2, 0.0);
    let rim = pow(1.0 - max(dot(n, -direction), 0.0), 3.0);
    let lit = color * day + view.globe_air.rgb * rim * smoothstep(-0.25, 0.4, dot(n, sun)) * 0.9;
    return vec4f(lit * sun_color, 1.0);
}

@fragment
fn paint_sky(p: Behind) -> Painted {
    let direction = normalize(p.direction);
    let towards = max(dot(direction, view.sun.xyz), 0.0);
    // The wide glow is light in the air. Without a bright sky there is none, and only the eye adds a little.
    let air = select(clamp(view.sun_color.w, 0.0, 1.0), 0.25, has_air());
    let glare = pow(towards, 2500.0) * 1.5 * (1.0 - air) + (pow(towards, 300.0) * 0.6 + pow(towards, 12.0) * 0.08) * air;
    let disc = smoothstep(0.99985, 0.99992, towards) * 40.0 + glare;
    let own = sun_light(vec3f(0.0)) / max(view.sun.w, 1e-3);
    var color = bare_sky(direction) + own * disc * min(view.sun.w, 1.0);
    var clear = 1.0;
    if (view.globe.w > 0.0 && !has_air()) {
        let world = globe_at(direction);
        color = color * (1.0 - world.a) + world.rgb;
        clear = 1.0 - world.a;
    }
    // Stars, where the sky itself is dark.
    let dark = clear * (1.0 - clamp(bright(color) * 12.0, 0.0, 1.0));
    if (dark * view.above.w > 0.0) {
        let q = turned(vec4f(-view.sky_turn.xyz, view.sky_turn.w), direction) * 220.0;
        let cell = floor(q);
        var seed = mixed(u32(i32(cell.x) + 4096)) ^ mixed(u32(i32(cell.y) + 9000) * 7u) ^ mixed(u32(i32(cell.z) + 20000) * 13u);
        let there = vec3f(chance(&seed), chance(&seed), chance(&seed));
        let size = chance(&seed);
        let off = length(q - cell - there);
        color += dark * vec3f(0.9, 0.95, 1.0) * smoothstep(0.24, 0.0, off) * pow(size, 40.0) * 8.0 * view.above.w;
    }
    return Painted(vec4f(through_near(color, p.screen.xy / vec2f(view.right.w, view.up.w), 1000.0), 1.0), vec4f(0.0), vec4f(0.0));
}

// ---- smoke, sparks and flashes ----

struct Puff {
    at: vec4f,        // w: size
    color: vec4f,     // w: how much it hides
    way: vec4f,       // sparks: how far they stretch. w: turn
    more: vec4f,      // glow, kind, seed, softness against walls in metres
}
@group(3) @binding(0) var<storage, read> puffs: array<Puff>;

const SMOKE = 0u;
const SPARK = 1u;
const FLASH = 2u;
const FLAME = 3u;

struct PuffPoint {
    @builtin(position) screen: vec4f,
    @location(0) at: vec3f,
    @location(1) uv: vec2f,
    @location(2) @interpolate(flat) which: u32,
    @location(3) around: vec3f,
}

// Half the width of a spark or a bullet's streak, for each metre to it. It is about two pixels.
const STREAK_WIDTH = 0.004;

@vertex
fn puff_point(@builtin(vertex_index) i: u32, @builtin(instance_index) which: u32) -> PuffPoint {
    let puff = puffs[which];
    var xs = array(-1.0, 1.0, -1.0, 1.0, 1.0, -1.0);
    var ys = array(-1.0, -1.0, 1.0, -1.0, 1.0, 1.0);
    let corner = vec2f(xs[i], ys[i]);
    let kind = u32(puff.more.y);
    var right = normalize(view.right.xyz);
    var up = normalize(view.up.xyz);
    var middle = puff.at.xyz;
    var size = puff.at.w;
    if (kind == SPARK) {
        size = min(size, max(dot(middle, view.forward.xyz), 0.06) * STREAK_WIDTH);
        let along = puff.way.xyz;
        let long = max(length(along), 1e-4);
        up = along * 0.5 / size + along / long;
        right = normalize(cross(along, middle) + vec3f(1e-6));
    }
    if (kind == FLAME) {
        up = puff.way.xyz * 0.5 / puff.at.w;
        right = normalize(cross(puff.way.xyz, middle) + vec3f(1e-6));
    }
    let c = cos(puff.way.w);
    let s = sin(puff.way.w);
    let q = select(vec2f(corner.x * c - corner.y * s, corner.x * s + corner.y * c), corner, kind == SPARK || kind == FLAME);
    let at = middle + (right * q.x + up * q.y) * size;
    var around = vec3f(0.0);
    if (kind == SMOKE) {
        around = bounced(middle, vec3f(0.0, 1.0, 0.0), 0.0) * 0.5 + bounced(middle, vec3f(0.0, -1.0, 0.0), 0.0) * 0.5;
        for (var l = 0u; l < min(u32(view.numbers.x), 256u); l++) {
            let lamp = lamps[l];
            let l = lamp_at(lamp, middle);
            if (l.w <= 0.0) { continue; }
            // Walls stop the light, and so does smoke that is nearer to the lamp. A puff must not do that to itself.
            let away = min(puff.at.w * 0.6, length(lamp.at.xyz - middle) * 0.5);
            around += lamp.color.rgb * l.w * 0.35 * lamp_reaching(lamp, middle + l.xyz * away, vec3f(0.0), 0.5, 6);
        }
        // The sun shines through it, and most of that goes on ahead. So smoke before the sun is bright.
        let ahead = dot(normalize(middle), view.sun.xyz);
        let onward = 0.84 / pow(1.16 - 0.8 * ahead, 1.5);
        // Smoke nearer to the sun takes some of it away. A puff must not do that to itself, so this asks before it.
        let sun = view.sun.xyz;
        let before = middle + (at - middle) * 0.5 + sun * puff.at.w * 0.5;
        let across = normalize(cross(sun, select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(sun.y) > 0.9))) * puff.at.w * 0.4;
        let along = cross(across, sun);
        var lit = 0.0;
        for (var k = 0; k < 8; k++) {
            let way = f32(k) * 2.39996323;
            lit += sun_reaching(before + (across * cos(way) + along * sin(way)) * sqrt((f32(k) + 0.5) / 8.0), vec3f(0.0), 0.5, 2);
        }
        around += sun_light(middle) * lit / 8.0 * 0.25 * onward;
    }
    return PuffPoint(view.to_screen * vec4f(at, 1.0), at, corner, which, around);
}

fn wobble(p: vec2f, seed: f32) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    var v = array<f32, 4>();
    for (var k = 0u; k < 4u; k++) {
        let c = i + vec2f(f32(k & 1u), f32(k >> 1u));
        v[k] = fract(sin(dot(c, vec2f(127.1, 311.7)) + seed * 17.0) * 43758.5453);
    }
    return mix(mix(v[0], v[1], u.x), mix(v[2], v[3], u.x), u.y);
}

/// How hot a flame is at a point, from 0 to 1. `uv` goes from -1 to 1, and up.
fn flame(uv: vec2f, seconds: f32, seed: f32) -> f32 {
    let h = uv.y * 0.5 + 0.5;
    let t = seconds * (1.0 + 0.25 * sin(seed * 9.0));
    let low = seed * 31.7;
    // Large tongues that sway, and small ones that tear off them. All of it runs upwards, and faster higher up.
    let sway = wobble(vec2f(uv.x * 0.9 + low, h * 1.3 - t * 1.5), 3.0) - 0.5;
    let x = uv.x + sway * 1.1 * h;
    let tongues = wobble(vec2f(x * 2.4 + low, h * 1.7 - t * 2.6), 5.0);
    let threads = wobble(vec2f(x * 5.5 - low, h * 3.4 - t * 4.3), 7.0);
    let wide = pow(1.0 - h, 0.55) * 0.86;
    let body = 1.0 - abs(x) / max(wide, 0.02);
    let fine = wobble(vec2f(x * 11.0 + low, h * 6.0 - t * 6.0), 11.0);
    let torn = (fine - 0.5) * 0.45 * h + (tongues - 0.5) * (0.5 + 1.5 * h) + (threads - 0.5) * (0.25 + 0.9 * h);
    return clamp(body * 1.15 + torn - h * 0.30, 0.0, 1.0) * smoothstep(1.0, 0.86, h) * smoothstep(0.0, 0.24, h + (tongues - 0.5) * 0.12);
}

@fragment
fn paint_puff(p: PuffPoint) -> @location(0) vec4f {
    let puff = puffs[p.which];
    let kind = u32(puff.more.y);
    let size = vec2f(view.right.w, view.up.w);
    let uv = p.screen.xy / size;
    let far = dot(p.at, view.forward.xyz);
    let behind = view.forward.w / max(textureLoad(depths, vec2i(p.screen.xy), 0), 1e-7);
    if (behind < far) { discard; }
    let soft = clamp((behind - far) / max(puff.more.w, 1e-3), 0.0, 1.0);
    let r = length(p.uv);
    let seed = puff.more.z;
    var alpha = 0.0;
    var color = linear(puff.color.rgb);
    var light = vec3f(0.0);
    if (kind == SMOKE) {
        let cloud = wobble(p.uv * 1.7 + seed, seed) * 0.55 + wobble(p.uv * 4.1 - seed, seed + 1.0) * 0.3 + wobble(p.uv * 9.0, seed + 2.0) * 0.15;
        // An eye inside of a large one has only a part of it before itself.
        let before_us = smoothstep(0.05, 0.4 + puff.at.w * 0.9, far);
        alpha = smoothstep(1.0, 0.1, r + (cloud - 0.5) * 0.9) * puff.color.a * soft * before_us;
        light = color * (p.around + puff.more.x) * alpha;
    } else if (kind == SPARK) {
        let thin = max(1.0 - abs(p.uv.x), 0.0);
        let ends = 1.0 - pow(abs(p.uv.y), 4.0);
        light = color * puff.more.x * thin * thin * ends * soft;
        alpha = 0.0;
    } else if (kind == FLAME) {
        let hot = flame(p.uv, puff.way.w, seed);
        // Soot glows dark red where it cools, then orange, and nearly white in the middle.
        let glows = mix(vec3f(0.50, 0.035, 0.002), vec3f(1.0, 0.20, 0.014), smoothstep(0.05, 0.55, hot));
        let white = mix(glows, vec3f(1.0, 0.47, 0.09), smoothstep(0.55, 1.0, hot));
        // Whoever stands in it sees past what is right before the eye.
        let there = soft * puff.color.a * smoothstep(0.4, 2.2, far);
        light = color * white * puff.more.x * hot * (0.35 + 1.3 * hot) * there;
        alpha = 0.35 * smoothstep(0.0, 0.5, hot) * there;
    } else {
        let around = atan2(p.uv.y, p.uv.x);
        let star = 0.45 + 0.55 * pow(abs(cos(around * 2.5 + seed)), 6.0) * wobble(vec2f(around * 2.0, seed), seed);
        let core = pow(max(1.0 - r / star, 0.0), 1.6) + 0.6 * pow(max(1.0 - r, 0.0), 4.0);
        light = color * puff.more.x * core * soft;
    }
    let there = textureSampleLevel(air, smooth_, vec3f(uv, sqrt(clamp(length(p.at) / AIR_REACH, 0.0, 1.0))), 0.0);
    return vec4f(light * there.a + there.rgb * alpha, alpha);
}
