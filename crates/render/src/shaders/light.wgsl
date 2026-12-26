// The light on a surface, for everything that is painted.

@group(0) @binding(4) var<storage, read> lamps: array<Lamp>;
@group(2) @binding(0) var<storage, read> near_lamps: array<u32>;
@group(2) @binding(1) var<storage, read> probes: array<vec4f>;
@group(2) @binding(2) var lamp_maps: texture_depth_2d;
@group(2) @binding(3) var sun_shadows: texture_depth_2d_array;
@group(2) @binding(4) var compare: sampler_comparison;
@group(2) @binding(5) var smooth_: sampler;
@group(2) @binding(6) var shade: texture_2d<f32>;        // how open each point is, from 0 to 1, and how far away
@group(2) @binding(7) var air: texture_3d<f32>;          // light in the air up to each point, and what gets through
@group(2) @binding(8) var last: texture_2d<f32>;         // the last picture
@group(2) @binding(9) var depths: texture_depth_2d;

// How much of a mirror this surface is. Leaves are less of one than anything flat.
var<private> shine: f32 = 1.0;

// What is mirrored can be painted on its own, to be made smooth later. See mirrors.wgsl. `followed` is how many
// metres a ray went, and 0 where none did. Below 0 it is how rough it is, `seen` is which way it faces, and trace_mirrors.wgsl follows the ray.
struct Apart { seen: vec3f, followed: f32, part: vec3f }
var<private> apart: Apart;
var<private> mirrored_far: f32 = 1000.0;
var<private> is_apart: bool = false;
// Clearer mirrors than this need a ray for each point.
const CLEAR_MIRROR = 0.10;

// How much light from behind comes through this surface, for each colour. Only leaves are that thin.
var<private> thin: vec3f = vec3f(0.0);

// How a surface sends light from one direction towards the eye.
fn reflected(n: vec3f, v: vec3f, l: vec3f, color: vec3f, mirror: vec3f, metal: f32, roughness: f32) -> vec3f {
    let nl = max(dot(n, l), 0.0);
    if (nl <= 0.0) { return vec3f(0.0); }
    let hl = v + l;
    let hl2 = dot(hl, hl);
    if (hl2 < 1e-8) { return vec3f(0.0); }
    let h = hl * inverseSqrt(hl2);
    let nv = max(dot(n, v), 1e-3);
    let nh = max(dot(n, h), 0.0);
    let a = max(roughness * roughness, 0.004);
    let a2 = a * a;
    let d = nh * nh * (a2 - 1.0) + 1.0;
    let spread = a2 / (PI * d * d);
    let hidden = 0.5 / (nl * sqrt(nv * nv * (1.0 - a2) + a2) + nv * sqrt(nl * nl * (1.0 - a2) + a2));
    // With a lamp at the eye, rounding can make 1 - dot(v, h) negative.
    let fresnel = clamp(1.0 - dot(v, h), 0.0, 1.0);
    let f2 = fresnel * fresnel;
    let edge = mirror + (1.0 - mirror) * (f2 * f2 * fresnel);
    let soft = color * (1.0 - metal) * (1.0 - edge);
    return (soft + min(edge * spread * hidden * PI, vec3f(60.0)) * shine) * nl;
}

// What a mirror of this roughness sends to the eye from all around, as one number for each kind of light.
fn mirror_strength(mirror: vec3f, roughness: f32, nv: f32) -> vec3f {
    let r = roughness * vec4f(-1.0, -0.0275, -0.572, 0.022) + vec4f(1.0, 0.0425, 1.04, -0.04);
    let a = min(r.x * r.x, exp2(-9.28 * nv)) * r.x + r.y;
    let ab = vec2f(-1.04, 1.04) * a + r.zw;
    return mirror * ab.x + ab.y;
}

// Follows a mirrored ray through the picture itself. The last picture has the light that is there.
fn mirrored(at: vec3f, way: vec3f, noise: f32, long: f32) -> vec4f {
    let start = view.to_screen_steady * vec4f(at, 1.0);
    let end = view.to_screen_steady * vec4f(at + way * long, 1.0);
    if (view.numbers.z < 2.0 || end.w < 0.05 || dot(way, normalize(at)) < 0.02) { return vec4f(0.0); }
    let a = start.xy / start.w;
    var b = end.xy / end.w;
    let size = vec2f(textureDimensions(depths));
    let near = view.forward.w;
    var before = 0.0;
    for (var i = 0; i < 24; i++) {
        let step = (f32(i) + 0.3 + noise) / 24.0;
        let t = step * step;
        // Straight on the screen, so depth must be mixed as its inverse.
        let xy = mix(a, b, t);
        if (any(abs(xy) > vec2f(1.0))) { break; }
        let depth = 1.0 / mix(1.0 / start.w, 1.0 / end.w, t);
        let uv = xy * vec2f(0.5, -0.5) + 0.5;
        let there = near / max(textureLoad(depths, vec2i(uv * size), 0), 1e-7);
        let behind = depth - there;
        if (behind > 0.02 && behind < max(0.35, (depth - before) * 1.6)) {
            let point = (view.forward.xyz + view.right.xyz * xy.x + view.up.xyz * xy.y) * there;
            let old = view.to_screen_before * (view.to_before * vec4f(point, 1.0));
            let old_uv = old.xy / old.w * vec2f(0.5, -0.5) + 0.5;
            if (any(old_uv < vec2f(0.0)) || any(old_uv > vec2f(1.0))) { break; }
            let edge = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
            mirrored_far = distance(point, at);
            let sure = smoothstep(0.0, 0.12, edge) * (1.0 - smoothstep(0.6, 1.0, t));
            return vec4f(min(textureSampleLevel(last, smooth_, old_uv, 0.0).rgb, vec3f(30.0)), sure);
        }
        before = depth;
    }
    return vec4f(0.0);
}

// The air close to the eye has the light of lamps in it, the air behind that only the sun's.
fn through_air(color: vec3f, uv: vec2f, far: f32) -> vec3f {
    // Under water there is no air in front of anything. What stands over it is seen through very little.
    if (view.sea.w > 0.0 && far < 400.0) { return color; }
    return through_near(through_far(color, uv, far), uv, far);
}

fn through_near(color: vec3f, uv: vec2f, far: f32) -> vec3f {
    let slice = sqrt(clamp(far / AIR_REACH, 0.0, 1.0));
    let there = textureSampleLevel(air, smooth_, vec3f(uv, slice), 0.0);
    if (view.ground.w >= SHOWS_LAMPS) { return select(color, there.rgb, view.ground.w == SHOWS_AIR); }
    // More than this is white to any eye, and much more is too large a number for the picture.
    return min(color * there.a + there.rgb, vec3f(1000.0));
}

// Shadows of what is too small for the maps, or too close to what it falls on: a stone on the ground, a pipe on a wall, a
// foot. Follows the light a short way through the picture itself.
fn touching(at: vec3f, n: vec3f, l: vec3f, noise: f32, long: f32, steps: i32) -> f32 {
    let far = length(at);
    if (far > 60.0) { return 1.0; }
    let size = vec2f(textureDimensions(depths));
    let start = at + n * (0.003 + far * 0.0015);
    for (var i = 0; i < steps; i++) {
        let part = (f32(i) + 0.2 + noise * 0.8) / f32(steps);
        let there = view.to_screen_steady * vec4f(start + l * long * part * part, 1.0);
        let uv = there.xy / there.w * vec2f(0.5, -0.5) + 0.5;
        if (there.w < view.forward.w || any(uv < vec2f(0.0)) || any(uv >= vec2f(1.0))) { break; }
        let behind = there.w - view.forward.w / max(textureLoad(depths, vec2i(uv * size), 0), 1e-7);
        // What is much nearer to the eye is something else, with room behind it.
        if (behind > 0.002 + there.w * 0.0012 && behind < 0.06 + long * 0.5) {
            return smoothstep(0.7, 1.0, part) + smoothstep(40.0, 60.0, far);
        }
    }
    return 1.0;
}

// Everything that lights a point. `soft` still has to be multiplied by the open part around it.
// How much clear lacquer lies over the surface that is being lit.
var<private> coat: f32 = 0.0;

// How much light goes into this surface and comes out a little further on, as with skin. Mostly red does.
var<private> softness: f32 = 0.0;
const DEEP = vec3f(1.0, 0.32, 0.18);

// What comes out there, besides what the surface itself sends back. `straight` is how directly it is lit.
fn come_through(straight: f32) -> vec3f {
    return DEEP * (max((straight + 0.45) / 1.45, 0.0) - max(straight, 0.0)) * softness * 0.6;
}

// What clear lacquer mirrors of one light.
fn coated(n: vec3f, v: vec3f, l: vec3f) -> vec3f {
    if (coat <= 0.0) { return vec3f(0.0); }
    return reflected(n, v, l, vec3f(0.0), vec3f(0.04), 0.0, 0.08) * coat;
}

// Corners are not as dark as they are narrow, because their sides light each other, and the more so the brighter they
// are. After Jimenez and others, "Practical Realtime Strategies for Accurate Indirect Occlusion", 2016.
fn open_with_sides(open: f32, color: vec3f) -> vec3f {
    let a = 2.0404 * color - 0.3324;
    let b = -4.7951 * color + 0.6417;
    let c = 2.7552 * color + 0.6903;
    return max(vec3f(open), ((open * a + b) * open + c) * open);
}

// What comes from where a mirror looks. The last number is how sure that is.
fn follow_mirror(at: vec3f, plain_n: vec3f, way: vec3f, roughness: f32, noise: f32) -> vec4f {
    let found = mirrored(at + plain_n * 0.02, way, noise, 12.0);
    if (found.a >= 0.99) { return found; }
    // The rest is not in the picture: behind the eye, or behind something.
    let beyond = traced(at, plain_n, way, roughness, noise);
    return vec4f(mix(beyond.rgb, found.rgb, found.a), max(found.a, beyond.a));
}

// Only a part of the light, to see where it comes from. See `Shows` in look.rs.
const SHOWS_LAMPS = 2.0;
const SHOWS_BOUNCED = 3.0;
const SHOWS_MIRRORED = 4.0;
const SHOWS_AIR = 5.0;

fn lit(at: vec3f, n: vec3f, plain_n: vec3f, color_: vec3f, metal_: f32, roughness: f32, uv: vec2f, noise: f32, open: f32) -> vec3f {
    let shows = view.ground.w;
    let grey = shows == SHOWS_LAMPS || shows == SHOWS_BOUNCED;
    let color = select(color_, vec3f(0.5), grey);
    let metal = select(metal_, 0.0, grey);
    let far = length(at);
    let v = -at / max(far, 1e-4);
    let mirror = mix(vec3f(0.04), color, metal);
    var light = vec3f(0.0);
    let first = cell_of(uv, dot(at, view.forward.xyz)) * LAMP_WORDS;
    for (var word = 0u; word < LAMP_WORDS; word++) {
        var bits = near_lamps[first + word];
        while (bits != 0u) {
            let i = word * 32u + firstTrailingBit(bits);
            bits &= bits - 1u;
            let lamp = lamps[i];
            let l = lamp_at(lamp, at);
            let straight = dot(l.xyz, n);
            if (l.w <= 0.0 || (straight <= -0.45 * f32(softness > 0.0) && thin.g <= 0.0)) { continue; }
            let strength = l.w * lamp.color.rgb;
            if (bright(strength) < 0.0008) { continue; }
            if (softness > 0.0) {
                light += color * come_through(straight) * strength * lamp_reaching(lamp, at, plain_n, noise, 4);
                if (straight <= 0.0) { continue; }
            } else if (straight <= 0.0) {
                light -= color * thin * straight * strength * lamp_reaching(lamp, at, -plain_n, noise, 4);
                continue;
            }
            var reaches = lamp_reaching(lamp, at, plain_n, noise, 6);
            if (reaches > 0.0 && lamp.color.w >= 0.0) {
                reaches *= touching(at, plain_n, l.xyz, noise, min(0.2, length(lamp.at.xyz - at) * 0.5), 6);
            }
            light += (reflected(n, v, l.xyz, color, mirror, metal, roughness) + coated(plain_n, v, l.xyz)) * strength * reaches
                * on_floors(lamp, plain_n, straight);
        }
    }
    if (view.sun.w > 0.0) {
        let shines = reflected(n, v, view.sun.xyz, color, mirror, metal, roughness) + coated(plain_n, v, view.sun.xyz);
        if (any(shines > vec3f(0.0))) {
            var reaches = sun_reaching(at, plain_n, noise, 8);
            if (reaches > 0.0) { reaches *= touching(at, plain_n, view.sun.xyz, noise, 0.2 + far * 0.012, 10); }
            light += shines * sun_light(at) * reaches;
        }
    }
    if (shows == SHOWS_LAMPS) { return light; }
    if (shows == SHOWS_BOUNCED || shows == SHOWS_MIRRORED) { light = vec3f(0.0); }
    // Light from all around.
    let sides = open_with_sides(open, color * (1.0 - metal));
    light += color * (1.0 - metal) * bounced(at, n, 0.35) * sides;
    if (thin.g > 0.0) {
        // What falls on the back of a leaf shines through it.
        light += color * thin * bounced(at, -n, 0.35) * sides;
    }
    if (shows == SHOWS_BOUNCED) { return light; }
    if (shows == SHOWS_MIRRORED) { light = vec3f(0.0); }
    let nv = max(dot(n, v), 1e-3);
    let way = reflect(-v, select(n, plain_n, coat > 0.0));
    var around = bounced(at, normalize(mix(way, n, roughness * roughness)), 0.35);
    let shiny = max(1.0 - smoothstep(0.35, 0.6, roughness), coat);
    var clear = around;
    let follows = shiny > 0.0 && (!is_apart || roughness < CLEAR_MIRROR || coat > 0.0);
    let rest = around;
    if (follows) {
        let found = follow_mirror(at, plain_n, way, max(roughness, 0.05) * (1.0 - coat), noise);
        clear = mix(clear, found.rgb, found.a);
        if (!is_apart) { around = mix(around, found.rgb, found.a * (1.0 - smoothstep(0.35, 0.6, roughness))); }
    }
    let open_mirror = clamp(pow(nv + open, exp2(-16.0 * roughness - 1.0)) - 1.0 + open, 0.0, 1.0);
    let over = mirror_strength(vec3f(0.04), 0.06, max(dot(plain_n, v), 1e-3)).x * coat;
    let strength = mirror_strength(mirror, roughness, nv) * open_mirror * shine;
    if (is_apart && shiny > 0.0) {
        let share = 1.0 - smoothstep(0.35, 0.6, roughness);
        apart = Apart(select(n, clear, follows), select(-roughness, max(mirrored_far, 0.01), follows), strength * share * (1.0 - over) + over * open);
        return (light + rest * strength * (1.0 - share)) * (1.0 - over);
    }
    light += around * strength;
    return light * (1.0 - over) + clear * over * open;
}
