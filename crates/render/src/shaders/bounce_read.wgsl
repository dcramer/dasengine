// Bounced light. Points a metre apart each know the light from six sides, and how far they can see that way.
// Needs `view` and `probes`.

const PROBES = vec3i(48, 16, 48);

fn probe_slot(cell: vec3i) -> u32 {
    let start = view.volume_start.xyz / 2;
    let s = (((start + cell) % PROBES) + PROBES) % PROBES;
    return u32((s.y * PROBES.z + s.z) * PROBES.x + s.x) * 6u;
}

// What the eight points around know, times how much each counts. The last number is how much all of them count.
fn around(p: vec3f, n: vec3f) -> vec4f {
    let grid = p - 0.5;
    let base = vec3i(floor(grid));
    let part = grid - floor(grid);
    let side = vec3u(select(vec3i(0), vec3i(1), n < vec3f(0.0))) + vec3u(0u, 2u, 4u);
    let share = n * n;
    var sum = vec3f(0.0);
    var total = 0.0;
    for (var i = 0; i < 8; i++) {
        let corner = vec3i(i & 1, (i >> 1) & 1, i >> 2);
        let cell = base + corner;
        if (any(cell < vec3i(0)) || any(cell >= PROBES)) { continue; }
        let slot = probe_slot(cell);
        let origin = p - (vec3f(cell) + 0.5);
        let far = length(origin);
        let way = origin / max(far, 1e-3);
        let towards = vec3u(select(vec3i(0), vec3i(1), way < vec3f(0.0))) + vec3u(0u, 2u, 4u);
        let free = dot(way * way, vec3f(probes[slot + towards.x].w, probes[slot + towards.y].w, probes[slot + towards.z].w));
        if (free <= 0.0) { continue; }
        let near = mix(1.0 - part, part, vec3f(corner));
        var weight = near.x * near.y * near.z + 1e-4;
        let seen = clamp(1.0 - (far - free) * 2.5, 0.0, 1.0);
        weight *= seen * seen * seen + 0.0005;
        // Points behind the surface see the other side of it.
        let front = dot(-way, n);
        let facing = front * 0.5 + 0.5;
        weight *= (facing * facing + 0.05) * select(0.002, 1.0, front > -0.3);
        sum += weight * (probes[slot + side.x].rgb * share.x + probes[slot + side.y].rgb * share.y + probes[slot + side.z].rgb * share.z);
        total += weight;
    }
    return vec4f(sum, total);
}

// The light that falls on a surface, as the colour of white paper there.
fn bounced(at: vec3f, n: vec3f, away: f32) -> vec3f {
    let p = at + n * away - view.volume.xyz;
    let outside = sky_at(n, 1.0) * select(0.55, 0.9, has_air());
    if (view.volume.w == 0.0) { return outside; }
    var found = around(p, n);
    // All of them can be inside a wall or behind it, if it stands just so. Then the next ones know.
    let few = smoothstep(0.06, 0.01, found.w);
    if (few > 0.0) { found += around(p + n * 0.7, n) * few; }
    let inside = p / vec3f(PROBES);
    let edge = min(min(min(inside.x, inside.y), inside.z), min(min(1.0 - inside.x, 1.0 - inside.y), 1.0 - inside.z));
    if (found.w <= 0.0) { return outside; }
    return mix(outside, found.rgb / found.w, smoothstep(0.0, 0.08, edge));
}
