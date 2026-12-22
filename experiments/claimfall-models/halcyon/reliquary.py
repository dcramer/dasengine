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


def shrine(b, t):
    # A clipped rectilinear abacus, hollow mouldings and a worn landing.
    for key, y, w, d, h in [
        ("steel", 2101, 922, 724, 96),
        ("stone", 2190, 887, 746, 149),
        ("frame", 2321, 811, 698, 45),
        ("flute", 3170, 773, 679, 114),
        ("stone", 3275, 876, 731, 188),
        ("onyx", 3450, 909, 748, 41),
        ("frame", 3480, 950, 781, 57),
        ("stone", 3522, 980, 812, 137),
        ("pearl", 3652, 866, 715, 29),
    ]:
        course(t, key, y, 808, w, d, h)
    for i in range(4):
        circlet("rotor", b, ("steel", "frame", "onyx", "brass")[i], [0, 1898 + 81 * i, 0], Y, 756 - i * 21, 59)
    sweep(
        "hatch",
        b,
        "brass",
        [
            (0, 803, 821, 41, 39),
            (0, 1130, 1176, 515, 124),
            (0, 1491, 1205, 657, 165),
            (0, 1789, 1134, 524, 124),
            (0, 1961, 897, 132, 84),
        ],
        -F,
        axis=Y,
        lip=51,
        bow=0.4,
        res=(60, 32),
    )
    jewel("latch", b, (0, 1472, 1364), Y, -F, 123, 281)
    # Keystone below the cap, flutes cut with diminishing radii.
    jewel("seal", t, (0, 2860, 1384), Y, -F, 155, 375, "steel")
    cut_stone(t, V([0, 2826, 1459]), Y, -F, 94, 138)
    for s in (1, -1):
        form.side = s
        # The two fixing holes remember the missing statue.
        for z, w, d in [(694, 112, 108), (1163, 166, 194)]:
            p = V([425, 3683, z])
            lens("socket", t, "onyx", p, (w, 14, d), Y, F, (38, 12))
            circlet("socket collar", t, "flute", p, Y, w, 12)
            circlet("socket collar", t, "pewter", p + Y * 11, Y, w * 0.67, 22)
            for j in range(6):
                a = j * pi / 3
                lens(
                    "rivet",
                    t,
                    "frame",
                    p + V([cos(a) * w * 0.88, 13, sin(a) * w * 0.88]),
                    (8, 7, 8),
                    Y,
                    F,
                    (12, 8),
                )
        for i in range(4):
            x = 256 + i * 105
            sweep(
                "reed",
                t,
                "flute",
                [
                    (x, 2377, 1439 - 11 * i, 4, 4),
                    (x, 2588, 1404 - 10 * i, 42, 39),
                    (x, 2957, 1349 - 9 * i, 35, 31),
                    (x, 3198, 1392 - 7 * i, 12, 24),
                ],
                -F,
                axis=Y,
                lip=7,
                res=(22, 20),
            )
        # Layered armour around the reliquary. Thin ribs veil the heart light.
        cowl = sweep(
            "cowl",
            t,
            "brass",
            [
                (54, 2161, -886, 5, 5),
                (477, 2313, -816, 195, 153),
                (657, 2706, -690, 204, 201),
                (610, 3102, -573, 197, 220),
                (357, 3527, -436, 141, 153),
                (165, 3841, -140, 87, 96),
                (67, 3958, 153, 4, 3),
            ],
            (0.72, 0, -1),
            axis=Y,
            bow=0.52,
            lip=44,
            res=(48, 44),
        )
        for i, mat in [(-1, "frame"), (1, "flute")]:
            chase(
                cowl,
                mat,
                [(0.09, 0, 1), (0.27, i * 0.68, 23), (0.52, i * 0.75, 31), (0.79, i * 0.43, 16), (0.943, 0.05, 1)],
                res=(16, 35),
            )
        for i in range(5):
            y = 2410 + 156 * i
            z = -1261 + max(0, i - 1) ** 1.53 * 28
            line(
                "slat",
                t,
                "steel",
                [
                    (12, y, z + 110, 23),
                    (228, y + 22, z + 27, 41),
                    (347, y + 52, z + 32, 39),
                    (508, y + 151, z + 167, 26),
                    (603, y + 219, z + 514, 24),
                ],
                15,
                Y,
                res=(18, 23),
            )
        line(
            "heart",
            t,
            "eye",
            [
                (150, 2394, -1138, 14),
                (258, 2556, -1136, 62),
                (321, 2721, -1108, 77),
                (279, 2959, -1053, 61),
                (193, 3234, -950, 15),
            ],
            30,
            X,
            res=(24, 25),
        )
        # Cheeks on the bow brace the front corners of the hull.
        sweep(
            "cheek",
            b,
            "brass",
            [
                (298, 849, -1102, 9, 6),
                (668, 1087, -881, 184, 219),
                (809, 1446, -687, 222, 229),
                (724, 1786, -606, 195, 178),
                (762, 2091, -519, 8, 3),
            ],
            (0.77, 0, -1),
            axis=Y,
            bow=0.33,
            lip=47,
            res=(46, 32),
        )
        for i in range(3):
            line(
                "feed",
                b,
                "steel",
                [
                    (672, 1446 + 96 * i, 916, 28),
                    (935, 1353 + 96 * i, 513, 61),
                    (1106, 1301 + 96 * i, 42, 74),
                    (1076, 1444 + 96 * i, -426, 43),
                    (729, 1550 + 96 * i, -698, 12),
                ],
                45,
                front=Y,
                res=(18, 20),
            )
    form.side = 1
    jewel("eye surround", t, (0, 2895, -1211), (0, 0.94, 0.31), (0, 0.31, -0.94), 130, 246, "steel")
    lens("watch", t, "eye", (0, 2884, -1282), (65, 119, 38), (0, 1, 0.31), F, (34, 20))

    cut_stone(t, V([0, 2886, -1318]), Y, unit(V([0, 0.3, -1])), 32, 68)


def cannon(b, slide, pivot, shell, barrel):
    y = 3108
    bore = V([1379, y, -2228])

    def collar(key, station, r, s):
        circlet("band", slide, key, [1379, 3060 + 48 * ramp(station, 1210, 2104), -station], F, r, s, Y)

    for z, r in [(961, 439), (1084, 414), (1422, 382), (1483, 367), (1858, 354)]:
        collar("steel", z, r, 34)
        collar("frame", z + 25, r + 6, 12)
    # Return inside the bore, leaving both the thickness and the rifling visible.
    sweep(
        "muzzle",
        slide,
        "brass",
        [
            (*(bore + F * z), r, r * 1.045)
            for z, r in [
                (-333, 329),
                (-264, 408),
                (-177, 443),
                (-16, 439),
                (31, 412),
                (42, 357),
                (31, 319),
                (9, 282),
                (-78, 279),
                (-173, 284),
                (-282, 292),
                (-333, 329),
            ]
        ],
        Y,
        axis=F,
        loop=True,
        res=(72, 42),
    )
    for z, r, w, key in [
        (19, 321, 19, "frame"),
        (-7, 295, 14, "steel"),
        (-51, 271, 13, "frame"),
        (-78, 254, 12, "beacon"),
    ]:
        circlet("crown", slide, key, bore + F * z, F, r, w, Y)
    lens("bore", slide, "onyx", bore - F * 96, (297, 24, 297), F, Y, (48, 16))
    lens("chamber", slide, "beacon", bore - F * 73, (148, 36, 148), F, Y, (44, 22))
    circlet("crown", slide, "steel", bore - F * 39, F, 120, 10, Y)
    circlet("crown", slide, "frame", bore - F * 27, F, 88, 6, Y)
    lens("pilot", slide, "eye", bore - F * 34, (78, 28, 78), F, Y, (32, 16))
    for i in range(8):
        a = 2 * pi * i / 8
        spindle = X * cos(a + pi / 8) + Y * sin(a + pi / 8)
        tangent = np.cross(F, spindle)
        line(
            "vane",
            slide,
            "flute",
            [
                (*(bore + F * z + spindle * r + tangent * x), w, h)
                for z, r, x, w, h in [
                    (-68, 146, 26, 2, 3),
                    (-66, 176, 7, 14, 9),
                    (-68, 224, -10, 23, 14),
                    (-65, 263, -29, 4, 6),
                ]
            ],
            16,
            F,
            axis=spindle,
            res=(16, 16),
        )
        face = X * cos(a) + Y * sin(a)
        line(
            "lands",
            slide,
            "steel",
            [
                (*(bore + F * z + face * r), w)
                for z, r, w in [(-85, 149, 6), (-59, 205, 19), (-37, 242, 13), (-42, 269, 8)]
            ],
            11,
            F,
            res=(12, 16),
        )
        if i % 2 == 0:
            line(
                "rib",
                slide,
                "brass",
                [
                    (*(bore + F * z + face * r), w, h)
                    for z, r, w, h in [
                        (-1302, 393, 18, 14),
                        (-1050, 393, 104, 66),
                        (-662, 352, 76, 47),
                        (-424, 352, 58, 39),
                        (-254, 371, 25, 13),
                    ]
                ],
                40,
                face,
                axis=F,
                lip=12,
                bow=0.36,
                res=(30, 24),
            )
        else:
            line(
                "flange",
                slide,
                "flute",
                [
                    (*(bore + F * z + face * r), w, h)
                    for z, r, w, h in [
                        (-374, 348, 19, 16),
                        (-199, 429, 89, 45),
                        (-83, 449, 74, 27),
                        (23, 392, 24, 19),
                    ]
                ],
                31,
                face,
                axis=F,
                lip=17,
                res=(24, 21),
            )
    # Relief cut into the sunken band behind each muzzle.
    for i in range(8):
        a = (i + 0.5) * pi / 4
        face = X * cos(a) + Y * sin(a)
        p = bore - F * 587 + face * 350
        jewel("vent", slide, p, F, face, 74, 214, "steel")
        lens("slot", slide, "onyx", p + face * 51, (34, 112, 10), F, face, (18, 12))
    # The upper sleeve stays on the rotating joint as the barrel recoils.
    for sign in (-1, 1):
        face = unit(V([sign, -0.5, 0]))
        sweep(
            "breech",
            b,
            "brass",
            [
                (*(pivot + face * r - F * z), w, h)
                for z, r, w, h in [
                    (-1301, 451, 7, 4),
                    (-985, 473, 121, 93),
                    (-693, 504, 210, 136),
                    (-335, 562, 229, 163),
                    (253, 554, 173, 119),
                    (818, 418, 7, 7),
                ]
            ],
            face,
            axis=-F,
            lip=36,
            bow=0.32,
            res=(40, 35),
        )
    for i in range(3):
        p = pivot + V([615 - 29 * i, -72, 37 + 134 * i])
        line(
            "exhaust",
            b,
            "onyx",
            [
                (*(p + V([x, y, z])), r)
                for x, y, z, r in [(-112, -363, 119, 5), (49, -184, 54, 41), (86, 13, 0, 39), (55, 176, -81, 9)]
            ],
            30,
            X,
            res=(16, 18),
        )
    jewel("lock", b, (1242, 3052, 1241), Y, -F, 212, 381, "pewter")
    cut_stone(b, V([1242, 3036, 1341]), Y, -F, 101, 159)
    for sign in (1, -1):
        chase(
            shell,
            "frame",
            [
                (0.036, 0.04, 2),
                (0.25, sign * 1.22, 19),
                (0.46, sign * 1.36, 34),
                (0.75, sign * 1.19, 17),
                (0.94, 0.1, 2),
            ],
            offset=7,
            res=(20, 43),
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
