// Clouds: how thick they are at each point, and the light that comes out of them. Everything about clouds uses this:
// what the eye sees, their shadows, what the sea mirrors and the light of the sky.
// Needs `view`, `cloud_noise`, `around_again` and sky_math.wgsl.

// Where a ray crosses a height, first and last. If it never does, the last is before the first.
fn crossings(height: f32, rise: f32, level: f32) -> vec2f {
    let b = (view.world.w + height) * rise;
    let c = (height - level) * (2.0 * view.world.w + height + level);
    let square = b * b - c;
    if (square <= 0.0) { return vec2f(1.0, -1.0); }
    let one = -(b + select(-sqrt(square), sqrt(square), b >= 0.0));
    let other = c / select(one, 1e-4, abs(one) < 1e-4);
    return vec2f(min(one, other), max(one, other));
}

// The parts of a ray that lie between the lowest and the highest cloud: from x to y, and then from z to w.
fn in_clouds(height: f32, rise: f32, until: f32) -> vec4f {
    let high = crossings(height, rise, view.cloud.y);
    if (high.y <= 0.0) { return vec4f(0.0); }
    let low = crossings(height, rise, view.cloud.x);
    let ground = to_ground(height, rise);
    let end = min(high.y, select(until, min(until, ground), ground >= 0.0));
    let start = max(high.x, 0.0);
    if (low.y <= 0.0) { return vec4f(min(start, end), end, end, end); }
    let first = min(max(low.x, start), end);
    return vec4f(min(start, end), first, clamp(low.y, first, end), end);
}

// How much of a cloud there is, from 0 to 1. `p` is from the eye. The fine edges cost another look.
fn cloud_part(p: vec3f, height: f32, fine: bool) -> f32 {
    let h = (height - view.cloud.x) / (view.cloud.y - view.cloud.x);
    if (h <= 0.0 || h >= 1.0) { return 0.0; }
    let q = view.cloud_at.xyz + turned(view.cloud_turn, p) / view.cloud.w;
    let wide = textureSampleLevel(cloud_noise, around_again, q * 0.25, 0.0).b;
    // In some parts of the sky there are more than in others, but never in a clear or a full one.
    let all = view.cloud_look.x;
    let cover = clamp(all + (wide - 0.5) * 2.0 * min(all, 1.0 - all) * 1.4, 0.0, 1.0);
    if (cover <= 0.0) { return 0.0; }
    // Flat below and round above. Where there are more of them they also grow higher.
    let form = smoothstep(0.0, 0.14, h) * (1.0 - smoothstep(0.2 + 0.55 * cover, 0.55 + 0.45 * cover, h));
    let here = textureSampleLevel(cloud_noise, around_again, q, 0.0);
    var part = clamp((here.r - (1.0 - cover * form)) / 0.45, 0.0, 1.0);
    if (part <= 0.0 || !fine) { return part; }
    // Heads on heads, and threads where a cloud ends below.
    let small = textureSampleLevel(cloud_noise, around_again, q * 4.0, 0.0).g;
    let tiny = textureSampleLevel(cloud_noise, around_again, q * 15.0, 0.0).g;
    let heads = 1.0 - (small * 0.68 + tiny * 0.32);
    let bite = mix(1.0 - heads, heads, clamp(h * 5.0, 0.2, 1.0)) * 0.72 * (1.0 - part * 0.55);
    part = clamp((part - bite) / (1.0 - bite), 0.0, 1.0);
    // Thin at its skin, and soon as thick as it gets.
    return clamp(part * 1.7, 0.0, 1.0);
}

fn forward_light(c: f32, g: f32) -> f32 {
    return 0.25 * (1.0 - g * g) / pow(max(1.0 + g * g - 2.0 * g * c, 1e-3), 1.5);
}

// The sun's light that comes out towards the eye, after `deep` of cloud. Light that is scattered often goes further and in
// all directions. After Wrenninge, "Oz: The Great and Volumetric", 2013.
fn cloud_shine(c: f32, deep: f32) -> f32 {
    let once = mix(forward_light(c, 0.75), forward_light(c, -0.2), 0.35) * exp(-deep);
    let few = mix(forward_light(c, 0.4), 0.25, 0.4) * exp(-deep * 0.32) * 0.75;
    let many = 0.25 * exp(-deep * 0.085) * 0.95;
    return (once + few + many) * 1.25;
}

struct Cloudy {
    light: vec3f,
    clear: f32,
    far: f32,         // metres to most of what is seen of it
}

// All cloud along a ray. `above` and `below` are the light of the sky and of the ground.
fn clouds_along(ahead: vec3f, until: f32, noise: f32, steps: i32, above: vec3f, below: vec3f) -> Cloudy {
    let up = eye_up();
    let rise = dot(ahead, up);
    let height = view.air_eye.x;
    let parts = in_clouds(height, rise, until);
    let first = parts.y - parts.x;
    let high = view.cloud.y - view.cloud.x;
    let whole = min(first + parts.w - parts.z, high * 24.0);
    // From below, the first part is empty and starts at the eye. A distance of nothing would have no direction.
    let begins = min(select(parts.z, parts.x, first > 0.0), 60000.0);
    var out = Cloudy(vec3f(0.0), 1.0, max(begins, 1.0));
    if (whole <= 0.0) { return out; }
    let sun = view.sun.xyz;
    let c = dot(ahead, sun);
    let sun_rise = dot(sun, up);
    let bend = clamp(whole / high / 4.0, 1.0, 2.0);
    let takes = view.cloud.z;
    var weight = 0.0;
    var far = 0.0;
    var before = 0.0;
    for (var i = 0; i < steps; i++) {
        let now = pow(f32(i + 1) / f32(steps), bend) * whole;
        let long = now - before;
        let t = before + long * noise;
        before = now;
        let along = parts.x + t + select(0.0, parts.z - parts.y, t > first);
        let p = ahead * along;
        let h = height_on(height, rise, along);
        var part = cloud_part(p, h, true);
        if (part <= 0.0) { continue; }
        // The last ones fade, because the ray is cut there.
        part *= 1.0 - smoothstep(0.8, 1.0, t / (high * 24.0));
        let up_sun = ((view.world.w + height) * sun_rise + along * c) / (view.world.w + h);
        var deep = 0.0;
        var step = high * 0.05;
        var at = 0.0;
        for (var k = 0; k < 4; k++) {
            let there = at + step * 0.5;
            deep += cloud_part(p + sun * there, height_on(h, up_sun, there), k < 1) * step;
            at += step;
            step *= 2.0;
        }
        let share = (h - view.cloud.x) / high;
        let lit = view.sun_color.rgb * view.sun.w * sun_left(h, up_sun) * cloud_shine(c, deep * takes);
        let around = above * mix(0.45, 0.95, share) + below * 0.35 * (1.0 - share);
        // Rain clouds are thick and dark below.
        let dark = 1.0 - view.cloud_look.y * 0.55 * (1.0 - share * 0.7);
        let passes = exp(-part * takes * long);
        let gives = out.clear * max(1.0 - passes, 0.0);
        out.light += gives * (lit + around) * dark;
        far += gives * along;
        weight += gives;
        out.clear *= passes;
        if (out.clear < 0.01) { out.clear = 0.0; break; }
    }
    // Of next to nothing one cannot say how far away it is. A wrong answer here would mix it with other parts of the sky.
    if (weight > 0.002) { out.far = clamp(far / weight, begins, max(begins, min(parts.w, 60000.0))); }
    return out;
}
