// Draws specks. Follows paint.wgsl and specks_read.wgsl.

@group(3) @binding(0) var<storage, read> list: array<Speck>;
@group(3) @binding(1) var<uniform> specks: Specks;

struct SpeckPoint {
    @builtin(position) screen: vec4f,
    @location(0) at: vec3f,
    @location(1) uv: vec2f,
    @location(2) light: vec3f,
    @location(3) @interpolate(flat) hides: vec3f,    // how much is there, how much of that hides, shape
}

@vertex
fn speck_point(@builtin(vertex_index) i: u32, @builtin(instance_index) id: u32) -> SpeckPoint {
    let speck = list[(specks.numbers.x + id) % specks.numbers.y];
    let middle = speck.at.xyz;
    let far = dot(middle, view.forward.xyz);
    if (speck.way.w <= 0.0 || far < 0.06) {
        return SpeckPoint(vec4f(0.0, 0.0, -1.0, 1.0), vec3f(0.0), vec2f(0.0), vec3f(0.0), vec3f(0.0));
    }
    let kind = specks.kinds[u32(speck.light.w)];
    let part = speck.at.w / speck.way.w;
    let shape = u32(kind.look.x);
    var xs = array(-1.0, 1.0, -1.0, 1.0, 1.0, -1.0);
    var ys = array(-1.0, -1.0, 1.0, -1.0, 1.0, 1.0);
    let corner = vec2f(xs[i], ys[i]);
    let size = mix(kind.size.x, kind.size.y, speck.pull.w) * mix(1.0, kind.size.z, part);
    // Never thinner than a pixel, or it would flicker. It is fainter instead.
    let pixel = far * length(view.up.xyz) * 2.0 / view.up.w;
    // A streak right before the eye stays a thin line. As wide as it is, it would be a glowing beam.
    let widest = select(1e9, far * STREAK_WIDTH, shape == LINE);
    let shown = max(min(size, widest), pixel * 0.6);
    var there = min(size / shown, 1.0);
    var right = normalize(view.right.xyz) * shown;
    var up = normalize(view.up.xyz) * shown;
    let along = speck.way.xyz * kind.size.w * 0.5;
    let long = length(along);
    if (long > shown * 0.5) {
        up = along + along / long * shown;
        right = normalize(cross(along, middle) + vec3f(1e-6)) * shown;
    } else {
        there *= min(size / shown, 1.0);
    }
    let at = middle + right * corner.x + up * corner.y;
    let fade = 1.0 - smoothstep(0.65, 1.0, part);
    // Soft ones come slowly, or they would pop up.
    let comes = select(1.0, smoothstep(0.0, 0.12, part), shape == SOFT);
    let look = mix(kind.first, kind.last, part);
    let falls_on = select(speck.light.rgb, vec3f(0.0), shape == LINE);
    let light = linear(look.rgb) * (max(falls_on, vec3f(0.0)) + look.w);
    let hides = select(kind.look.y, 0.0, shape == LINE);
    return SpeckPoint(view.to_screen * vec4f(at, 1.0), at, corner, light, vec3f(there * fade * comes, hides, f32(shape)));
}

@fragment
fn paint_speck(p: SpeckPoint) -> @location(0) vec4f {
    let far = dot(p.at, view.forward.xyz);
    let behind = view.forward.w / max(textureLoad(depths, vec2i(p.screen.xy), 0), 1e-7);
    let r = length(p.uv);
    let shape = u32(p.hides.z);
    var much = p.hides.x;
    var light = p.light;
    if (shape == LINE) {
        let thin = max(1.0 - abs(p.uv.x), 0.0);
        much *= thin * (1.0 - pow(abs(p.uv.y), 4.0));
    } else if (shape == BALL) {
        much *= smoothstep(1.0, 0.75, r);
        // Rounder than a disc.
        light *= 1.15 - 0.45 * r * r;
    } else {
        much *= smoothstep(1.0, 0.0, r) * clamp((behind - far) * 4.0, 0.0, 1.0);
    }
    if (much < 0.002) { discard; }
    let uv = p.screen.xy / vec2f(view.right.w, view.up.w);
    let air_there = textureSampleLevel(air, smooth_, vec3f(uv, sqrt(clamp(length(p.at) / AIR_REACH, 0.0, 1.0))), 0.0);
    let alpha = much * p.hides.y;
    let shines = select(alpha, much, p.hides.y == 0.0);
    return vec4f(light * air_there.a * shines + air_there.rgb * alpha, alpha);
}
