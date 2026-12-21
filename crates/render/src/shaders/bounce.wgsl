// Bounced light, worked out live, so that it follows when a lamp breaks or a wall opens.
//
// The world around the eye is kept as a rough grid of half-metre cells. Each solid cell remembers the light that
// leaves each of its six faces. Points in the air look around through the grid, and gather that light.

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(4) var<storage, read> lamps: array<Lamp>;
@group(1) @binding(0) var cells: texture_3d<f32>;
@group(1) @binding(1) var<storage, read_write> leaving: array<vec2u>;
@group(1) @binding(2) var<storage, read_write> probes: array<vec4f>;

const GRID = vec3i(96, 32, 96);
const CELL = 0.5;
// What part of everything is worked out again in each picture.
const PARTS = 8;

fn slot(cell: vec3i) -> vec3i {
    return (((view.volume_start.xyz + cell) % GRID) + GRID) % GRID;
}

fn cell_at(cell: vec3i) -> vec4f {
    return textureLoad(cells, slot(cell), 0);
}

fn face_index(cell: vec3i, face: u32) -> u32 {
    let s = slot(cell);
    return u32((s.y * GRID.z + s.z) * GRID.x + s.x) * 6u + face;
}

const FACES = array<vec3f, 6>(
    vec3f(1.0, 0.0, 0.0), vec3f(-1.0, 0.0, 0.0), vec3f(0.0, 1.0, 0.0),
    vec3f(0.0, -1.0, 0.0), vec3f(0.0, 0.0, 1.0), vec3f(0.0, 0.0, -1.0),
);

struct Hit { far: f32, cell: vec3i, face: u32, solid: bool }

// Walks through the grid until something solid. `from` is in cells, and so is `most`.
fn look(origin: vec3f, way: vec3f, most: f32) -> Hit {
    var cell = vec3i(floor(origin));
    let step = vec3i(sign(way));
    let gap = abs(1.0 / max(abs(way), vec3f(1e-6)));
    var next = (select(origin - floor(origin), 1.0 - (origin - floor(origin)), way > vec3f(0.0))) * gap;
    var far = 0.0;
    var face = 0u;
    for (var i = 0; i < 140; i++) {
        if (next.x < next.y && next.x < next.z) {
            far = next.x; next.x += gap.x; cell.x += step.x; face = select(0u, 1u, step.x > 0);
        } else if (next.y < next.z) {
            far = next.y; next.y += gap.y; cell.y += step.y; face = select(2u, 3u, step.y > 0);
        } else {
            far = next.z; next.z += gap.z; cell.z += step.z; face = select(4u, 5u, step.z > 0);
        }
        if (far >= most) { return Hit(most, cell, face, false); }
        if (any(cell < vec3i(0)) || any(cell >= GRID)) { return Hit(1000.0, cell, face, false); }
        if (cell_at(cell).a > 0.0) { return Hit(far, cell, face, true); }
    }
    return Hit(far, cell, face, false);
}

@compute @workgroup_size(4, 4, 4)
fn light_faces(@builtin(global_invocation_id) id: vec3u) {
    let layer = (i32(view.numbers.z) * 3) % PARTS;
    let cell = vec3i(id) + vec3i(0, layer * 4, 0);
    let own = cell_at(cell);
    if (own.a == 0.0) { return; }
    var color = own.rgb * own.rgb;
    // 1 is solid, 2 is leaves, and more than that glows.
    let kind = i32(own.a * 255.0 + 0.5);
    // Leaves that kept everything they get would light each other up without end.
    if (kind == 2) { color = min(color, vec3f(0.45)); }
    let glow = f32(max(kind - 2, 0)) / 253.0 * 12.0;
    var faces = FACES;
    var falls = array<vec3f, 6>();
    var free = array<bool, 6>();
    for (var face = 0u; face < 6u; face++) {
        let n = faces[face];
        let next = cell + vec3i(n);
        if (all(next >= vec3i(0)) && all(next < GRID)) {
            let beside = i32(cell_at(next).a * 255.0 + 0.5);
            if (beside == 2 && kind == 2) {
                // From leaf to leaf.
                let packed = leaving[face_index(next, face ^ 1u)];
                falls[face] = vec3f(unpack2x16float(packed.x), unpack2x16float(packed.y).x);
                free[face] = true;
            }
            if (beside > 0) { continue; }
        }
        free[face] = true;
        let origin = vec3f(cell) + 0.5 + n * 0.52;
        let at = origin * CELL + view.volume.xyz;
        var light = vec3f(0.0);
        for (var i = 0u; i < u32(view.numbers.x); i++) {
            let lamp = lamps[i];
            let to = lamp.at.xyz - at;
            let far = length(to);
            let way = to / max(far, 1e-3);
            let facing = dot(way, n);
            if (far >= lamp.at.w || facing <= 0.0) { continue; }
            let cone = beam(lamp, dot(-way, lamp.way.xyz));
            if (cone <= 0.0) { continue; }
            // Its own housing is solid too, so stop just before it.
            if (look(origin, way, max(far / CELL - 1.6, 0.0)).solid) { continue; }
            let fade = max(1.0 - pow(far / lamp.at.w, 4.0), 0.0);
            light += lamp.color.rgb * cone * facing * fade * fade / max(far * far + lamp.more.z * lamp.more.z + lamp.more.w * lamp.more.w, 0.25);
        }
        if (view.sun.w > 0.0 && dot(n, view.sun.xyz) > 0.0 && !look(origin, view.sun.xyz, 400.0).solid) {
            light += sun_light(vec3f(0.0)) * dot(n, view.sun.xyz);
        }
        falls[face] = light + bounced(at, n, 0.5);
    }
    for (var face = 0u; face < 6u; face++) {
        if (!free[face]) { continue; }
        var out = color * falls[face] + own.rgb * glow;
        // Leaves let about as much through as they throw back.
        if (kind == 2) { out += color * vec3f(1.25, 1.15, 0.45) * 0.8 * falls[face ^ 1u]; }
        let index = face_index(cell, face);
        let old = leaving[index];
        let before = vec3f(unpack2x16float(old.x), unpack2x16float(old.y).x);
        out = min(out, vec3f(200.0));
        // How much it changed is kept beside the light, for a few rounds. Whoever gathers it then knows a real change from
        // the noise of its own rays.
        let much = abs(bright(out) - bright(before));
        let part = much / (max(bright(out), bright(before)) + 0.02);
        let news = max(much * smoothstep(0.02, 0.06, part), unpack2x16float(old.y).y * 0.7);
        let new_light = mix(before, out, mix(0.5, 1.0, smoothstep(0.02, 0.06, part)));
        leaving[index] = vec2u(pack2x16float(new_light.rg), pack2x16float(vec2f(new_light.b, news)));
    }
}

const RAYS = 28u;

@compute @workgroup_size(8, 1, 8)
fn gather(@builtin(global_invocation_id) id: vec3u) {
    let layer = (i32(view.numbers.z) * 3) % PARTS;
    let probe = vec3i(id) + vec3i(0, layer * 2, 0);
    let slot = probe_slot(probe);
    let origin = (vec3f(probe) + 0.5) * 2.0;
    if (cell_at(vec3i(origin)).a > 0.0) {
        for (var i = 0u; i < 6u; i++) { probes[slot + i] = vec4f(0.0); }
        return;
    }
    var seed = mixed(slot) ^ mixed(u32(view.numbers.z) + 1u);
    let spin = chance(&seed) * 2.0 * PI;
    let shift = chance(&seed);
    var faces = FACES;
    var light = array<vec3f, 6>();
    var free = array<vec2f, 6>();
    var news = array<f32, 6>();
    for (var i = 0u; i < RAYS; i++) {
        let y = 1.0 - (2.0 * f32(i) + 2.0 * shift) / f32(RAYS);
        let around = f32(i) * 2.39996323 + spin;
        let flat_part = sqrt(max(1.0 - y * y, 0.0));
        let way = vec3f(cos(around) * flat_part, y, sin(around) * flat_part);
        let hit = look(origin, way, 200.0);
        var found = sky_at(way, 0.3);
        var changed = 0.0;
        if (hit.solid) {
            let packed = leaving[face_index(hit.cell, hit.face)];
            let rest = unpack2x16float(packed.y);
            found = vec3f(unpack2x16float(packed.x), rest.x);
            changed = rest.y;
        }
        let far = min(hit.far * CELL, 4.0);
        for (var side = 0u; side < 6u; side++) {
            let facing = max(dot(way, faces[side]), 0.0);
            light[side] += found * facing * 4.0 / f32(RAYS);
            news[side] += changed * facing * 4.0 / f32(RAYS);
            let share = facing * facing;
            free[side] += vec2f(far * share, share);
        }
    }
    for (var side = 0u; side < 6u; side++) {
        let old = probes[slot + side];
        let far = max(free[side].x / max(free[side].y, 1e-3), 0.05);
        // Big changes, such as a lamp that goes out, arrive faster than small noise.
        let most = max(bright(old.rgb), bright(light[side])) + 0.02;
        let change = abs(bright(light[side]) - bright(old.rgb)) / most;
        let known = mix(0.06, 0.7, smoothstep(0.01, 0.10, news[side] / most));
        let guessed = mix(0.06, 0.35, smoothstep(0.35, 0.9, change));
        let pace = select(max(known, guessed), 1.0, old.w == 0.0);
        probes[slot + side] = vec4f(mix(old.rgb, light[side], pace), mix(old.w, far, pace));
    }
}

// The volume moved with the eye. What came in on the far side is still about somewhere else.
@group(1) @binding(3) var<uniform> moved: array<vec4i, 2>;   // where it started before, and now

@compute @workgroup_size(8, 4, 8)
fn forget(@builtin(global_invocation_id) id: vec3u) {
    let cell = vec3i(id);
    if (any(cell >= GRID)) { return; }
    let old = moved[1].xyz + cell - moved[0].xyz;
    if (all(old >= vec3i(0)) && all(old < GRID)) { return; }
    for (var face = 0u; face < 6u; face++) { leaving[face_index(cell, face)] = vec2u(0u); }
    if (all((cell & vec3i(1)) == vec3i(0))) {
        let slot = probe_slot(cell / 2);
        for (var side = 0u; side < 6u; side++) { probes[slot + side] = vec4f(0.0); }
    }
}
