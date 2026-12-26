// The sea. It has no triangles: every pixel works out where its ray meets the water, so it is as exact at one's feet as
// from space. Waves are a sum of many, whose places are worked out for each picture in exact numbers.

const WAVES = 24;

struct Sea {
    color: vec4f,                    // of deep water. w: how much foam
    waves: array<vec4f, WAVES>,      // which way they go, times how close they are. w: where in it the eye is
    sizes: array<vec4f, WAVES>,      // half their height, how close they are
    dry: array<vec4f, 3>,            // the box that the eye is in, if it keeps the water out. w: where the eye is in it
    holes: array<vec4f, 64>,         // balls that its surface is not in. w: how far they reach, 0 after the last
}

@group(1) @binding(0) var<uniform> sea: Sea;
@group(1) @binding(1) var behind: texture_2d<f32>;

fn sea_height(rise: f32, far: f32) -> f32 {
    let r = view.sea.y + view.sea.x;
    let more = (2.0 * r * rise + far) * far;
    return view.sea.x + more / (sqrt(max(r * r + more, 0.0)) + r);
}

// Metres to where a ray meets still water that is `lift` higher than it is, or -1.
fn sea_far(rise: f32, lift: f32) -> f32 {
    let h = view.sea.x - lift;
    let b = (view.sea.y + view.sea.x) * rise;
    let c = h * (2.0 * view.sea.y + view.sea.x + lift);
    let square = b * b - c;
    if (h >= 0.0) {
        if (b >= 0.0 || square < 0.0) { return -1.0; }
        return c / (sqrt(square) - b);
    }
    return select(sqrt(square) - b, -c / max(b + sqrt(square), 1e-6), b > 0.0);
}

struct Wave { height: f32, slope: vec3f, fine: f32, lost: f32 }

// `wide` is how many metres a pixel covers there. Waves smaller than that only make the water rougher.
fn wave_at(at: vec3f, wide: f32, many: i32) -> Wave {
    var q = at;
    var wave = Wave(0.0, vec3f(0.0), 0.0, 0.0);
    for (var i = 0; i < many; i++) {
        let k = sea.waves[i];
        let size = sea.sizes[i];
        let shown = 1.0 - smoothstep(0.5, 1.8, wide * size.y);
        wave.lost += size.x * size.x * size.y * size.y * 0.12 * (1.0 - shown * shown);
        if (shown <= 0.0) { continue; }
        let x = dot(k.xyz, q) + k.w;
        let w = exp(sin(x) - 1.0);
        let d = w * cos(x);
        wave.height += (w - 0.466) * size.x * 2.0 * shown;
        wave.slope += k.xyz * d * size.x * 2.0 * shown;
        wave.fine += select(0.0, (w - 0.466) * shown, i > 7);
        // Each wave pushes the smaller ones on it together, which makes crests sharp.
        q -= k.xyz / size.y * d * size.x * 1.1;
    }
    return wave;
}

fn solid_far(uv: vec2f, ahead: vec3f) -> f32 {
    let size = vec2f(textureDimensions(depths));
    let depth = view.forward.w / max(textureLoad(depths, vec2i(clamp(uv, vec2f(0.0), vec2f(0.9999)) * size), 0), 1e-7);
    return depth / max(dot(ahead, view.forward.xyz), 1e-3);
}

fn ahead_of(uv: vec2f) -> vec3f {
    return normalize(view.forward.xyz + view.right.xyz * (uv.x * 2.0 - 1.0) + view.up.xyz * (1.0 - uv.y * 2.0));
}

fn in_hole(at: vec3f) -> bool {
    for (var i = 0; i < 64; i++) {
        let hole = sea.holes[i];
        if (hole.w <= 0.0) { return false; }
        if (distance(hole.xyz, at) < hole.w) { return true; }
    }
    return false;
}

// Metres that a ray stays in the dry, from the eye on.
fn dry_until(ahead: vec3f) -> f32 {
    var far = 1e9;
    for (var i = 0; i < 3; i++) {
        let row = sea.dry[i];
        if (abs(row.w) >= 1.0) { return 0.0; }
        let along = dot(row.xyz, ahead);
        far = min(far, (1.0 - row.w * sign(along)) / max(abs(along), 1e-6));
    }
    return far;
}

// Where a ray meets the waves, or -1.
fn meets(ahead: vec3f, rise: f32, solid: f32) -> f32 {
    let flat_far = sea_far(rise, 0.0);
    let crest = view.sea_up.w;
    var start = max(sea_far(rise, crest), 0.0);
    if (view.sea.x > crest && start <= 0.0) { return -1.0; }
    if (start > 160.0 || crest < 0.01) { return flat_far; }
    var end = sea_far(rise, -crest);
    if (end < 0.0) { end = max(flat_far, start + 60.0); }
    end = min(end, start + 160.0);
    if (start >= solid) { return -1.0; }
    var before = start;
    var over = sea_height(rise, start) - wave_at(ahead * start, 0.02, 9).height;
    for (var i = 1; i <= 14; i++) {
        let part = f32(i) / 14.0;
        let now = mix(start, end, part * part);
        let left = sea_height(rise, now) - wave_at(ahead * now, now * 0.002, 9).height;
        if (left < 0.0 && over >= 0.0) { return mix(before, now, over / max(over - left, 1e-5)); }
        before = now;
        over = left;
    }
    return flat_far;
}

// The water moves with the world under it. Without this it would be smeared like something that stands still.
@fragment
fn sea_moved(p: Behind) -> @location(0) vec4f {
    let uv = p.screen.xy / vec2f(view.right.w, view.up.w);
    let ahead = ahead_of(uv);
    let far = sea_far(dot(ahead, view.sea_up.xyz), 0.0);
    if (view.sea.x < 0.0 || far < 0.0 || far > solid_far(uv, ahead) || far < dry_until(ahead) || in_hole(ahead * far)) { discard; }
    let at = vec4f(ahead * far, 1.0);
    let now = view.to_screen_steady * at;
    let before = view.to_screen_before * (view.to_before * at);
    return vec4f((now.xy / now.w - before.xy / before.w) * vec2f(0.5, -0.5), 0.0, 0.0);
}

fn lump(q: vec3f) -> f32 {
    let i = floor(q);
    let f = q - i;
    let u = f * f * (3.0 - 2.0 * f);
    var sum = 0.0;
    for (var k = 0; k < 8; k++) {
        let c = vec3f(f32(k & 1), f32((k >> 1) & 1), f32(k >> 2));
        let near = mix(1.0 - u, u, c);
        let n = vec3i(i + c) & vec3i(1023);
        sum += near.x * near.y * near.z * f32(mixed(u32(n.x) ^ mixed(u32(n.y) ^ mixed(u32(n.z)))) & 65535u) / 65535.0;
    }
    return sum;
}

// The colour that deep water has in this light. `deep` is how far below the surface the eye is.
fn water_glow(at: vec3f, up: vec3f, sun: vec3f, deep: f32) -> vec3f {
    let falls = sky_at(up, 1.0) + sun * max(dot(up, view.sun.xyz), 0.0);
    return sea.color.rgb * falls * exp(-view.sea_absorbs.rgb * max(deep, 0.0) * 0.6);
}

// The sun's light in the water along a ray. The waves gather it in lines, and those hang in the water as shafts.
fn shafts(ahead: vec3f, dry: f32, long: f32, noise: f32) -> vec3f {
    let steps = 10;
    var sum = vec3f(0.0);
    var all = 0.0;
    // Most of what one sees is within the first metres.
    let takes = max(view.sea_absorbs.g, 0.02);
    let most = 1.0 - exp(-takes * min(long, 40.0));
    for (var i = 0; i < steps; i++) {
        let part = (f32(i) + noise) / f32(steps);
        let far = dry - log(1.0 - part * most) / takes;
        let at = ahead * far;
        sum += sun_light(at) * sun_reaching(at, vec3f(0.0), noise, 1);
        all += 1.0;
    }
    return sum / all;
}

@fragment
fn paint_sea(p: Behind) -> @location(0) vec4f {
    let size = vec2f(view.right.w, view.up.w);
    let uv = p.screen.xy / size;
    let seen = textureLoad(behind, vec2i(p.screen.xy), 0);
    let ahead = ahead_of(uv);
    let rise = dot(ahead, view.sea_up.xyz);
    let solid = solid_far(uv, ahead);
    let noise = grain(p.screen.xy, view.numbers.z);
    // Out of a ship one looks through its windows first.
    let dry = dry_until(ahead);
    if (dry >= solid) { return seen; }
    let under = sea_height(rise, dry) < wave_at(ahead * dry, 0.02, 9).height;
    if (!under && view.sea.x < 0.0) { return seen; }
    let absorbs = view.sea_absorbs.rgb;
    if (under) {
        // Under a wave, the eye can be higher than still water. Then the surface is just over it.
        let level = select(max(0.0, view.sea.x + 0.02), 0.0, dry > 0.0);
        var far = sea_far(rise, level);
        if (far < dry) { far = -1.0; }
        let up = view.sea_up.xyz;
        let sun = sun_light(vec3f(0.0));
        var color = seen.rgb;
        var long = solid;
        if (far >= 0.0 && far < solid) {
            long = far;
            let at = ahead * far;
            let wave = wave_at(at, far * length(view.up.xyz) * 2.0 / size.y / max(abs(rise), 0.15), WAVES);
            let n = -normalize(up - (wave.slope - up * dot(up, wave.slope)));
            let out = refract(ahead, n, 1.333);
            let shines = water_glow(at, up, sun, 0.0);
            if (dot(out, out) > 0.0) {
                // Everything above is seen through a round window, and the rest of the surface is a mirror.
                let fresnel = clamp(1.0 - dot(out, -n), 0.0, 1.0);
                let f2 = fresnel * fresnel;
                let mirror = 0.02 + 0.98 * (f2 * f2 * fresnel);
                let off = vec2f(dot(n + up, normalize(view.right.xyz)), -dot(n + up, normalize(view.up.xyz))) * 0.12;
                let there = textureSampleLevel(behind, smooth_, clamp(uv + off, vec2f(0.001), vec2f(0.999)), 0.0).rgb;
                color = mix(there, shines, mirror);
            } else {
                color = shines;
            }
        }
        long = max(long - dry, 0.0);
        let left = exp(-absorbs * long);
        let towards = pow(max(dot(ahead, view.sun.xyz), 0.0), 6.0);
        let deep = -view.sea.x - rise * min(long, 12.0) * 0.5;
        let glow = water_glow(vec3f(0.0), up, vec3f(0.0), deep)
            + sea.color.rgb * shafts(ahead, dry, long, noise) * max(dot(up, view.sun.xyz), 0.0) * (1.0 + 2.0 * towards);
        return vec4f(color * left + glow * (1.0 - left), 1.0);
    }
    let far = meets(ahead, rise, solid);
    if (far < dry || far < 0.0 || far >= solid || in_hole(ahead * far)) { return seen; }
    let at = ahead * far;
    let r = view.sea.y + view.sea.x;
    let up = normalize(view.sea_up.xyz * r + at);
    let slant = max(-dot(ahead, up), 0.02);
    let wide = far * length(view.up.xyz) * 2.0 / size.y / sqrt(slant);
    let wave = wave_at(at, wide, WAVES);
    let v = -ahead;
    var n = normalize(up - (wave.slope - up * dot(up, wave.slope)));
    // Of waves too small to see, one sees mostly the sides that face the eye.
    let rough = sqrt(wave.lost);
    n = normalize(n + v * (rough * 1.1 * (1.0 - clamp(dot(n, v), 0.0, 1.0)) + max(mix(0.03, 0.2, smoothstep(30.0, 160.0, far)) - dot(n, v), 0.0)));
    let nv = max(dot(n, v), 0.02);
    let roughness = clamp(sqrt(0.0016 + rough * 0.5), 0.04, 0.42);

    // What is under it, bent by the waves.
    let lean = n - up;
    let across = vec2f(dot(lean, normalize(view.right.xyz)), -dot(lean, normalize(view.up.xyz)));
    let bend = across * 0.10 * clamp((solid - far) * 0.6, 0.0, 1.0) / (1.0 + far * 0.05);
    var under_uv = clamp(uv + bend, vec2f(0.001), vec2f(0.999));
    var bed = solid_far(under_uv, ahead_of(under_uv));
    if (bed < far) { under_uv = uv; bed = solid; }
    // On a small world a ray can leave the water on its other side and never meet the ground.
    let b = (view.sea.y + view.sea.x) * rise;
    let chord = 2.0 * sqrt(max(b * b - view.sea.x * (2.0 * view.sea.y + view.sea.x), 0.0));
    let leaves = bed > far + chord;
    let long = min(bed - far, chord);
    let left = exp(-absorbs * long);
    let shade = sun_reaching(at, up, noise, 4);
    let sun = sun_light(at) * shade;
    let glows = water_glow(at, up, sun, 0.0);
    // Light that comes through a crest from behind.
    let crest = clamp(wave.height / max(view.sea_up.w, 0.01), 0.0, 1.0);
    let through = pow(max(dot(ahead, view.sun.xyz), 0.0), 3.0) * crest * 1.6;
    var color = textureSampleLevel(behind, smooth_, under_uv, 0.0).rgb * left + (glows + sea.color.rgb * sun * through) * (1.0 - left);

    // Foam where it is shallow and on the highest crests.
    let deep = select(-sea_height(dot(ahead_of(under_uv), view.sea_up.xyz), bed), 100.0, leaves);
    let place = at + view.anchor.xyz;
    var foam = 0.0;
    let shallow = 1.0 - smoothstep(0.0, 0.16 + view.sea_up.w * 1.3, deep + wave.height * 0.8);
    let broken = smoothstep(0.62, 1.0, crest);
    if (sea.color.w > 0.0 && shallow + broken > 0.0) {
        let time = view.numbers.y;
        let lace = lump(place * 3.1 + time * 0.13) * 0.55 + lump(place * 7.7 - time * 0.21) * 0.3 + lump(place * 19.0) * 0.15;
        let line = 0.5 + 0.5 * sin(deep * 14.0 / (0.5 + view.sea_up.w) + time * 1.1 + lace * 4.0);
        let amount = max(shallow * (0.55 + 0.45 * line), broken * 0.7);
        // It hangs together in threads, with holes between them.
        let thread = 1.0 - abs(lace * 2.0 - 1.0) * 1.6;
        foam = smoothstep(0.95 - amount * 0.75, 1.10 - amount * 0.45, thread) * sea.color.w * smoothstep(0.0, 0.25, amount);
        foam = mix(foam, amount * 0.35 * sea.color.w, smoothstep(0.05, 0.3, wide));
    }

    // What it mirrors: things in the picture, or else the sky.
    var way = reflect(ahead, n);
    way = normalize(way + up * max(0.015 - dot(way, up), 0.0) * 2.0);
    // Waves too small to see lean every way, so what is mirrored far away is smeared, and most of all upwards.
    let smear = max(rough * 0.5, 0.10 * smoothstep(40.0, 300.0, far));
    let beside = normalize(cross(way, up) + vec3f(1e-5)) * smear;
    var around = sky_at(way, roughness * 0.4) * 0.34;
    around += sky_at(normalize(way + beside * 0.8 + up * smear * 0.7), roughness * 0.4) * 0.33;
    around += sky_at(normalize(way - beside * 0.8 + up * smear * 1.6), roughness * 0.4) * 0.33;
    let shown = mirrored(at, way, noise, clamp(far * 1.5, 12.0, 300.0));
    let found = water_shows(shown, at, n, way, far, noise);
    // From far away the steps are longer than anything on the shore.
    around = mix(around, found.rgb, found.a * (1.0 - smoothstep(150.0, 400.0, far)));
    let mirror = mirror_strength(vec3f(0.02), roughness, nv).x;
    color = mix(color, around, mirror) + reflected(n, v, view.sun.xyz, vec3f(0.0), vec3f(0.02), 0.0, max(roughness, 0.07)) * sun;
    let white = vec3f(0.85) * (sky_at(up, 1.0) + sun * max(dot(n, view.sun.xyz), 0.0));
    color = mix(color, white, clamp(foam, 0.0, 0.92));
    color = through_air(color, uv, far);
    // The very edge of the water is thin.
    return vec4f(mix(seen.rgb, color, smoothstep(0.0, 0.05, long)), 1.0);
}
