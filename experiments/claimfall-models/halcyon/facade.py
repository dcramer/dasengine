"""Folded, chamfered architectural profiles. mm, front towards -Z."""

from chapel import *


def cut(name, key, keys, front=F, b=B, steps=8, lo=0, hi=1, span=1, depth=1, dx=0, dz=0, axis=None, ogive=False):
    # Keep the arrises and both end bevels even on small caps.
    t = np.linspace(0, 1, steps + 1)
    t[1], t[-2] = 0.035, 0.965
    t[0], t[-1] = 0, 1
    q = lo + (hi - lo) * t
    data = curve(keys, q)
    at = data[:, :3]
    tangent = unit(np.gradient(at, axis=0)) if axis is None else np.broadcast_to(axis, at.shape)
    cross = unit(np.cross(front, tangent))
    normal = np.cross(tangent, cross)
    w, d = np.maximum(data[:, 3:5].T, 1)
    at += cross * (w * dx)[:, None] + normal * (d * dz)[:, None]
    w, d = w * span, d * depth
    if ogive:
        w *= 0.39 + 0.61 * np.sin(pi * t) ** 0.65
        at += cross * (0.12 * w * np.sin(2 * pi * t))[:, None]
    chamfer = np.minimum(np.minimum(w, d) * 0.21, np.linalg.norm(at[-1] - at[0]) * 0.034)
    end = ((t == 0) | (t == 1)) * chamfer
    # Eight chamfers, shallow pitched top, clipped shoulders.
    profile = V(
        [
            (0, -1),
            (-0.52, -1),
            (-0.82, -0.96),
            (-1, -0.65),
            (-1, 0),
            (-1, 0.62),
            (-0.78, 0.94),
            (-0.62, 1),
            (0, 1.028),
            (0.62, 1),
            (0.78, 0.94),
            (1, 0.62),
            (1, 0),
            (1, -0.65),
            (0.82, -0.96),
            (0.52, -1),
        ]
    )
    pts = (
        at[:, None]
        + ((w - end)[:, None] * profile[:, 0])[..., None] * cross[:, None]
        + ((d - end)[:, None] * profile[:, 1])[..., None] * normal[:, None]
    )
    o = grid(name, b, key, pts, 16, steps)
    o["fixed"] = True
    o["arrises"] = True
    return o


def inset(name, keys, front, b=B, lo=0.06, hi=0.94, span=0.72, dx=0, steps=10, key="side"):
    for colour, margin, width, dz, depth in [
        ("flute", 0, 1, 0.994, 0.089),
        ("frame", 0.012, 0.94, 1.054, 0.061),
        (key, 0.033, 0.827, 1.101, 0.023),
    ]:
        cut(
            name,
            colour,
            keys,
            front,
            b,
            steps,
            lo + margin,
            hi - margin,
            width * span,
            depth,
            dx,
            dz,
            ogive=name not in ("horn field", "roof reserve"),
        )


def crescent(s, tag):
    # The two keeps extend along the tilted wheel plane. Negative side
    # carries the last, higher return. The dark continuous core shows at joints.
    b = "mantle" + tag
    base = 480 * s
    keys = [
        (base + x, y, z, w, d)
        for x, y, z, w, d in [
            (3840, 6160, -540, 1610, 1770),
            (4530, 8010, -372, 1530, 1630),
            (5020, 9880, 26, 1440, 1650),
            (4910, 11820, 830, 1310, 1510),
            (4110, 13610, 1570, 1080, 1230),
            (2590, 14935, 2180, 761, 878),
            (325 if s < 0 else 895, 15997 if s < 0 else 15630, 2750, 4, 6),
        ]
    ]
    cut("crescent tie", "steel", keys, F, b, 44, span=0.85, depth=0.84)
    for i, (a, c) in enumerate([(0.0, 0.182), (0.191, 0.31), (0.319, 0.691), (0.701, 0.86), (0.87, 1)]):
        cut("voussoir", "brass", keys, F, b, 24, a, c)
        cut("beaded heel", "frame", keys, F, b, 7, a, a + 0.017, 1.027, 1.03)
        if i in (1, 3):
            inset("horn field", keys, F, b, a + 0.009, c - 0.006, 0.73)
    for sign in (-1, 1):
        cut("horn arris", "frame", keys, F, b, 40, 0.03, 0.982, 0.066, 0.087, 0.61, 0.972 * sign)
        cut("horn spine", "frame", keys, F, b, 36, 0.22, 0.942, 0.084, 0.085, -0.696, 0.95 * sign)
        cut("chased groove", "flute", keys, F, b, 42, 0.333, 0.69, 0.047, 0.066, -0.49, 0.988 * sign)
    # Small punched vents follow the curve of the heel.
    for i in range(3):
        a = 0.361 + 0.021 * i
        cut("vent surround", "frame", keys, F, b, 6, a, a + 0.017, 0.181, 0.039, 0.22, 1.01)
        cut("vent", "steel", keys, F, b, 6, a + 0.003, a + 0.014, 0.153, 0.029, 0.22, 1.032)
    cut("lateral field", "flute", keys, F, b, 24, 0.423, 0.681, 0.063, 0.537, 1, 0, ogive=True)
    cut("lateral frame", "frame", keys, F, b, 24, 0.433, 0.669, 0.057, 0.488, 1.025, 0, ogive=True)
    cut("lateral enamel", "side", keys, F, b, 24, 0.442, 0.659, 0.042, 0.412, 1.052, 0, ogive=True)
    for i in range(10):
        a = 0.256 + 0.056 * i
        cut("inner light", "beacon", keys, F, b, 7, a, a + 0.047, 0.05, 0.55, -1, 0)
    for key, dx, span in [("flute", 1, 0.048), ("frame", 1.04, 0.03)]:
        cut("outer rail", key, keys, F, b, 35, 0.338, 0.92, span, 0.24, dx)
    # The free-standing pinnacle belongs to the east course.
    if s > 0:
        spur = [
            (7280, 3440, -2310, 1390, 1550),
            (8110, 6390, -2390, 1280, 1210),
            (8680, 8310, -2630, 903, 1070),
            (8540, 10510, -2540, 660, 743),
            (7340, 12110, -2340, 9, 10),
        ]
        cut("satellite", "brass", spur, steps=29)
        inset("secondary field", spur, F, lo=0.18, hi=0.91, steps=23)
        for i in range(5):
            a = 0.37 + 0.085 * i
            cut("inner light", "beacon", spur, steps=6, lo=a, hi=a + 0.073, dx=-1, span=0.04, depth=0.5)
        for a in [0.265, 0.372, 0.792]:
            cut("ferrule", "frame", spur, steps=6, lo=a, hi=a + 0.025, span=1.06, depth=1.07)


def courses(s):
    # Flared feet and two-storey buttresses embrace the side chapels.
    for j, z in enumerate([-4810, -2440, -70, 1880, 5980]):
        w = 821 if j != 3 else 634
        foot = [
            (8480, 92, z, w + 140, 1330),
            (8480, 605, z, w + 70, 1290),
            (8370, 1220, z, w, 1180),
            (7890, 2980, z, w * 0.63, 910),
            (7840, 4210, z, w * 0.58, 840),
            (7460, 5490, z, w * 0.83, 932),
        ]
        cut("flying buttress", "brass", foot, X, steps=18, axis=Y)
        for a, c in [(0.03, 0.19), (0.21, 0.25), (0.721, 0.79)]:
            cut("shoe course", "frame", foot, X, steps=7, lo=a, hi=c, span=1.045, depth=1.06)
        inset("claw field", foot, X, lo=0.31, hi=0.865, span=0.77, steps=13)
        for k in [-1, 1]:
            cut("talon", "frame", foot, X, steps=14, lo=0.22, hi=0.75, span=0.108, dx=k * 0.71, dz=0.9, depth=0.09)
    for j, z in enumerate([-5020, -2480, -110, 1920, 6010]):
        # A separate pointing claw breaks the long straight shadow line.
        path = [
            (9205, 42, z, 667, 637),
            (9395, 554, z, 542, 501),
            (9515, 1360, z, 316, 302),
            (9255, 2220, z, 40, 49),
        ]
        cut("claw", "brass", path, X, steps=16, axis=Y)
        cut("claw rim", "frame", path, X, steps=6, lo=0.08, hi=0.21, span=1.06, depth=1.05, axis=Y)
        cut("claw notch", "flute", path, X, steps=12, lo=0.25, hi=0.91, span=0.36, depth=0.119, dz=1, axis=Y)
        cut("claw light", "beacon", path, X, steps=12, lo=0.3, hi=0.83, span=0.19, depth=0.098, dz=1.068, axis=Y)
    for start, end in [(-5740, 2930), (5100, 7020)]:
        block("aisle shadow", "basalt", (6980, 3160, (start + end) / 2), (830, 4300, end - start), bevel=80)
        for y, w, d, key in [
            (1290, 292, 1320, "brass"),
            (1540, 105, 1350, "frame"),
            (4130, 230, 1280, "frame"),
            (4450, 317, 1450, "brass"),
            (4730, 123, 1490, "beacon"),
        ]:
            block(
                "side moulding",
                key,
                (7140, y, (start + end) / 2),
                (d, w, end - start),
                bevel=34,
                res=(24, 6),
                power=21,
            )
    for j in range(3):
        for k in [-1, 0, 1]:
            z = [-3625, -1255, 905][j] + k * 286
            window = [(7460, 1960, z, 117, 113), (7460, 3500, z, 122, 124), (7460, 3960, z, 9, 54)]
            cut("lancet", "frame", window, X, steps=6, axis=Y)
            cut("slit", "lens", window, X, steps=6, lo=0.04, hi=0.94, span=0.67, depth=0.41, dz=0.74, axis=Y)
    # Staggered upper fascia in three tiers, the light behind the seams.
    for i in range(5):
        z = -4470 + 2590 * i
        body = [
            (7070, 4440, z, 1260, 965),
            (7390, 5010, z, 1260, 1150),
            (7470, 5650, z, 1260, 1370),
            (6530, 6410, z, 1230, 1090),
            (5110, 6990, z, 1080, 678),
        ]
        setback = [-964, -219, 63, -460, -1070][i]
        body = [(x + setback, y + 0.47 * setback, z, w, d) for x, y, z, w, d in body]
        cut("shoulder", "steel", body, X, steps=14, depth=0.82, span=1.03)
        for a, c, key in [
            (0, 0.178, "brass"),
            (0.19, 0.259, "frame"),
            (0.274, 0.306, "beacon"),
            (0.316, 0.99, "brass"),
        ]:
            cut("return", key, body, X, steps=15, lo=a, hi=c)
        inset("arcade", body, X, lo=0.351, hi=0.944, span=0.907, steps=21)
        for side in [-1, 1]:
            cut(
                "arcade trim",
                "frame",
                body,
                X,
                steps=22,
                lo=0.325,
                hi=0.973,
                span=0.039,
                dx=0.731 * side,
                dz=0.935,
                depth=0.054,
            )
        cut("gap", "lens", body, X, steps=19, lo=0.392, hi=0.921, span=0.031, dx=-1.01, dz=0.29, depth=0.33)
    for i in range(3):
        z = -3270 + 4100 * i
        tile = [(430, 6690, z, 1980, 376), (3640, 6730, z, 2000, 485), (6440, 6150, z, 1930, 506)]
        cut("roof course", "brass", tile, Y, steps=14)
        inset("roof reserve", tile, Y, lo=0.12, hi=0.96, span=0.8)
    # The canted coping and stairs spring out from the central drum.
    slope = [
        (142, 6090, -5270, 110, 128),
        (1300, 6870, -4510, 835, 458),
        (2100, 7350, -3140, 1055, 598),
        (2200, 7630, -1600, 563, 274),
    ]
    cut("pediment", "brass", slope, Y, steps=24)
    inset("pediment arm", slope, Y, span=0.76, steps=23)
    cut("pediment rib", "frame", slope, Y, steps=23, span=0.068, depth=0.097, dx=0.636, dz=0.99)
    # A string course, deep drip edge and projecting shields break the back
    # into three bays, with the choir windows shining through between.
    for y, w, d, key in [
        (710, 507, 263, "brass"),
        (1020, 108, 290, "frame"),
        (1170, 116, 246, "flute"),
        (5470, 134, 251, "frame"),
        (5740, 297, 318, "brass"),
        (5930, 77, 292, "beacon"),
        (6060, 145, 313, "frame"),
    ]:
        block("west cornice", key, (3250, y, 7530), (6470, w, d * 2), bevel=31, res=(20, 6), power=20)
    for x in [2690, 5490]:
        path = [
            (x, 149, 7560, 835, 391),
            (x, 1150, 7520, 683, 448),
            (x, 2730, 7580, 360, 366),
            (x, 4230, 7450, 304, 387),
            (x, 5620, 7360, 690, 539),
            (x, 6460, 7070, 880, 491),
        ]
        cut("apse pier", "brass", path, -F, steps=22)
        inset("apse field", path, -F, lo=0.13, hi=0.94, span=0.716, steps=19)
        cut("footing", "frame", path, -F, lo=0.055, hi=0.18, span=1.052, depth=1.04)
    # Front, flared staircase cheek and the niche.
    foot = [(5310, 80, -5790, 1430, 1210), (5310, 790, -5860, 1370, 1190), (5310, 1560, -5720, 1210, 1000)]
    cut("niche base", "brass", foot, steps=9, axis=Y)
    cut("statue dais", "frame", foot, steps=6, lo=0.85, span=1.03, depth=1.02)
    for k in [0, 0.21, 0.42]:
        cut("niche reveal", "frame", foot, steps=6, lo=0.071 + k, hi=0.113 + k, depth=1.03, span=1.02, axis=Y)
    block("niche back", "basalt", (5290, 3320, -5400), (2480, 3830, 440), bevel=130)
    for j in [-1, 1]:
        keys = [
            (5280 + j * x, y, z, w, d)
            for x, y, z, w, d in [
                (1230, 890, -5910, 310, 664),
                (1100, 2710, -5750, 213, 580),
                (935, 4080, -5710, 245, 540),
                (510, 4650, -5770, 291, 642),
                (12, 4880, -5630, 168, 460),
            ]
        ]
        cut("niche jamb", "brass", keys, steps=21)
        cut("niche trim", "frame", keys, steps=18, lo=0.03, hi=0.91, span=0.37, depth=0.123, dz=1)
    brow = [
        (5290, 4360, -6390, 390, 260),
        (5210, 5520, -5800, 1560, 820),
        (4940, 6450, -4650, 1780, 925),
        (4530, 7100, -2470, 1370, 617),
        (4390, 7510, -1090, 591, 373),
    ]
    cut("front coping", "brass", brow, steps=24)
    inset("coping inset", brow, F, span=0.78, steps=27)
    # Shingled lower course. The broad front plates turn under the
    # gallery and show a gold leading edge from the stair.
    cut("visor rebate", "flute", brow, F, steps=18, lo=0.012, hi=0.402, span=1.022, depth=1.19)
    cut("visor lip", "frame", brow, F, steps=16, lo=0.024, hi=0.386, span=1.038, depth=1.237)
    cut("visor plate", "brass", brow, F, steps=16, lo=0.044, hi=0.357, depth=1.267)
    for j in (-1, 1):
        cut(
            "incision",
            "flute",
            brow,
            F,
            steps=11,
            lo=0.098,
            hi=0.316,
            span=0.051,
            dx=j * 0.541,
            dz=1.27,
            depth=0.027,
            ogive=True,
        )
        cut(
            "bank",
            "frame",
            brow,
            F,
            steps=11,
            lo=0.093,
            hi=0.32,
            span=0.023,
            dx=j * 0.602,
            dz=1.278,
            depth=0.035,
            ogive=True,
        )
    cut(
        "clasp back", "steel", brow, F, steps=13, lo=0.059, hi=0.334, span=0.388, dz=1.285, depth=0.095, ogive=True
    )
    cut(
        "clasp face", "frame", brow, F, steps=13, lo=0.068, hi=0.325, span=0.346, dz=1.342, depth=0.082, ogive=True
    )
    cut(
        "inlaid stone",
        "crystal",
        brow,
        F,
        steps=13,
        lo=0.093,
        hi=0.306,
        span=0.26,
        dz=1.416,
        depth=0.126,
        ogive=True,
    )
    # A sunk inlay, chased ridge and pierced plate over the bottom third.
    for key, span, dz in [("flute", 0.078, 1.118), ("frame", 0.041, 1.145)]:
        cut(
            "chase",
            key,
            brow,
            F,
            steps=26,
            lo=0.315,
            hi=0.712,
            span=span,
            depth=0.033,
            dz=dz,
            dx=0.037,
            ogive=True,
        )
    for j in (-1, 1):
        cut("coping trim", "frame", brow, steps=19, span=0.074, depth=0.096, dx=0.68 * j, dz=0.965)


def sentinel():
    # Votive duelist, hands resting on extinguished emitters.
    x, y, z = 5290, 1560, -6070

    def part(name, key, path):
        sweep(name, B, key, [(x + u, y + v, z + t, w, h) for u, v, t, w, h in path], res=(16, 11))

    part(
        "votive",
        "stone",
        [
            (0, 731, 20, 182, 137),
            (0, 1060, 36, 117, 118),
            (0, 1430, -60, 290, 205),
            (0, 1620, -21, 335, 177),
            (0, 1810, -11, 77, 88),
        ],
    )
    part(
        "mask",
        "stone",
        [(0, 1740, -100, 70, 97), (0, 1930, -59, 143, 196), (0, 2050, 25, 131, 170), (0, 2180, 350, 4, 5)],
    )
    part("gorget", "frame", [(0, 1140, -180, 11, 28), (0, 1470, -247, 91, 33), (0, 1640, -214, 32, 37)])
    part("drape", "travertine", [(0, 124, 33, 120, 43), (0, 679, -140, 132, 57), (0, 1010, -117, 112, 73)])
    for s in [-1, 1]:
        for i in range(3):
            line(
                "votive fluting",
                B,
                "brass",
                [
                    (x + 19 * s, y + 1240 + i * 91, z - 177 - i * 26, 6),
                    (x + 176 * s, y + 1360 + i * 90, z - 183 - i * 20, 21),
                    (x + 224 * s, y + 1520 + i * 52, z - 136, 6),
                ],
                16,
                res=(8, 9),
            )
        part(
            "heel",
            "stone",
            [
                (174 * s, 1, -175, 105, 200),
                (169 * s, 286, 97, 70, 110),
                (169 * s, 596, -90, 98, 124),
                (113 * s, 998, 0, 122, 142),
            ],
        )
        part(
            "pauldron",
            "frame",
            [
                (441 * s, 1240, -21, 56, 52),
                (377 * s, 1620, 8, 167, 171),
                (295 * s, 1780, 35, 117, 111),
                (253 * s, 1950, 110, 4, 3),
            ],
        )
        part(
            "arm",
            "stone",
            [(389 * s, 1530, 0, 96, 121), (453 * s, 1180, -31, 71, 88), (320 * s, 990, -231, 67, 88)],
        )
        part(
            "blade",
            "frame",
            [(92 * s, 372, -244, 4, 3), (382 * s, 944, -184, 54, 77), (488 * s, 1190, -126, 41, 67)],
        )
        line(
            "visor", B, "lens", [(x + 24 * s, y + 1905, z - 249), (x + 104 * s, y + 1947, z - 194)], 16, res=(8, 6)
        )
    for s in [-1, 1]:
        line(
            "diadem",
            B,
            "frame",
            [
                (x + s * 38, y + 1820, z - 200, 4),
                (x + s * 94, y + 1960, z - 232, 16),
                (x + s * 91, y + 2040, z - 129, 20),
                (x + s * 22, y + 2150, z + 239, 5),
            ],
            14,
            res=(12, 13),
        )
        part(
            "hand",
            "stone",
            [(321 * s, 903, -204, 35, 36), (343 * s, 973, -223, 81, 95), (349 * s, 1045, -194, 52, 71)],
        )
        for j in range(3):
            line(
                "knuckle",
                B,
                "travertine",
                [
                    (x + 285 * s, y + 926 + 35 * j, z - 262, 9),
                    (x + 343 * s, y + 929 + 35 * j, z - 319, 18),
                    (x + 407 * s, y + 937 + 35 * j, z - 256, 13),
                ],
                17,
                res=(8, 7),
            )
    band("aureole", B, "halo", (x, y + 1860, z + 444), 453, 28, 27, steps=36)


def balcony():
    for key, y, w, h, d in [
        ("flute", 5500, 7990, 330, 1910),
        ("brass", 5680, 8280, 215, 2130),
        ("frame", 5810, 8300, 74, 2170),
    ]:
        block("gallery", key, (0, y, -5420), (w, h, d), bevel=37, power=22)
    for j in range(-10, 11):
        x = 391 * j
        if abs(j) < 2:
            continue
        h = 1010 if j % 4 else 1290
        line(
            "baluster",
            B,
            "brass",
            [(x, 5830, -6280, 61), (x, 6200, -6280, 27), (x, 5830 + h, -6280, 52)],
            43,
            res=(12, 7),
        )
        if not j % 4:
            lens("gallery lamp", B, "halo", (x, 5840 + h, -6280), (98, 185, 98), res=(16, 9))
            band("lamp foot", B, "frame", (x, 5750 + h, -6280), 114, 24, 23, axis=Y, steps=16)
    for s, _ in sides:
        for y, r in [(6170, 27), (6790, 62)]:
            line("parapet", B, "frame", [(s * 520, y, -6280), (s * 3940, y, -6280)], r, Y, res=(16, 6))
    for s in [-1, 1]:
        for j in range(4):
            x = s * (935 + j * 781)
            line(
                "gallery bracket",
                B,
                "brass",
                [(x, 5350, -5340, 97), (x, 5360, -5690, 88), (x, 5540, -6400, 133)],
                92,
                Y,
                res=(12, 9),
            )
            cut_stone(B, V([x, 5630, -6500]), Y, F, 86, 124)
        for j in range(8):
            x = s * (2.5 + j) * 391
            line(
                "balcony arch",
                B,
                "frame",
                [(x - 195.5, 6290, -6280, 22), (x, 6750, -6280, 36), (x + 195.5, 6290, -6280, 22)],
                26,
                res=(8, 8),
            )
    setting(B, (0, 6280, -6330), 593, 997)
    # Wicket in the west leaf travels with its parent into the pocket.
    b = "door.l"
    for key, w, z in [("flute", 850, -4850), ("frame", 778, -4881), ("steel", 713, -4905), ("brass", 654, -4926)]:
        cut(
            "wicket",
            key,
            [(-2490, 1020, z, w, 69), (-2490, 3040, z, w, 69), (-2490, 3420 + w - 654, z, w * 0.49, 69)],
            F,
            b,
            10,
        )
    for sign in [-1, 1]:
        line(
            "wicket bead",
            b,
            "frame",
            [
                (-2490 + sign * x, y, -4997, r)
                for x, y, r in [(477, 1220, 17), (502, 2170, 29), (460, 2830, 23), (20, 3290, 5)]
            ],
            26,
            res=(12, 14),
        )
        for j in range(4):
            lens("rose nail", b, "frame", (-2490 + sign * 564, 1430 + j * 371, -4997), (42, 42, 32), res=(12, 8))
    block("kick plate", "frame", (-2490, 1230, -5010), (1250, 320, 73), b)
    line("hasp", b, "frame", [(-2060, 2130, -4990), (-2060, 2130, -5070)], 41, Y, res=(12, 7))
    band("pull", b, "frame", (-2060, 2010, -5050), 117, 27, 33, steps=22)
    cut_stone(b, V([-2490, 2980, -5000]), Y, F, 198, 295)


def exterior():
    for s, tag in sides:
        form.side = s
        crescent(s, tag)
        courses(s)
        sentinel()
    form.side = 1
    for r, y, w, d, key in [
        (3940, 6750, 542, 540, "brass"),
        (3580, 7120, 297, 212, "flute"),
        (3520, 7270, 281, 161, "beacon"),
        (3190, 7360, 315, 238, "frame"),
        (2510, 7210, 412, 310, "steel"),
        (1820, 7230, 293, 205, "lens"),
    ]:
        band("oculus", B, key, (480, y, 840), r, w, d, axis=Y, steps=96)
    # Keep the light well dark under its iris, with one cold focal point.
    block("iris seat", "steel", (480, 7040, 840), (3210, 475, 3250), bevel=170, power=3)
    band("iris", B, "frame", (480, 7310, 840), 1160, 119, 132, axis=Y)
    lens("iris lamp", B, "aether", (480, 7280, 840), (861, 261, 861), res=(44, 18))
    balcony()
