// The surface of a river: a band from bank to bank. It needs the sea's colours, and what is behind the water.

struct StreamPoint {
    at: vec4f,        // the middle, from the eye. w: 1 if a river starts here
    side: vec4f,      // from the middle to one bank. w: how much it hides what is under it
    flow: vec4f,      // metres a second. w: how steep it is
}

@group(3) @binding(0) var<storage, read> streams: array<StreamPoint>;

struct Stream {
    @builtin(position) screen: vec4f,
    @location(0) at: vec3f,
    @location(1) flow: vec4f,
    @location(2) up: vec3f,
    @location(3) across: vec2f,    // -1 and 1 at its banks, and how much it hides
}

@vertex
fn stream_point(@builtin(vertex_index) corner: u32, @builtin(instance_index) i: u32) -> Stream {
    let ends = array<u32, 6>(0u, 1u, 0u, 1u, 1u, 0u);
    let sides = array<f32, 6>(-1.0, -1.0, 1.0, -1.0, 1.0, 1.0);
    let p = streams[i + ends[corner]];
    // A little into the banks, which hide it there. So there is no gap where the land is drawn with fewer triangles.
    let half = length(p.side.xyz);
    let across = sides[corner] * (half + 0.8) / half;
    let at = p.at.xyz + p.side.xyz * across;
    var out = Stream(view.to_screen * vec4f(at, 1.0), at, p.flow, normalize(view.sea_up.xyz), vec2f(across, p.side.w));
    if (streams[i + 1u].at.w > 0.5) { out.screen = vec4f(0.0, 0.0, -1.0, 1.0); }
    return out;
}

// How steep small waves are at a point. They go with the water: two sets of them, and while one starts over the other is
// seen.
fn ripples(place: vec3f, flow: vec3f, up: vec3f, close: f32) -> vec3f {
    var sum = vec3f(0.0);
    for (var i = 0; i < 2; i++) {
        let part = fract(view.numbers.y * 0.45 + f32(i) * 0.5);
        let q = (place - flow * (part - 0.5) / 0.45) * close + f32(i) * 17.3;
        let here = lump(q);
        let e = 0.08;
        let slope = vec3f(lump(q + vec3f(e, 0.0, 0.0)), lump(q + vec3f(0.0, e, 0.0)), lump(q + vec3f(0.0, 0.0, e))) - here;
        sum += slope / e * (1.0 - abs(part * 2.0 - 1.0));
    }
    return sum - up * dot(sum, up);
}

@fragment
fn paint_stream(p: Stream) -> @location(0) vec4f {
    let size = vec2f(view.right.w, view.up.w);
    let uv = p.screen.xy / size;
    let far = length(p.at);
    // Which way this piece really faces. Next to a fall that is not what the light sees.
    let faces = cross(dpdx(p.at), dpdy(p.at));
    let ahead = p.at / far;
    let solid = solid_far(uv, ahead);
    if (far >= solid || far < dry_until(ahead)) { discard; }
    let fast = length(p.flow.xyz);
    // Where it falls, its surface faces the way it goes.
    let goes = p.flow.xyz / max(fast, 0.001);
    let up = normalize(p.up - goes * dot(p.up, goes) * step(0.001, fast));
    let place = p.at + view.anchor.xyz;
    let wide = far * length(view.up.xyz) * 2.0 / size.y / sqrt(max(abs(dot(ahead, up)), 0.02));
    // Steep water is rough water.
    let wild = 0.05 + 0.05 * fast + clamp(p.flow.w * 2.0, 0.0, 0.5);
    let shown = 1.0 - smoothstep(0.15, 0.8, wide);
    var slope = vec3f(0.0);
    if (shown > 0.0) {
        slope = (ripples(place, p.flow.xyz, up, 1.1) + ripples(place, p.flow.xyz * 1.2, up, 3.7) * 0.45) * wild * shown;
    }
    let v = -ahead;
    let below = dot(v, faces) * dot(faces, p.up) < 0.0;
    var n = normalize(up - slope);
    if (below) { n = -n; }
    n = normalize(n + v * max(0.03 - dot(n, v), 0.0));
    let nv = max(dot(n, v), 0.02);
    let roughness = clamp(0.05 + wild * (1.0 - shown) * 0.5, 0.05, 0.4);

    // What is under it, bent by the waves.
    let lean = n - select(up, -up, below);
    let across = vec2f(dot(lean, normalize(view.right.xyz)), -dot(lean, normalize(view.up.xyz)));
    var under_uv = clamp(uv + across * 0.08 * clamp((solid - far) * 0.8, 0.0, 1.0) / (1.0 + far * 0.05), vec2f(0.001), vec2f(0.999));
    var bed = solid_far(under_uv, ahead_of(under_uv));
    if (bed < far) { under_uv = uv; bed = solid; }
    let noise = grain(p.screen.xy, view.numbers.z);
    let sun = sun_light(p.at) * sun_reaching(p.at, up, noise, 4);
    let long = select(min(bed - far, 60.0), 0.0, below);
    let left = exp(-view.sea_absorbs.rgb * long);
    var color = textureSampleLevel(behind, smooth_, under_uv, 0.0).rgb * left + water_glow(p.at, up, sun, 0.0) * (1.0 - left);

    // White where it falls, where it is shallow over stones, and along its banks.
    let deep = max((bed - far) * abs(dot(ahead, up)), 0.0);
    let edge = 1.0 - smoothstep(0.0, 0.10 + fast * 0.05, deep);
    let rapid = smoothstep(0.12, 0.9, p.flow.w) * 0.75 + smoothstep(1.2, 2.5, p.flow.w) * 0.25;
    var foam = 0.0;
    var threads = 1.0;
    let falls = smoothstep(0.8, 2.0, p.flow.w);
    let amount = max(edge * (0.25 + 0.3 * smoothstep(0.02, 0.3, p.flow.w)), rapid);
    if (amount > 0.01 && !below) {
        var lace = 0.0;
        for (var i = 0; i < 2; i++) {
            let part = fract(view.numbers.y * 0.45 + f32(i) * 0.5);
            var q = place - p.flow.xyz * (part - 0.5) / 0.45;
            // Falling water is drawn out into threads.
            q -= goes * dot(q, goes) * 0.85 * falls;
            lace += (lump(q * 2.3) * 0.5 + lump(q * 6.1) * 0.32 + lump(q * 15.0) * 0.18) * (1.0 - abs(part * 2.0 - 1.0));
        }
        let thread = 1.0 - abs(lace * 2.0 - 1.0) * 1.6;
        foam = smoothstep(0.95 - amount * 0.75, 1.10 - amount * 0.45, thread) * min(sea.color.w, 1.0) * smoothstep(0.0, 0.25, amount);
        foam = mix(foam, amount * 0.4, smoothstep(0.05, 0.3, wide));
        // Between the threads one sees into the water, which is full of air.
        foam = mix(foam, 0.35 + 0.6 * smoothstep(0.3, 0.75, lace), falls);
        threads = mix(1.0, 0.55 + 0.45 * smoothstep(0.3, 0.7, lace), falls);
    }

    var way = reflect(ahead, n);
    var around = sky_at(way, roughness * 0.4);
    let known = mirrored(p.at, way, noise, clamp(far * 1.5, 12.0, 120.0));
    let found = water_shows(known, p.at, n, way, far, noise);
    around = mix(around, found.rgb, found.a);
    let mirror = mirror_strength(vec3f(0.02), roughness, nv).x;
    if (!below) {
        color = mix(color, around, mirror) + reflected(n, v, view.sun.xyz, vec3f(0.0), vec3f(0.02), 0.0, max(roughness, 0.09)) * sun;
    }
    let white = vec3f(0.8) * threads * (sky_at(up, 1.0) + sun * max(dot(up, view.sun.xyz), 0.0));
    color = mix(color, white, clamp(foam, 0.0, 0.9));
    color = through_air(color, uv, far);
    // The very edge is thin, and at its mouth it turns into the sea.
    let hides = smoothstep(0.0, 0.04, bed - far) * p.across.y;
    return vec4f(color * hides, hides);
}
