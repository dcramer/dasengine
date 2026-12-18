// What a mark is, and how each kind looks. For the marks themselves, and for what mirrors show of them.

struct Mark {
    at: vec4f,       // the middle. w: half its width
    way: vec4f,      // where the surface faces. w: half its height
    side: vec4f,     // to its right. w: how far it reaches in front of the surface and behind
    color: vec4f,    // w: how much it hides
    more: vec4f,     // kind, seed, glow, roughness or -1 for that of its kind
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
