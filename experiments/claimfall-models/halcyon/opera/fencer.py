"""The Second Bow. The lead hand and foot are on +X. Front is -Z."""

from motifs import *

pairs = [(1, ".r"), (-1, ".l")]


def face():
    b = "head"
    lens("lining", b, "stocking", (0, 2043, 2), (118, 149, 132), res=(44, 26))

    def model(p, t, a):
        f = bell(a / 0.99)
        x = abs(p[..., 0])
        y = p[..., 1]
        p[..., 2] += f * (
            17 * bell((x - 49) / 34) * bell((y - 2058) / 21)
            - 26 * bell(x / 16) * bell((y - 2031) / 51)
            - 13 * bell((x - 59) / 31) * bell((y - 2023) / 25)
            - 17 * bell((y - 2081 - 0.16 * x) / 16)
        )

    mask = sweep(
        "mask",
        b,
        "bisque",
        [
            (0, 1892, -98, 8, 10),
            (0, 1917, -88, 51, 54),
            (0, 1968, -62, 83, 75),
            (0, 2020, -42, 109, 102),
            (0, 2070, -31, 117, 103),
            (0, 2130, -24, 109, 97),
            (0, 2185, -21, 62, 54),
            (0, 2200, -17, 5, 5),
        ],
        axis=Y,
        detail=model,
        res=(108, 76),
    )
    for s, _ in pairs:
        for key, r, z in [("cast", 16, 0), ("stocking", 13, 5), ("flame", 2.42, 14)]:
            chase(
                mask,
                key,
                [
                    (0.461, 0.124 * s, 0.13),
                    (0.511, 0.32 * s, r * 0.774),
                    (0.53, 0.547 * s, r),
                    (0.562, 0.78 * s, r * 0.55),
                    (0.616, 1.197 * s, 0.04),
                ],
                offset=z,
                res=(24, 44),
            )
        chase(
            mask,
            "reed",
            [(0.55, 0.06 * s, 0.12), (0.597, 0.29 * s, 4), (0.614, 0.627 * s, 2.5), (0.669, 1.34 * s, 0.15)],
            offset=1,
        )
        chase(
            mask,
            "wire",
            [(0.036, 0.28 * s, 0.51), (0.265, s * 0.96, 1.8), (0.53, 1.158 * s, 2.4), (0.821, 1.104 * s, 0.31)],
            offset=0.6,
        )
        band("ear", b, "cast", (s * 111, 2030, 3), 45, 7, 7, axis=unit(X * s + 0.02 * F), steps=43)
        stud(b, "shell", (s * 120, 2024, 3), 19, 32, 18)
    for path in [
        [
            (0.92, 0.63),
            (0.783, 0.69),
            (0.699, 0.438),
            (0.606, 0.472),
            (0.522, 0.538),
            (0.421, 0.441),
            (0.37, 0.599),
            (0.231, 0.51),
            (0.031, 0.73),
        ],
        [(0.421, 0.441), (0.387, 0.212), (0.323, 0.147), (0.256, -0.222)],
        [(0.7, 0.433), (0.721, 0.137), (0.691, 0.051), (0.738, -0.315)],
    ]:
        chase(
            mask,
            "wire",
            [(t, a, 1.655 if i else 0.43) for i, (t, a) in enumerate(path)],
            offset=1.21,
            res=(14, 66),
        )
        for j in range(3):
            a = 0.48 + j * 0.117
            chase(
                mask,
                "reed",
                [
                    (0.47 + j * 0.008, s * a, 0.16),
                    (0.448, s * (a + 0.036), 1.54),
                    (0.398 + j * 0.022, s * (a - 0.067), 0.12),
                ],
                offset=0.29,
                res=(16, 24),
            )
    return mask


def fan():
    b = "bodice"

    def point(t, a):
        r = 126 + t * (478 + 37 * cos(a * 2))
        return V([r * sin(a), 1757 + r * cos(a), 158 + 144 * t - 51 * sin(a) ** 2])

    for j in range(-6, 7):
        a = j * 0.197
        pts = []
        for t, w in [(0, 11), (0.39, 34), (0.75, 49), (0.922, 58), (0.977, 39), (1, 3)]:
            pts.append((*point(t, a), w, 8 + 9 * t))
        o = sweep("fan rib", b, "satin", pts, F, bow=0.21, lip=4, res=(32, 26))
        if abs(j) > 2:

            def scallop(xyz, t, u):
                xyz[..., 2] -= 21 * sin(t * pi)

            sweep(
                "feather",
                b,
                "inlay",
                [
                    (*point(t, a), w, 5)
                    for t, w in [(0.322, 5), (0.59, 32), (0.823, 43), (0.958, 15), (0.991, 0.4)]
                ],
                F,
                bow=0.08,
                detail=scallop,
                res=(24, 23),
            )
        # The reverse shows the peacock eye and split spine of each rib.
        eye = point(0.783, a) - F * 23
        stem = V([sin(a), cos(a), 0.30])
        across = V([cos(a), -sin(a), 0])
        if j:
            sweep(
                "lining",
                b,
                "inlay",
                [(*(eye + stem * v), w, 6) for v, w in [(-227, 0.3), (-132, 13), (-26, 37), (14, 31), (61, 0.7)]],
                -F,
                res=(20, 20),
            )
        for side in [-1, 1]:
            rod(
                b,
                "reed",
                [
                    eye - stem * 125,
                    eye - stem * 28 + across * side * 34,
                    eye + stem * 13 + across * side * 25,
                    eye + stem * 67,
                ],
                3,
                m=19,
                front=F,
            )
        stud(b, "cast", eye - F * 6, 19, 25, 8)
        stud(b, "shell", eye - F * 14, 9, 12, 5)
        hem(o, "cast", 1.397, w=4)
        hem(o, "wire", -0.05, w=1.55)
        p = point(0.812, a) + F * 25
        axis = V([sin(a), cos(a), 0.19])
        side = V([cos(a), -sin(a), 0])
        for s in [-1, 1]:
            rod(
                b,
                "cast",
                [p - side * 8 * s, p + axis * 64 + side * s * 36, p + axis * 124 + side * s * 23, p + axis * 161],
                5,
                m=24,
                front=F,
            )
        stud(b, "shell", p + axis * 74, 12, 23, 13)
        stud(b, "wire", p + axis * 159, 6)
        if j % 2 == 0:
            for u in [-1, 1]:
                curl(b, "reed", p + axis * 80 + side * 21 * u, side * u * 17, axis * 33, 4)
        rod(b, "cast", [point(t, a) - F * 19 for t in [0.16, 0.55, 0.78, 1]], 4, m=23)
    for t in [0.173, 0.54]:
        rod(b, "reed", [point(t, a) + F * 20 for a in np.linspace(-1.24, 1.24, 31)], 6, m=54, front=F)


def torso():
    b = "bodice"
    sweep(
        "neck", b, "stocking", [(0, 1690, 14, 105, 100), (0, 1830, 8, 75, 71), (0, 1970, 5, 67, 68)], res=(44, 18)
    )
    for y, w, k in [(1840, 91, "cast"), (1858, 93, "reed"), (1873, 88, "bisque"), (1894, 83, "wire")]:
        band("ruff", b, k, (0, y, 0), w, 7, 10, axis=Y, steps=52)
    # The waist of the soundboard cuts sharply back inside its two bouts.
    o = sweep(
        "belly",
        b,
        "satin",
        [
            (0, 1230, 0, 83, 68),
            (0, 1300, 0, 153, 106),
            (0, 1390, -9, 157, 113),
            (0, 1480, 0, 117, 90),
            (0, 1540, -9, 128, 119),
            (0, 1640, -16, 208, 151),
            (0, 1728, 0, 211, 133),
            (0, 1790, 4, 121, 101),
            (0, 1807, 8, 69, 78),
        ],
        lip=9,
        res=(76, 66),
    )
    for s, _ in pairs:
        hem(o, "cast", s * 1.31, 0.08, 0.96, 11, 3)
        hem(o, "wire", s * 1.148, 0.071, 0.948, 3.16, 1)
        hem(o, "cord", s * 2.06, 0.03, 0.972, 9, 2)
        # Scroll sound holes have an undercut bead and a dark throat.
        hole = [
            (0.684, 0.54),
            (0.702, 0.697),
            (0.663, 0.703),
            (0.627, 0.579),
            (0.55, 0.542),
            (0.411, 0.766),
            (0.36, 0.71),
            (0.333, 0.538),
            (0.356, 0.459),
            (0.378, 0.538),
        ]
        for key, w, off in [("reed", 11, 1), ("stocking", 9, 5)]:
            chase(
                o,
                key,
                [(t, a * s, w if j not in [0, 9] else 0.13) for j, (t, a) in enumerate(hole)],
                offset=off,
                res=(16, 54),
            )
        for t, a in [(0.687, 0.529), (0.373, 0.534)]:
            p = trace(o, t, s * a, 4)
            stud(b, "wire", p, 13, 13, 7)
            stud(b, "stocking", p + F * 5, 9, 9, 5)
        for i in range(2):
            x = s * (7 + 14 * i)
            rod(
                b,
                "wire",
                [(x, 1281, -116), (x, 1391, -147), (x, 1536, -178), (x, 1650, -186), (x, 1730, -167)],
                1.68,
                m=31,
            )
        leaf(b, "cast", V([0, 1730, -146]), V([132 * s, 1759, -86]), Y, 22, 9)
        for j in range(3):
            t = j * 0.03
            chase(
                o,
                "reed",
                [
                    (0.59, s * (0.86 + t), 0.25),
                    (0.689, s * (0.78 + 2 * t), 3.45),
                    (0.769, s * (0.611 + 3 * t), 2),
                    (0.803, s * (0.281 + 4 * t), 0.21),
                ],
                offset=1,
            )
        # A pierced bridge with scroll feet and a pear-shaped heart cutout.
        rod(
            b,
            "cast",
            [
                (52 * s, 1501, -131, 8),
                (37 * s, 1514, -158, 8),
                (47 * s, 1544, -170, 6),
                (52 * s, 1563, -174, 3),
                (23 * s, 1557, -174, 4),
                (0, 1560, -174, 4),
            ],
            8,
            front=F,
        )
        rod(b, "reed", [(0, 1516, -166), (19 * s, 1538, -171), (13 * s, 1545, -171), (0, 1538, -171)], 3, front=F)
        curl(b, "reed", V([s * 31, 1524, -172]), X * s * 11, Y * 17, 3.5)
        stud(b, "wire", (s * 46, 1502, -135), 15, 5, 27)
        for j in range(3):
            stud(b, "shell", (s * (9 + 7 * j), 1559, -178), 2.28)
    rod(b, "cast", [(0, 1284, -110, 12, 13), (0, 1332, -142, 25, 12), (0, 1413, -147, 38, 14)], 19)
    for x in [-21, -7, 7, 21]:
        stud(b, "wire", (x, 1390, -158), 5, 7, 4)
    flower(b, V([0, 1724, -150]), "shell", 33)
    lens("hips", "hips", "stocking", (0, 1240, 4), (167, 137, 128), res=(48, 32))
    return o


def mantle():
    # Cut a bias hem, gather tightly under the left bight, release into long folds.
    def fold(p, t, a):
        f = sin(a)
        p[..., 2] += (
            (29 + 51 * t) * sin(14 * f + 2 * t + 0.61 * sin(4 * t + f * 4)) + 11 * sin(32 * f + 0.5 * t)
        ) * (0.36 + t * 0.64)
        p[..., 1] += (f * 132 + 39 * cos(f * 16)) * t * t + 39 * f * (1 - t)

    o = sweep(
        "opera half",
        "cape",
        "pile",
        [
            (-180, 1787, 99, 112, 35),
            (-269, 1610, 385, 207, 49),
            (-319, 1320, 588, 253, 33),
            (-419, 908, 682, 328, 29),
            (-563, 522, 778, 421, 19),
        ],
        axis=Y,
        front=F,
        detail=fold,
        res=(192, 62),
    )
    # The sweep runs downwards with a fixed up-axis section.
    o["inverted"] = True
    o.data.flip_normals()
    for t, w, key in [(0.989, 6, "reed"), (0.96, 3, "wire"), (0.922, 2, "wire")]:
        rim(o, key, t, w, n=160)
    for a in [1.51, -1.51]:
        hem(o, "wire", a, w=4)
    for a in np.linspace(-1.43, 1.43, 11):
        p = trace(o, 0.994, a)
        rod("cape", "wire", [p, p - Y * 37], 2)
        stud("cape", "cast", p - Y * 41, 11, 16)
        rod("cape", "cord", [(*(p - Y * 48), 8), (*(p - Y * 72), 13), (*(p - Y * 114), 6)], 8)
    return o


def leg(s, tag):
    a = "upper" + tag
    b = "boot" + tag
    c = "slipper" + tag
    dz = -245 * s
    h = V([s * 105, 1233, 0])
    k = V([s * 191, 674, dz * 0.69 - 91])
    foot = V([s * 236, 115, dz])
    for key, parent, p in [(a, "hips", h), (b, a, k), (c, "base", foot)]:
        bone(key, parent, p)

    def at(t):
        return (1 - t) * h + t * k

    u = sweep(
        "hose",
        a,
        "stocking",
        [(*at(t), w, w * 1.1) for t, w in [(0, 85), (0.182, 109), (0.407, 96), (0.747, 68), (1, 59)]],
        res=(48, 36),
    )
    for i in range(3):
        hem(u, "cord", s * (0.77 + i * 0.112), 0.08, 0.984, 3)
    for t in [0.218, 0.243, 0.596]:
        rim(u, "reed", t, 4.2)
    q = sweep(
        "cuirass",
        a,
        "bisque",
        [
            (*(at(t) + F * z), w, d)
            for t, z, w, d in [
                (0, 67, 21, 19),
                (0.183, 88, 81, 51),
                (0.349, 98, 74, 37),
                (0.576, 87, 41, 18),
                (0.73, 78, 3, 5),
            ]
        ],
        bow=0.49,
        lip=4,
        res=(44, 28),
    )
    hem(q, "wire", 0.67 * s, 0.03, 0.947, 2)
    lens("knee", b, "cast", k, (74, 84, 74))
    leaf(b, "bisque", k + F * 61 - Y * 84, k + F * 75 + Y * 85, X, 59, 24)
    boot = sweep(
        "buskin",
        b,
        "satin",
        [
            (*(k * (1 - t) + foot * t), w, d)
            for t, w, d in [(0, 54, 63), (0.229, 71, 91), (0.478, 63, 76), (0.769, 43, 46), (1, 39, 46)]
        ],
        lip=5,
        res=(48, 37),
    )
    for j in [-1, 1]:
        hem(boot, "cast", j * 1.01, 0.08, 0.966, 7)
    for t in [0.089, 0.142, 0.884, 0.945]:
        rim(boot, "reed", t, 4)
    shoe = sweep(
        "silk toe",
        c,
        "cast",
        [
            (*(foot + V([0, y, z])), w, d)
            for y, z, w, d in [
                (4, 61, 26, 19),
                (-19, 23, 50, 62),
                (-41, -31, 55, 63),
                (-71, -107, 62, 41),
                (-86, -151, 44, 29),
                (-71, -212, 3, 6),
            ]
        ],
        Y,
        axis=F,
        lip=4,
        res=(48, 36),
    )
    leaf(c, "bisque", foot + Y * 44, foot + F * 192 - Y * 54, X, 49, 20)
    heel = foot + V([0, -115, 28])
    coil(
        c, heel, Y, 36, [(0, 1.04), (5, 1.07), (9, 0.99), (17, 0.907), (34, 0.61), (58, 0.977), (77, 1.06)], "cast"
    )
    for y, w in [(6, 39), (21, 31), (52, 33)]:
        band("welt", c, "wire", heel + Y * y, w, 2, 2, axis=Y, steps=31)
    lens("sole", c, "cord", foot + V([0, -104, -114]), (62, 11, 61))
    for i in [-1, 1]:
        rod(
            c,
            "reed",
            [heel + [i * 29, 11, 18], heel + [i * 17, 41, 25], heel + [i * 35, 88, 41], heel + [i * 21, 133, 5]],
            3.75,
        )
    flower(c, heel + V([0, 82, 40]), "shell", 22)
    # Plane the two bearing surfaces in the same finish pass.
    for obj in objects:
        if obj["bone"] != c:
            continue
        data = obj.data.vertices
        coords = np.empty(3 * len(data), "f")
        data.foreach_get("co", coords)
        coords[1::3] = np.maximum(0, coords[1::3])
        data.foreach_set("co", coords)
        obj.data.update()
    return shoe


def arm(s, tag):
    b = "sleeve" + tag
    f = "wrist" + tag
    g = "hand" + tag
    sword = "steel" + tag
    lead = s > 0
    p = V([222 * s, 1713, 0])
    e = V([399, 1425, -14]) if lead else V([-408, 1468, 119])
    q = V([488, 1244, -309]) if lead else V([-289, 1331, 381])
    v = unit(V([0.573, -0.249, -0.819]) if lead else V([-0.949, 0.401, -0.236]))
    across = unit(np.cross(v, Y))
    for name, parent, point in [(b, "bodice", p), (f, b, e), (g, f, q), (sword, g, q)]:
        bone(name, parent, point)
    lens("round", b, "inlay", p, (116, 111, 118))
    for j in range(-2, 3):
        a = j * 0.48
        rib = X * s * cos(a) + F * sin(a)
        rod(b, "reed", [p + Y * 111, p + rib * 77 + Y * 85, p + rib * 116 + Y * 21], 4.1)
        stud(b, "wire", p + rib * 81 + Y * 82, 7)
    sleeve = sweep(
        "puff",
        b,
        "inlay",
        [
            (*(p + t * (e - p)), w, w * 0.94)
            for t, w in [(-0.09, 65), (0.11, 118), (0.34, 113), (0.64, 69), (1, 54)]
        ],
        res=(52, 28),
    )
    for a in np.linspace(-pi, pi, 9)[:-1]:
        chase(
            sleeve,
            "satin",
            [(0.029, a, 16), (0.321, a + 0.153, 9), (0.711, a + 0.47, 4), (0.95, a + 0.39, 0.9)],
            res=(12, 26),
        )
    for t in [0.071, 0.703, 0.792, 0.889]:
        rim(sleeve, "cast", t, 6)
    lens("elbow", f, "oxide", e, (59, 63, 61))
    br = sweep(
        "glove",
        f,
        "bisque",
        [(*(e + t * (q - e)), w, w * 0.9) for t, w in [(0, 54), (0.24, 77), (0.53, 61), (0.84, 43), (1, 36)]],
        res=(52, 31),
    )
    for a in [1.15, -1.15]:
        hem(br, "cast", a, 0.062, 0.952, 6)
    for t in [0.11, 0.74, 0.81, 0.853]:
        rim(br, "reed", t, 3.3)
    lens("palm", g, "cord", q, (57, 63, 63))
    for j in range(4):
        centre = q + v * (31 - j * 21)
        rod(
            g,
            "stocking",
            [
                (*(centre + across * 45 - Y * 18), 15),
                (*(centre + across * 38 + Y * 37), 14),
                (*(centre + Y * 55), 11),
                (*(centre - across * 36 + Y * 34), 9),
            ],
            12,
        )
        stud(g, "reed", centre + Y * 51, 8)
    rod(g, "cord", [q - across * 32, q + v * 51 - across * 21, q + v * 52 + Y * 36], 18)
    coil(
        sword,
        q,
        v,
        23,
        [(-151, 0.22), (-134, 1.41), (-113, 1.08), (-77, 0.84), (79, 0.898), (89, 1.59), (131, 0.89)],
        "cast",
        Y,
    )
    guard = q + v * 91
    band("bowl", sword, "cast", guard, 87, 9, 11, axis=v, steps=51)
    for j in range(8):
        a = pi * j / 4
        right = unit(np.cross(X, v))
        r = cos(a) * unit(np.cross(v, right)) + sin(a) * right
        rod(sword, "reed", [guard + r * 91, guard + r * 66 + v * 47, guard + r * 23 + v * 71], 6)
    # Shell guard and double quillon.
    for sign in [-1, 1]:
        r = unit(np.cross(v, across)) * sign
        path = [guard + v * 32, guard + r * 93, guard + r * 116 - v * 63, guard + r * 91 - v * 137, q - v * 107]
        rod(sword, "cast", path, 8, m=31)
        leaf(sword, "bisque", guard + v * 22 + r * 48, guard - v * 67 + r * 112, across, 38, 11)
        stud(sword, "wire", guard + r * 114 - v * 66, 11)
    for dist in [-120, -100, 62, 91, 145]:
        band("bezel", sword, "wire", q + v * dist, 27, 4, 4, axis=v, steps=26)
    length = 1310 if lead else 608
    for key, w, d in [("ember", 43, 9), ("flame", 34, 20)]:
        sweep(
            "foil",
            sword,
            key,
            [
                (*(guard + v * t), w * r, d * r)
                for t, r in [(27, 0.38), (99, 1), (length * 0.54, 0.74), (length * 0.934, 0.34), (length, 0.028)]
            ],
            across,
            axis=v,
            res=(32, 34),
        )


def make(edition):
    for key, parent, p in [
        ("base", None, (0, 0, 0)),
        ("hips", "base", (0, 1233, 0)),
        ("bodice", "hips", (0, 1370, 0)),
        ("head", "bodice", (0, 1890, -18)),
        ("cape", "bodice", (-211, 1771, 102)),
        ("train1", "cape", (-300, 1420, 226)),
        ("train2", "train1", (-377, 1050, 344)),
        ("train3", "train2", (-495, 682, 437)),
    ]:
        bone(key, parent, p)
    mask = face()
    fan()
    sound = torso()
    cape = mantle()
    for s, tag in pairs:
        leg(s, tag)
        arm(s, tag)
    if edition >= 3:
        lace(mask, sound, cape)
    if edition >= 4:
        curtain(mask, sound, cape)


def lace(mask, o, cape):
    for s, tag in pairs:
        # Wet rim along the lower eyelid, diamond end to each repaired seam.
        chase(
            mask,
            "reed",
            [
                (0.438, 0.162 * s, 0.05),
                (0.478, 0.31 * s, 1.43),
                (0.501, 0.52 * s, 1.25),
                (0.537, 0.824 * s, 0.071),
            ],
            offset=1.9,
            res=(12, 34),
        )
        for a, t in [(0.46, 0.466), (0.594, 0.489), (0.72, 0.513)]:
            p = trace(mask, t, s * a, 2)
            stud("head", "wire", p, 2.33, 3.6, 2.08)
        # Sleeve caps: five curved openings between ribs, above layered scales.
        b = "sleeve" + tag
        centre = V([s * 222, 1713, 0])
        for i in range(5):
            a = i * 0.551 - 0.762
            axis = s * X * cos(a) + F * sin(a)
            span = s * X * sin(a) - F * cos(a)

            def at(u, r=128):
                return centre + axis * r * sin(u) + Y * r * cos(u)

            for j in [-1, 1]:
                rod(
                    b,
                    "cast",
                    [
                        (*(at(t) + span * j * w), d)
                        for t, w, d in [(0.013, 0, 2), (0.36, 14, 5), (0.897, 22, 5), (1.32, 19, 4), (1.62, 0, 2)]
                    ],
                    4,
                    m=22,
                )
            leaf(b, "bisque", at(0.93, 124), at(1.65), span, 17, 5)
            stud(b, "shell", at(0.812), 7, 10, 8)
        # Carved calf seams and a laced glove.
        for obj in objects.copy():
            if obj["bone"] == "boot" + tag and obj.name.startswith("buskin"):
                for v in (-1, 1):
                    chase(
                        obj,
                        "reed",
                        [(0.196, v * 0.68, 1), (0.343, v * 0.46, 6), (0.44, v * 0.24, 3), (0.564, v * 0.12, 0.3)],
                        res=(12, 28),
                    )
                    chase(obj, "cord", [(0.128, v * 2.22, 1), (0.323, v * 2.61, 4.8), (0.848, v * 3.039, 0.8)])
                for i in range(5):
                    t = 0.33 + i * 0.065
                    stud("boot" + tag, "reed", trace(obj, t, pi, 2), 5, 6, 4)
            if obj["bone"] == "wrist" + tag and obj.name.startswith("glove"):
                for v in (-1, 1):
                    chase(
                        obj,
                        "cast",
                        [
                            (0.11, v * 0.639, 0.11),
                            (0.292, v * 0.212, 6),
                            (0.397, v * 0.105, 4),
                            (0.714, v * 0.536, 0.41),
                        ],
                    )
                    for i in range(3):
                        t = 0.47 + i * 0.066
                        stud("wrist" + tag, "wire", trace(obj, t, v * 0.2, 2), 4)
        # A turned counter, an engraved crescent, two smaller bolts.
        cuff = V([236 * s, 74, -245 * s])
        for d in [-1, 1]:
            end = cuff + X * d * 47
            curl("slipper" + tag, "wire", end - F * 31, X * d * 9, Y * 17, 1.67)
            for j in range(3):
                stud("slipper" + tag, "reed", end + Y * (j * 11 - 18) - F * 27, 3)
        # Smaller scattered mends to the rib.
        chase(
            o,
            "wire",
            [
                (0.23, s * 0.68, 0.2),
                (0.31, s * 0.82, 1.12),
                (0.379, s * 0.851, 1.68),
                (0.41, s * 1.08, 1.92),
                (0.492, s * 1.14, 0.12),
            ],
        )
        chase(
            o,
            "cast",
            [
                (0.08, pi + s * 0.05, 2),
                (0.31, pi + s * 0.65, 5),
                (0.60, pi + s * 0.32, 9),
                (0.834, pi + s * 0.68, 1),
            ],
        )
    # Split basque and the two cords on the back.
    for j in range(12):
        a = j * pi / 6
        right = cos(a) * X - sin(a) * F
        v = sin(a) * X + cos(a) * F
        p = Y * 1363 + v * 114
        q = Y * (1154 + 49 * cos(a * 2)) + v * 202
        leaf("hips", "cast" if j % 2 == 0 else "satin", p, q, right, 53, 26)
        stud("hips", "wire", q + Y * 42, 6)
    for y, r, w, key in [(1280, 158, 22, "cast"), (1307, 154, 6, "reed"), (1325, 153, 4, "wire")]:
        band("girdle", "hips", key, (0, y, 0), r, w, w, axis=Y)
    flower("hips", V([0, 1289, -181]), "shell", 55)
    # Follow the reversed side of the bias-cut hem.
    for j in range(10):
        a = pi - 0.974 + j * 0.216
        chase(
            cape,
            "wire",
            [
                (0.947, a - 0.096, 1.45),
                (0.882, a - 0.067, 3),
                (0.84 - (j % 3) * 0.04, a, 0.93),
                (0.878, a + 0.049, 2.27),
                (0.946, a + 0.089, 1.38),
            ],
            offset=-2,
            res=(10, 31),
        )
    for t in [0.792, 0.819]:
        rim(cape, "reed", t, 2.5, pi / 2, pi * 1.5, n=135)


def curtain(mask, o, cape):
    # Palm-scale detail at the three focal points.
    for s, tag in pairs:
        for i in range(7):
            a = 0.934 + 0.047 * i
            t = 0.616 + 0.026 * sin(i * 0.46)
            stud("head", "wire", trace(mask, t, a * s, 1), 1.74 - i * 0.136)
        # Broken laurel impressed into the lower ridge of the visor.
        for i in range(5):
            t = 0.21 + i * 0.049
            a = 0.771 + 0.06 * sin(i)
            chase(
                mask,
                "reed",
                [(t, a * s, 0.11), (t + 0.017, (a + 0.106) * s, 1.4), (t + 0.062, (a + 0.195) * s, 0.05)],
                offset=0.64,
                res=(8, 14),
            )
        for j in range(3):
            x = (28 + 6 * j) * s
            rod("bodice", "wire", [(x, 1554, -178), (x + s * 5, 1547, -178), (x + s * 3, 1543, -178)], 0.91, m=10)
        for j in range(4):
            stud("bodice", "shell", (s * (36 + 4 * j), 1514 + 10 * j, -165 - 3 * j), 2.35)
        for j in range(6):
            t = 0.207 + j * 0.062
            a = 2.81 - 0.212 * cos(j * 0.72)
            chase(
                o,
                "wire",
                [(t, (a - 0.19) * s, 0.12), (t + 0.031, a * s, 2.47), (t + 0.074, (a + 0.104) * s, 0.124)],
                res=(10, 18),
            )
        heel = V([236 * s, 0, -245 * s + 28])
        for j in range(9):
            a = pi + 0.39 * (j - 4)
            rod(
                "slipper" + tag,
                "wire",
                [
                    heel + V([34 * sin(a), 14, -34 * cos(a)]),
                    heel + V([25 * sin(a + 0.31), 31, -25 * cos(a + 0.31)]),
                    heel + V([29 * sin(a + 0.201), 48, -29 * cos(a + 0.201)]),
                ],
                1.409,
                n=8,
                m=12,
            )
        for j in range(3):
            stud("slipper" + tag, "wire", heel + V([j * 7 - 7, 83, 46]), 1.9, 3, 2)
        # Curled lyre points on the high collar, pierced through to the back.
        for j in range(1, 7):
            a = j * 0.197 * s
            p = V([431 * sin(a), 1757 + 431 * cos(a), 202 - 51 * sin(a) ** 2])
            up = V([sin(a), cos(a), 0.244])
            side = V([cos(a), -sin(a), 0])
            for d in [-1, 1]:
                rod(
                    "bodice",
                    "reed",
                    [p - up * 40, p + side * 27 * d + up * 38, p + side * d * 20 + up * 75, p + up * 119],
                    3.62,
                    m=21,
                )
            stud("bodice", "shell", p + up * 44, 8, 16, 8)
    for j in range(8):
        a = pi + 0.253 * (j - 3.5)
        path = [(0.27, a - 0.062, 0.21), (0.47, a - 0.054, 1.8), (0.617, a + 0.017, 2.22), (0.788, a, 1.46)]
        chase(cape, "wire", path, offset=-2, res=(10, 56))
