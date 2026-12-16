// Drops in the air, and where they burst. The graphics card makes them all: each is one of a fixed number in a box that
// moves with the eye, while they themselves stay in the world. Follows paint.wgsl.

struct Drop {
    @builtin(position) screen: vec4f,
    @location(0) at: vec3f,
    @location(1) uv: vec2f,
    @location(2) @interpolate(flat) look: vec2f,     // how much of it there is, and 1 for a splash
}

const NO_DROP = Drop(vec4f(0.0, 0.0, -1.0, 1.0), vec3f(0.0), vec2f(0.0), vec2f(0.0));

fn three(which: u32, more: u32) -> vec3f {
    var seed = mixed(which * 3u + more * 7919u);
    let a = chance(&seed);
    let b = chance(&seed);
    return vec3f(a, b, chance(&seed));
}

fn corner_of(i: u32) -> vec2f {
    var xs = array(-1.0, 1.0, -1.0, 1.0, 1.0, -1.0);
    var ys = array(-1.0, -1.0, 1.0, -1.0, 1.0, 1.0);
    return vec2f(xs[i], ys[i]);
}

// What the map from above has at a place: metres above the eye, along the way that is up.
fn roof_at(p: vec3f) -> f32 {
    let size = vec2f(textureDimensions(sun_shadows));
    let depth = textureLoad(sun_shadows, clamp(vec2i(p.xy * size), vec2i(0), vec2i(size) - 1), RAIN_MAP, 0);
    return select((0.5 - depth) * RAIN_DEEP, -1e6, depth >= 1.0);
}

@vertex
fn drop_point(@builtin(vertex_index) i: u32, @builtin(instance_index) which: u32) -> Drop {
    let corner = corner_of(i);
    // Three of four are close by. The others stand for all that are further away.
    let further = (which & 3u) == 3u;
    let box = select(16.0, 32.0, further);
    let start = three(which, 0u);
    let middle = (fract(start + (view.rain_moved.xyz - view.anchor.xyz) / box) - 0.5) * box;
    let far = length(middle);
    let ahead = dot(middle, view.forward.xyz);
    if (ahead < 0.3 || far > box * 0.5) { return NO_DROP; }
    let up = view.sky_up.xyz;
    let map = on_rain_map(middle);
    if (all(map.xy > vec2f(0.0)) && all(map.xy < vec2f(1.0)) && roof_at(map) > dot(middle, up)) { return NO_DROP; }
    // As long as it falls while a shutter would be open.
    let along = view.rain_falls.xyz * select(0.018, 0.030, further);
    let side = normalize(cross(along, middle) + vec3f(1e-6));
    let pixel = far * length(view.up.xyz) * 2.0 / view.up.w;
    let wide = select(0.0016, 0.0045, further);
    let shown = max(wide, pixel * 0.55);
    let at = middle + along * 0.5 * corner.y + side * shown * corner.x;
    let fade = smoothstep(0.4, 1.4, far) * (1.0 - smoothstep(0.36, 0.5, far / box));
    return Drop(view.to_screen * vec4f(at, 1.0), at, corner, vec2f(fade * wide / shown, 0.0));
}

@vertex
fn splash_point(@builtin(vertex_index) i: u32, @builtin(instance_index) which: u32) -> Drop {
    let corner = corner_of(i);
    let time = view.numbers.y / 0.16 + three(which, 0u).x;
    let turn = floor(time);
    let part = time - turn;
    let box = 16.0;
    let start = three(which, u32(turn % 65536.0) + 1u);
    let high = (fract(start - view.anchor.xyz / box) - 0.5) * box;
    let up = view.sky_up.xyz;
    let map = on_rain_map(high);
    let roof = roof_at(map);
    if (roof < -1e5) { return NO_DROP; }
    // On the sea if that is higher.
    let level = select(roof, max(roof, -view.sea.x), view.sea.z > 0.0);
    let middle = high + up * (level - dot(high, up));
    let far = length(middle);
    if (dot(middle, view.forward.xyz) < 0.3 || far > 8.0) { return NO_DROP; }
    let size = (0.010 + 0.022 * part) * (0.7 + 0.6 * start.y);
    let side = normalize(cross(up, middle) + vec3f(1e-6));
    let at = middle + side * corner.x * size + up * (corner.y * 0.6 + 0.6) * size;
    let fade = (1.0 - part) * (1.0 - smoothstep(5.0, 8.0, far)) * smoothstep(0.4, 1.0, far);
    return Drop(view.to_screen * vec4f(at, 1.0), at, corner, vec2f(fade, 1.0));
}

@fragment
fn paint_drop(p: Drop) -> @location(0) vec4f {
    var part = 0.0;
    if (p.look.y > 0.5) {
        // A little crown: a bowl that is open above.
        let bowl = abs(length(vec2f(p.uv.x, p.uv.y * 0.9 - 0.6)) - 0.85);
        part = smoothstep(0.32, 0.0, bowl) * step(p.uv.y, 0.75) * 0.55;
    } else {
        part = (1.0 - abs(p.uv.x) * 0.7) * (1.0 - p.uv.y * p.uv.y) * 0.62;
    }
    part *= p.look.x;
    if (part <= 0.002) { discard; }
    let behind = view.forward.w / max(textureLoad(depths, vec2i(p.screen.xy), 0), 1e-7);
    if (behind < dot(p.at, view.forward.xyz)) { discard; }
    // A drop turns the picture upside down: mostly one sees the bright sky in it.
    let up = view.sky_up.xyz;
    let ahead = normalize(p.at);
    var light = sky_at(normalize(ahead + up * 0.9), 1.0) * 0.75 + bounced(p.at, up, 0.0) * 0.25;
    for (var l = 0u; l < min(u32(view.numbers.x), 24u); l++) {
        light += lamps[l].color.rgb * lamp_at(lamps[l], p.at).w * 0.12;
    }
    return vec4f(light * part, part * 0.6);
}
