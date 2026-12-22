// Follows rays through the real shapes around the eye, for what a mirror shows beyond the picture. See rays.rs.

@group(2) @binding(10) var<storage, read> rays: array<vec4u>;

// Whole numbers and fractions lie side by side. Read as a fraction, a small whole number could turn into 0.
fn row(i: u32) -> vec4f { return bitcast<vec4f>(rays[i]); }

const RAY_THINGS = 2u;
const RAY_NODES = 10242u;      // RAY_THINGS + (2048 + 512) * 4
const ROUND_PART = 0xFFFFFFFEu;   // In place of a triangle: something round stands for a part of a body.
const RAY_COPIES = 2048u;      // From this one on they are copies, such as trees. Their places count from an older eye.

struct RayHit { far: f32, thing: u32, triangle: u32, side: vec3f }   // side: of a box its axis, of a triangle where on it

// When a ray gets into a box, or a very large number.
fn into_box(low: vec3f, high: vec3f, from_: vec3f, over: vec3f, most: f32) -> f32 {
    let a = (low - from_) * over;
    let b = (high - from_) * over;
    let first = min(a, b);
    let last = max(a, b);
    let enter = max(max(first.x, first.y), max(first.z, 0.0));
    let leave = min(min(last.x, last.y), min(last.z, most));
    return select(1e30, enter, enter <= leave);
}

fn one_over(way: vec3f) -> vec3f {
    return 1.0 / select(way, vec3f(1e-9), abs(way) < vec3f(1e-9));
}

fn hit_triangles(first: u32, count: u32, from_: vec3f, way: vec3f, thing: u32, best: ptr<function, RayHit>) {
    for (var i = 0u; i < count; i++) {
        let at = first + i * 5u;
        let a = row(at).xyz;
        let ab = row(at + 1u).xyz - a;
        let ac = row(at + 2u).xyz - a;
        let p = cross(way, ac);
        let size = dot(ab, p);
        if (abs(size) < 1e-14) { continue; }
        let t = from_ - a;
        let u = dot(t, p) / size;
        let q = cross(t, ab);
        let v = dot(way, q) / size;
        let far = dot(ac, q) / size;
        if (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && far > 0.0 && far < (*best).far) {
            *best = RayHit(far, thing, at, vec3f(1.0 - u - v, u, v));
        }
    }
}

fn hit_shape(nodes: u32, triangles: u32, from_: vec3f, way: vec3f, thing: u32, best: ptr<function, RayHit>) {
    let over = one_over(way);
    var stack: array<u32, 20>;
    var deep = 0u;
    var node = nodes;
    for (var i = 0; i < 160; i++) {
        var near = vec2f(1e30);
        var next = vec2u(0u);
        for (var side = 0u; side < 2u; side++) {
            let low = rays[node + side * 2u];
            let high = rays[node + side * 2u + 1u];
            let far = into_box(bitcast<vec3f>(low.xyz), bitcast<vec3f>(high.xyz), from_, over, (*best).far);
            if (far > 1e29) { continue; }
            if (high.w > 0u) {
                hit_triangles(triangles + low.w * 5u, high.w, from_, way, thing, best);
            } else {
                near[side] = far;
                next[side] = nodes + low.w * 4u;
            }
        }
        // The nearer one first. It often hides the other.
        let first = select(0u, 1u, near.y < near.x);
        if (near[first] < 1e29) {
            node = next[first];
            if (near[1u - first] < 1e29 && deep < 20u) { stack[deep] = next[1u - first]; deep++; }
        } else {
            if (deep == 0u) { return; }
            deep--;
            node = stack[deep];
        }
    }
}

// When a ray that gets into a box after `far` meets its round edges: a ball at each corner and a tube along each edge.
fn into_round(from_: vec3f, way: vec3f, flat_part: vec3f, round: f32, far: f32) -> f32 {
    let place = from_ + way * far;
    let side = select(vec3f(-1.0), vec3f(1.0), place >= vec3f(0.0));
    let past = abs(place) - flat_part;
    // Two of the three are within the flat part of a side.
    let two = max(past.xyz, past.yzx);
    if (min(two.x, min(two.y, two.z)) < 0.0) { return far; }
    let o = from_ * side - flat_part;
    let d = way * side;
    var best = 1e30;
    let ball = dot(o, d) * dot(o, d) - dot(d, d) * (dot(o, o) - round * round);
    if (ball > 0.0) {
        let t = (-dot(o, d) - sqrt(ball)) / dot(d, d);
        // Only the part of the ball that is beyond all three sides belongs to it.
        if (t > 0.0 && all(o + d * t >= vec3f(-1e-3))) { best = t; }
    }
    for (var axis = 0; axis < 3; axis++) {
        let use_ = vec3f(f32(axis != 0), f32(axis != 1), f32(axis != 2));
        let a = dot(d * use_, d);
        let b = dot(o * use_, d);
        let h = b * b - a * (dot(o * use_, o) - round * round);
        if (a < 1e-9 || h <= 0.0) { continue; }
        let t = (-b - sqrt(h)) / a;
        let along = o[axis] + d[axis] * t;
        if (t > 0.0 && t < best && along <= 0.0 && along >= -2.0 * flat_part[axis]) { best = t; }
    }
    return best;
}

// How far the light from one point is spread: for each metre of the ray, and from the start because the eye is far away.
var<private> ray_soft: vec2f;
// What is spread over more than this part of a body's part may as well be round.
const ENOUGH_ROUND = 0.5;

// Something round that fills its box, in which the ray is as long as outside.
fn hit_round(start: vec3f, along: vec3f, thing: u32, best: ptr<function, RayHit>) {
    let a = dot(along, along);
    let b = dot(start, along);
    let h = b * b - a * (dot(start, start) - 1.0);
    if (h <= 0.0) { return; }
    let t = (-b - sqrt(h)) / a;
    if (t > 0.0 && t < (*best).far) { *best = RayHit(t, thing, ROUND_PART, start + along * t); }
}

fn hit_thing(i: u32, from_: vec3f, way: vec3f, best: ptr<function, RayHit>) {
    let at = RAY_THINGS + i * 4u;
    let x = row(at);
    let y = row(at + 1u);
    let z = row(at + 2u);
    let what = rays[at + 3u];
    // Its own space, where the ray is as many of its steps long as here.
    let start = vec3f(dot(x, vec4f(from_, 1.0)), dot(y, vec4f(from_, 1.0)), dot(z, vec4f(from_, 1.0)));
    let along = vec3f(dot(x.xyz, way), dot(y.xyz, way), dot(z.xyz, way));
    if ((what.w & 255u) == 3u) {
        // All of it: both sides of the first node. The second one can be missing.
        let is_two = bitcast<f32>(rays[what.x + 3u].x) < 1e29;
        let low = min(row(what.x).xyz, select(vec3f(1e30), row(what.x + 2u).xyz, is_two));
        let high = max(row(what.x + 1u).xyz, select(vec3f(-1e30), row(what.x + 3u).xyz, is_two));
        let middle = (low + high) * 0.5;
        let half = max((high - low) * 0.5, vec3f(0.005));
        let away = length(start - middle);
        if (ray_soft.x * away + ray_soft.y > ENOUGH_ROUND * max(half.x, max(half.y, half.z))) {
            hit_round((start - middle) / half, along / half, i, best);
            return;
        }
    }
    if ((what.w & 255u) > 0u) {
        hit_shape(what.x, what.y, start, along, i, best);
        return;
    }
    // A mirror that starts inside of a box, as at its round edges, does not see its inside.
    if (all(abs(start) < vec3f(0.5))) { return; }
    let over = one_over(along);
    let far = into_box(vec3f(-0.5), vec3f(0.5), start, over, (*best).far);
    if (far > 1e29) { return; }
    let there = start + along * far;
    let item = items[what.z];
    let half = item.size.xyz * 0.5;
    let round = min(item.at.w, min(half.x, min(half.y, half.z)));
    // Less is too small to be seen in a mirror.
    if (round > 0.04) {
        // In metres, because round edges are not stretched. The ray is as long there as here.
        let found = into_round(start * item.size.xyz, along * item.size.xyz, half - round, round, far);
        if (found > 1e29 || found > (*best).far) { return; }
        let place = (start + along * found) * item.size.xyz;
        let out = max(abs(place) - (half - round), vec3f(0.0)) * sign(place);
        *best = RayHit(found, i, 0xFFFFFFFFu, out * item.size.xyz);
        return;
    }
    let axis = step(max(abs(there).yzx, abs(there).zxy), abs(there));
    *best = RayHit(far, i, 0xFFFFFFFFu, axis * sign(there));
}

// What a rough mirror shows from further away is as soft as the light all around, and that is known already.
const ROUGH_REACH = 12.0;
fn is_rough_ray() -> bool { return ray_soft.x > 0.06; }

// One loop and one list of what is still to do for both trees, and one place where things are looked at. A call for each
// tree and each side reads better, but every call puts all of this code into the program once more, and that made mirrors
// more than ten times as slow. After Aila and Laine, "Understanding the Efficiency of Ray Traversal on GPUs", 2009.
fn follow_ray(from_: vec3f, way: vec3f) -> RayHit {
    var best = RayHit(select(row(0u).y, ROUGH_REACH, is_rough_ray()), 0xFFFFFFFFu, 0u, vec3f(0.0));
    let of_copies = RAY_NODES + RAY_COPIES * 4u;
    let shift = row(1u).xyz;
    let over = one_over(way);
    var stack: array<u32, 22>;
    var deep = 0u;
    var node = of_copies;
    // The copies first: they are walls and trees, and hide the most.
    if (rays[0].z == 0u) {
        if (rays[0].x == 0u) { return best; }
        node = RAY_NODES;
    } else if (rays[0].x > 0u) {
        stack[0] = RAY_NODES;
        deep = 1u;
    }
    for (var i = 0; i < 400; i++) {
        let start = select(from_, from_ + shift, node >= of_copies);
        var near = vec2f(1e30);
        var next = vec2u(0u);
        for (var side = 0u; side < 2u; side++) {
            let low = rays[node + side * 2u];
            let high = rays[node + side * 2u + 1u];
            let far = into_box(bitcast<vec3f>(low.xyz), bitcast<vec3f>(high.xyz), start, over, best.far);
            if (far > 1e29) { continue; }
            if (high.w > 0u) {
                hit_thing(low.w, start, way, &best);
            } else {
                near[side] = far;
                next[side] = RAY_NODES + low.w * 4u;
            }
        }
        let first = select(0u, 1u, near.y < near.x);
        if (near[first] < 1e29) {
            node = next[first];
            if (near[1u - first] < 1e29 && deep < 22u) { stack[deep] = next[1u - first]; deep++; }
        } else {
            if (deep == 0u) { break; }
            deep--;
            node = stack[deep];
        }
    }
    return best;
}

fn unfolded(packed: u32) -> vec3f {
    let p = unpack2x16snorm(packed);
    var n = vec3f(p, 1.0 - abs(p.x) - abs(p.y));
    let back = max(-n.z, 0.0);
    n.x += select(back, -back, n.x >= 0.0);
    n.y += select(back, -back, n.y >= 0.0);
    return n;
}

struct RaySurface { color: vec3f, n: vec3f, glow: f32, roughness: f32, metal: f32 }

// What is there. A mirror shows it smaller and softer, so the coarse sizes of all pictures will do.
fn ray_surface(hit: RayHit, from_: vec3f, way: vec3f) -> RaySurface {
    let at = RAY_THINGS + hit.thing * 4u;
    let x = row(at);
    let y = row(at + 1u);
    let z = row(at + 2u);
    let what = rays[at + 3u];
    var item = items[what.z];
    let is_copy = hit.thing >= RAY_COPIES;
    if (is_copy) {
        item.size = vec4f(1.0);
        item.color = vec4f(1.0);
        item.extra = vec4f(1.0, 0.0, 0.0, 0.0);
    }
    var out: RaySurface;
    var local_n = hit.side;
    var material = i32(item.extra.z + 0.5);
    let there = vec4f(from_ + way * hit.far + select(vec3f(0.0), row(1u).xyz, is_copy), 1.0);
    var inside = vec3f(dot(x, there), dot(y, there), dot(z, there)) * item.size.xyz;
    if (hit.triangle != 0xFFFFFFFFu) {
        let is_round = hit.triangle == ROUND_PART;
        let triangle = select(hit.triangle, what.y + (what.w >> 8u) * 5u, is_round);
        let side = select(hit.side, vec3f(1.0 / 3.0), is_round);
        if (!is_round) {
            let facings = rays[triangle + 3u];
            local_n = unfolded(facings.x) * side.x + unfolded(facings.y) * side.y + unfolded(facings.z) * side.z;
        }
        let looks = rays[triangle + 4u];
        let stuff = unpack4x8unorm(looks.y);
        let own = metal_and_material(stuff);
        material = i32(own.y + 0.5);
        let ground = material == 255;
        out.color = linear(unpack4x8unorm(looks.x).rgb * select(item.color.rgb, vec3f(1.0), ground) * select(unpack4x8unorm(what.w >> 8u).rgb, vec3f(1.0), (what.w & 255u) == 3u));
        out.glow = stuff.z * 8.0 * item.extra.x;
        out.roughness = stuff.x;
        out.metal = own.x;
        if (material >= SKIN && !ground) {
            let a = unpack2x16snorm(rays[triangle].w);
            let b = unpack2x16snorm(rays[triangle + 1u].w);
            let c = unpack2x16snorm(rays[triangle + 2u].w);
            let uv = (a * side.x + b * side.y + c * side.z) * UV_REACH;
            let skin = ray_skin(material - SKIN, uv);
            if (skin.a >= 0.0) {
                out.color *= skin.rgb;
                let is_metal = skin.a > 0.5;
                out.roughness *= select(skin.a, skin.a - 128.0 / 255.0, is_metal) * 255.0 / 127.0;
                out.metal *= f32(is_metal);
            } else {
                out.color *= 0.35;
            }
        }
    } else {
        out.color = linear(item.color.rgb);
        out.glow = item.extra.x;
        out.roughness = item.size.w;
        out.metal = item.color.w;
        inside += item.size.xyz * 0.5;
    }
    out.n = normalize(x.xyz * local_n.x + y.xyz * local_n.y + z.xyz * local_n.z);
    // Both sides of what is thin.
    if (dot(out.n, way) > 0.0) { out.n = -out.n; }
    if (material > 0 && material < SKIN) { out.color *= ray_pattern(material, local_n, inside); }
    return out;
}

// What comes from there: the light of lamps and the sun, light from all around, and its own.
fn ray_light(s: RaySurface, at: vec3f, noise: f32) -> vec3f {
    var light = bounced(at, s.n, 0.35);
    // Only those near it. To ask every lamp took more time than to follow the ray.
    let block = block_of(at);
    let count = min(u32(view.numbers.x), LAMP_WORDS * 32u);
    for (var word = 0u; word * 32u < count; word++) {
        var bits = 0xFFFFFFFFu;
        if (block != 0xFFFFFFFFu) { bits = near_lamps[block * LAMP_WORDS + word]; }
        while (bits != 0u) {
            let i = word * 32u + firstTrailingBit(bits);
            bits &= bits - 1u;
            if (i >= count) { break; }
            let l = lamp_at(lamps[i], at);
            let straight = dot(l.xyz, s.n);
            if (l.w <= 0.0 || straight <= 0.0) { continue; }
            light += lamps[i].color.rgb * l.w * straight * lamp_reaching(lamps[i], at, s.n, noise, 2)
                * on_floors(lamps[i], s.n, straight);
        }
    }
    let sunny = dot(s.n, view.sun.xyz);
    if (view.sun.w > 0.0 && sunny > 0.0) { light += sun_light(at) * sunny * sun_reaching(at, s.n, noise, 2); }
    return s.color * (light + s.glow);
}

// What a mirror shows that way, from the shapes themselves. The last number is how sure it is.
fn traced(at: vec3f, n: vec3f, way: vec3f, roughness: f32, noise: f32) -> vec4f {
    if (rays[0].x + rays[0].z == 0u) { return vec4f(0.0); }
    // A rough mirror looks a little to all sides. Many pictures together make that soft.
    let around = noise * 2.0 * PI;
    let high = fract(noise * 7.13 + 0.31) * 2.0 - 1.0;
    let off = vec3f(cos(around) * sqrt(1.0 - high * high), high, sin(around) * sqrt(1.0 - high * high));
    var aim = normalize(way + off * roughness * roughness * 0.7);
    if (dot(aim, n) < 0.02) { aim = way; }
    let start = at + n * (0.004 + length(at) * 0.0008);
    // A picture has about a thousand lines, and what is as small as a few of them has no form.
    ray_soft = vec2f(roughness * roughness * 0.7, length(at) * 0.004);
    let hit = follow_ray(start, aim);
    mirrored_far = select(1000.0, hit.far, hit.thing != 0xFFFFFFFFu);
    if (hit.thing == 0xFFFFFFFFu && is_rough_ray()) { return vec4f(0.0); }
    if (hit.thing == 0xFFFFFFFFu) { return vec4f(sky_at(aim, roughness), 1.0); }
    let there = start + aim * hit.far;
    var s = ray_surface(hit, start, aim);
    // A rough mirror shows no marks, only their colour, and that is not worth it.
    if (roughness < 0.3) { s = worn(s, there); }
    var light = ray_light(s, there, noise);
    // What is a mirror itself shows more than its own colour. One ray further is enough for the eye.
    let shows = mirror_strength(mix(vec3f(0.04), s.color, s.metal), s.roughness, max(-dot(aim, s.n), 1e-3));
    let smooth_part = 1.0 - smoothstep(0.35, 0.6, s.roughness);
    let onward = reflect(aim, s.n);
    var seen = bounced(there, normalize(mix(onward, s.n, s.roughness * s.roughness)), 0.35);
    if (max(shows.r, max(shows.g, shows.b)) * smooth_part > 0.12) {
        ray_soft = vec2f(max(ray_soft.x, s.roughness * s.roughness * 0.7), ray_soft.y + ray_soft.x * hit.far + 0.05);
        let next = follow_ray(there + s.n * 0.01, onward);
        // A short ray that met nothing does not know that the sky is there.
        var beyond = select(sky_at(onward, s.roughness), seen, is_rough_ray());
        if (next.thing != 0xFFFFFFFFu) {
            beyond = ray_light(ray_surface(next, there + s.n * 0.01, onward), there + onward * next.far, noise);
        }
        seen = mix(seen, beyond, smooth_part);
    }
    light = light * (1.0 - s.metal) + s.color * s.glow * s.metal + seen * shows;
    return vec4f(min(light, vec3f(30.0)), 1.0);
}

// What water shows: first what the picture itself knows, then the things around, and nothing where there is only sky.
fn water_shows(found: vec4f, at: vec3f, n: vec3f, way: vec3f, far: f32, noise: f32) -> vec4f {
    let near = 1.0 - smoothstep(60.0, 90.0, far);
    if (found.a > 0.98 || near <= 0.0 || rays[0].x + rays[0].z == 0u) { return found; }
    let start = at + n * (0.01 + far * 0.001);
    ray_soft = vec2f(0.004, far * 0.004);
    let hit = follow_ray(start, way);
    if (hit.thing == 0xFFFFFFFFu) { return found; }
    let light = ray_light(ray_surface(hit, start, way), start + way * hit.far, noise);
    let sure = mix(near, 1.0, found.a);
    return vec4f(mix(min(light, vec3f(30.0)), found.rgb, found.a), sure);
}
