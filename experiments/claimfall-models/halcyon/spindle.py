"""The host turns first. Two luminous cuts withdraw inside a cold core."""

from chapel import *
from facade import cut, inset
from mathutils import Matrix


def quartz():
    # A biased brilliant cut with long star facets between alternating tips.
    a = np.arange(12) * pi / 6
    parity = cos(6 * a)

    def row(y, r, turn, k=0):
        return np.stack([r * sin(a + turn), y + k * parity, -r * cos(a + turn)], -1)

    lower = [row(753, 7, 0), row(1950, 386, -0.09, 181), row(3140, 856, 0, 130), row(4510, 1204, 0)]
    upper = [
        row(4507, 1207, 0),
        row(5860, 1066, -0.034, 140),
        row(8490, 852, 0.123, 478),
        row(10860, 537, -0.04, 292),
        row(12450, 189, 0.03, 106),
        row(12997, 4, 0),
    ]
    for b, key, pts in [
        ("crystal", "crystal", lower[:-1] + upper),
        ("crown", "moon", upper),
        ("root", "moon", lower),
    ]:
        xyz = V(pts)
        if b == "crystal":
            xyz = (xyz - Y * 4510) * [0.996, 0.99, 0.996] + Y * 4510
        o = grid("quartz", b, key, xyz, 12, len(pts) - 1)
        o["fixed"] = True
        if not grey and key == "moon":
            for i in range(12):
                points = [
                    (*v, r) for v, r in zip(xyz[:, i], ([4, 10, 7, 4] if b == "root" else [6, 11, 17, 12, 5, 2]))
                ]
                # Linear along each cut. A spline pulls the hot edge away from the facet.
                n = 12
                a = np.arange(n) * 2 * pi / n
                edge = np.array([V(v[:3]) + v[3] * (sin(a)[:, None] * X + cos(a)[:, None] * F) for v in points])
                ridge = grid("edge ray", b, "halo", edge, n, len(edge) - 1)
                ridge["fixed"] = True


def petal(j):
    start = len(objects)
    b = "host"
    path = [
        (21, 498, -1330, 6, 8),
        (16, 1880, -1550, 399, 187),
        (-71, 3410, -1620, 727, 252),
        (-134, 4770, -1650, 797, 241),
        (-88, 5910, -1510, 645, 218),
        (117, 7220, -1390, 369, 182),
        (182, 8410, -1330, 211, 108),
        (153, 9220, -1440, 8, 8),
    ]
    cut("sepal", "steel", path, F, b, 44, span=0.914, depth=0.79)
    for lo, hi in [(0, 0.38), (0.391, 0.618), (0.628, 1)]:
        cut("petal", "brass", path, F, b, 26, lo, hi)
        cut("heel", "frame", path, F, b, 8, lo, lo + 0.018, 1.022, 1.04)
    for s, _ in sides:
        cut("gold rib", "frame", path, F, b, 43, 0.013, 0.986, 0.079, 0.156, 0.677 * s, 0.925)
    inset("upper field", path, F, b, 0.383, 0.982, 0.868, steps=31)
    inset("drop", path, F, b, 0.035, 0.397, 0.846, steps=24)
    if not grey:
        for s, _ in sides:
            cut("gutter", "flute", path, F, b, 40, 0.099, 0.907, 0.031, 0.063, s * 0.705, 0.988)
            cut("edge", "frame", path, F, b, 40, 0.071, 0.881, 0.022, 0.067, s * 0.639, 1.002)
        cut("spine", "frame", path, F, b, 38, 0.406, 0.741, 0.057, 0.053, 0, 1.103, ogive=True)
        for i in range(3):
            a = 0.222 + i * 0.03
            cut("vent", "steel", path, F, b, 8, a, a + 0.019, 0.29, 0.064, 0, 1.122)
        for s, _ in sides:
            for lo, hi in [(0.114, 0.373), (0.401, 0.6), (0.654, 0.897)]:
                cut("flank", "flute", path, F, b, 18, lo, hi, 0.032, 0.59, s, 0)
                cut("edge stone", "side", path, F, b, 18, lo + 0.009, hi - 0.009, 0.024, 0.399, s * 1.018, 0)
        lens("bezel", b, "frame", (-122, 5000, -1919), (172, 301, 47), res=(48, 17))
        cut_stone(b, V([-122, 5000, -1934]), Y, F, 128, 229)
        cut("awl", "frame", path, F, b, 26, 0.058, 0.238, 0.064, 0.073, 0, 1.111, ogive=True)
        for i in range(4):
            t = 0.303 + i * 0.014
            cut("score", "frame", path, F, b, 8, t, t + 0.005, 0.162 - i * 0.033, 0.03, 0, 1.117)
    for o in objects[start:]:
        o.data.transform(Matrix.Rotation((j + 0.019) * pi / 2, 4, "Y"))


def make():
    bone("host", B, (0, 4630, 0))
    bone("crystal", B, (0, 4510, 0))
    bone("crown", "crystal", (0, 4510, 0))
    bone("root", "crystal", (0, 4510, 0))
    bone("glow", B, (0, 47, 0))
    quartz()
    for j in range(4):
        petal(j)
    for y, r, w, h, key in [
        (4060, 1430, 183, 162, "brass"),
        (4260, 1470, 163, 73, "frame"),
        (4470, 1420, 132, 144, "steel"),
        (4730, 1480, 159, 123, "frame"),
        (4920, 1430, 179, 111, "brass"),
    ]:
        band("shuttle", "host", key, (0, y, 0), r, w, h, axis=Y, steps=151)
    for r, w, key in [(959, 924, "lens"), (1893, 29, "halo"), (1981, 19, "beacon")]:
        band("projection", "glow", key, (0, 42, 0), r, w, 36, axis=Y, steps=131)

    for r, w, h, key in [(1728, 136, 18, "frame"), (1728, 85, 19, "side")]:
        band("sundial", "glow", key, (0, 67 + (key == "side") * 7, 0), r, w, h, axis=Y, steps=144)
    if grey:
        return
    for j in range(24):
        a = j * pi / 12
        for y, r, w, h, key in [
            (4470, 1530, 63, 113, "side"),
            (4410, 1570, 55, 42, "frame"),
            (4534, 1570, 51, 29, "crystal"),
        ]:
            band("index", "host", key, (0, y, 0), r, w, h, a + 0.024, a + 0.232, axis=Y, steps=11)
    for j in range(4):
        start = len(objects)
        path = [
            (0, 2990, -1200, 6, 17),
            (0, 4110, -1570, 274, 131),
            (0, 4930, -1570, 319, 154),
            (0, 5520, -1420, 190, 141),
            (0, 6250, -1320, 8, 14),
        ]
        cut("guide", "brass", path, F, "host", steps=33)
        inset("lancet", path, F, "host", lo=0.15, hi=0.945, span=0.92, steps=24)
        for y, z, w in [(4290, -1740, 76), (4760, -1760, 113), (5180, -1630, 63)]:
            cut_stone("host", V([0, y, z]), Y, F, w, w * 1.44)
        for o in objects[start:]:
            o.data.transform(Matrix.Rotation((j + 0.519) * pi / 2, 4, "Y"))
    for j in range(12):
        a = j * pi / 6
        band("afterglow", "glow", "halo", (0, 78, 0), 1510, 33, 9, a, a + 0.406, axis=Y, steps=23)
