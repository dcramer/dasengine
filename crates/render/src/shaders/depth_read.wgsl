// Where the points of the picture are, from `depths` alone.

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
