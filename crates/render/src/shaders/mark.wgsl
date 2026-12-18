// Marks on surfaces: holes, soot, blood, cracks, leaks, tracks and signs. Each is a box, and whatever surface lies in it
// wears the mark, around corners too. A mark has its own relief and shine, and takes light as the surface would.

@group(3) @binding(0) var<storage, read> marks: array<Mark>;
// Which way the surface faces at each pixel, from the first pass.
@group(1) @binding(0) var facings: texture_2d<f32>;

struct MarkPoint { @builtin(position) screen: vec4f, @location(0) ray: vec3f, @location(1) @interpolate(flat) which: u32 }

// A rectangle on the screen around the box. Its sides would vanish as soon as the eye is in it.
@vertex
fn mark_point(@builtin(vertex_index) i: u32, @builtin(instance_index) which: u32) -> MarkPoint {
    let mark = marks[which];
    let up = cross(mark.way.xyz, mark.side.xyz);
    var low = vec2f(1.0);
    var high = vec2f(-1.0);
    for (var c = 0u; c < 8u; c++) {
        let s = vec3f(f32(c & 1u), f32((c >> 1u) & 1u), f32(c >> 2u)) * 2.0 - 1.0;
        let at = mark.at.xyz + mark.side.xyz * (s.x * mark.at.w) + up * (s.y * mark.way.w) + mark.way.xyz * (s.z * mark.side.w);
        let p = view.to_screen * vec4f(at, 1.0);
        if (p.w < 0.02) { low = vec2f(-1.0); high = vec2f(1.0); break; }
        low = min(low, p.xy / p.w);
        high = max(high, p.xy / p.w);
    }
    low = max(low, vec2f(-1.0));
    high = min(high, vec2f(1.0));
    var xs = array(0.0, 1.0, 0.0, 1.0, 1.0, 0.0);
    var ys = array(0.0, 0.0, 1.0, 0.0, 1.0, 1.0);
    let p = mix(low, high, vec2f(xs[i], ys[i]));
    return MarkPoint(vec4f(p, 0.5, 1.0), view.forward.xyz + view.right.xyz * p.x + view.up.xyz * p.y, which);
}

@fragment
fn paint_mark(p: MarkPoint) -> @location(0) vec4f {
    let mark = marks[p.which];
    let pixel = vec2i(p.screen.xy);
    let found = textureLoad(depths, pixel, 0);
    if (found <= 0.0) { discard; }
    let at = p.ray * (view.forward.w / found);
    let up = cross(mark.way.xyz, mark.side.xyz);
    let from_middle = at - mark.at.xyz;
    let place = vec3f(dot(from_middle, mark.side.xyz) / mark.at.w, dot(from_middle, up) / mark.way.w, dot(from_middle, mark.way.xyz) / mark.side.w);
    if (any(abs(place) > vec3f(1.0))) { discard; }
    let n = normalize(textureLoad(facings, pixel, 0).xyz);
    // Not on what stands across it, or the mark would be drawn out into lines.
    let turned_to = smoothstep(0.25, 0.5, dot(n, mark.way.xyz));
    let kind = i32(mark.more.x);
    let seed = mark.more.y;
    // Blades of grass turn every way, and burn all the same.
    let wears = select(turned_to, 1.0, kind == BURNT);
    let here = stamp(kind, place.xy, seed);
    let hides = clamp(here.x, 0.0, 1.0) * mark.color.a * wears * (1.0 - smoothstep(0.7, 1.0, abs(place.z)));
    if (hides <= 0.004) { discard; }
    var bent = n;
    // How large a pixel is on the mark. Relief that is smaller would only sparkle.
    let small = length(at) * 2.0 * length(view.up.xyz) / view.up.w / mark.at.w;
    if (small < 0.12) {
        let step = max(small, 0.012);
        let rise = vec2f(stamp(kind, place.xy + vec2f(step, 0.0), seed).y, stamp(kind, place.xy + vec2f(0.0, step), seed).y) - here.y;
        bent = normalize(n - (mark.side.xyz * rise.x + up * rise.y) / step * (1.0 - small / 0.12));
    }
    let far = length(at);
    let uv = p.screen.xy / vec2f(view.right.w, view.up.w);
    let color = pow(mark.color.rgb, vec3f(2.2)) * here.w;
    let rough = select(here.z, mark.more.w, mark.more.w >= 0.0);
    let light = lit(at, bent, n, color, 0.0, rough, uv, grain(p.screen.xy, view.numbers.z), open_at(uv, dot(at, view.forward.xyz))) + color * mark.more.z;
    let there = textureSampleLevel(air, smooth_, vec3f(uv, sqrt(clamp(far / AIR_REACH, 0.0, 1.0))), 0.0);
    return vec4f(min(light * there.a + there.rgb, vec3f(1000.0)) * hides, hides);
}
