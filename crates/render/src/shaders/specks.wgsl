// Makes specks and moves them. Follows common.wgsl, those that read light, and specks_read.wgsl.

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(4) var<storage, read> lamps: array<Lamp>;
@group(1) @binding(0) var<storage, read> near_lamps: array<u32>;
@group(1) @binding(1) var<storage, read> probes: array<vec4f>;
@group(1) @binding(2) var lamp_maps: texture_depth_2d;
@group(1) @binding(3) var sun_shadows: texture_depth_2d_array;
@group(1) @binding(4) var compare: sampler_comparison;
@group(1) @binding(5) var smooth_: sampler;
@group(1) @binding(6) var depths: texture_depth_2d;
@group(1) @binding(7) var<storage, read_write> list: array<Speck>;
@group(1) @binding(8) var<uniform> specks: Specks;

// A way in a cone around another. Every part of the cone gets as many.
fn in_cone(way: vec3f, edge: f32, a: f32, b: f32) -> vec3f {
    let c = mix(edge, 1.0, a);
    let s = sqrt(max(1.0 - c * c, 0.0));
    let side = normalize(cross(way, select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(way.y) > 0.9)));
    return way * c + (side * cos(b * 2.0 * PI) + cross(way, side) * sin(b * 2.0 * PI)) * s;
}

@compute @workgroup_size(64)
fn make_specks(@builtin(global_invocation_id) id: vec3u) {
    if (id.x >= specks.numbers.z) { return; }
    // Which of the births it is from.
    var which = 0u;
    var own = id.x;
    while (which + 1u < specks.numbers.w && own >= u32(specks.births[which].at.w)) {
        own -= u32(specks.births[which].at.w);
        which++;
    }
    let birth = specks.births[which];
    var seed = mixed(own * 2u + u32(birth.more.y) * 65537u);
    let ball = in_cone(vec3f(0.0, 1.0, 0.0), -1.0, chance(&seed), chance(&seed)) * pow(chance(&seed), 1.0 / 3.0);
    let out = in_cone(birth.way.xyz, birth.way.w, chance(&seed), chance(&seed));
    let speed = mix(birth.speed.x, birth.speed.y, chance(&seed));
    let lives = mix(birth.speed.z, birth.speed.w, chance(&seed));
    // What comes in a stream does not come all at once in each picture.
    let ago = birth.moves.w * (f32(own) + chance(&seed)) / max(birth.at.w, 1.0);
    let way = birth.moves.xyz + out * speed;
    let at = birth.at.xyz + ball * birth.more.x + out * speed * ago;
    list[(specks.first_new.x + id.x) % specks.numbers.y] =
        Speck(vec4f(at, ago), vec4f(way, lives), vec4f(birth.pull.xyz, chance(&seed)), vec4f(vec3f(-1.0), birth.pull.w));
}

// Where the surface is that a pixel shows, from the eye.
fn shown_at(pixel: vec2i, size: vec2f) -> vec3f {
    let uv = (vec2f(pixel) + 0.5) / size;
    let ray = view.forward.xyz + view.right.xyz * (uv.x * 2.0 - 1.0) + view.up.xyz * (1.0 - uv.y * 2.0);
    return ray * (view.forward.w / max(textureLoad(depths, pixel, 0), 1e-7));
}

fn light_at(at: vec3f, uv: vec2f) -> vec3f {
    var light = bounced(at, vec3f(0.0, 1.0, 0.0), 0.0) * 0.5 + bounced(at, vec3f(0.0, -1.0, 0.0), 0.0) * 0.5;
    let first = cell_of(uv, dot(at, view.forward.xyz)) * LAMP_WORDS;
    for (var word = 0u; word < LAMP_WORDS; word++) {
        var bits = near_lamps[first + word];
        while (bits != 0u) {
            let lamp = lamps[word * 32u + firstTrailingBit(bits)];
            bits &= bits - 1u;
            let reaches = lamp_at(lamp, at).w;
            if (reaches > 0.0) { light += lamp.color.rgb * reaches * 0.35 * lamp_reaching(lamp, at, vec3f(0.0), 0.5, 1); }
        }
    }
    return light + sun_light(at) * sun_reaching(at, vec3f(0.0), 0.5, 1) * 0.35;
}

@compute @workgroup_size(64)
fn move_specks(@builtin(global_invocation_id) id: vec3u) {
    let slot = (specks.numbers.x + id.x) % specks.numbers.y;
    var speck = list[slot];
    if (speck.way.w <= 0.0) { return; }
    let new_one = speck.light.x < 0.0;
    let passed = select(specks.shift.w, 0.0, new_one);
    // A new one was put where the eye is now.
    let start = speck.at.xyz - select(specks.shift.xyz, vec3f(0.0), new_one);
    let age = speck.at.w + passed;
    if (age >= speck.way.w) {
        list[slot].way.w = 0.0;
        return;
    }
    let kind = specks.kinds[u32(speck.light.w)];
    var rests = fract(speck.light.w) > 0.25;
    var way = speck.way.xyz;
    var at = start;
    let size = vec2f(view.right.w, view.up.w);
    if (!rests && passed > 0.0) {
        way += speck.pull.xyz * kind.moves.x * passed;
        if (kind.moves.y > 0.0) {
            // Air that turns, but that comes from nowhere and goes nowhere.
            let p = (start + view.anchor.xyz) * 1.7 + vec3f(0.0, view.numbers.y * 0.31, 0.0);
            let q = p.yzx * 2.3 + 1.7;
            let swirl = vec3f(sin(p.z) + cos(p.y), sin(p.x) + cos(p.z), sin(p.y) + cos(p.x))
                + 0.6 * vec3f(sin(q.z) + cos(q.y), sin(q.x) + cos(q.z), sin(q.y) + cos(q.x));
            let air = view.wind.xyz * kind.moves.z + swirl * kind.moves.w;
            way = mix(way, air, 1.0 - exp(-kind.moves.y * passed));
        }
        at = start + way * passed;
        let screen = view.to_screen_steady * vec4f(at, 1.0);
        let uv = screen.xy / screen.w * vec2f(0.5, -0.5) + 0.5;
        if (kind.look.z >= 0.0 && screen.w > 0.0 && all(uv > vec2f(0.0)) && all(uv < vec2f(1.0))) {
            let pixel = min(vec2i(uv * size), vec2i(size) - 2);
            let there = shown_at(pixel, size);
            if (dot(at - there, view.forward.xyz) > 0.0) {
                let right = shown_at(pixel + vec2i(1, 0), size) - there;
                let down = shown_at(pixel + vec2i(0, 1), size) - there;
                var n = normalize(cross(down, right) + vec3f(0.0, 1e-9, 0.0));
                n = select(n, -n, dot(n, there) > 0.0);
                let into = dot(way, n);
                // Only what just went in. What is deeper is behind the thing, and not in it. This is not asked along the
                // view, where a floor seen from low above has a lot behind it.
                let deep = dot(there - at, n);
                if (into < 0.0 && deep < 0.04 - into * passed * 1.5) {
                    way = (way - n * into) * 0.75 - n * into * kind.look.z;
                    at = start;
                    let slow = length(speck.pull.xyz) * kind.moves.x * passed * 2.0 + 0.05;
                    if (kind.look.z == 0.0 || length(way) < slow) {
                        // It lies there.
                        way = vec3f(0.0);
                        at = there + n * 0.004;
                        rests = true;
                    }
                }
            }
        }
    }
    var light = speck.light.rgb;
    // What falls on it changes slowly, so a part of them is looked at in each picture.
    if (new_one || (slot + u32(view.numbers.z)) % 6u == 0u) {
        light = vec3f(0.0);
        if (kind.look.x > 0.5) {
            let screen = view.to_screen_steady * vec4f(at, 1.0);
            light = light_at(at, screen.xy / max(screen.w, 1e-3) * vec2f(0.5, -0.5) + 0.5);
        }
    }
    list[slot] = Speck(vec4f(at, age), vec4f(way, speck.way.w), speck.pull, vec4f(light, floor(speck.light.w) + select(0.0, 0.5, rests)));
}
