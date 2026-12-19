// What rough surfaces mirror, at half size. The pass before only noted which points are such mirrors and which way they
// face. Each picture asks another one of any four points, and mirrors.wgsl spreads what they know over the others.

@group(3) @binding(1) var noted: texture_2d<f32>;        // rgb: which way it faces. a: how rough it is, below 0

@fragment
fn trace_mirrors(@builtin(position) screen: vec4f) -> @location(0) vec4f {
    let size = vec2f(view.right.w, view.up.w);
    let q = min(asked_of(vec2i(screen.xy), view.numbers.z), vec2i(size) - 1);
    let note = textureLoad(noted, q, 0);
    if (note.a >= 0.0) { return vec4f(0.0); }
    let at = place_of(q, size);
    let n = normalize(note.rgb);
    let v = normalize(at);
    // Which way the triangles face is a little off at edges, and must not turn away from the eye there.
    var plain_n = plain_facing(q, at, size);
    plain_n = select(n, plain_n, dot(plain_n, n) > 0.3);
    let way = reflect(v, n);
    let roughness = -note.a;
    let found = follow_mirror(at, plain_n, way, roughness, grain(vec2f(q) + 0.5, view.numbers.z));
    let around = bounced(at, normalize(mix(way, n, roughness * roughness)), 0.35);
    return vec4f(min(mix(around, found.rgb, found.a), vec3f(100.0)), max(mirrored_far, 0.01));
}
