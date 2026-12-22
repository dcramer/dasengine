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
    d = v * h - bow * r * u * u
    if lip:
        f = abs(a)
        d += lip * (bell((f - 1.18) / 0.24) - 0.38 * bell((f - 0.865) / 0.10)) * np.minimum(1, r / (lip * 2))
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
    sweep(name, b, key, p, z, res=(12, 56) if name in ("race", "fillet") else (10, 32), loop=True)


def field(o, start, end, span, name, k=1):
    # The panel and its seating follow the same turns, even over a double curvature.
    for mat, scale in [("frame", 1), ("onyx", 0.956), ("side", 0.89)]:
        if grey and mat != "side":
            continue
        n, m = (76, 42) if mat == "side" else (56, 34)
        count = 24 if grey else n * density
        t = np.linspace(0, 1, 17 if grey else m * density + 1)[:, None]
        a = np.arange(-count // 2, count // 2)[None, :] * (2 * pi / count)
        w = np.maximum(0.012, sin(pi * t)) ** 0.56 * (1.16 - 0.34 * t)
        # Move the keel toward the forward-facing third of the dome.
        # This map preserves both boundaries and never folds the backing.
        bend = {"standard": 0.63, "pennant": 0.35, "carapace": 0.365, "shield": 0.27}[name]
        u = span * w * (sin(a) - bend) / (1 - bend * sin(a)) * scale
        v = (start + end) / 2 + (t - 0.5) * (end - start) * scale
        # Bilinear interpolation of the host, raised along the local normal.
        data = o.data
        rows, cols, *_ = o["grid"]

        def read(key):
            p = np.empty(len(data.vertices) * 3, "f")
            data.vertices.foreach_get(key, p)
            p = p.reshape(rows, cols, 3) * [o["sign"], 1, 1]
            i, j = v * (rows - 1), cols * (0.5 + u / (2 * pi))
            r, c = i.astype(int), j.astype(int)

            def at(k):
                return p[k, c] * (1 - j % 1)[..., None] + p[k, c + 1] * (j % 1)[..., None]

            return at(r) * (1 - i % 1)[..., None] + at(r + 1) * (i % 1)[..., None]

        # The lip returns onto the stepped outer bevel. An ebony
        # backing is visible along the bevel, where the stone falls away.
        front = ramp(cos(a), 0, 0.16)
        if mat == "frame":
            d = (
                3
                + 5 * w * cos(a)
                + front
                * (
                    20 * bell((abs(sin(a)) - 0.95) / 0.085) * w
                    + 16 * bell((t - 0.043) / 0.041)
                    + 12 * bell((t - 0.944) / 0.04)
                )
            )
        elif mat == "onyx":
            d = 6 + 5 * w * cos(a) + 7 * w * front * bell((abs(sin(a)) - 0.94) / 0.092)
        else:
            # A stepped edge, two pitched faces and a dropped outer facet.
            x = sin(a) - 0.31 * sin(2 * pi * t - 0.65)
            ridge = np.maximum(0, 1 - abs(x) * 1.15)
            bevel = ramp(abs(sin(a)), 0.792, 0.875)
            d = 7 + w * (
                5 * cos(a)
                + front * (10 + 31 * ridge - 12 * bevel - 15 * ramp(x, 0.32, 0.42) + 13 * ramp(x, 0.42, 0.72))
            )
        pts = read("co") * 1000 + read("normal") * (k * d)[..., None]
        panel = grid(name, o["bone"], mat, pts, n, m)
    if grey:
        return
    # Chase along the enamel itself. A black return under the bright edge
    # makes the physical height legible even with light flat on the panel.
    path = [
        (0.21, -1.39, 7),
        (0.217, -0.82, 10),
        (0.245, -0.37, 12),
        (0.327, 0.17, 12),
        (0.43, 0.285, 9),
        (0.59, 0.04, 7),
        (0.72, -0.21, 5),
        (0.84, -0.27, 2.8),
        (0.93, -0.16, 0.2),
    ]
    for mat, scale, height in [("onyx", 1.38, 0), ("frame", 1, 6)]:
        chase(
            panel, mat, [(t, a, w * k * scale) for t, a, w in path], offset=height * k, res=(16, 44), name="volute"
        )
    chase(
        panel,
        "flute",
        [
            (0.32, 0.75, 0.2),
            (0.457, 0.62, 3 * k),
            (0.60, 0.36, 2.4 * k),
            (0.72, 0.094, 1.8 * k),
            (0.82, -0.09, 0.25),
        ],
        res=(10, 32),
    )
    if name in ("carapace", "shield"):
        # The second bank hooks round the underside of the raised jewel.
        for a0, w0 in [(0.81, 1), (-0.59, -1)]:
            chase(
                panel,
                "steel",
                [
                    (0.106, 0.05 * w0, 1),
                    (0.206, a0 * 0.7, 6 * k),
                    (0.412, a0, 7 * k),
                    (0.551, a0 * 0.86, 5 * k),
                    (0.72, a0 * 0.45, 3 * k),
                    (0.849, 0.11 * w0, 0.5),
                ],
                offset=1,
                res=(14, 36),
            )
            # Inset a fine second line that curls back into the dark edge.
            chase(
                panel,
                "silver",
                [
                    (0.232, a0 * 0.78, 0.14),
                    (0.355, a0 * 0.956, 1.7 * k),
                    (0.504, a0 * 0.787, 2 * k),
                    (0.65, a0 * 0.478, 1.3 * k),
                    (0.738, a0 * 0.338, 0.14),
                ],
                offset=0.55 * k,
                res=(10, 32),
            )
        k *= 1.43 if name == "carapace" else 1.27
    # A lozenge set across the elbow of the S, with an octagonal crown.
    t, a = 0.41, 0.26
    loc = trace(panel, t, a, 9 * k)
    face = unit(trace(panel, t, a, 10 * k) - loc)
    axis = unit(trace(panel, t + 0.01, a) - trace(panel, t - 0.01, a))
    jewel("collet", o["bone"], loc, axis, face, 48 * k, 76 * k, "flute")
    cut_stone(o["bone"], loc + face * 23 * k, axis, face, 34 * k, 46 * k)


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
