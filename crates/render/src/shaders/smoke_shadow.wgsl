// Smoke in the maps of the sun. A map can only say where the light ends, so smoke is drawn with holes: as many as there is
// light that gets through. What asks the map asks several points, and sees them as half a shadow.

@group(0) @binding(0) var<uniform> view: View;

struct Puff { at: vec4f, color: vec4f, way: vec4f, more: vec4f }
@group(1) @binding(0) var<storage, read> puffs: array<Puff>;

struct SmokePoint { @builtin(position) screen: vec4f, @location(0) uv: vec2f, @location(1) @interpolate(flat) which: u32 }

// Six points for each map, so the number of the point says which map it is.
@vertex
fn smoke_point(@builtin(vertex_index) i: u32, @builtin(instance_index) which: u32) -> SmokePoint {
    let puff = puffs[which];
    var xs = array(-1.0, 1.0, -1.0, 1.0, 1.0, -1.0);
    var ys = array(-1.0, -1.0, 1.0, -1.0, 1.0, 1.0);
    let corner = vec2f(xs[i % 6u], ys[i % 6u]);
    let map = view.sun_maps[i / 6u];
    let metre = length(vec3f(map[0].x, map[1].x, map[2].x));
    let middle = map * vec4f(puff.at.xyz, 1.0);
    // Only smoke. Sparks and flashes hide nothing.
    let wide = select(0.0, puff.at.w * metre, u32(puff.more.y) == 0u);
    return SmokePoint(vec4f(middle.xy + corner * wide, middle.z, 1.0), corner, which);
}

@fragment
fn smoke_in_shadow(p: SmokePoint) {
    let puff = puffs[p.which];
    let hides = smoothstep(1.0, 0.1, length(p.uv)) * puff.color.a;
    // Jimenez, "Next generation post processing in Call of Duty: Advanced Warfare", 2014: noise that is even in every
    // small square. Each puff moves it on, or all would leave the same holes open.
    let even = fract(52.9829189 * fract(dot(p.screen.xy, vec2f(0.06711056, 0.00583715))) + puff.more.z * 7.31);
    if (hides <= even) { discard; }
}
