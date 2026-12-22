"""A vent, three condensers and the last service of the evening."""

from chapel import *
from facade import cut, inset


def flue(x, z, h, tag):
    # Each lip is cut obliquely across the draft. The throat is hollow.
    k = 1 if grey else form.density
    wide = 1 if x else 1.32
    depth = 1.68 if x else 1.12

    def wall(name, key, profile, steps=14, lobes=0):
        cols = 68 * k
        a = np.linspace(-pi, pi, cols, endpoint=False)[None, :]
        t = np.linspace(0, 1, steps * k + 1)
        y, r = curve(profile, t).T
        y = y[:, None]
        r = r[:, None]
        # From a splayed claw to the smaller, flared mouth.
        front = cos(a)
        r = r * (1 + lobes * cos(12 * a) + 0.046 * cos(3 * a) * ramp(y, 0.79, 0.1))
        roll = ramp(y, 0.001, 0.53)
        dz = -r * front * depth
        py = y * h + roll * dz * 0.29
        px = x + wide * r * sin(a)
        pz = z + dz + (y - 1) * (930 if x else 600)
        return grid(name, B, key, np.stack([px, py, pz], -1), 68, steps)

    wall("tank", "steel", [(0, 1250), (0.1, 1350), (0.5, 1120), (0.93, 915), (0.95, 680)], 25)
    wall("shoe lip", "basalt", [(0, 1409), (0.021, 1452), (0.069, 1463), (0.11, 1380)])
    wall(
        "apron",
        "brass",
        [(0.067, 1340), (0.082, 1476), (0.135, 1471), (0.336, 1310), (0.382, 1211), (0.386, 1110)],
        22,
    )
    wall("sleeve", "side", [(0.384, 1130), (0.415, 1274), (0.553, 1186), (0.628, 1110), (0.637, 1031)], 18)
    wall(
        "neck", "brass", [(0.626, 998), (0.641, 1151), (0.691, 1139), (0.855, 936), (0.91, 1067), (0.92, 1012)], 22
    )
    wall(
        "bowl",
        "frame",
        [(0.911, 970), (0.921, 1097), (0.974, 1088), (1, 935), (0.987, 790), (0.969, 706), (0.899, 634)],
        28,
    )
    wall("burner", "lens", [(0.932, 666), (0.953, 616), (0.971, 350), (0.975, 5)], 16)
    if not grey:
        fastening(x, z, h)
        for y, r in [
            (0.095, 1471),
            (0.373, 1253),
            (0.397, 1257),
            (0.628, 1120),
            (0.644, 1144),
            (0.834, 962),
            (0.937, 1098),
        ]:
            wall("raised fillet", "frame", [(y - 0.009, r - 27), (y, r + 36), (y + 0.01, r - 18)], 8)
        wall("reeds", "flute", [(0.843, 940), (0.87, 966), (0.902, 1057)], 11, 0.018)
        for y, r in [(0.953, 565), (0.972, 383)]:
            wall("pilot", "halo", [(y - 0.003, r + 40), (y + 0.009, r), (y + 0.006, r - 37)], 9)
    for layer in range(2):
        b = bone("smoke" + str(layer) + tag, B, (x, h, z))
        for j in range(2 if grey else 5):
            points = []
            for t in np.linspace(0, 1, 13):
                a = j * 2.4 + layer * 1.31 + t * (3.2 if layer else -2.92) + 0.39 * sin(10 * t + j)
                r = 65 + layer * 117 + 42 * sin(pi * t)
                w = (173 + 122 * cos(j * 5)) * (1 - t) ** 0.78 * (1 + 0.49 * sin(15 * t + j)) + 0.9
                points.append(
                    (
                        x + r * sin(a) + 343 * t * t + 96 * sin(7 * t),
                        h - 199 + t * (2240 - 103 * j - layer * 231),
                        z + r * cos(a) + 251 * t + 186 * sin(6 * t + layer),
                        w,
                        w * 0.61,
                    )
                )
            sweep("wisp", b, ["aether", "lens", "lens", "halo", "aether"][j], points, axis=Y, res=(12, 38))


def vessel():
    # The long axis of the egg inclines towards the high chimney.
    lens(
        "retort",
        B,
        "aether",
        (0, 3300, -1150),
        (2220, 4060, 2240),
        axis=unit(Y * 0.549 - F),
        front=Y,
        res=(100, 68),
    )
    block("tray plinth", "basalt", (0, 360, -345), (5920, 720, 10950), bevel=172, power=3.1)
    block("sole", "frame", (0, 742, -380), (6120, 245, 11016), bevel=81, power=3.1)
    barrel = [
        (0, 2740, -1210, 3060, 2390),
        (0, 2970, -100, 3210, 2590),
        (0, 3190, 1710, 3130, 2800),
        (0, 3380, 3420, 2550, 3060),
        (0, 3390, 4230, 2120, 2680),
    ]
    sweep("still house", B, "flute", barrel, Y, axis=-F, res=(84, 35))
    for i, (lo, hi, key) in enumerate(
        [
            (0.063, 0.23, "brass"),
            (0.238, 0.401, "side"),
            (0.413, 0.492, "brass"),
            (0.505, 0.679, "side"),
            (0.689, 0.86, "brass"),
        ]
    ):
        axis = curve(barrel, np.linspace(lo, hi, 7))
        axis[:, 3:] += V([36, 151, 198, 200, 188, 142, 27])[:, None]
        sweep("cowl", B, key, axis.tolist(), Y, axis=-F, res=(80, 16))
    for s, _ in sides:
        form.side = s
        # Paired spurs wrap the long dome.
        cheek = [
            (720, 1155, -4940, 88, 92),
            (1820, 1700, -4130, 723, 435),
            (2470, 2610, -2740, 895, 540),
            (2420, 3650, -1380, 847, 588),
            (2020, 4880, -600, 739, 541),
            (1680, 5950, -80, 556, 477),
            (1560, 6740, 356, 24, 24),
        ]
        cut("jaw", "brass", cheek, F, steps=46)
        cut("welt", "frame", cheek, F, steps=46, dx=-0.64, dz=0.897, span=0.086, depth=0.193)
        inset("jaw enamel", cheek, F, lo=0.012, hi=0.594, span=0.953, steps=30)
        inset("brow", cheek, F, lo=0.625, hi=0.95, span=0.728, steps=26, key="flute")
        duct = [
            (2120, 1370, 2830, 1080, 1310),
            (3420, 1530, 2790, 1100, 1320),
            (4300, 1860, 1500, 934, 1085),
            (4310, 2140, -250, 781, 891),
        ]
        sweep("supply", B, "steel", duct, Y, res=(48, 32))
        if not grey:
            for i in range(9):
                t = 0.11 + 0.085 * i
                keys = curve(duct, np.linspace(t, t + 0.068, 5))
                keys[:, 3:] += V([0, 87, 99, 82, 0])[:, None]
                sweep("coupling", B, "frame" if i % 3 == 1 else "brass", keys.tolist(), Y, res=(48, 9))
            cut(
                "tooth",
                "frame",
                cheek,
                F,
                steps=27,
                lo=0.624,
                hi=0.957,
                dz=1.12,
                span=0.054,
                depth=0.054,
                ogive=True,
            )
            cut(
                "comb",
                "flute",
                cheek,
                F,
                steps=18,
                lo=0.436,
                hi=0.591,
                dx=0.685,
                dz=1.022,
                span=0.115,
                depth=0.127,
            )
            for i in range(4):
                t = 0.453 + i * 0.035
                cut(
                    "grate",
                    "steel",
                    cheek,
                    F,
                    steps=9,
                    lo=t,
                    hi=t + 0.017,
                    dx=0.674,
                    dz=1.143,
                    span=0.089,
                    depth=0.061,
                )
            cut(
                "crest",
                "frame",
                cheek,
                F,
                steps=28,
                lo=0.052,
                hi=0.567,
                dx=-0.18,
                dz=1.132,
                span=0.059,
                depth=0.046,
                ogive=True,
            )
            lens("socket jewel", B, "frame", (1850, 5500, -837), (256, 334, 146), res=(44, 33))
            cut_stone(B, V([1850, 5500, -936]), Y, F, 204, 274)
            ledge = [
                (x, y, -z, 229, 132)
                for x, y, z in [(325, 459, 5780), (1460, 460, 5560), (2730, 452, 4270), (2920, 453, 2190)]
            ]
            cut("foot ledge", "brass", ledge, Y, steps=27)
            inset("step", ledge, Y, span=0.77, steps=19)
            for j in range(6):
                a = (j + 0.5) * 0.124
                x = sin(a) * 1840
                z = -5825 + 307 * (x / 1400) ** 2
                block("pilot slit", "flute", (x, 334, z), (132, 295, 169), bevel=41)
                block("pilot light", "lens", (x, 357, z - 72), (55, 228, 66), bevel=23)
        form.side = 1


def make():
    vessel()
    for s, tag in sides:
        flue(4357 * s, -790, 5770, tag)
    flue(0, 4760, 9959, ".high")
    service()
    # Dress the bottom of the windings flush with the vent.
    for o in objects:
        if o.bound_box[0][1] < 0:
            data = o.data.vertices
            coords = np.empty(len(data) * 3, "f")
            data.foreach_get("co", coords)
            coords[1::3] = np.maximum(0, coords[1::3])
            data.foreach_set("co", coords)
            o.data.update()


def service():
    bone("salver", B, (0, 970, -5260))
    block("counter", "brass", (0, 912, -5390), (2120, 266, 1027), bevel=101)
    block("salver", "frame", (0, 1088, -5260), (1900, 51, 517), "salver", 19)
    # The tap draws from the crystal. The salver slides out under the spout.
    cut(
        "font",
        "flute",
        [
            (0, 837, -4860, 709, 260),
            (0, 1510, -4730, 587, 343),
            (0, 2109, -4610, 432, 348),
            (0, 2580, -4460, 142, 193),
            (0, 2642, -4310, 6, 23),
        ],
        F,
        steps=25,
    )
    lens("rose", B, "frame", (0, 1882, -4985), (282, 292, 112), res=(44, 27))
    line(
        "tap",
        B,
        "brass",
        [(0, 1882, -5030, 127, 127), (0, 1882, -5211, 72, 72), (0, 1850, -5260, 81, 81), (0, 1750, -5260, 52, 52)],
        72,
        X,
        res=(36, 25),
    )
    # Quarter-turn valve with a jewelled thumb rest.
    bone("valve", B, (0, 1920, -5190))
    line("cock", B, "flute", [(0, 1910, -5190), (0, 2033, -5190)], 32, res=(32, 12))
    line(
        "key",
        "valve",
        "frame",
        [
            (-59, 2033, -5190, 28, 22),
            (31, 2033, -5190, 43, 33),
            (177, 2064, -5190, 17, 21),
            (212, 2082, -5190, 34, 34),
        ],
        23,
        Y,
        axis=X,
        res=(32, 23),
    )
    lens("drop", "valve", "crystal", (214, 2082, -5190), (28, 31, 37), res=(24, 18))
    for j in range(4):
        b = bone("pour" + str(j), B, (0, 1741, -5260))
        y = 1751 - 73 * j
        line(
            "thread",
            b,
            "halo",
            [(0, y, -5260, 18 - 2 * j, 18 - 2 * j), (0, y - 82, -5260, 16 - 2 * j, 16 - 2 * j)],
            11,
            res=(20, 9),
        )
    if grey:
        return
    for j in range(12):
        a = j * pi / 6
        band("marks", B, "flute", (0, 1882, -5058), 204, 9, 13, a + 0.03, a + 0.445, steps=13)
        band("dial", B, "frame", (0, 1882, -5066), 206, 6, 11, a + 0.041, a + 0.432, steps=13)
    band("rim", B, "frame", (0, 1895, -5080), 151, 13, 13, steps=52)
    band("mouth", B, "frame", (0, 1747, -5260), 58, 9, 12, axis=Y, steps=38)
    for i in range(-2, 3):
        x = i * 328
        h = 1114
        z = -5260
        for key, profile in [
            ("frame", [(0, 75), (7, 91), (17, 79), (26, 31), (44, 15), (88, 11), (113, 20), (118, 27)]),
            (
                "crystal",
                [
                    (105, 15),
                    (128, 49),
                    (162, 89),
                    (225, 108),
                    (302, 104),
                    (348, 90),
                    (348, 84),
                    (302, 98),
                    (225, 102),
                    (162, 83),
                    (128, 40),
                ],
            ),
            ("aether", [(132, 39), (162, 79), (225, 102), (281, 99), (335, 89), (341, 64), (348, 2)]),
            ("lens", [(345, 76), (360, 70), (366, 54), (367, 3)]),
            ("frame", [(332, 94), (340, 97), (350, 93), (350, 85)]),
        ]:
            sweep(
                "glass",
                "salver",
                key,
                [(x, h + y, z, r, r) for y, r in profile],
                axis=Y,
                res=(38, len(profile) * 3),
            )
        band("line", "salver", "frame", (x, h + 185, z), 100, 3, 4, axis=Y, steps=41)
        for j in range(3):
            path = [
                (x + 4 * j, h + 286, z, 23, 19),
                (x + 38 * cos(j), h + 342, z - 18, 16, 13),
                (x + 42 * sin(j), h + 388 + j * 19, z + 12, 7, 6),
                (x + 55 * cos(j), h + 427 + j * 17 + (i + 2) * 11, z + 37, 1, 1),
            ]
            sweep("toast", "salver", "lens", path, axis=Y, res=(12, 17))


def fastening(x, z, h):
    # Basal callipers close around the chamber with their own lit seams.
    for i in range(8):
        a = i * pi / 4
        radial = sin(a) * X + cos(a) * F
        path = []
        for t, r, w, d in [
            (0.025, 1377, 291, 91),
            (0.079, 1500, 350, 118),
            (0.184, 1457, 272, 83),
            (0.279, 1373, 189, 71),
            (0.332, 1343, 22, 27),
        ]:
            rr = r * (1 + 0.046 * cos(3 * a))
            dz = -rr * cos(a) * (1.68 if x else 1.12)
            y = h * t + dz * 0.29 * ramp(t, 0.001, 0.53)
            path.append((x + rr * sin(a) * (1 if x else 1.32), y, z + dz + (t - 1) * (930 if x else 600), w, d))
        cut("calliper", "frame", path, radial, steps=16)
        inset("chase", path, radial, lo=0.051, hi=0.818, span=0.685, key="flute", steps=13)
        cut("slit", "lens", path, radial, steps=12, lo=0.19, hi=0.661, span=0.061, depth=0.081, dz=1.12)
