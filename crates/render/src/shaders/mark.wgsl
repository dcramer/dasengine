// Marks on surfaces: holes, soot, blood, cracks, leaks, tracks and signs. Each is a box, and whatever surface lies in it
// wears the mark, around corners too. A mark has its own relief and shine, and takes light as the surface would.

struct Mark {
    at: vec4f,       // the middle. w: half its width
    way: vec4f,      // where the surface faces. w: half its height
    side: vec4f,     // to its right. w: how far it reaches in front of the surface and behind
    color: vec4f,    // w: how much it hides
    more: vec4f,     // kind, seed, glow, roughness or -1 for that of its kind
}
@group(3) @binding(0) var<storage, read> marks: array<Mark>;
// Which way the surface faces at each pixel, from the first pass.
@group(1) @binding(0) var facings: texture_2d<f32>;

struct MarkPoint { @builtin(position) screen: vec4f, @location(0) ray: vec3f, @location(1) @interpolate(flat) which: u32 }

// A rectangle on the screen around the box. Its sides would vanish as soon as the eye is in it.
@vertex
fn mark_point(@builtin(vertex_index) i: u32, @builtin(instance_index) which: u32) -> MarkPoint {
    let mark = marks[which];
    let up = cross(mark.way.xyz, mark.side.xyz);
    var low = vec2f(1.0);
    var high = vec2f(-1.0);
    for (var c = 0u; c < 8u; c++) {
        let s = vec3f(f32(c & 1u), f32((c >> 1u) & 1u), f32(c >> 2u)) * 2.0 - 1.0;
        let at = mark.at.xyz + mark.side.xyz * (s.x * mark.at.w) + up * (s.y * mark.way.w) + mark.way.xyz * (s.z * mark.side.w);
        let p = view.to_screen * vec4f(at, 1.0);
        if (p.w < 0.02) { low = vec2f(-1.0); high = vec2f(1.0); break; }
        low = min(low, p.xy / p.w);
        high = max(high, p.xy / p.w);
    }
    low = max(low, vec2f(-1.0));
    high = min(high, vec2f(1.0));
    var xs = array(0.0, 1.0, 0.0, 1.0, 1.0, 0.0);
    var ys = array(0.0, 0.0, 1.0, 0.0, 1.0, 1.0);
    let p = mix(low, high, vec2f(xs[i], ys[i]));
    return MarkPoint(vec4f(p, 0.5, 1.0), view.forward.xyz + view.right.xyz * p.x + view.up.xyz * p.y, which);
}

const HOLE = 0;
const SOOT = 1;
const WET = 2;
const CRACK = 3;
const LEAK = 4;
const TRACK = 5;
const STRIPES = 6;
const ARROW = 7;
const RING = 8;
const CROSS = 9;
const BURNT = 10;

// How much of it is at a place from -1 to 1, how high it stands as a part of its width, roughness, and how dark.
fn stamp(kind: i32, p: vec2f, seed: f32) -> vec4f {
    let r = length(p);
    // Around the middle without a seam, which an angle would have.
    let around = p / max(r, 1e-3);
    let rough_edge = wobble(around * 2.2 + seed, seed) * 0.4 + wobble(p * 5.0 + seed, seed) * 0.35;
    switch kind {
        case HOLE: {
            // A pit, a broken rim around it, and dust.
            let q = r + (rough_edge - 0.37) * 0.35;
            let pit = 1.0 - smoothstep(0.22, 0.34, q);
            let rim = smoothstep(0.24, 0.36, q) * (1.0 - smoothstep(0.42, 0.72, q));
            return vec4f(max(pit, rim * 0.75) + (1.0 - smoothstep(0.5, 1.0, q)) * 0.25, rim * 0.10 - pit * 0.32, 0.95, mix(2.6, 0.35, pit));
        }
        case SOOT: {
            let rays = wobble(around * 5.0 + r * 0.7 + seed, seed + 3.0);
            let left = 1.0 - smoothstep(0.1, 1.0, r + (rays - 0.5) * 0.55 + (rough_edge - 0.37) * 0.3);
            return vec4f(left * left * (0.75 + 0.25 * wobble(p * 14.0, seed)), 0.0, 1.0, 1.0);
        }
        case CRACK: {
            var least = 9.0;
            for (var k = 0; k < 6; k++) {
                let own = fract(sin(f32(k) * 91.7 + seed * 13.1) * 4373.3);
                let way = (f32(k) + own * 0.8) * 1.0472;
                let c = vec2f(cos(way), sin(way));
                let along = dot(p, c);
                let aside = dot(p, vec2f(-c.y, c.x)) + (wobble(vec2f(along * 7.0, f32(k)), seed) - 0.5) * 0.22 * along;
                let long = 0.45 + own * 0.55;
                if (along > 0.0 && along < long) { least = min(least, abs(aside) / (0.028 * (1.0 - along / long) + 0.004)); }
            }
            let gap = 1.0 - smoothstep(0.6, 1.4, least);
            return vec4f(gap, -gap * 0.05, 0.95, 0.3);
        }
        case LEAK: {
            // From the top down, in streaks of different lengths.
            let lane = p.x * 5.0 + (wobble(vec2f(p.y * 2.0, seed), seed) - 0.5) * 0.7;
            let long = wobble(vec2f(lane, seed * 1.7), seed + 5.0);
            let thin = wobble(vec2f(lane * 4.0, p.y * 0.8 + seed), seed + 9.0);
            let down = (1.0 - p.y) * 0.5;
            let runs = 1.0 - smoothstep(long * 0.75, long * 0.75 + 0.25, down);
            return vec4f(runs * (1.0 - smoothstep(0.6, 1.0, abs(p.x))) * smoothstep(0.15, 0.7, thin + 0.25 * long), 0.0, 0.7, 1.0);
        }
        case TRACK: {
            // Treads that point ahead, in a bed. They go on in the next one.
            let bar = fract(p.y * 3.0 + abs(p.x) * 0.9);
            let pressed = smoothstep(0.08, 0.2, bar) * (1.0 - smoothstep(0.5, 0.62, bar)) * (1.0 - smoothstep(0.75, 0.95, abs(p.x)));
            let worn = smoothstep(0.2, 0.5, wobble(p * 3.0 + seed, seed));
            let bed = 0.32 * (1.0 - smoothstep(0.8, 1.0, abs(p.x)));
            return vec4f(max(pressed * worn, bed), -pressed * 0.05 - bed * 0.05, 0.95, 1.0);
        }
        case STRIPES, ARROW, RING, CROSS: {
            var there = 1.0;
            if (kind == STRIPES) { there = smoothstep(0.23, 0.27, abs(fract((p.x + p.y) * 1.5) - 0.5)); }
            if (kind == ARROW) {
                let head = max(abs(p.x) - (0.85 - p.y) * 0.75, 0.05 - p.y);
                let shaft = max(abs(p.x) - 0.22, abs(p.y + 0.4) - 0.5);
                there = 1.0 - smoothstep(-0.01, 0.01, min(head, shaft));
            }
            if (kind == RING) { there = 1.0 - smoothstep(0.1, 0.13, abs(r - 0.75)); }
            if (kind == CROSS) { there = 1.0 - smoothstep(-0.01, 0.01, max(min(abs(p.x), abs(p.y)) - 0.25, max(abs(p.x), abs(p.y)) - 0.85)); }
            // Paint that has been there for some time.
            let old = smoothstep(0.2, 0.36, wobble(p * 9.0 + seed, seed) * 0.6 + wobble(p * 31.0 + seed, seed) * 0.4);
            return vec4f(there * old, there * old * 0.004, 0.55, 1.0);
        }
        case BURNT: {
            let ash = wobble(p * 9.0 + seed, seed + 3.0);
            let there = 1.0 - smoothstep(0.62, 0.95, r + (rough_edge - 0.37) * 0.5);
            return vec4f(there * (0.82 + 0.18 * ash), 0.0, 1.0, 0.6 + 0.9 * ash);
        }
        default: {                      // wet
            let q = r + rough_edge * 0.6 - 0.15;
            let there = smoothstep(0.62, 0.52, q);
            // Drops thrown out around it.
            let cell = floor(p * 7.0);
            let own = fract(sin(vec2f(dot(cell, vec2f(127.1, 311.7)), dot(cell, vec2f(269.5, 183.3))) + seed) * 43758.5453);
            let drop = 1.0 - smoothstep(0.10, 0.2, length(fract(p * 7.0) - 0.3 - own * 0.4) + (1.0 - own.x) * 0.25);
            let all = max(there, drop * (1.0 - smoothstep(0.7, 1.0, r)));
            return vec4f(all, all * 0.03, 0.14, 1.0);
        }
    }
}

@fragment
fn paint_mark(p: MarkPoint) -> @location(0) vec4f {
    let mark = marks[p.which];
    let pixel = vec2i(p.screen.xy);
    let found = textureLoad(depths, pixel, 0);
    if (found <= 0.0) { discard; }
    let at = p.ray * (view.forward.w / found);
    let up = cross(mark.way.xyz, mark.side.xyz);
    let from_middle = at - mark.at.xyz;
    let place = vec3f(dot(from_middle, mark.side.xyz) / mark.at.w, dot(from_middle, up) / mark.way.w, dot(from_middle, mark.way.xyz) / mark.side.w);
    if (any(abs(place) > vec3f(1.0))) { discard; }
    let n = normalize(textureLoad(facings, pixel, 0).xyz);
    // Not on what stands across it, or the mark would be drawn out into lines.
    let turned_to = smoothstep(0.25, 0.5, dot(n, mark.way.xyz));
    let kind = i32(mark.more.x);
    let seed = mark.more.y;
    // Blades of grass turn every way, and burn all the same.
    let wears = select(turned_to, 1.0, kind == BURNT);
    let here = stamp(kind, place.xy, seed);
    let hides = clamp(here.x, 0.0, 1.0) * mark.color.a * wears * (1.0 - smoothstep(0.7, 1.0, abs(place.z)));
    if (hides <= 0.004) { discard; }
    var bent = n;
    // How large a pixel is on the mark. Relief that is smaller would only sparkle.
    let small = length(at) * 2.0 * length(view.up.xyz) / view.up.w / mark.at.w;
    if (small < 0.12) {
        let step = max(small, 0.012);
        let rise = vec2f(stamp(kind, place.xy + vec2f(step, 0.0), seed).y, stamp(kind, place.xy + vec2f(0.0, step), seed).y) - here.y;
        bent = normalize(n - (mark.side.xyz * rise.x + up * rise.y) / step * (1.0 - small / 0.12));
    }
    let far = length(at);
    let uv = p.screen.xy / vec2f(view.right.w, view.up.w);
    let color = pow(mark.color.rgb, vec3f(2.2)) * here.w;
    let rough = select(here.z, mark.more.w, mark.more.w >= 0.0);
    let light = lit(at, bent, n, color, 0.0, rough, uv, grain(p.screen.xy, view.numbers.z), open_at(uv, dot(at, view.forward.xyz))) + color * mark.more.z;
    let there = textureSampleLevel(air, smooth_, vec3f(uv, sqrt(clamp(far / AIR_REACH, 0.0, 1.0))), 0.0);
    return vec4f(min(light * there.a + there.rgb, vec3f(1000.0)) * hides, hides);
}
