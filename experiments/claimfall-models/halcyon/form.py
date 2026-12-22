"""Swept sections in millimetres. X right, Y up, Z aft. Store the loom in the mesh
(vertex order = row, angle) so reduction can keep the exact section landmarks."""

import sys
from pathlib import Path
import bpy
import numpy as np
from numpy import sin, cos, pi, exp, sqrt

sys.path.insert(0, str(Path.cwd() / "tools/art/blender"))
import das_art as art

out = Path("target/halcyon").resolve()
master = Path.home() / ".local/share/claimfall-models/duelist/duelist.blend"
V = np.asarray
Y = V([0, 1, 0])
F = V([0, 0, -1])
X = V([1, 0, 0])
density = 4
grey = "grey" in sys.argv
palette = {
    "steel": "586d84",
    "opal": "52a6c3",
    "beacon": "61c9fb",
    "pewter": "abb4bf",
    "silver": "c4cbd5",
    "temper": "78859a",
    "suit": "292b39",
    "seal": "403e49",
    "onyx": "201c25",
    "brass": "c69c52",
    "frame": "eac577",
    "mirror": "deb76c",
    "flute": "946b37",
    "stone": "d4c7ac",
    "side": "ededed",
    "blade": "aefaff",
    "skin": "727993",
    "face": "788599",
    "pearl": "b9bcc4",
    "cloth": "303753",
    "eye": "6fd8ff",
    "nail": "46536a",
    "crystal": "438298",
    "rim": "248cff",
    "scar": "ffe7ac",
}
mats = {}
rig = []
objects = []
side = 1


def unit(a):
    return a / np.maximum(np.linalg.norm(a, axis=-1, keepdims=True), 1e-9)


def ramp(x, a, b):
    v = np.clip((x - a) / (b - a), 0, 1)
    return v * v * (3 - 2 * v)


def bell(u):
    return exp(-u * u)


def curve(keys, t):
    data = V([keys[0], *keys, keys[-1]], float)
    u = t * (len(keys) - 1)
    i = np.minimum(u.astype(int), len(keys) - 2)
    k = (u - i)[..., None]
    a, b, c, d = [data[i + j] for j in range(4)]
    return b + 0.5 * k * (c - a + k * (2 * a - 5 * b + 4 * c - d + k * (3 * (b - c) + d - a)))


def bone(name, parent, pos):
    rig.append((name, parent, (V(pos) * [side, 1, 1]).tolist()))
    return name


def mesh(name, coords, faces, key, cap=0):
    data = bpy.data.meshes.new(name)
    data.vertices.add(len(coords))
    data.vertices.foreach_set("co", np.ascontiguousarray(coords * 0.001, "f").ravel())
    # Close both ends. Fan triangulation would cut across the bowed sheet,
    # so walk the opposing surfaces together, from the left edge to the right.
    starts = np.arange(0, faces.size, faces.shape[1], dtype="i")
    if cap:
        sections = []
        for i in range(cap // 4, cap // 4 + cap // 2):
            ids = list(dict.fromkeys([i, i + 1, (cap // 2 - i - 1) % cap, (cap // 2 - i) % cap]))
            sections.append(ids)
        ends = sections + [[k + len(coords) - cap for k in ids[::-1]] for ids in sections]
        if faces[0, 0] != 0:
            ends = [ids[::-1] for ids in ends]
        starts = np.r_[starts, faces.size + np.cumsum([0] + list(map(len, ends[:-1])))].astype("i")
        faces = np.concatenate([faces.ravel(), np.array([k for ids in ends for k in ids])])
    data.loops.add(faces.size)
    data.loops.foreach_set("vertex_index", np.ascontiguousarray(faces, "i").ravel())
    data.polygons.add(len(starts))
    data.polygons.foreach_set("loop_start", starts)
    data.update(calc_edges=True)
    data.shade_smooth()
    obj = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(obj)
    if key not in mats:
        mat = bpy.data.materials.new(key)
        rgb = (V(list(bytes.fromhex(palette[key]))) / 255.0) ** 2.2
        if grey:
            rgb = [0.14 if key in ("onyx", "suit", "seal", "cloth") else 0.48] * 3
        mat.diffuse_color = (*rgb, 1)
        if key != "side":
            art.keeps(mat)
        mats[key] = mat
    data.materials.append(mats[key])
    return obj


def grid(name, b, key, pts, n, m, loop=False):
    rows, cols = pts.shape[:2]
    i = np.arange((rows - int(not loop)) * cols)
    j = i + 1 - (i % cols == cols - 1) * cols
    faces = np.column_stack([i, i + cols, j + cols, j]) % (rows * cols)
    if side < 0:
        faces = faces[:, ::-1]
    obj = mesh(name, pts.reshape(-1, 3) * [side, 1, 1], faces, key, 0 if loop else cols)
    obj["bone"], obj["fabric"], obj["sign"] = b, key, side
    obj["grid"] = [rows, cols, n, m, int(loop)]
    objects.append(obj)
    return obj


def sweep(name, b, key, keys, front=F, axis=None, bow=0, lip=0, detail=None, res=(32, 20), loop=False):
    """Spine, half span, half thickness. Bow wraps the field around its wearer.
    The raised moulding and recessed channel follow the changing width."""
    n, m = res
    scale = 0.6 if grey else density
    cols = max(8, round(n * scale / 4) * 4)
    rows = max(6, int(m * scale)) + int(not loop)
    t = np.linspace(0, 1, rows, endpoint=not loop)
    a = np.arange(-cols // 2, cols // 2)[None, :] * (2 * pi / cols)
    data = curve(keys, t)
    p = data[:, :3]
    r, h = np.maximum(0.12, data[:, 3:5].T[:, :, None])
    path = unit(np.gradient(p, axis=0)) if axis is None else unit(np.broadcast_to(axis, p.shape))
    across = unit(np.cross(front, path))
    normal = np.cross(path, across)
    u, v = sin(a), cos(a)
    if name in ("finger", "thumb", "joint head", "knuckle"):
        # Squared phalanx and flatter palmar side.
        c = (u**4 + v**4) ** (-0.25)
        u, v = u * c, v * c
    if name in ("breach", "pedestal", "cornice", "socket", "shoe", "mantlet", "breech", "sill", "basin"):
        # Rounded rectangular stone courses and chamfered armour.
        power = (
            5
            if name in ("pedestal", "cornice", "socket", "sill")
            else 5.6
            if name in ("breach", "mantlet")
            else 3.1
        )
        c = (abs(u) ** power + abs(v) ** power) ** (-1 / power)
        u, v = u * c, v * c
    d = v * h - bow * r * u * u
    if lip:
        f = abs(a)
        d += lip * (bell((f - 1.18) / 0.24) - 0.38 * bell((f - 0.865) / 0.10)) * np.minimum(1, r / (lip * 2))
    if (
        lip
        and name
        in (
            "shank",
            "thigh",
            "vault",
            "cowl",
            "mantlet",
            "nose",
            "runner",
            "spar",
            "shoe",
            "fin",
            "prow",
            "flight",
            "scabbard",
        )
        and b.split(".")[0] in ("gun", "turret", "shin", "thigh", "sole", "hull", "wing", "heart", "engine")
        and density >= 5
    ):
        # A single double-curved cut in each cheek. Keep its banks polished.
        path_angle = 0.54 + 0.16 * sin(t * 2 * pi - 0.8)
        width = np.minimum(1, r / 100) * sin(pi * t[:, None]) ** 0.55
        g = abs(a) - path_angle[:, None]
        d += np.minimum(lip * 0.58, 19) * width * (0.36 * bell((g - 0.108) / 0.081) - bell(g / 0.083))
    xyz = p[:, None] + (r * u)[..., None] * across[:, None] + d[..., None] * normal[:, None]
    if detail:
        detail(xyz, t[:, None], a)
    return grid(name, b, key, xyz, n, m, loop)


def line(name, b, key, path, r, front=F, **kw):
    return sweep(
        name, b, key, [(*p[:3], r if len(p) == 3 else p[3], r if len(p) < 5 else p[4]) for p in path], front, **kw
    )


def lens(name, b, key, at, r, axis=Y, front=F, res=(26, 14)):
    a, c, d = r
    keys = [
        (*(V(at) + unit(V(axis)) * c * sin(q)), a * cos(q), d * cos(q)) for q in np.linspace(-pi / 2, pi / 2, 9)
    ]
    return sweep(name, b, key, keys, front, axis, res=res)


def trace(o, t, u, offset=0):
    """Seat chased work on the actual surface. Coordinates are length fraction and azimuth."""
    rows, cols, *_ = o["grid"]
    data = np.empty(len(o.data.vertices) * 3, "f")
    o.data.vertices.foreach_get("co", data)
    p = data.reshape(rows, cols, 3) * [o["sign"] * 1000, 1000, 1000]

    def sample(t, u):
        a = np.clip(t * (rows - 1), 0, rows - 1.00001)
        b = (u / (2 * pi) + 0.5) * cols
        i, j = int(a), int(b) % cols

        def mix(i):
            return p[i, j] * (1 - b % 1) + p[i, (j + 1) % cols] * (b % 1)

        return mix(i) * (1 - a % 1) + mix(i + 1) * (a % 1)

    n = unit(np.cross(sample(t + 0.002, u) - sample(t - 0.002, u), sample(t, u + 0.02) - sample(t, u - 0.02)))
    return sample(t, u) + n * offset


def chase(o, key, points, r=5, offset=0, res=(12, 22), name="wire"):
    # Resample in surface coordinates before going into space. Otherwise
    # the chord can disappear inside the curved panel halfway along a wire.
    count = max(len(points), res[1] + 1)
    fit = curve(points, np.linspace(0, 1, count))
    pts = [(*trace(o, t, a, offset), max(0.14, w)) for t, a, w in fit]
    p = V(pts)[:, :3]
    guide = np.eye(3)[np.argmin(abs(unit(p[-1] - p[0])))]
    return line(name, o["bone"], key, pts, r, front=guide, res=res)


def jewel(name, b, loc, long, front, w, h, key="crystal"):
    along = unit(V(long))
    face = unit(V(front))

    def drop(key, k, height, depth):
        a = V(loc) + depth * face
        sweep(
            name,
            b,
            key,
            [
                (*(a + c * h * along), max(0.2, k * x * w), max(0.2, height * x * w))
                for c, x in [(-1, 0), (-0.63, 0.72), (-0.15, 1), (0.4, 0.65), (1, 0)]
            ],
            face,
            axis=along,
            res=(24, 14),
        )

    drop("frame", 1, 0.41, 0)
    drop("onyx", 0.83, 0.36, w * 0.16)
    drop(key, 0.7, 0.49, w * 0.24)


def circlet(name, b, key, loc, axis, radius, r, front=F):
    z = unit(V(axis))
    x = unit(np.cross(front, z))
    y = np.cross(z, x)
    p = [(*np.round(V(loc) + radius * (cos(q) * x + sin(q) * y), 4), r, r) for q in np.linspace(0, 2 * pi, 17)]
    sweep(
        name,
        b,
        key,
        p,
        z,
        res=(12, 56)
        if name in ("race", "fillet")
        else (12, 64)
        if name in ("crown", "socket collar", "band")
        else (10, 32),
        loop=True,
    )


def field(o, start, end, span, name, k=1):
    """A rolled surround, black rebate and three shingled leaves.
    Every layer has a front, back and closed returns. Work in the host's
    coordinates, so that neither the keel nor the edges float on a bend.
    """
    rows, cols, *_ = o["grid"]

    def lattice(attr):
        a = np.empty(len(o.data.vertices) * 3, "f")
        o.data.vertices.foreach_get(attr, a)
        return a.reshape(rows, cols, 3) * [o["sign"], 1, 1]

    surface = lattice("co") * 1000
    normal = lattice("normal")
    if name == "underwing":
        surface, normal = (np.roll(data, cols // 2, axis=1) for data in (surface, normal))
    aero = name in ("pinion", "underwing", "nacelle")
    steel = name in ("carapace", "shield")
    shift = {"standard": -0.39, "pennant": -0.15, "carapace": -0.14, "shield": -0.08}.get(name, 0)

    # The two cusps run at different angles to the spine.
    def plate(material, layer, n, m):
        count = 32 if grey else n * density
        r = np.linspace(0, 1, 12 if grey else m * density + 1)[:, None]
        a = np.arange(-count // 2, count // 2)[None, :] * 2 * pi / count
        x = sin(a)
        if layer >= 2:
            # Keep both metal boundaries on whole meridians throughout
            # reduction. Narrow the actual sections at the upper point.
            ratio = 0.72 - 0.54 * r if layer == 4 else 0.86 - 0.18 * r
            x = x * (1 - (1 - ratio) * bell(x / 0.19))
        face = ramp(cos(a), -0.20, 0.20)
        lower = 0.139 + 0.111 * abs(x + 0.17) + 0.042 * x
        upper = 0.511 + 0.215 * abs(x - 0.19) - 0.075 * x
        lo, hi = [(0.01, 0.99), (0.034, 0.966), (0.052, lower + 0.023), (lower, upper + 0.023), (upper, 0.943)][
            layer
        ]
        if name == "pauldron" and layer >= 2:
            # Exaggerated chevron return for the broad shoulders of a gun.
            upper = 0.43 + 0.31 * abs(x - 0.23) - 0.054 * x
            lo, hi = [(0.052, lower + 0.014), (lower, upper + 0.014), (upper, 0.943)][layer - 2]
        if aero and layer >= 2:
            # One rounded chevron, with a full overlap beneath the return.
            lower = 0.115 + 0.084 * x * x
            upper = 0.48 + 0.176 * sqrt(0.022 + (x - 0.16) ** 2) - 0.052 * x
            lo, hi = [(0.052, lower + 0.038), (lower, upper + 0.041), (upper, 0.954)][layer - 2]
        t = lo + r * (hi - lo)
        # Align the sharp fold to a column in the mesh even after sampling.
        bend = shift + 0.278 * sin(2 * pi * t - 0.53)
        lateral = (x + bend) / (1 + bend * x)
        width = np.maximum(0.02, sin(pi * t)) ** 0.58 * (1.13 - 0.29 * t)
        span_scale = [1, 0.966, 0.894, 0.938, 0.929][layer]
        u = span * width * lateral * span_scale
        v = start + t * (end - start)
        i, j = v * (rows - 1), cols * (0.5 + u / (2 * pi))
        y, z = i.astype(int), j.astype(int)

        def read(data):
            def row(y):
                return data[y, z] * (1 - j % 1)[..., None] + data[y, z + 1] * (j % 1)[..., None]

            return row(y) * (1 - i % 1)[..., None] + row(y + 1) * (i % 1)[..., None]

        if layer == 0:
            rim = ramp(abs(x), 0.857, 0.925) * ramp(abs(x), 1, 0.968)
            rim = np.maximum(rim, ramp(abs(t - 0.5), 0.402, 0.462))
            top = 8 + width * 28 * rim
            base = -4
        elif layer == 1:
            top = 11 + width * (3 + 9 * ramp(abs(x), 0.86, 0.94))
            base = 3
        else:
            # Drop beneath the next piece. Expose a dark shadow on the return
            # followed by a narrow bright bevel, then the long satin face.
            roll = ramp(r, 0.0, 0.065) if layer > 2 else ramp(r, 0, 0.23)
            seat = ramp(r, 1, 0.805)
            lip = 6 * ramp(r, 0.32, 0) * roll
            ridge = 14 * np.maximum(0, 1 - abs(x) * 1.32) + 8 * bell(x / 0.086)
            shoulder = 7 * ramp(abs(x), 0.68, 0.76) - 10 * ramp(abs(x), 0.77, 0.91)
            fold = 6 * ramp(abs(x), 0.41, 0.50) - 5 * ramp(abs(x), 0.52, 0.62)
            ridge += fold
            if name in ("pauldron", "apron", "greave", "pinion", "nacelle"):
                ridge += 12 * ramp(abs(x), 0.51, 0.43) + 15 * bell(x / 0.124)
                lip *= 1.64
                seat = ramp(r, 1, 0.84)
            top = 12 + width * (5 + (ridge + 9 + lip + shoulder) * seat * roll)
            base = 10 + width * (2 + 4 * ramp(r, 0.31, 0))
        if aero:
            if layer == 1:
                top = 6 + width * 3
            if layer >= 2:
                top += 10 + 6 * ramp(abs(x), 0.64, 0.91)
                base = 7
        d = base + (top - base) * face
        pts = read(surface) + unit(read(normal)) * (k * d)[..., None]
        obj = grid(name, o["bone"], material, pts, n, m)
        if layer >= 2:
            obj["rim"] = "silver" if steel else "frame"
            obj["tier"] = layer
        return obj

    if not grey:
        plate("frame", 0, 76, 40)
        plate("flute" if aero else "onyx", 1, 56, 32)
    plate("silver" if steel else "stone", 2, 72, 18)
    mid = plate("side", 3, 96, 28)
    upper = plate("side", 4, 96, 30)
    if name in ("pauldron", "pinion") and not grey:
        for sign in (-1, 1):
            # Two bright flutes sweep onto the outer bevel of the upper leaf.
            chase(
                upper,
                "frame",
                [
                    (0.126, sign * 0.87, 2),
                    (0.28, sign * 0.79, 15),
                    (0.64, sign * 0.62, 23),
                    (0.86, sign * 0.26, 9),
                    (0.929, sign * 0.08, 2),
                ],
                offset=3,
                res=(16, 40),
            )
    if grey:
        return
    t, a = 0.541, 0
    p = trace(mid, t, a, 6 * k)
    face = unit(trace(mid, t, a, 9 * k) - p)
    up = unit(trace(mid, t + 0.02, a) - trace(mid, t - 0.02, a))
    size = k * (1.34 if steel else 0.87)
    jewel("collet", o["bone"], p, up, face, 46 * size, 74 * size, "steel" if steel else "flute")
    cut_stone(o["bone"], p + face * 23 * size, up, face, 30 * size, 43 * size)


def cut_stone(b, loc, axis, face, w, h):
    # Straight girdle sides, pitched crown and a flat table. Preserve
    # the cutter's edges through reduction instead of averaging normals.
    cross = unit(np.cross(face, axis))
    up = unit(np.cross(cross, face))
    n = 8
    a = np.arange(n) * 2 * pi / n
    ring = (w * sin(a))[:, None] * cross + (h * cos(a))[:, None] * up
    pts = np.array(
        [
            loc + face * w * z + ring * r
            for z, r in [(-0.46, 0.15), (-0.03, 1), (0.06, 1), (0.47, 0.61), (0.47, 0.02)]
        ]
    )
    # Winding of the longitudinal and angular tangents must point out.
    grid("table", b, "opal" if b == "hood" or b.startswith("knee.") else "crystal", pts[:, ::-1], 8, 4)
