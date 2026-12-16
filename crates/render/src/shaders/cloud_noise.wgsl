// A block of noise that fits onto itself on all sides: billows, their small copies, and large soft areas.

@group(0) @binding(0) var out: texture_storage_3d<rgba8unorm, write>;

fn mixed(n: u32) -> u32 {
    var x = n * 747796405u + 2891336453u;
    x = ((x >> ((x >> 28u) + 4u)) ^ x) * 277803737u;
    return (x >> 22u) ^ x;
}

fn corner(c: vec3i, period: i32, seed: u32) -> vec3f {
    let w = vec3u((c % period + period) % period);
    let a = mixed(w.x ^ mixed(w.y ^ mixed(w.z ^ mixed(seed))));
    let b = mixed(a);
    return vec3f(f32(a), f32(b), f32(mixed(b))) / 4294967296.0;
}

// Soft hills, about -1 to 1.
fn soft(p: vec3f, period: i32, seed: u32) -> f32 {
    let q = p * f32(period);
    let i = floor(q);
    let f = q - i;
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    var sum = 0.0;
    for (var k = 0; k < 8; k++) {
        let c = vec3f(f32(k & 1), f32((k >> 1) & 1), f32(k >> 2));
        let near = mix(1.0 - u, u, c);
        sum += near.x * near.y * near.z * dot(corner(vec3i(i + c), period, seed) * 2.0 - 1.0, f - c);
    }
    return sum * 1.6;
}

// 1 at points that are strewn about, and less the further from them.
fn cells(p: vec3f, period: i32, seed: u32) -> f32 {
    let q = p * f32(period);
    let i = floor(q);
    let f = q - i;
    var nearest = 1.0;
    for (var k = 0; k < 27; k++) {
        let c = vec3f(f32(k % 3), f32((k / 3) % 3), f32(k / 9)) - 1.0;
        let d = c + corner(vec3i(i + c), period, seed) - f;
        nearest = min(nearest, dot(d, d));
    }
    return 1.0 - sqrt(nearest);
}

@compute @workgroup_size(4, 4, 4)
fn make_noise(@builtin(global_invocation_id) id: vec3u) {
    let size = textureDimensions(out);
    if (any(id >= size)) { return; }
    let p = (vec3f(id) + 0.5) / vec3f(size);
    let hills = soft(p, 3, 1u) * 0.6 + soft(p, 6, 2u) * 0.3 + soft(p, 12, 3u) * 0.15;
    let balls = cells(p, 4, 4u) * 0.6 + cells(p, 8, 5u) * 0.27 + cells(p, 16, 6u) * 0.13;
    // Spread evenly from 0 to 1, so that a cover of a half is half of the sky.
    let big = smoothstep(0.12, 0.88, 0.5 + hills * 0.42 + (balls - 0.52) * 0.9);
    let small = clamp((cells(p, 4, 7u) * 0.5 + cells(p, 8, 8u) * 0.32 + cells(p, 16, 9u) * 0.18 - 0.2) * 1.7, 0.0, 1.0);
    let wide = smoothstep(-0.55, 0.55, soft(p, 3, 10u) * 0.75 + soft(p, 6, 11u) * 0.4);
    textureStore(out, id, vec4f(big, small, wide, 1.0));
}
