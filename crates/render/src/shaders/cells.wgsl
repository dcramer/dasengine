// Finds which lamps reach each cell of the view, and each block of the world around the eye.

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(4) var<storage, read> lamps: array<Lamp>;
@group(1) @binding(0) var<storage, read_write> near_lamps: array<u32>;

@compute @workgroup_size(4, 3, 4)
fn find_lamps(@builtin(global_invocation_id) id: vec3u) {
    if (any(id >= CELLS)) { return; }
    let low = vec2f(id.xy) / vec2f(CELLS.xy);
    let high = vec2f(id.xy + 1u) / vec2f(CELLS.xy);
    let near = cell_depth(f32(id.z));
    let far = cell_depth(f32(id.z) + 1.0);
    // The corners of the cell, right and up and ahead.
    let wide = length(view.right.xyz);
    let tall = length(view.up.xyz);
    let left = (low.x * 2.0 - 1.0) * wide;
    let right = (high.x * 2.0 - 1.0) * wide;
    let top = (1.0 - low.y * 2.0) * tall;
    let bottom = (1.0 - high.y * 2.0) * tall;
    let small = vec3f(min(left * near, left * far), min(bottom * near, bottom * far), near);
    let large = vec3f(max(right * near, right * far), max(top * near, top * far), far);
    let first = ((id.z * CELLS.y + id.y) * CELLS.x + id.x) * LAMP_WORDS;
    let count = min(u32(view.numbers.x), LAMP_WORDS * 32u);
    for (var word = 0u; word < LAMP_WORDS; word++) {
        var bits = 0u;
        for (var bit = 0u; bit < 32u; bit++) {
            let i = word * 32u + bit;
            if (i >= count) { break; }
            let lamp = lamps[i];
            let at = vec3f(dot(lamp.at.xyz, view.right.xyz) / wide, dot(lamp.at.xyz, view.up.xyz) / tall, dot(lamp.at.xyz, view.forward.xyz));
            let off = at - clamp(at, small, large);
            if (dot(off, off) < lamp.at.w * lamp.at.w) { bits |= 1u << bit; }
        }
        near_lamps[first + word] = bits;
    }
}

@compute @workgroup_size(4, 4, 4)
fn find_lamps_around(@builtin(global_invocation_id) id: vec3u) {
    if (any(id >= BLOCKS)) { return; }
    let low = (vec3f(id) - vec3f(BLOCKS) * 0.5) * BLOCK;
    let first = block_of(low + BLOCK * 0.5) * LAMP_WORDS;
    let count = min(u32(view.numbers.x), LAMP_WORDS * 32u);
    for (var word = 0u; word < LAMP_WORDS; word++) {
        var bits = 0u;
        for (var bit = 0u; bit < 32u; bit++) {
            let i = word * 32u + bit;
            if (i >= count) { break; }
            let off = lamps[i].at.xyz - clamp(lamps[i].at.xyz, low, low + BLOCK);
            let reach = lamps[i].at.w;
            if (dot(off, off) < reach * reach) { bits |= 1u << bit; }
        }
        near_lamps[first + word] = bits;
    }
}
