// What surfaces mirror is painted on its own, because one ray for each point is too few for a rough mirror. Here
// neighbours on the same surface and the pictures before make it smooth, and then it joins the rest of the light.

@group(0) @binding(0) var<uniform> view: View;

@group(1) @binding(0) var depths: texture_depth_2d;
@group(1) @binding(1) var facings: texture_2d<f32>;
@group(1) @binding(2) var mirrors: texture_2d<f32>;      // what is mirrored. a: metres the ray went, 0 if there was none
@group(1) @binding(3) var parts: texture_2d<f32>;        // how much of it reaches the eye. a: roughness
@group(1) @binding(4) var before: texture_2d<f32>;       // the smooth ones of the last picture. a: how many are in it
@group(1) @binding(5) var moved: texture_2d<f32>;
@group(1) @binding(6) var smooth_: sampler;

struct Full { @builtin(position) screen: vec4f, @location(0) uv: vec2f }

@vertex
fn full(@builtin(vertex_index) i: u32) -> Full {
    let corner = vec2f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0);
    return Full(vec4f(corner, 0.0, 1.0), corner * vec2f(0.5, -0.5) + 0.5);
}

// A single very bright point must not outshine all others.
fn squeezed(c: vec3f) -> vec3f { return c / (1.0 + bright(c)); }
fn opened(c: vec3f) -> vec3f { return c / max(1.0 - bright(c), 1e-3); }

fn place_of(q: vec2i, size: vec2f) -> vec3f {
    let far = view.forward.w / max(textureLoad(depths, q, 0), 1e-7);
    let xy = (vec2f(q) + 0.5) / size * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0);
    return (view.forward.xyz + view.right.xyz * xy.x + view.up.xyz * xy.y) * far;
}

// The way the plain surface faces, without its bumps. The neighbour that is nearer in depth is on the same surface.
fn plain_facing(q: vec2i, at: vec3f, size: vec2f) -> vec3f {
    let limit = vec2i(size) - 1;
    let a = place_of(min(q + vec2i(1, 0), limit), size) - at;
    let b = at - place_of(max(q - vec2i(1, 0), vec2i(0)), size);
    let c = place_of(min(q + vec2i(0, 1), limit), size) - at;
    let d = at - place_of(max(q - vec2i(0, 1), vec2i(0)), size);
    let x = select(b, a, dot(a, a) < dot(b, b));
    let y = select(d, c, dot(c, c) < dot(d, d));
    return normalize(cross(y, x) + vec3f(0.0, 1e-12, 0.0));
}

const SAMPLES = 12;

@fragment
fn smooth_mirrors(p: Full) -> @location(0) vec4f {
    let q = vec2i(p.screen.xy);
    let part = textureLoad(parts, q, 0);
    if (max(part.r, max(part.g, part.b)) < 1e-4) { return vec4f(0.0); }
    let size = vec2f(textureDimensions(mirrors));
    let limit = vec2i(size) - 1;
    let n = textureLoad(facings, q, 0).xyz;
    let at = place_of(q, size);
    let plain = plain_facing(q, at, size);
    let near = 0.004 + length(at) * 0.003;
    let own = textureLoad(mirrors, q, 0);
    // On rough surfaces one of any four points knows it.
    let right = textureLoad(mirrors, min(q + vec2i(1, 0), limit), 0).a;
    let under = textureLoad(mirrors, min(q + vec2i(0, 1), limit), 0).a;
    let across = textureLoad(mirrors, min(q + vec2i(1, 1), limit), 0).a;
    let went = select(max(right, max(under, across)), own.a, own.a > 0.0);
    // As far as the mirror itself would spread it: more, the further away what it shows is.
    let pixels = size.y / (2.0 * length(view.up.xyz));
    let wide = min(0.5 * part.a * part.a * went / (went + length(at)) * pixels, size.y * 0.03);
    var total = select(0.0, 1.0, own.a > 0.0);
    var sum = squeezed(own.rgb) * total;
    var square = sum * sum;
    if (wide > 0.7 || own.a == 0.0) {
        let turn = grain(p.screen.xy, view.numbers.z) * 2.0 * PI;
        for (var i = 0; i < SAMPLES; i++) {
            let out = max(wide, 1.5) * sqrt((f32(i) + 0.5) / f32(SAMPLES));
            let way = turn + f32(i) * 2.39996323;
            let there = clamp(q + vec2i(round(vec2f(cos(way), sin(way)) * out)), vec2i(0), limit);
            let found = textureLoad(mirrors, there, 0);
            if (found.a == 0.0) { continue; }
            let beside = textureLoad(facings, there, 0).xyz;
            let off = abs(dot(plain, place_of(there, size) - at));
            let rough = textureLoad(parts, there, 0).a;
            let weight = smoothstep(0.2, 0.7, dot(n, beside)) * exp(-off / near - abs(rough - part.a) * 3.0) + 1e-5;
            let c = squeezed(found.rgb);
            sum += c * weight;
            square += c * c * weight;
            total += weight;
        }
    }
    let old_uv = p.uv - textureLoad(moved, q, 0).xy;
    let is_known = view.numbers.z >= 2.0 && all(old_uv >= vec2f(0.0)) && all(old_uv <= vec2f(1.0));
    let old = select(vec4f(0.0), textureSampleLevel(before, smooth_, old_uv, 0.0), is_known);
    if (total <= 0.0) { return old; }
    let mean = sum / total;
    if (old.a < 0.5) { return vec4f(opened(mean), 1.0); }
    // What a clear mirror shows does not move with its surface, so only rough ones remember for long.
    // Too few neighbours cannot tell how much it changes.
    let spread = sqrt(max(square / total - mean * mean, vec3f(0.0))) * 1.5 + 0.004 + 0.3 * exp(-total) * smoothstep(0.1, 0.3, part.a);
    let kept = clamp(squeezed(old.rgb), mean - spread, mean + spread);
    let count = min(old.a + 1.0, mix(2.0, 20.0, smoothstep(0.06, 0.2, part.a)));
    return vec4f(opened(mix(kept, mean, 1.0 / count)), count);
}

@fragment
fn add_mirrors(p: Full) -> @location(0) vec4f {
    let q = vec2i(p.screen.xy);
    return vec4f(textureLoad(mirrors, q, 0).rgb * textureLoad(parts, q, 0).rgb, 0.0);
}
