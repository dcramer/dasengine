"""The last regiment. Dimensions of additions are in millimetres."""

import defence, repair
from heir import *

finishes = dict(
    brass="cast",
    frame="reed",
    flute="oxide",
    stone="satin",
    mirror="bisque",
    scar="wire",
    suit="stocking",
    seal="cord",
    cloth="pile",
    onyx="stocking",
    pearl="nacre",
    crystal="shell",
    blade="flame",
    rim="ember",
    eye="flame",
    skin="cord",
    nail="reed",
    side="side",
    steel="oxide",
    opal="nacre",
    pewter="cast",
    silver="reed",
)


def collect():
    saved = {}
    # Read *all* source scenes before adding objects. Otherwise Blender
    # renames the second master's gold joints to avoid the first one's wires.
    models = ["duelist", "strider", "duelist-2"]
    for model in models:
        with extract(model) as archive:
            if model == "duelist-2":
                seams = {n for n, b, f, *_ in json.loads(str(archive["meta"]))[0] if f == "wire"}
                assert seams == {"wire.010", "wire.014", "wire.018"}, "Reload the mask in an empty scene."
    for model in models:
        with extract(model) as a:
            parts, skeleton = json.loads(str(a["meta"]))
            if model == "duelist":
                rig.extend((b, "base" if b.startswith("foot.") else parent, p) for b, parent, p in skeleton)
            for name, b, f, sign, res, flags in parts:
                p = a[name].astype(float)
                key = finishes.get(f, f)
                shape = name.split(".")[0]
                if shape == "corset":
                    # Three telescoping bands. Return their ends under the
                    # next band so the seam stays covered in a deep bow.
                    y = p[:, 0, 1]
                    for joint, low, high in [("hips", 900, 1320), ("spine", 1170, 1540), ("chest", 1360, 1900)]:
                        band = p[(y >= low) & (y <= high)].copy()
                        at = band[:, 0, 1]
                        if joint == "spine":
                            fold = ramp(at, 1240, 1170) + ramp(at, 1450, 1540)
                        elif joint == "hips":
                            fold = ramp(at, 1235, 1320)
                        else:
                            fold = ramp(at, 1450, 1360)
                        band[:, :, [0, 2]] *= (1 - 0.32 * fold)[:, None, None]
                        new = grid("doublet", joint, key, band, 52, round(len(band) * 42 / len(p)))
                        new["salvage"] = model + "/" + name
                    continue
                if model == "duelist-2":
                    if name.startswith("wire") and f in ("flame", "cast", "stocking"):
                        continue
                    key = f
                    p[:, :, 2] -= 80
                if model == "strider":
                    b = "chest"
                    turn = Matrix.Rotation(radians(31), 3, "Z") @ Matrix.Rotation(radians(10), 3, "Y")
                    p = (p - [851, 1452, -800]) @ V(turn).T + [474, 1783, 3]
                    if shape == "shield" and f == "side":
                        key = "oxide"
                if model == "duelist":
                    if not repair.retain(shape,name,b):continue
                    if shape in ("greave", "poleyn", "toe", "talon"):
                        key = "bisque"
                    if shape == "mantle":
                        key = "satin"
                    if f == "cloth":
                        key = "cord"
                    if b == "fore.l" and shape in ("pommel", "breath"):
                        continue
                    if b == "blade.l":
                        c = V([-773, 1172, -252])
                        p = c + 0.626 * (p - c)
                        key = "shell" if f == "blade" else "reed"
                    if b == "fore.l" and shape in ("talon", "coil", "torch", "cannon"):
                        key = "oxide" if f != "frame" else "cast"
                    if shape == "greave" and sign < 0:
                        p = p[: round(0.79 * len(p))]
                        p[:, :, 1] += ramp(np.linspace(0, 1, len(p)), 0, 1)[:, None] * 9
                    p,key=repair.distort(shape,name,b,p,key)
                form.side = sign
                o = grid(name, b, key, p * [sign, 1, 1], *res)
                for k, v in flags.items():
                    o[k] = v
                o["salvage"] = model + "/" + name
                saved[model, name] = o
    form.side = 1
    return saved


def coronet(saved):
    b = "head"
    # Short remnant of a ridge. The broken end is held by a pair of cleats.
    sweep(
        "nape",
        b,
        "cast",
        [
            (0, 2142, -84, 14, 8),
            (0, 2165, -16, 37, 32),
            (0, 2155, 57, 45, 41),
            (0, 2123, 143, 30, 37),
            (0, 2112, 161, 23, 22),
        ],
        Y,
        res=(36, 35),
        lip=5,
    )
    for j in [-1, 1]:
        rod(
            b,
            "reed",
            [(j * 16, 2187, -47, 2), (j * 28, 2186, 12, 5), (j * 30, 2172, 73, 4), (j * 18, 2132, 157, 1)],
            4,
        )
        stud(b, "wire", [32 * j, 2140, 114], 6)
    for z in [92, 105]:
        circlet("cramp", b, "wire", [0, 2168 - 0.27 * z, z], unit([0, -0.37, 1]), 38, 3, Y)
    sweep(
        "restored",
        b,
        "bisque",
        [(0, 2133, 108, 28, 32), (0, 2114, 156, 27, 27), (0, 2097, 213, 11, 9), (0, 2097, 228, 1, 1)],
        Y,
        res=(28, 21),
    )
    mask = saved["duelist-2", "mask"]
    for j in [-1, 1]:
        # Nest the light deep in the black bezel and taper the ends into it.
        for mat, w, d in [("reed", 12, 1), ("stocking", 10.1, 3.4), ("flame", 3.21, 11)]:
            chase(
                mask,
                mat,
                [
                    (0.471, 0.108 * j, 0.21),
                    (0.498, 0.321 * j, 0.61 * w),
                    (0.523, 0.57 * j, w),
                    (0.55, 0.808 * j, 0.71 * w),
                    (0.59, 1.01 * j, 0.2),
                ],
                offset=d,
                res=(20, 57),
            )
    # Close the two older seams on the cheek with an odd piece of glaze.
    bounds = [(0.256, -0.222, 0.51), (0.323, 0.147, 0.563), (0.387, 0.212, 0.535), (0.421, 0.441, 0.441)]
    inset(mask, bounds, "celadon", 1.62, 1.45)
    chase(mask, "wire", [(0.256, -0.222, 1.6), (0.238, 0.18, 1.65), (0.256, 0.53, 1.8)], offset=1.42)


def inset(o, bounds, mat, h, w):
    # Sample both faces directly from the damaged plate.
    n, m = 40, 28
    rows, cols = m * form.density + 1, n * form.density
    r, c, *_ = o["grid"]
    buf = np.empty((r, c, 3), "f")
    o.data.vertices.foreach_get("co", buf.ravel())
    buf *= [o["sign"] * 1000, 1000, 1000]
    t, a, b = curve(bounds, np.linspace(0, 1, rows)).T
    u = np.linspace(-pi, pi, cols, endpoint=False)
    i = (r - 1) * t[:, None]
    j = c * (0.5 + (a[:, None] + (b - a)[:, None] * (0.5 + 0.5 * sin(u))) / (2 * pi))

    def sample(i, j):
        x, y = np.floor(i).astype(int), np.floor(j).astype(int)

        def row(k):
            return buf[k, y % c] + (j - y)[..., None] * (buf[k, (y + 1) % c] - buf[k, y % c])

        return row(x) + (i - x)[..., None] * (row(x + 1) - row(x))

    normal = unit(np.cross(sample(i + 0.1, j) - sample(i - 0.1, j), sample(i, j + 0.1) - sample(i, j - 0.1)))
    grid("odd glaze", o["bone"], mat, sample(i, j) + normal * (h + w * cos(u))[:, None], n, m)


def brackets():
    b = "chest"
    for s in [-1, 1]:
        # Two cheeks carrying the former axle into the front and rear shell.
        z = s * 146
        o = sweep(
            "yoke",
            b,
            "cast",
            [
                (165, 1620, z, 27, 23),
                (235, 1747, z, 63, 32),
                (285, 1822, z, 52, 28),
                (383, 1851, z, 36, 22),
                (487, 1804, z * 0.68, 34, 30),
            ],
            s * -F,
            lip=11,
            res=(40, 40),
        )
        for a in [-1, 1]:
            hem(o, "reed", a * 0.86, w=4)
        hem(o, "oxide", 0, w=10)
        for t in [0.22, 0.38, 0.59, 0.77, 0.91]:
            stud(b, "wire", trace(o, t, 0, 11), 6)
        rod(b, "reed", [(221, 1693, z), (287, 1647, z), (324, 1677, z), (345, 1767, z), (395, 1846, z)], 16)
        curl(b, "cast", V([299, 1726, z]), X * 43, Y * 54, 11)
        for y in [1653, 1765]:
            p = V([232, y, z * 1.22])
            coil(b, p, -s * F, 23, [(-29, 1), (0, 1), (3, 0.76), (11, 0.78)], "reed", Y)
            stud(b, "wire", p - s * F * 12, 10)
    rod(b, "cast", [(334, 1808, -149), (300, 1827, 0), (334, 1808, 149)], 33)
    for z in [-108, 108]:
        circlet("hook", b, "reed", [318, 1817, z], F, 34, 6, Y)


def damage(o, positions):
    r, c, *_ = o["grid"]
    p = np.empty((r, c, 3), "f")
    o.data.vertices.foreach_get("co", p.ravel())
    p *= 1000
    t = np.linspace(0, 1, r)[:, None]
    a = np.linspace(-pi, pi, c, endpoint=False)[None, :]
    for j, (v, u, w) in enumerate(positions):
        # Split the lip with angular, uneven breaks. A lining shows in the cut.
        d = abs((t - v) / w) + abs((a - u) / 0.25) + 0.126 * sin(65 * a + 158 * t)
        sink = ramp(d, 1.17, 0.47)
        p += sink[..., None] * (p.mean(1)[:, None, :] - p) * 0.12
    o.data.vertices.foreach_set("co", np.ascontiguousarray(p * 0.001, "f").ravel())
    for j, (v, u, w) in enumerate(positions):
        chase(
            o,
            "wire" if not j else "cast",
            [
                (v - w, u, 1),
                (v - 0.34 * w, u - 0.153, 2.3),
                (v, u - 0.2, 2.9),
                (v + 0.51 * w, u - 0.117, 1.7),
                (v + w, u, 0.6),
            ],
            offset=1.25,
            res=(12, 26),
        )


def armour(saved):
    get = lambda k: saved["duelist", k]
    repair.breast(get("looking glass"))

    def chip(o, v, u, dt, da):
        # A bevel exposing the bronze bed. The return on the sound edge is gilded.
        k = [
            (v - dt, u - 0.07 * da, u),
            (v - 0.24 * dt, u - 0.75 * da, u + 0.41 * da),
            (v + 0.08 * dt, u - 0.69 * da, u + 0.8 * da),
            (v + 0.44 * dt, u - 0.36 * da, u + 0.61 * da),
            (v + dt, u + 0.55 * da, u + 0.62 * da),
        ]
        inset(o, k, "cast", 0.37, 2.11)
        chase(o, "wire", [(t, a, 2.06) for t, a, _ in k], offset=2, res=(12, 25))
        chase(
            o,
            "wire",
            [
                (v - 0.16 * dt, u - 0.69 * da, 1.63),
                (v - 0.24 * dt, u - 1.1 * da, 1.4),
                (v + 0.22 * dt, u - 1.34 * da, 1.1),
                (v + 0.31 * dt, u - 1.76 * da, 0.26),
            ],
            offset=0.91,
            res=(12, 27),
        )

    repair.lower(saved)
    for sign, ext in [(1, ""), (-1, ".001")]:
        form.side = sign
        for k in ["greave"]:
            o = get(k + ext)
            damage(o, [(0.41, 1.09, 0.095), (0.61, -1.22, 0.073)])
            if sign == -1:
                chip(o, 0.616, 0.748, 0.106, 0.206)
            for a in [-1, 1]:
                hem(o, "reed", 1.42 * a, w=4)
        if sign < 0:
            o = get("greave.001")
            for t, r, key in [(1, 8, "reed"), (0.867, 7, "cast"), (0.805, 3, "wire")]:
                rim(o, key, t, r)
            for a in np.arange(-1.6, 1.65, 0.31):
                stud(o["bone"], "cast", trace(o, 0.844, a, 7), 7)
            o = get("cannon.001")
            for t in [0.31, 0.535]:
                # Double-thickness leather, turned edge and tongue buckle.
                angles = np.linspace(-pi, pi, 81)
                rows = []
                for a in angles[:-1]:
                    face = lambda q: trace(o, q, a, 10 + 22 * bell(a / 0.52) * ramp(t, 0.28, 0.5))
                    pos = face(t)
                    w = unit(face(t + 0.012) - face(t - 0.012))
                    normal = unit(trace(o, t, a, 5) - trace(o, t, a))
                    u = np.linspace(-pi, pi, 20 * form.density, endpoint=False)
                    r = (abs(sin(u)) ** 5 + abs(cos(u)) ** 5) ** (-0.2)
                    rows.append(pos + r[:, None] * (-w * 22 * sin(u[:, None]) + normal * 9 * cos(u[:, None])))
                grid("belt", "fore.l", "cord", V(rows), 20, 80, True)
                for j in [-1, 1]:
                    path = [row[int(len(row) * (0.25 if j > 0 else 0.75))] for row in rows]
                    rod("fore.l", "reed", path + [path[0]], 2.7, m=84, front=Y)
                corner = lambda v, a: trace(o, t + v, a, 23 + 22 * bell(a / 0.52) * ramp(t, 0.28, 0.5))
                for j in [-1, 1]:
                    rod("fore.l", "reed", [corner(v, 0.785 + j * 0.203) for v in [-0.073, 0, 0.073]], 6)
                    rod("fore.l", "reed", [corner(j * 0.064, a) for a in [0.58, 0.784, 0.989]], 5)
                    stud("fore.l", "wire", corner(j * 0.062, 0.58), 7)
                rod("fore.l", "wire", [corner(0, a) for a in [0.545, 0.77, 1.013]], 4)
                for a in np.arange(-1.26, 0.39, 0.185):
                    stud("fore.l", "reed", corner(0, a), 5)
    form.side = 1


def curtain():
    b = bone("cape", "chest", [-299, 1810, 4])
    for j in range(1, 4):
        bone("train" + str(j), "cape" if j == 1 else "train" + str(j - 1), [-374, 1812 - 376 * j, 263 + 57 * j])

    # From the short front corner, over the shoulder, to the long back corner.
    def folds(p, t, a):
        u = sin(a)
        p[..., 1] += (u * 0.5 + 0.24 * sin(u * 6)) * 150 * (bell(t / 0.17) + bell((t - 1) / 0.13))
        ripple = sin(14 * u + 2 * t) + 0.26 * sin(28 * u + 4 * t + 0.3)
        p[..., 2] += ripple * 23 * np.tanh(11 * (t - 0.30))
        p[..., 1] += ripple * 14 * bell((t - 0.30) / 0.098)

    control = [
        (-423, 1429, -139, 136, 6),
        (-377, 1624, -195, 171, 8),
        (-322, 1808, -165, 173, 8),
        (-317, 1870, -7, 155, 8),
        (-316, 1810, 184, 181, 8),
        (-336, 1613, 286, 220, 8),
        (-341, 1417, 291, 235, 8),
        (-339, 1228, 349, 251, 8),
        (-401, 1006, 372, 253, 8),
        (-430, 797, 418, 253, 7),
        (-448, 594, 469, 276, 6),
    ]
    n, m = 128, 104
    t = np.linspace(0, 1, m * form.density + 1)
    a = np.linspace(-pi, pi, n * form.density, endpoint=False)[None, :]
    rows = curve(control, t)
    normal = unit(np.cross(np.gradient(rows[:, :3], axis=0), X))
    p = (
        rows[:, None, :3]
        + (rows[:, 3:4] * sin(a))[..., None] * X
        + (rows[:, 4:5] * cos(a))[..., None] * normal[:, None]
    )
    folds(p, t[:, None], a)
    # Warp gathered fanwise over the shoulder, weighted weft at the sill.
    u = sin(a)
    bottom = ramp(t, 0.86, 1)[:, None]
    wear = 7 * sin(24 * u) + 3 * sin(77 * u) + 29 * bell((u + 0.34) / 0.067) + 14 * bell((u - 0.714) / 0.05)
    p[..., 1] += bottom * wear
    p[..., 0] += sin(7 * t[:, None] + 3 * u) * 18 * ramp(t, 0.365, 0.888)[:, None]
    p[..., 2] += sin(3 * u + 11 * t[:, None]) * 44 * ramp(t, 0.456, 0.883)[:, None]
    o = grid("curtain", b, "pile", p, n, m)
    for s in [-1, 1]:
        for a, w in [(1.51, 4), (1.27, 1.8)]:
            hem(o, "reed", s * a, w=w)
    for t in [0.009, 0.024, 0.968, 0.992]:
        rim(o, "reed", t, 2, -1.57, 1.57, 84)
    for a in np.linspace(-1.16, 1.16, 7):
        p = trace(o, 0.24, a, 10)
        circlet("ring", b, "reed", p, Y, 33, 5)
        stud(b, "cast", p + F * 30, 9, 13, 7)
    for i in range(11):
        a = -1.25 + i * 0.248
        chase(o, "reed", [(0.944, a - 0.12, 1), (0.925, a, 2.3), (0.944, a + 0.12, 1)], offset=1.2)
        stud(b, "wire", trace(o, 0.938, a, 2), 3)
    # Loose threads in two small worn areas, with the binding re-sewn.
    for ai in [-0.35, 0.812]:
        for j in range(13):
            a = ai + (j - 6) * 0.016
            end = trace(o, 1, a)
            rod(
                b,
                "cord" if j % 3 else "pile",
                [end, end - Y * 5 + X * 2, end - Y * (9 + 6 * cos(17 * j)) + F * (2 + j * 0.4)],
                1.14,
                n=8,
                m=8,
                front=X,
            )
    for t, a in [(0.073, -0.249), (0.68, 0.46), (0.881, -0.655)]:
        for i in range(13):
            dt = (i - 6) * 0.0027 + 0.00057 * sin(4 * i)
            chase(
                o,
                "cord" if i % 3 else "wire",
                [
                    (t + dt, a - 0.18 - 0.026 * cos(4 * i), 1.65),
                    (t + dt + 0.002, a, 1.67),
                    (t + dt, a + 0.14 + 0.021 * sin(7 * i), 1.6),
                ],
                offset=1,
                res=(8, 11),
            )
        for i in range(9):
            da = (i - 4) * 0.035
            chase(
                o,
                "satin",
                [
                    (t - 0.021 + 0.003 * sin(3 * i), a + da, 1),
                    (t, a + da + 0.02, 1.1),
                    (t + 0.018 + 0.0024 * cos(2 * i), a + da, 1),
                ],
                offset=1.65,
                res=(8, 10),
            )


def make(edition):
    saved = collect()
    coronet(saved)
    for i in range(4):
        coil(
            "neck",
            V([0, 1859 + i * 14, -47 - i * 6]),
            Y,
            117 - i * 3,
            [(-9, 0.93), (-6, 1), (3, 1), (8, 0.93)],
            "oxide" if i % 2 else "cast",
            n=48,
        )
    brackets()
    armour(saved)
    curtain()
    relic(saved)
    # Taper the bright edge of the casting where it meets the socket.
    o = saved["duelist", "cannon"]
    for sign in [-1, 1]:
        for delta, w, key in [(0.048, 2.2, "reed"), (0, 3.1, "oxide")]:
            chase(
                o,
                key,
                [
                    (0.127, sign * 0.09, 0.18),
                    (0.26, sign * (0.23 + delta), w),
                    (0.41, sign * (0.54 + delta), w),
                    (0.583, sign * (0.88 + delta), w * 0.72),
                    (0.81, sign * 1.12, 0.38),
                ],
                offset=1.1,
                res=(12, 42),
            )
        for t in [0.31, 0.37, 0.43]:
            stud("fore.r", "wire", trace(o, t, sign * (0.43 + (t - 0.31) * 2.15), 3), 4)
    # Short centred seam around the throat of the cut-down greave.
    form.side = -1
    o = saved["duelist", "greave.001"]
    rim(o, "oxide", 0.77, 3.6)
    form.side = 1


def relic(saved):
    plate = saved["strider", "knee shield"]
    for s in [-1, 1]:
        # Old screw holes with a fitted bronze gallery fixed to the flange.
        hem(plate, "cast", s * 1.31, 0.135, 0.856, w=6, offset=3)
        hem(plate, "reed", s * 1.39, 0.135, 0.856, w=2.4, offset=3)
        for t in [0.215, 0.264, 0.313, 0.629, 0.684, 0.739]:
            p = trace(plate, t, s * 1.34, 6)
            stud("chest", "reed", p, 9)
            stud("chest", "oxide", trace(plate, t, s * 1.34, 12), 5)
    for key in ("shield.003", "shield.004"):
        o = saved["strider", key]
        for a in [-1, 1]:
            chase(
                o,
                "cast",
                [(0.166, 1.06 * a, 0.4), (0.324, 0.916 * a, 3.4), (0.522, 1.02 * a, 3.4), (0.825, 0.946 * a, 1.3)],
                offset=1.84,
                res=(12, 50),
            )
    # An old split in the green field. Three bronze staples cross the
    # fitted seam and each terminates in a recessed peened stud.
    shield = saved["strider", "shield.003"]
    chase(
        shield,
        "wire",
        [
            (0.229, -0.968, 0.32),
            (0.267, -0.762, 2.06),
            (0.381, -0.655, 2.3),
            (0.513, -0.739, 2.2),
            (0.608, -0.634, 2.5),
            (0.716, -0.732, 1.4),
            (0.809, -0.566, 0.21),
        ],
        offset=1.06,
        res=(12, 62),
    )
    for t, a in [(0.341, -0.681), (0.504, -0.742), (0.653, -0.673)]:
        chase(
            shield,
            "reed",
            [(t - 0.012, a - 0.146, 4.1), (t, a, 5.3), (t + 0.012, a + 0.146, 4.1)],
            offset=5.3,
            res=(12, 21),
        )
        for sign in [-1, 1]:
            q = t + sign * 0.012
            u = a + sign * 0.146
            stud("chest", "cast", trace(shield, q, u, 5), 9)
            stud("chest", "wire", trace(shield, q, u, 11), 4)
    # Cap the reverse of the mask below the broken crest.
    o = saved["duelist-2", "lining"]
    for s in [-1, 1]:
        for j in range(4):
            t = 0.211 + j * 0.094
            chase(
                o,
                "oxide",
                [
                    (t + 0.08, s * 1.59, 0.3),
                    (t, s * 2.1, 6.7),
                    (t + 0.056, s * 2.83, 9),
                    (t + 0.128, s * 3.143, 3),
                ],
                offset=3,
            )
            chase(
                o,
                "reed",
                [
                    (t + 0.08, s * 1.59, 0.3),
                    (t, s * 2.1, 2.7),
                    (t + 0.056, s * 2.83, 3),
                    (t + 0.128, s * 3.143, 1),
                ],
                offset=9,
            )
    for t in [0.35, 0.457, 0.555, 0.652]:
        stud("head", "wire", trace(o, t, pi, 9), 5)
