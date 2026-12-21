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
    let glow_known = p.mix.z > 0.5 && p.stuff.w != GROUND;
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
    if (kind >= SKIN && f32(kind) != GROUND) { more.z = max(p.mix.w, 0.0); }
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
    // Only a rough pane scatters light. What a smooth one keeps is lost in it, but for a trace of dust.
    let dust = color * (1.0 + p.lines) * mix(0.1, 1.0, smoothstep(0.05, 0.5, s.roughness));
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

// The same at several sizes at once, from coarse to fine. Still from 0 to 1, and mostly in the middle.
fn rough(p: vec3f, count: i32) -> f32 {
    var at = p;
    var sum = 0.0;
    var part = 0.5;
    var all = 0.0;
    for (var i = 0; i < count; i++) {
        sum += cloudy(at) * part;
        all += part;
        part *= 0.52;
        // Turned each time, or the grid shows. Only turned: anything else squeezes what is fine into streaks.
        at = vec3f(at.y * 0.80 + at.z * 0.60, at.y * 0.36 - at.x * 0.80 - at.z * 0.48, at.z * 0.64 - at.x * 0.60 - at.y * 0.48) * 2.03 + 11.3;
    }
    return sum / all;
}

// How thick the clouds of a world are at a point of it. They curl where the air turns.
fn covered(q: vec3f) -> f32 {
    let bend = vec3f(rough(q * 2.1 + 31.0, 3), rough(q * 2.1 + 57.0, 3), rough(q * 2.1 + 83.0, 3)) - 0.5;
    // Drawn out along the way that the wind goes around.
    let p = q * vec3f(4.6, 7.4, 4.6) + bend * 2.6;
    let large = rough(q * 1.9 + bend * 1.2 + 5.0, 3);
    // Large weather, torn into small clouds at its edges.
    let torn = rough(q * 34.0 + bend * 6.0, 4) - 0.5;
    return smoothstep(0.47, 0.70, rough(p, 7) * 0.62 + large * 0.40 + torn * 0.20 - 0.01);
}

struct Ground { color: vec3f, sea: f32 }

// Land and seas, from the shelf under water to the snow on the peaks.
fn land_at(q: vec3f) -> Ground {
    let bend = vec3f(cloudy(q * 2.6 + 3.0), cloudy(q * 2.6 + 19.0), cloudy(q * 2.6 + 41.0)) - 0.5;
    let high = rough(q * 1.9 + bend * 1.1, 7);
    let fine = rough(q * 21.0, 3);
    let sea = smoothstep(0.512, 0.500, high);
    let shelf = smoothstep(0.40, 0.50, high);
    let water = mix(vec3f(0.008, 0.028, 0.075), vec3f(0.03, 0.13, 0.17), shelf * shelf);
    let cold = smoothstep(0.52, 0.86, abs(q.y) + (fine - 0.5) * 0.35 + (high - 0.5) * 0.7);
    let low = mix(vec3f(0.07, 0.10, 0.045), vec3f(0.26, 0.19, 0.11), smoothstep(0.35, 0.65, rough(q * 4.3 + 70.0, 4)));
    let hills = mix(low, vec3f(0.24, 0.20, 0.17), smoothstep(0.56, 0.66, high)) * mix(0.72, 1.25, fine);
    let ground = mix(hills, vec3f(0.80, 0.85, 0.90), max(cold, smoothstep(0.66, 0.72, high + (fine - 0.5) * 0.08)));
    // The sea freezes only near the poles.
    let ice = smoothstep(0.55, 0.75, cold);
    return Ground(mix(ground, mix(water, vec3f(0.62, 0.72, 0.80), ice), sea), sea * (1.0 - ice));
}

// A giant of gas, from the map that gas.wgsl makes. `facing` is how straight one looks at it.
fn gas_at(q: vec3f, facing: f32) -> vec3f {
    if (view.cloud_map.w >= 0.0) { return plain_gas(q); }
    let uv = vec2f(atan2(q.z, q.x) / (2.0 * PI), asin(clamp(q.y, -1.0, 1.0)) / PI) + 0.5;
    // How many points of the map are in one of the picture.
    let pixel = length(view.up.xyz) * 2.0 / view.up.w / view.globe.w;
    let many = f32(textureDimensions(cloud_map).y) / PI * pixel / sqrt(max(facing, 0.05));
    let there = textureSampleLevel(cloud_map, around_again, uv, log2(max(many, 1.0))).rgb;
    // Closer than the map is fine, small wisps go on.
    let fine = (rough(q * vec3f(160.0, 420.0, 160.0) + there * 9.0, 3) - 0.5) * smoothstep(1.2, 0.4, many);
    return there * there * 2.0 * (1.0 + 0.30 * fine);
}

// While the map is being made: bands that shear along each other.
fn plain_gas(q: vec3f) -> vec3f {
    let slow = rough(q * 3.0 + 7.0, 3);
    let curl = vec3f(rough(q * vec3f(5.0, 11.0, 5.0) + 13.0, 4), 0.0, rough(q * vec3f(5.0, 11.0, 5.0) + 47.0, 4)) - 0.5;
    let y = q.y + (slow - 0.5) * 0.09 + curl.x * 0.055;
    let band = cloudy(vec3f(2.0, y * 13.0, 5.0));
    let thin = cloudy(vec3f(9.0, y * 41.0, 3.0));
    let streak = rough(vec3f(q.x * 5.0, y * 38.0, q.z * 5.0) + curl * 3.0, 4);
    let base = view.globe_color.rgb * mix(0.40, 1.42, band) * mix(0.82, 1.14, thin) * mix(0.72, 1.24, streak);
    return mix(base, vec3f(bright(base)) * vec3f(1.12, 0.95, 0.80), 0.55 * smoothstep(0.35, 0.7, streak));
}

// How much of the light the rings of a world stop, so many of its radii from its middle: wide bands of ice, thin gaps
// where moons have swept it clean, and thousands of fine ringlets.
fn ringed(far: f32) -> f32 {
    // In radii of the world.
    let pixel = length(view.up.xyz) * 2.0 / view.up.w / view.globe.w;
    if (far < 1.22 || far > 2.32) { return 0.0; }
    let inner = smoothstep(1.24, 1.52, far) * 0.42;
    let wide = smoothstep(1.52, 1.56, far) * smoothstep(1.96, 1.94, far);
    let outer = smoothstep(2.03, 2.05, far) * smoothstep(2.27, 2.25, far) * 0.62;
    let gap = 1.0 - 0.85 * smoothstep(0.008, 0.003, abs(far - 2.215));
    // Ringlets at every size, but none finer than the picture can show.
    let coarse = cloudy(vec3f(far * 23.0, 3.0, 7.0));
    let grain = rough(vec3f(far * 70.0, 3.0, 7.0), 4);
    let fine = mix(0.5, cloudy(vec3f(far * 620.0, 1.0, 2.0)), smoothstep(0.0016, 0.0004, pixel));
    let moons = smoothstep(0.004, 0.009, abs(far - 1.655)) * smoothstep(0.003, 0.007, abs(far - 1.83));
    return clamp(max(inner * (1.0 - wide), wide) + outer, 0.0, 1.0) * gap * mix(0.25, 1.0, moons)
        * mix(0.62, 1.0, coarse) * mix(0.35, 1.0, smoothstep(0.30, 0.64, grain)) * mix(0.70, 1.0, fine) * view.globe_rings.w;
}

// The rings where one looks: their light, how much they hide, and how far away they are.
struct Rings { light: vec3f, hides: f32, along: f32 }

fn rings_at(direction: vec3f) -> Rings {
    let axis = view.globe_rings.xyz;
    let wide = view.globe.w;
    let slant = dot(direction, axis);
    let along = dot(view.globe.xyz, axis) / select(slant, 1e-5, abs(slant) < 1e-5);
    if (along <= 0.0) { return Rings(vec3f(0.0), 0.0, 1e9); }
    let p = (direction * along - view.globe.xyz) / wide;
    let far = length(p);
    let thick = ringed(far);
    // Seen from the side, one looks through more of it.
    let hides = 1.0 - pow(1.0 - min(thick, 0.97), clamp(0.35 / max(abs(slant), 0.05), 0.8, 4.0));
    let sun = view.sun.xyz;
    let ahead = dot(p, sun);
    // The world's shadow lies across them.
    let shade = select(smoothstep(0.96, 1.03, length(p - sun * ahead)), 1.0, ahead > 0.0);
    // The side that the sun shines on is bright. On the other one, light only seeps through where they are thin.
    let same = dot(axis, sun) * slant < 0.0;
    let lit = select(0.30 * (1.0 - thick), 0.95, same) * mix(0.55, 1.0, abs(dot(axis, sun)));
    // Dusty bands lie between those of clean ice.
    let dusty = rough(vec3f(far * 17.0, 9.0, 4.0), 3);
    let tint = mix(vec3f(0.62, 0.48, 0.35), vec3f(1.0, 0.91, 0.78), smoothstep(1.35, 1.7, far) * mix(0.45, 1.0, smoothstep(0.35, 0.6, dusty)));
    return Rings(tint * lit * shade * view.sun_color.rgb * 1.35, hides, along);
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
        let up = dot(side, sun);
        // Thin and blue on top, and red low down where the sun only grazes it.
        let thin = exp(-(off - 1.0) * 70.0) * 1.5 + exp(-(off - 1.0) * 34.0) * 0.10;
        let dusk = vec3f(1.0, 0.42, 0.16) * exp(-(off - 1.0) * 150.0) * smoothstep(-0.32, -0.02, up) * smoothstep(0.22, 0.0, up);
        let air = view.globe_air.rgb * thin * smoothstep(-0.28, 0.45, up) + dusk;
        return vec4f(air * sun_color * smoothstep(1.12, 1.05, off) * 1.2, 0.0);
    }
    let n = (direction * (along - sqrt(inner)) - view.globe.xyz) / wide;
    let back = vec4f(-view.sky_turn.xyz, view.sky_turn.w);
    let q = turned(back, n);
    let towards = dot(n, sun);
    let facing = max(dot(n, -direction), 0.0);
    // The night comes over it red.
    let light = max(towards, 0.0) * mix(vec3f(1.0, 0.45, 0.22), vec3f(1.0), smoothstep(0.0, 0.26, towards))
        + vec3f(1.0, 0.36, 0.15) * 0.05 * smoothstep(-0.09, 0.02, towards) * smoothstep(0.14, 0.02, towards);
    let gassy = view.globe_color.w;
    var lit = vec3f(0.0);
    if (gassy < 1.0) {
        let ground = land_at(q);
        let clouds = covered(q);
        // Clouds hang above it, so their shadows fall beside them.
        let shade = covered(normalize(q + turned(back, sun - n * towards) * 0.012));
        let mirror = max(dot(reflect(direction, n), sun), 0.0);
        let glint = ground.sea * (pow(mirror, 26.0) * 0.16 + pow(mirror, 240.0) * 0.9);
        let tinted = ground.color * (0.55 + view.globe_color.rgb);
        lit = (tinted * (1.0 - 0.62 * shade) + glint * (1.0 - shade)) * light;
        lit = mix(lit, vec3f(0.86, 0.89, 0.93) * mix(0.72, 1.0, clouds) * light, clouds * 0.94);
    }
    if (gassy > 0.0) { lit = mix(lit, gas_at(q, facing) * light, gassy); }
    if (view.globe_rings.w > 0.0) {
        // Its rings throw thin lines of shadow on it.
        let axis = view.globe_rings.xyz;
        let climb = dot(sun, axis);
        let along_sun = -dot(n, axis) / select(climb, 1e-4, abs(climb) < 1e-4);
        if (along_sun > 0.0) { lit *= 1.0 - 0.85 * ringed(length(n + sun * along_sun)); }
    }
    // One looks through more of its air towards the edge.
    let through = pow(1.0 - facing, 2.6);
    let sunny = smoothstep(-0.18, 0.5, towards);
    lit = lit * (1.0 - 0.55 * through) + view.globe_air.rgb * sunny * (0.05 + 0.85 * through);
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
        if (view.globe_rings.w > 0.0) {
            // Half of the rings are behind the world, and the other half before it.
            let rings = rings_at(direction);
            let ahead = dot(direction, view.globe.xyz);
            let behind = world.a > 0.0 && rings.along > ahead;
            let hides = select(rings.hides, 0.0, behind);
            color = (color * (1.0 - world.a) + world.rgb) * (1.0 - hides) + rings.light * hides;
            clear = (1.0 - world.a) * (1.0 - hides);
        } else {
            color = color * (1.0 - world.a) + world.rgb;
            clear = 1.0 - world.a;
        }
    }
    // Stars, where the sky itself is dark.
    let dark = clear * (1.0 - clamp(bright(color) * 12.0, 0.0, 1.0));
    if (dark * view.above.w > 0.0) {
        let q = turned(vec4f(-view.sky_turn.xyz, view.sky_turn.w), direction) * 220.0;
        let cell = floor(q);
        var seed = mixed(u32(i32(cell.x) + 4096)) ^ mixed(u32(i32(cell.y) + 9000) * 7u) ^ mixed(u32(i32(cell.z) + 20000) * 13u);
        let there = vec3f(chance(&seed), chance(&seed), chance(&seed));
        let size = chance(&seed);
        let warm = chance(&seed);
        let off = length(q - cell - there);
        // Far more of them, and a glow, where one looks along the disc of the galaxy. Lanes of dust cross it.
        let far = q / 220.0;
        let away = abs(dot(far, normalize(vec3f(0.36, 0.80, 0.48))) + (rough(far * 3.0 + 9.0, 3) - 0.5) * 0.16);
        let band = exp(-away * away * 26.0);
        let dust = smoothstep(0.38, 0.62, rough(far * 5.5 + 3.0, 5));
        let tint = mix(vec3f(0.70, 0.82, 1.0), vec3f(1.0, 0.82, 0.62), warm);
        color += dark * tint * smoothstep(0.24, 0.0, off) * pow(size, mix(40.0, 14.0, band * dust)) * 8.0 * view.above.w;
        color += dark * mix(vec3f(0.55, 0.62, 0.95), vec3f(1.0, 0.80, 0.62), dust) * band * dust * 0.010 * view.above.w;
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
        // Large enough for all of it, also for whoever looks down on it.
        right = normalize(cross(puff.way.xyz, middle) + vec3f(1e-6));
        let across = normalize(cross(right, middle) + vec3f(1e-6));
        up = puff.way.xyz * 0.5 / puff.at.w + across * sign(dot(across, puff.way.xyz) + 1e-6) * 1.05;
        right *= 1.15;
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

fn ember_at(c: vec3i) -> f32 {
    var h = u32(c.x) * 0x8da6b343u + u32(c.y) * 0xd8163841u + u32(c.z) * 0xcb1ab31fu;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    return f32((h ^ (h >> 13u)) & 0xffffu) / 65535.0;
}

fn swirl(p: vec3f) -> f32 {
    let i = vec3i(floor(p));
    let f = p - floor(p);
    let u = f * f * (3.0 - 2.0 * f);
    let low = mix(mix(ember_at(i), ember_at(i + vec3i(1, 0, 0)), u.x), mix(ember_at(i + vec3i(0, 1, 0)), ember_at(i + vec3i(1, 1, 0)), u.x), u.y);
    let high = mix(mix(ember_at(i + vec3i(0, 0, 1)), ember_at(i + vec3i(1, 0, 1)), u.x), mix(ember_at(i + vec3i(0, 1, 1)), ember_at(i + vec3i(1, 1, 1)), u.x), u.y);
    return mix(low, high, u.z);
}

/// How much burning gas there is at a point, from 0 to 1. `q` is 1 wide from the middle to the edge, and its height goes from 0 to 1.
/// `tall` is how many times as high as half its width it is.
fn burning(q: vec3f, tall: f32, seconds: f32, seed: f32) -> f32 {
    let h = q.y;
    let run = seconds * 2.4;
    let p = vec3f(q.x, h * tall, q.z);
    // It leans and curls more the higher it gets, and all of that is carried upwards.
    let big = p * vec3f(0.95, 0.55, 0.95) + vec3f(seed, seed - run * 0.62, -seed);
    let bend = (vec2f(swirl(big), swirl(big + 31.7)) - 0.5) * (0.25 + 1.75 * h);
    let at = vec3f(p.x + bend.x, p.y, p.z + bend.y);
    let wide = (0.74 + 0.16 * sin(seed * 5.0)) * pow(1.0 - h, 0.62) * smoothstep(-0.05, 0.12, h);
    let sheets = swirl(at * vec3f(2.5, 1.05, 2.5) + vec3f(-seed, -run * 1.15, seed)) - 0.5;
    let threads = swirl(at * vec3f(5.6, 2.3, 5.6) + vec3f(seed, -run * 2.1, 0.0)) - 0.5;
    let edge = wide - length(at.xz) + sheets * (0.55 + 1.25 * h) + threads * (0.22 + 0.55 * h);
    // The gas burns at its skin. What is inside has no air yet, and is dark near to the fuel.
    let inside = smoothstep(0.30, 0.62, edge) * (1.0 - h) * 0.72;
    return clamp(edge * 4.2, 0.0, 1.0) * (1.0 - inside);
}

/// What an eye sees of a flame along its look: light, and in w how much of what is behind is hidden.
fn flame(look: vec3f, up_to: f32, puff: Puff) -> vec4f {
    let long = max(length(puff.way.xyz), 1e-3);
    let up = puff.way.xyz / long;
    let side = normalize(cross(up, look) + vec3f(1e-6, 0.0, 1e-6));
    let front = cross(side, up);
    let foot = puff.at.xyz - puff.way.xyz * 0.5;
    let wide = puff.at.w;
    // The look within a round column around it.
    let from_ = vec3f(dot(-foot, side) / wide, dot(-foot, up) / long, dot(-foot, front) / wide);
    let way = vec3f(dot(look, side) / wide, dot(look, up) / long, dot(look, front) / wide);
    let a = max(dot(way.xz, way.xz), 1e-6);
    let b = dot(from_.xz, way.xz);
    let c = dot(from_.xz, from_.xz) - 1.3;
    let root = b * b - a * c;
    if (root <= 0.0) { return vec4f(0.0); }
    var near = max((-b - sqrt(root)) / a, 0.15);
    var far = min((-b + sqrt(root)) / a, up_to);
    let low = -from_.y / select(way.y, 1e-5, abs(way.y) < 1e-5);
    let high = (1.0 - from_.y) / select(way.y, 1e-5, abs(way.y) < 1e-5);
    near = max(near, min(low, high));
    far = min(far, max(low, high));
    if (far <= near) { return vec4f(0.0); }
    // Far away it is small, and needs fewer.
    let steps = i32(clamp(170.0 * wide / near, 5.0, 18.0));
    let step = (far - near) / f32(steps);
    let shift = fract(52.9829189 * fract(dot(floor(look.xy * 2000.0), vec2f(0.06711056, 0.00583715))));
    var light = vec3f(0.0);
    var through = 1.0;
    for (var i = 0; i < steps; i++) {
        let q = from_ + way * (near + step * (f32(i) + shift));
        let gas = burning(q, long / wide, puff.way.w, puff.more.z);
        if (gas <= 0.003) { continue; }
        // Nearly white where it is thick and low, then orange, and dark red where soot cools at the tips.
        let heat = gas * (1.12 - 0.72 * q.y);
        var glows = mix(vec3f(0.42, 0.020, 0.0008), vec3f(1.0, 0.17, 0.010), smoothstep(0.08, 0.50, heat));
        glows = mix(glows, vec3f(1.0, 0.36, 0.05), smoothstep(0.55, 1.05, heat));
        let much = gas * step / wide;
        light += through * glows * much * (0.35 + 2.9 * heat * heat);
        through *= exp(-much * 0.85);
    }
    return vec4f(light, 1.0 - through);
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
        // It rolls: what is small is carried along by what is large.
        let roll = vec2f(wobble(p.uv * 1.3 - seed, seed + 3.0), wobble(p.uv * 1.3 + seed + 9.0, seed + 4.0)) - 0.5;
        let place = p.uv + roll * 0.9;
        let cloud = wobble(place * 1.7 + seed, seed) * 0.46 + wobble(place * 3.9 - seed, seed + 1.0) * 0.27 + wobble(place * 8.3, seed + 2.0) * 0.17 + wobble(place * 17.0, seed + 5.0) * 0.10;
        // Each lump has a side that is turned to the sky, and one that lies in its own shade.
        let c = cos(puff.way.w);
        let s = sin(puff.way.w);
        let higher = place + vec2f(s, c) * 0.13;
        let above = wobble(higher * 1.7 + seed, seed) * 0.46 + wobble(higher * 3.9 - seed, seed + 1.0) * 0.27 + wobble(higher * 8.3, seed + 2.0) * 0.17 + 0.05;
        let lump = clamp(1.0 + (cloud - above) * 2.6, 0.45, 1.6);
        // An eye inside of a large one has only a part of it before itself.
        let before_us = smoothstep(0.05, 0.4 + puff.at.w * 0.9, far);
        alpha = smoothstep(1.0, 0.1, r + (cloud - 0.5) * 0.9) * puff.color.a * soft * before_us;
        light = color * (p.around * lump + puff.more.x) * alpha;
    } else if (kind == SPARK) {
        let thin = max(1.0 - abs(p.uv.x), 0.0);
        let ends = 1.0 - pow(abs(p.uv.y), 4.0);
        light = color * puff.more.x * thin * thin * ends * soft;
        alpha = 0.0;
    } else if (kind == FLAME) {
        let look = p.at / max(far, 1e-3);
        let seen = flame(look, behind, puff);
        light = color * seen.rgb * puff.more.x * puff.color.a;
        alpha = seen.w * 0.55 * puff.color.a;
    } else {
        let around = atan2(p.uv.y, p.uv.x);
        let star = 0.45 + 0.55 * pow(abs(cos(around * 2.5 + seed)), 6.0) * wobble(vec2f(around * 2.0, seed), seed);
        let core = pow(max(1.0 - r / star, 0.0), 1.6) + 0.6 * pow(max(1.0 - r, 0.0), 4.0);
        light = color * puff.more.x * core * soft;
    }
    let there = textureSampleLevel(air, smooth_, vec3f(uv, sqrt(clamp(length(p.at) / AIR_REACH, 0.0, 1.0))), 0.0);
    return vec4f(light * there.a + there.rgb * alpha, alpha);
}
