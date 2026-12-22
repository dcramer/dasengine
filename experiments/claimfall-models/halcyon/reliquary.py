"""Fittings of the mobile shrine. Keep fixed mantlets separate from the sliding barrels."""

from form import *
import form


def course(b, key, y, z, w, d, h):
    sweep(
        "cornice",
        b,
        key,
        [
            (0, y + h * q, z, w * s, d * s)
            for q, s in [
                (0, 0.92),
                (0.08, 0.965),
                (0.23, 0.994),
                (0.65, 1),
                (0.83, 0.982),
                (0.99, 0.95),
                (1, 0.912),
            ]
        ],
        axis=Y,
        res=(68, 17),
    )


def hub(b, p, r, axle):
    for a in (axle, -axle):
        q = p + a * r * 0.85
        sweep(
            "socket",
            b,
            "flute",
            [
                (*(q + a * r * z), r * w, r * w)
                for z, w in [(-0.36, 0.75), (-0.14, 0.92), (0.08, 0.91), (0.181, 0.78), (0.21, 0.48)]
            ],
            Y,
            axis=a,
            res=(40, 16),
        )
        for key, h, rad, width in [
            ("brass", 0.13, 0.76, 0.114),
            ("onyx", 0.205, 0.568, 0.12),
            ("frame", 0.241, 0.683, 0.035),
        ]:
            circlet("race", b, key, q + a * r * h, a, rad * r, width * r, Y)
        lens("pin", b, "pewter", q + a * r * 0.219, (r * 0.491, r * 0.143, r * 0.491), a, Y, (32, 18))
        lens("cap", b, "flute", q + a * r * 0.321, (r * 0.296, r * 0.101, r * 0.296), a, Y, (28, 14))
        for i in range(3):
            a1 = i * 2 * pi / 3
            lens(
                "port",
                b,
                "onyx",
                q + a * r * 0.332 + r * 0.374 * (Y * cos(a1) + np.cross(Y, a) * sin(a1)),
                (0.047 * r, 0.024 * r, 0.047 * r),
                a,
                Y,
                (12, 7),
            )


def strut(b, c, e, hip, knee, ankle, ray, axle, shank, foot, f):
    for sign in (-1, 1):
        side = sign * axle
        p = ankle + side * 246
        line(
            "brace",
            c,
            "steel",
            [
                (*(p + (knee - ankle) * t - ray * x), r)
                for t, x, r in [(0.035, 66, 59), (0.24, 110, 81), (0.63, 129, 72), (0.91, 136, 49)]
            ],
            60,
            ray,
            res=(24, 24),
        )
        for i in range(4):
            v = knee - ankle
            circlet("washer", c, "pewter", p + v * (0.26 + 0.05 * i) - ray * 113, v, 76, 13, axle)
        sweep(
            "spat",
            e,
            "brass",
            [
                (*(ankle + Y * y + side * x + ray * z), w, h)
                for x, y, z, w, h in [
                    (202, -342, 273, 8, 9),
                    (248, -257, 81, 211, 69),
                    (246, -71, 16, 193, 58),
                    (150, 151, -118, 8, 5),
                ]
            ],
            side,
            axis=Y,
            lip=26,
            bow=0.4,
            res=(34, 27),
        )
        chase(
            shank,
            "frame",
            [
                (0.072, sign * 0.17, 1),
                (0.258, sign * 1.04, 21),
                (0.538, sign * 1.29, 29),
                (0.759, sign * 1.32, 15),
                (0.94, sign * 0.55, 1),
            ],
            offset=4,
            res=(14, 32),
        )
    # Folded gold and a pewter tread guard around the instep.
    for i in (-1, 1):
        chase(
            foot,
            "frame",
            [(0.24, i * 1.31, 3), (0.39, i * 0.78, 18), (0.63, i * 0.43, 13), (0.79, i * 0.09, 3)],
            offset=4,
            res=(16, 25),
        )
    p = trace(foot, 0.526, 0)
    up = unit(trace(foot, 0.532, 0) - trace(foot, 0.52, 0))
    n = unit(trace(foot, 0.526, 0, 10) - p)
    jewel("shoe latch", e, p, up, n, 71, 129, "pewter")
    cut_stone(e, p + n * 44, up, n, 32, 48)
    # Split toe caps lift off a separate load-bearing sole.
    for i in (-1, 1):
        sweep(
            "toe",
            e,
            "brass",
            [
                (*(ankle + Y * (y - 415) + ray * z + i * axle * x), w, h)
                for x, y, z, w, h in [
                    (110, 32, 531, 5, 5),
                    (130, 93, 368, 97, 57),
                    (143, 167, 236, 138, 84),
                    (121, 288, 139, 107, 68),
                    (36, 388, 77, 4, 3),
                ]
            ],
            ray,
            axis=Y,
            bow=0.49,
            lip=19,
            res=(32, 24),
        )
    sweep(
        "spur",
        c,
        "flute",
        [
            (*(knee + ray * x + Y * y), w, h)
            for x, y, w, h in [
                (-258, -510, 3, 8),
                (-218, -169, 242, 128),
                (-141, 118, 273, 219),
                (16, 432, 158, 116),
                (23, 591, 5, 3),
            ]
        ],
        -ray,
        axis=Y,
        lip=25,
        res=(36, 24),
    )
    jewel("crest", c, knee - ray * 166 + Y * 311, Y, -ray, 102, 279)
    # An exposed sliver of the bearing's energy cell at the knee.
    fin = sweep(
        "fin",
        c,
        "steel",
        [
            (*(knee + ray * x + Y * y), w, h)
            for x, y, w, h in [
                (283, 36, 72, 46),
                (272, 179, 137, 66),
                (208, 384, 103, 59),
                (67, 551, 69, 48),
                (-23, 680, 2, 2),
            ]
        ],
        ray,
        axis=Y,
        lip=15,
        res=(36, 26),
    )
    chase(
        fin,
        "beacon",
        [(0.197, 0, 3), (0.336, 0, 54), (0.518, 0, 39), (0.731, 0, 21), (0.87, 0, 1)],
        offset=3,
        res=(28, 31),
        name="cell",
    )
    for sign in (-1, 1):
        chase(
            fin,
            "frame",
            [(0.17, 0, 2), (0.394, 0.64 * sign, 9), (0.57, 0.67 * sign, 7), (0.868, 0.1 * sign, 1)],
            offset=3,
            res=(12, 26),
        )
    if f > 0:
        jewel("greave", c, trace(shank, 0.54, 0), knee - ankle, ray, 165, 421, "stone")


def tower(b, t):
    # Abacus, scotia and four empty fixing holes behind the pivot.
    for key, y, w, d, h in [
        ("flute", 1530, 853, 669, 115),
        ("stone", 1618, 883, 667, 117),
        ("stone", 1711, 714, 556, 302),
        ("frame", 1974, 764, 602, 50),
        ("stone", 2011, 841, 659, 135),
        ("stone", 2143, 708, 557, 16),
    ]:
        course(t, key, y, 721, w, d, h)
    for s in (1, -1):
        form.side = s
        for z in (707, 1048):
            p = V([402, 2163, z])
            lens("socket", t, "onyx", p, (113, 13, 126), Y, F, (28, 10))
            circlet("rim", t, "flute", p, Y, 109, 14)
            circlet("cup", t, "pewter", p + Y * 9, Y, 76, 17)
        for i in range(3):
            lens("reed", t, "flute", (206 + i * 111, 1868, 1272 - i * 6), (28, 143, 28), Y, F, (24, 18))
    form.side = 1
    # Paired returns flank a cold counterweight on the back.
    sweep(
        "dorsal",
        t,
        "steel",
        [
            (0, 1972, 346, 5, 6),
            (0, 2236, 444, 221, 145),
            (0, 2779, 517, 317, 156),
            (0, 3383, 540, 194, 116),
            (0, 3936, 593, 9, 11),
        ],
        -F,
        axis=Y,
        lip=38,
        res=(54, 38),
    )
    jewel("keystone", t, (0, 2738, 664), Y, -F, 146, 449, "beacon")
    for s in (-1, 1):
        form.side = s
        sweep(
            "cowl",
            t,
            "frame",
            [
                (49, 2040, 371, 5, 6),
                (263, 2346, 432, 97, 102),
                (341, 2779, 473, 115, 96),
                (212, 3326, 511, 94, 79),
                (21, 3904, 572, 9, 6),
            ],
            -F,
            axis=Y,
            lip=16,
            res=(36, 36),
        )
        for i in range(3):
            line(
                "vent",
                b,
                "steel",
                [
                    (756, 1461 + i * 79, 721, 9),
                    (1063, 1347 + i * 79, 318, 45),
                    (1124, 1336 + i * 79, -98, 51),
                    (997, 1507 + i * 79, -555, 6),
                ],
                38,
                front=Y,
                res=(20, 28),
            )
    form.side = 1
    jewel("hatch", b, (0, 1428, 1166), Y, -F, 343, 482, "steel")
    jewel("key", b, (0, 1400, 1242), Y, -F, 164, 311, "crystal")
    for j, key in enumerate(["flute", "frame", "beacon", "steel", "frame"]):
        circlet("neck", t, key, (0, 1554 + j * 62, -339), Y, 436 - j * 15, 48)
    sweep(
        "vault",
        t,
        "brass",
        [
            (0, y, z, w, h)
            for y, z, w, h in [
                (1652, -303, 218, 267),
                (1891, -244, 487, 469),
                (2337, -101, 616, 593),
                (2771, 31, 589, 542),
                (3184, 148, 392, 422),
                (3605, 297, 217, 289),
                (3890, 465, 113, 149),
                (4000, 611, 26, 24),
            ]
        ],
        axis=Y,
        lip=51,
        res=(88, 55),
    )
    sweep(
        "window",
        t,
        "beacon",
        [
            (0, y, z, w, h)
            for y, z, w, h in [
                (1745, -803, 138, 93),
                (1941, -771, 387, 201),
                (2315, -711, 492, 243),
                (2674, -623, 442, 230),
                (2977, -546, 352, 204),
                (3387, -433, 194, 171),
                (3650, -241, 38, 56),
            ]
        ],
        axis=Y,
        res=(68, 52),
    )
    sweep(
        "spire",
        t,
        "frame",
        [
            (0, y, z, w, h)
            for y, z, w, h in [
                (1698, -931, 44, 32),
                (2070, -982, 107, 67),
                (2424, -949, 61, 47),
                (2827, -827, 52, 42),
                (3190, -714, 103, 66),
                (3492, -616, 141, 85),
                (3662, -451, 106, 97),
                (3888, 56, 54, 82),
                (3981, 459, 3, 3),
            ]
        ],
        axis=Y,
        lip=19,
        res=(48, 52),
    )
    sweep(
        "horn",
        t,
        "frame",
        [
            (0, 3335, -557, 2, 2),
            (0, 3521, -532, 116, 113),
            (0, 3761, -341, 126, 132),
            (0, 3932, -95, 91, 102),
            (0, 3998, 101, 5, 6),
        ],
        F,
        axis=Y,
        lip=23,
        res=(42, 31),
    )
    jewel("brow", t, (0, 3456, -694), (0, 1, 0.34), F, 108, 232, "steel")
    lens("watch", t, "eye", (0, 3454, -774), (62, 113, 27), (0, 1, 0.34), F, (36, 26))
    for s in (1, -1):
        form.side = s
        sweep(
            "cowl",
            t,
            "brass",
            [
                (x, y, z, w, h)
                for x, y, z, w, h in [
                    (82, 1701, -664, 9, 8),
                    (412, 1917, -578, 133, 221),
                    (548, 2308, -432, 162, 325),
                    (488, 2698, -322, 155, 341),
                    (333, 3177, -188, 121, 314),
                    (239, 3483, -123, 111, 302),
                    (156, 3699, 47, 74, 285),
                    (35, 3966, 534, 4, 9),
                ]
            ],
            (0.33, 0, -1),
            axis=Y,
            lip=33,
            res=(60, 48),
        )
        for i, (y, z, w) in enumerate(
            [
                (1875, -966, 353),
                (2078, -996, 466),
                (2284, -981, 513),
                (2491, -928, 503),
                (2696, -879, 452),
                (2896, -815, 392),
                (3087, -749, 318),
                (3279, -701, 258),
            ]
        ):
            line(
                "slat",
                t,
                "steel",
                [
                    (26, y, z + 25, 19),
                    (w * 0.49, y + 13, z + 48, 27),
                    (w * 0.81, y + 36, z + 106, 25),
                    (w, y + 71, z + 194, 19),
                    (w * 1.03, y + 107, z + 340, 9),
                ],
                21,
                Y,
                res=(16, 24),
            )
        line(
            "yoke",
            t,
            "flute",
            [(377, 2179, 161, 236), (756, 2394, 232, 145), (1042, 2596, 224, 139), (1371, 2805, 131, 215)],
            160,
            Y,
            res=(40, 30),
        )
        for i in range(3):
            circlet(
                "power",
                t,
                ["frame", "beacon", "frame"][i],
                (814 + 56 * i, 2434 + 42 * i, 225),
                (0.8, 0.6, 0),
                145,
                24,
                Y,
            )
    form.side = 1


def batteries(s, tag):
    pivot = V([1450, 2921, 0])
    b = bone("gun" + tag, "turret", pivot)
    slide = bone("slide" + tag, b, pivot + F * 625)
    case = sweep(
        "mantlet",
        b,
        "brass",
        [
            (1450, y, z, w, h)
            for y, z, w, h in [
                (2866, -885, 299, 411),
                (2882, -742, 437, 566),
                (2919, -509, 504, 632),
                (2973, -65, 557, 653),
                (2934, 374, 487, 589),
                (2823, 743, 346, 411),
                (2712, 964, 76, 47),
            ]
        ],
        (0.92, 1, 0),
        axis=-F,
        lip=45,
        res=(72, 48),
    )
    field(case, 0.031, 0.963, 1.49, "pauldron", 2.1)
    # Curved shutters protect the carriage but leave the recoil slide clear.
    for sign in (1, -1):
        n = unit(V([sign, -0.33, 0]))
        sweep(
            "scabbard",
            b,
            "frame",
            [
                (*(pivot + n * r + V([0, y, z])), w, h)
                for z, y, r, w, h in [
                    (-1008, -31, 262, 3, 4),
                    (-768, -66, 408, 152, 97),
                    (-344, -81, 553, 222, 119),
                    (105, -101, 574, 204, 99),
                    (616, -83, 431, 104, 75),
                    (871, -90, 159, 3, 4),
                ]
            ],
            n,
            axis=-F,
            bow=0.32,
            lip=27,
            res=(40, 35),
        )
    for i in range(3):
        line(
            "intake",
            b,
            "steel",
            [
                (1876, 2493, 145 + 93 * i, 7),
                (1961, 2670, 41 + 98 * i, 38),
                (2019, 2839, -54 + 108 * i, 33),
                (2005, 3039, -135 + 108 * i, 8),
            ],
            23,
            X,
            res=(22, 24),
        )
    jewel("lock", b, (1450, 2852, 916), Y, -F, 197, 342, "steel")
    cut_stone(b, V([1450, 2866, 1045]), Y, -F, 105, 149)
    for i in (-1, 1):
        p = pivot + Y * (i * 293 - 35)
        sweep(
            "breach",
            slide,
            "flute",
            [
                (*(p + F * z), w, h)
                for z, w, h in [
                    (470, 265, 253),
                    (781, 314, 298),
                    (891, 303, 291),
                    (941, 263, 240),
                    (1106, 252, 223),
                    (1184, 232, 219),
                    (1222, 191, 175),
                    (1176, 167, 148),
                    (1104, 156, 130),
                ]
            ],
            Y,
            axis=F,
            lip=24,
            res=(60, 38),
        )
        for z, r, w, key in [
            (923, 267, 22, "steel"),
            (983, 253, 12, "frame"),
            (1132, 233, 21, "frame"),
            (1194, 173, 19, "steel"),
            (1194, 136, 9, "frame"),
        ]:
            circlet("crown", slide, key, p + F * z, F, r, w, Y)
        lens("pilot", slide, "beacon", p + F * 1183, (133, 48, 133), F, Y, (38, 23))
        circlet("crown", slide, "flute", p + F * 1221, F, 76, 7, Y)
        for j in range(6):
            d = X * sin(j * pi / 3) + Y * cos(j * pi / 3)
            lens("stop", slide, "frame", p + F * 1207 + d * 169, (11, 12, 23), F, d, (14, 9))
        lens("iris", slide, "eye", p + F * 1223, (58, 16, 58), F, Y, (32, 14))
    if s > 0:
        flash = bone("flash", slide, p + F * 1183)
        sweep(
            "flare",
            flash,
            "eye",
            [(*(p + F * z), w, w) for z, w in [(586, 2), (733, 81), (930, 64), (1142, 2)]],
            Y,
            axis=F,
            res=(32, 26),
        )
        for i in range(6):
            a = i * pi / 3
            ray = X * cos(a) + Y * sin(a)
            line(
                "ray",
                flash,
                "beacon",
                [
                    (*(p + F * z + ray * d), w)
                    for z, d, w in [(591, 36, 2), (752, 111, 22), (978, 73, 11), (1066, 37, 1)]
                ],
                14,
                ray,
                axis=F,
                res=(16, 18),
            )
