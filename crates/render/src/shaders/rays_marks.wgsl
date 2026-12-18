// Marks on what a clear mirror shows. Those near the eye lie in the buffer of the rays, one after the other.

const RAY_MARKS = 20482u;      // RAY_NODES + (2048 + 512) * 4

fn worn(before: RaySurface, at: vec3f) -> RaySurface {
    var s = before;
    // Where many marks lie on each other, the last ones cover the others.
    for (var i = 0u; i < rays[1].w; i++) {
        let first = RAY_MARKS + i * 5u;
        let middle = row(first);
        let from_middle = at - middle.xyz;
        let way = row(first + 1u);
        let side = row(first + 2u);
        let place = vec3f(dot(from_middle, side.xyz) / middle.w, dot(from_middle, cross(way.xyz, side.xyz)) / way.w, dot(from_middle, way.xyz) / side.w);
        if (any(abs(place) > vec3f(1.0))) { continue; }
        let color = row(first + 3u);
        let more = row(first + 4u);
        let kind = i32(more.x);
        let here = stamp(kind, place.xy, more.y);
        let wears = select(smoothstep(0.25, 0.5, dot(s.n, way.xyz)), 1.0, kind == BURNT);
        let hides = clamp(here.x, 0.0, 1.0) * color.a * wears * (1.0 - smoothstep(0.7, 1.0, abs(place.z)));
        let own = pow(color.rgb, vec3f(2.2)) * here.w;
        // Its glow is of its own colour, and that of a surface too.
        let glow = mix(s.color * s.glow, own * more.z, hides);
        s.color = mix(s.color, own, hides);
        s.glow = max(glow.r, max(glow.g, glow.b)) / max(max(s.color.r, max(s.color.g, s.color.b)), 1e-3);
        s.roughness = mix(s.roughness, select(here.z, more.w, more.w >= 0.0), hides);
        s.metal = mix(s.metal, 0.0, hides);
    }
    return s;
}
