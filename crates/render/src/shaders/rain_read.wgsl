// Where rain arrives, and what it does to a surface. Needs `view`, `sun_shadows` and `compare`. The last of the maps
// looks straight down from above, so what it sees gets wet.

const RAIN_MAP = 3u;
const RAIN_DEEP = 400.0;     // as SUN_DEPTH in renderer.rs

fn has_rain() -> bool { return view.rain.x + view.rain.y > 0.0; }

fn on_rain_map(at: vec3f) -> vec3f {
    let p = view.sun_maps[RAIN_MAP] * vec4f(at, 1.0);
    return vec3f(p.xy * vec2f(0.5, -0.5) + 0.5, p.z);
}

// How much of the sky's water arrives at a point: 0 under a roof, 1 in the open. Its edge is as wide as rain that falls
// a little aslant makes it.
fn rained_on(at: vec3f, n: vec3f, noise: f32, taps: i32) -> f32 {
    let p = on_rain_map(at + view.sky_up.xyz * 0.06 + n * 0.10);
    if (any(p.xy < vec2f(0.01)) || any(p.xy > vec2f(0.99)) || p.z > 1.0) { return 1.0; }
    var open = 0.0;
    for (var i = 0; i < taps; i++) {
        let around = (f32(i) + noise) * 2.39996323;
        let out = sqrt((f32(i) + 0.5) / f32(taps)) * 9.0 / 2048.0;
        open += textureSampleCompareLevel(sun_shadows, compare, p.xy + vec2f(cos(around), sin(around)) * out, RAIN_MAP, p.z);
    }
    return open / f32(taps);
}

fn rain_chance(cell: vec2f, seed: f32) -> vec3f {
    let q = fract(vec3f(cell.xyx + seed * 0.37) * vec3f(0.1031, 0.1030, 0.0973));
    let r = q + dot(q, q.yxz + 33.33);
    return fract((r.xxy + r.yzz) * r.zyx);
}

// The slope that drops make on water: one ring in each cell, and each time somewhere else.
fn rings(q: vec2f, seconds: f32, hard: f32) -> vec2f {
    let cell = floor(q);
    let first = rain_chance(cell, 1.0);
    let time = seconds * 1.6 + first.x;
    let turn = floor(time);
    let part = time - turn;
    let chance = rain_chance(cell, 2.0 + turn % 97.0);
    if (chance.z > hard) { return vec2f(0.0); }
    let away = q - cell - (0.3 + 0.4 * chance.xy);
    let far = length(away);
    let ring = far - part * 0.42;
    let wave = sin(ring * 60.0) * exp(-ring * ring * 420.0) * (1.0 - part) * (1.0 - part);
    return away / max(far, 1e-3) * wave * smoothstep(0.5, 0.42, far);
}

struct Wetted { color: vec3f, n: vec3f, roughness: f32 }

// Water makes dull things darker and smoother. Where it is flat, it stands in puddles. After Lagarde, "Water drop", 2012.
fn wetted(at: vec3f, plain_n: vec3f, n: vec3f, color: vec3f, roughness: f32, metal: f32, pixel: f32, noise: f32, holds: f32) -> Wetted {
    var out = Wetted(color, n, roughness);
    let up = view.sky_up.xyz;
    let facing = dot(plain_n, up);
    if (view.rain.y <= 0.0 || facing < -0.4 || above_clouds(at)) { return out; }
    let wet = view.rain.y * rained_on(at, plain_n, noise, 4) * smoothstep(-0.4, 0.4, facing);
    if (wet <= 0.0) { return out; }
    let soaks = clamp((roughness - 0.35) * 2.0, 0.0, 1.0) * (1.0 - metal);
    out.color = color * mix(1.0, 0.52, wet * soaks);
    out.roughness = mix(roughness, max(roughness * 0.42, 0.12), wet);
    if (facing < 0.9 || holds <= 0.0) { return out; }
    // Along the two axes that lie flattest, so that puddles stay where they are.
    let place = view.anchor.xyz + at;
    let a = abs(up);
    let q = select(select(place.xy, place.xz, a.y >= a.z), place.zy, a.x > a.y && a.x > a.z);
    let hollow = puddle_noise(q * 0.55) * 0.65 + puddle_noise(q * 1.7 + 19.0) * 0.35;
    let level = mix(0.80, 0.50, view.rain.y);
    let deep = smoothstep(level, level + 0.07, hollow) * smoothstep(0.955, 0.985, facing) * wet * holds;
    if (deep <= 0.0) { return out; }
    var slope = vec2f(0.0);
    let clear = 1.0 - smoothstep(0.012, 0.035, pixel);
    if (view.rain.x > 0.0 && clear > 0.0) {
        slope = (rings(q * 5.0, view.numbers.y, view.rain.x) + rings(q * 7.3 + 3.7, view.numbers.y + 0.5, view.rain.x)) * 0.35 * clear;
    }
    let lean = select(select(vec3f(slope, 0.0), vec3f(slope.x, 0.0, slope.y), a.y >= a.z), vec3f(0.0, slope.y, slope.x), a.x > a.y && a.x > a.z);
    out.n = normalize(mix(n, normalize(up - (lean - up * dot(up, lean))), deep));
    out.color = mix(out.color, color * 0.42, deep);
    out.roughness = mix(out.roughness, 0.05 + 0.10 * view.rain.x * (1.0 - clear), deep);
    return out;
}

fn puddle_noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    let a = rain_chance(i, 5.0).x;
    let b = rain_chance(i + vec2f(1.0, 0.0), 5.0).x;
    let c = rain_chance(i + vec2f(0.0, 1.0), 5.0).x;
    let d = rain_chance(i + vec2f(1.0, 1.0), 5.0).x;
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}
