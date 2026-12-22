// Stretches a picture to another size, for what a new size of the picture still needs from the one before.

@group(0) @binding(0) var from_picture: texture_2d<f32>;
@group(0) @binding(1) var smooth_edge: sampler;

struct Corner { @builtin(position) at: vec4f, @location(0) uv: vec2f }

@vertex
fn corner(@builtin(vertex_index) i: u32) -> Corner {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Corner(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}

@fragment
fn carry(p: Corner) -> @location(0) vec4f {
    return textureSampleLevel(from_picture, smooth_edge, p.uv, 0.0);
}
