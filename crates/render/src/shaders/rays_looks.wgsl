// What rays see on the things that they hit: their skins and the patterns of their surfaces.

// The last number is below 0 while the skin has not arrived.
fn ray_skin(skin: i32, uv: vec2f) -> vec4f {
    let finest = skins_ready[skin].y;
    if (finest >= 8.5) { return vec4f(-1.0); }
    return textureSampleLevel(skins, again, uv, i32(skins_ready[skin].x), max(finest, 2.0));
}

fn ray_pattern(of_: i32, facing: vec3f, inside: vec3f) -> vec3f {
    var material = of_;
    if (material >= LAYERED) { material = i32(layered[material - LAYERED].much.x); }
    let layer = layer_of(material);
    if (layer < 0 || material == LEAF) { return vec3f(1.0); }
    let a = abs(facing);
    let q = inside / REPEATS;
    let place = select(select(q.xy, q.xz, a.y > a.z), q.zy, a.x > max(a.y, a.z));
    return textureSampleLevel(tints, again, place, layer, 2.5).rgb * 2.0;
}
