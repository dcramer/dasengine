// The clouds of a giant of gas, worked out once and kept as a map of its whole surface. Follows common.wgsl.
//
// Each point asks where its cloud came from: it goes back through the wind, in many small steps. The wind is made of jets
// around the axis, of eddies where two jets shear along each other, and of storms. What comes out has curls within curls,
// which no noise has by itself. After Bridson, "Curl-Noise for Procedural Fluid Flow", 2007.

@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var map_out: texture_storage_2d<rgba8unorm, write>;
@group(1) @binding(1) var finer: texture_2d<f32>;
@group(1) @binding(2) var<uniform> slice: vec4u;     // the first of the rows to make now, and how many

const STEPS = 120;
const STORMS = 18;

fn dice(c: vec3i) -> f32 {
    let u = vec3u(c);
    return f32(mixed((u.x * 73856093u) ^ (u.y * 19349663u) ^ (u.z * 83492791u))) / 4294967296.0;
}

// Smooth noise from 0 to 1 in w, and which way it rises in xyz.
fn hills(p: vec3f) -> vec4f {
    let c = vec3i(floor(p));
    let f = fract(p);
    let s = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let d = 30.0 * f * f * (f * (f - 2.0) + 1.0);
    let a = dice(c); let b = dice(c + vec3i(1, 0, 0)); let e = dice(c + vec3i(0, 1, 0)); let g = dice(c + vec3i(1, 1, 0));
    let h = dice(c + vec3i(0, 0, 1)); let i = dice(c + vec3i(1, 0, 1)); let j = dice(c + vec3i(0, 1, 1)); let k = dice(c + vec3i(1, 1, 1));
    let x = b - a; let y = e - a; let z = h - a;
    let xy = a - b - e + g; let yz = a - e - h + j; let zx = a - b - h + i;
    let xyz = -a + b + e - g + h - i - j + k;
    let v = a + x * s.x + y * s.y + z * s.z + xy * s.x * s.y + yz * s.y * s.z + zx * s.z * s.x + xyz * s.x * s.y * s.z;
    let rise = d * vec3f(x + xy * s.y + zx * s.z + xyz * s.y * s.z, y + yz * s.z + xy * s.x + xyz * s.z * s.x, z + zx * s.x + yz * s.y + xyz * s.x * s.y);
    return vec4f(rise, v);
}

fn many(p: vec3f, count: i32) -> f32 {
    var at = p;
    var sum = 0.0;
    var part = 0.5;
    var all = 0.0;
    for (var i = 0; i < count; i++) {
        sum += hills(at).w * part;
        all += part;
        part *= 0.52;
        at = at.yzx * 2.03 + 11.3;
    }
    return sum / all;
}

struct Storm { at: vec3f, wide: f32, turns: f32 }

var<private> storms: array<Storm, STORMS>;

// Two great ones on opposite sides, and strings of small ones between the jets.
fn brew() {
    for (var i = 0; i < STORMS; i++) {
        var seed = u32(i) * 71u + 5u;
        let around = f32(i) * 2.399963 + chance(&seed) * 0.5;
        var high = array(-0.55, 0.30, -0.57, 0.52)[i & 3] + (chance(&seed) - 0.5) * 0.05;
        var wide = 0.045 + 0.045 * chance(&seed) * chance(&seed);
        var turn = around;
        if (i < 2) {
            high = array(-0.36, 0.27)[i];
            wide = array(0.20, 0.13)[i];
            turn = 0.6 + 3.3 * f32(i);
        }
        let flat = sqrt(1.0 - high * high);
        storms[i] = Storm(vec3f(cos(turn) * flat, high, sin(turn) * flat), wide, select(-1.0, 1.0, high < 0.0));
    }
}

fn wind(p: vec3f) -> vec3f {
    let y = p.y;
    let jet = 0.55 * sin(y * 15.0 + 0.6) + 0.35 * sin(y * 27.0 + 2.1) + 0.5 * exp(-y * y * 49.0);
    var v = jet * vec3f(p.z, 0.0, -p.x);
    let sheared = cos(y * 15.0 + 0.6);
    let much = (0.35 + 0.65 * sheared * sheared) * (1.0 - 0.6 * smoothstep(0.75, 0.97, abs(y)));
    var size = 9.0;
    var strong = 0.30;
    for (var i = 0; i < 3; i++) {
        let rise = hills(p * vec3f(1.0, 1.5, 1.0) * size + size * 1.7 + 300.0).xyz * vec3f(1.0, 1.5, 1.0);
        v += cross(p, rise) * strong * much;
        size *= 2.26;
        strong *= 0.39;
    }
    for (var i = 0; i < STORMS; i++) {
        let storm = storms[i];
        let far = distance(p, storm.at) / storm.wide;
        if (far > 3.0) { continue; }
        // It keeps the rest of the wind out. It is still in its middle, and fastest at its rim.
        v *= 1.0 - 0.93 * smoothstep(1.25, 0.75, far);
        v += cross(storm.at, p) / (far * storm.wide + 1e-4) * storm.turns * 0.62 * far * exp(1.0 - far * far);
    }
    return v;
}

fn gas_color(q: vec3f) -> vec3f {
    var p = q;
    for (var i = 0; i < STEPS; i++) { p = normalize(p - wind(p) * 0.0127); }
    let y = p.y + (many(p * 2.6 + 307.0, 3) - 0.5) * 0.10;
    let band = smoothstep(0.28, 0.72, many(vec3f(302.0, y * 9.0 + 300.0, 305.0), 3));
    let thin = hills(vec3f(309.0, y * 46.0 + 300.0, 303.0)).w - 0.5;
    let streak = many(p * vec3f(7.0, 30.0, 7.0) + 303.0, 4) - 0.5;
    let t = clamp(band * 0.80 + thin * 0.38 + streak * 0.85 - 0.04, 0.0, 1.0);
    // From the deep and dark clouds to the high and pale ones, around the world's own colour.
    let own = view.globe_color.rgb;
    var color = own * mix(vec3f(0.12, 0.060, 0.044), vec3f(0.34, 0.19, 0.125), smoothstep(0.0, 0.25, t));
    color = mix(color, own * vec3f(0.68, 0.53, 0.43), clamp((t - 0.25) / 0.23, 0.0, 1.0));
    color = mix(color, own * vec3f(0.98, 0.86, 0.78), clamp((t - 0.48) / 0.24, 0.0, 1.0));
    color = mix(color, own * vec3f(1.29, 1.43, 1.72), clamp((t - 0.72) / 0.28, 0.0, 1.0));
    for (var i = 0; i < 2; i++) {
        let far = distance(q, storms[i].at) / storms[i].wide;
        let shades = smoothstep(0.2, 1.0, many(vec3f(far * 5.0 + streak * 1.2 + 300.0, 300.0, 300.0), 2) * 1.3);
        color = mix(color, own * vec3f(0.86, 0.43, 0.31) * (0.55 + 0.9 * shades), 0.8 * smoothstep(1.0, 0.55, far));
        color = mix(color, own * vec3f(1.29, 1.43, 1.72), 0.55 * smoothstep(1.3, 1.08, far) * smoothstep(0.85, 1.02, far));
    }
    // Colder and greyer at the poles.
    let pole = 0.5 * smoothstep(0.78, 0.98, abs(q.y));
    return mix(color, vec3f(bright(own)) * vec3f(0.60, 0.58, 0.58) * (0.6 + t), pole);
}

@compute @workgroup_size(8, 8)
fn make_gas(@builtin(global_invocation_id) id: vec3u) {
    let size = textureDimensions(map_out);
    let at = vec2u(id.x, id.y + slice.x);
    if (any(at >= size)) { return; }
    brew();
    // Four of them, because threads of cloud get thinner than a point of the map.
    var sum = vec3f(0.0);
    for (var i = 0; i < 4; i++) {
        let uv = (vec2f(at) + array(vec2f(0.37, 0.12), vec2f(0.87, 0.37), vec2f(0.12, 0.62), vec2f(0.62, 0.87))[i]) / vec2f(size);
        let turn_and_low = (uv - vec2f(0.5, 0.5)) * vec2f(2.0, 1.0) * PI;
        let flat = cos(turn_and_low.y);
        sum += gas_color(vec3f(cos(turn_and_low.x) * flat, sin(turn_and_low.y), sin(turn_and_low.x) * flat));
    }
    // The root keeps the dark ones apart, as only 256 steps are kept.
    textureStore(map_out, at, vec4f(sqrt(min(sum * 0.25, vec3f(1.0))), 1.0));
}

// The next smaller map.
@compute @workgroup_size(8, 8)
fn halve_gas(@builtin(global_invocation_id) id: vec3u) {
    if (any(id.xy >= textureDimensions(map_out))) { return; }
    var sum = vec4f(0.0);
    for (var i = 0u; i < 4u; i++) { sum += textureLoad(finer, id.xy * 2u + vec2u(i & 1u, i >> 1u), 0); }
    textureStore(map_out, id.xy, sum * 0.25);
}
