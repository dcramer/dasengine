// Light in dusty air. The view is filled with points. Each gathers the light of the lamps near it, with shadows,
// and then everything between the eye and each point is added up.

const AIR_REACH = 70.0;
const AIR = vec3u(128u, 72u, 64u);

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(4) var<storage, read> lamps: array<Lamp>;
@group(1) @binding(0) var<storage, read> near_lamps: array<u32>;
@group(1) @binding(1) var<storage, read> probes: array<vec4f>;
@group(1) @binding(2) var lamp_maps: texture_depth_2d;
@group(1) @binding(3) var sun_shadows: texture_depth_2d_array;
@group(1) @binding(4) var compare: sampler_comparison;
@group(1) @binding(5) var smooth_: sampler;
@group(1) @binding(6) var before: texture_3d<f32>;
@group(1) @binding(7) var out: texture_storage_3d<rgba16float, write>;

@group(1) @binding(9) var cells: texture_3d<f32>;

// How much of the haze there is here. Past the end of the grid it is as at its edge.
fn dust_at(at: vec3f) -> f32 {
    if (view.globe_air.w == 0.0) { return 1.0; }
    let grid = vec3i(96, 32, 96);
    let own = clamp(vec3i(floor((at - view.volume.xyz) / 0.5)), vec3i(0), grid - 1);
    let cell = textureLoad(cells, (((view.volume_start.xyz + own) % grid) + grid) % grid, 0);
    return select(1.0 - view.globe_air.w, 1.0, cell.a > 0.0 || cell.r > 0.5);
}

fn depth_of(slice: f32) -> f32 {
    let part = slice / f32(AIR.z);
    return part * part * AIR_REACH;
}

@compute @workgroup_size(8, 8, 4)
fn light_air(@builtin(global_invocation_id) id: vec3u) {
    if (any(id >= AIR)) { return; }
    let noise = grain(vec2f(id.xy) + f32(id.z) * 7.3, view.numbers.z);
    let uv = (vec2f(id.xy) + 0.5) / vec2f(AIR.xy);
    let far = depth_of(f32(id.z) + noise);
    let ahead = normalize(view.forward.xyz + view.right.xyz * (uv.x * 2.0 - 1.0) + view.up.xyz * (1.0 - uv.y * 2.0));
    let at = ahead * far;
    let height = dot(at - view.volume.xyz, view.sky_up.xyz);
    let density = dust_at(at) * view.sky_up.w * (1.0 + view.air.w * exp(-max(height - 7.0, 0.0) * 0.8));
    var light = (bounced(at, -ahead, 0.0) + bounced(at, ahead, 0.0)) * 0.5;
    let first = cell_of(uv, dot(at, view.forward.xyz)) * LAMP_WORDS;
    for (var word = 0u; word < LAMP_WORDS; word++) {
        var bits = near_lamps[first + word];
        while (bits != 0u) {
            let i = word * 32u + firstTrailingBit(bits);
            bits &= bits - 1u;
            let lamp = lamps[i];
            let l = lamp_at(lamp, at);
            if (l.w * lamp.more.x <= 0.0) { continue; }
            // Dust sends more light on in the direction it was going.
            let c = dot(-l.xyz, -ahead);
            let onward = 0.6 + 0.9 * pow(max(c, 0.0), 6.0);
            light += lamp.color.rgb * min(l.w, 4.0) * onward * 0.5 * lamp.more.x * lamp_reaching(lamp, at, vec3f(0.0), noise, 1);
        }
    }
    if (view.sun.w > 0.0) {
        let c = max(dot(ahead, view.sun.xyz), 0.0);
        light += sun_light(at) * (0.3 + 1.4 * pow(c, 8.0)) * 0.4 * sun_reaching(at, vec3f(0.0), noise, 1);
    }
    var found = vec4f(light * density * view.air.rgb, density);
    // Mix with what the last picture found here, which hides the grain.
    let steady = ahead * depth_of(f32(id.z) + 0.5);
    let old = view.to_before * vec4f(steady, 1.0);
    let screen = view.to_screen_before * old;
    let old_uv = screen.xy / screen.w * vec2f(0.5, -0.5) + 0.5;
    let old_slice = sqrt(length(old.xyz) / AIR_REACH);
    if (screen.w > 0.0 && all(old_uv > vec2f(0.0)) && all(old_uv < vec2f(1.0)) && old_slice < 1.0 && view.numbers.z > 1.0) {
        found = mix(found, textureSampleLevel(before, smooth_, vec3f(old_uv, old_slice), 0.0), 0.88);
    }
    textureStore(out, id, found);
}

@group(1) @binding(8) var lit_air: texture_3d<f32>;

@compute @workgroup_size(8, 8, 1)
fn add_air(@builtin(global_invocation_id) id: vec3u) {
    if (any(id.xy >= AIR.xy)) { return; }
    var light = vec3f(0.0);
    var clear = 1.0;
    for (var z = 0u; z < AIR.z; z++) {
        let long = depth_of(f32(z) + 1.0) - depth_of(f32(z));
        let here = textureLoad(lit_air, vec3u(id.xy, z), 0);
        let passes = exp(-here.a * long);
        light += here.rgb / max(here.a, 1e-6) * (1.0 - passes) * clear;
        clear *= passes;
        textureStore(out, vec3u(id.xy, z), vec4f(light, clear));
    }
}
