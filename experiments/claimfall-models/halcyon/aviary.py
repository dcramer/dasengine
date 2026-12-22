"""Open pilot's saddle, wing drive, lifting lens and the silk at the tips."""

import form
from form import *


def cockpit(b):
    # Floating longitudinal vanes over the rotor races.
    for i in range(8):
        a = (i + 0.5) * pi / 4
        n = X * cos(a) + Y * sin(a)
        line(
            "key",
            "ring",
            "brass",
            [
                (*(n * r - F * z), w, h)
                for z, r, w, h in [
                    (-183, 846, 9, 7),
                    (-77, 896, 64, 34),
                    (185, 924, 109, 49),
                    (438, 877, 81, 33),
                    (551, 824, 5, 7),
                ]
            ],
            36,
            n,
            axis=-F,
            lip=16,
            res=(32, 30),
        )
    # Frame the windshield with the same split return as the duelist's gorget.
    for sign in (-1, 1):
        form.side = sign
        sweep(
            "winglet",
            b,
            "pewter",
            [
                (113, 132, -3357, 4, 6),
                (271, 152, -2954, 58, 27),
                (428, 179, -2533, 109, 63),
                (419, 264, -2155, 83, 49),
                (342, 361, -1863, 3, 4),
            ],
            Y,
            axis=-F,
            lip=19,
            res=(36, 26),
        )
        line(
            "chase",
            b,
            "frame",
            [
                (109, 126, -3314, 3),
                (286, 164, -2944, 13),
                (441, 231, -2532, 21),
                (416, 305, -2155, 19),
                (338, 365, -1861, 2),
            ],
            16,
            Y,
            res=(20, 27),
        )
    form.side = 1
    # A shallow bucket set down into the keel. Only the upper body shows.
    for mat, y, w, h in [("frame", 149, 418, 177), ("steel", 202, 374, 152), ("onyx", 253, 341, 111)]:
        lens("bath", b, mat, (0, y, -1740), (w, 791, h), -F, Y, (60, 33))
    lens("seat", b, "suit", (0, 419, -1374), (261, 365, 168), Y, F, (40, 28))
    pilot = bone("pilot", b, (0, 337, -1605))
    sweep(
        "torso",
        pilot,
        "suit",
        [
            (0, 260, -1666, 135, 126),
            (0, 418, -1609, 178, 135),
            (0, 594, -1577, 249, 151),
            (0, 701, -1556, 163, 102),
        ],
        axis=Y,
        res=(44, 27),
    )
    jewel("breast", pilot, (0, 522, -1719), Y, F, 175, 194, "brass")
    lens("collar", pilot, "steel", (0, 693, -1567), (145, 68, 133), Y, F, (38, 22))
    head = bone("helm", pilot, (0, 695, -1584))
    sweep(
        "helm",
        head,
        "brass",
        [
            (0, 678, -1621, 31, 61),
            (0, 781, -1598, 103, 175),
            (0, 883, -1552, 124, 196),
            (0, 969, -1414, 90, 233),
            (0, 1028, -1097, 6, 15),
        ],
        F,
        axis=Y,
        lip=18,
        res=(56, 39),
    )
    jewel("visor", head, (0, 821, -1753), Y, F, 101, 139, "steel")
    jewel("brow lock", head, (0, 905, -1789), Y, F, 31, 70, "flute")
    cut_stone(head, V([0, 905, -1810]), Y, F, 17, 26)
    sweep(
        "windscreen",
        b,
        "crystal",
        [
            (0, 130, -2651, 48, 35),
            (0, 298, -2419, 272, 114),
            (0, 493, -2214, 311, 87),
            (0, 553, -2059, 216, 44),
            (0, 625, -2001, 42, 11),
        ],
        F,
        axis=Y,
        bow=0.26,
        lip=27,
        res=(64, 33),
    )
    for s in (-1, 1):
        form.side = s
        line(
            "sight",
            head,
            "eye",
            [(11, 824, -1823, 2), (36, 833, -1814, 12), (61, 849, -1798, 10), (79, 862, -1776, 2)],
            11,
            F,
            res=(20, 22),
        )
        line(
            "brow",
            head,
            "frame",
            [
                (0, 897, -1799, 9),
                (59, 891, -1783, 11),
                (114, 916, -1646, 18),
                (79, 977, -1368, 8),
                (32, 1004, -1184, 1),
            ],
            14,
            X,
            res=(22, 29),
        )
        line(
            "cheek",
            head,
            "pewter",
            [(12, 695, -1740, 1), (63, 752, -1761, 14), (95, 812, -1741, 16), (109, 883, -1591, 4)],
            14,
            X,
            res=(20, 28),
        )
        jewel("ear", head, (109, 848, -1541), (0, 0.33, 1), X, 63, 119, "pewter")
        line(
            "sleeve",
            pilot,
            "suit",
            [
                (181, 604, -1575, 92),
                (251, 555, -1615, 90),
                (269, 410, -1712, 69),
                (214, 423, -1857, 62),
                (191, 511, -1951, 42),
            ],
            67,
            X,
            res=(30, 27),
        )
        for i in range(3):
            line(
                "pauldron",
                pilot,
                "frame",
                [
                    (174, 615 + i * 25, -1687, 1),
                    (245, 596 + i * 28, -1685, 9),
                    (328, 574 + i * 33, -1617, 13),
                    (317, 551 + i * 31, -1497, 4),
                ],
                11,
                Y,
                res=(14, 21),
            )
        lens("guard", pilot, "brass", (229, 624, -1577), (109, 158, 127), Y, F, (36, 23))
        line("lever", b, "pewter", [(185, 291, -1801, 39), (185, 409, -1937, 25), (185, 557, -1940, 21)], 30, X)
        lens("mitt", pilot, "steel", (185, 506, -1946), (47, 58, 53), Y, F, (24, 16))
        for i in range(3):
            lens("grip", pilot, "brass", (190, 482 + i * 21, -1986), (35, 12, 17), Y, F, (20, 11))
        line(
            "canopy",
            b,
            "frame",
            [
                (118, 44, -2777, 7),
                (329, 238, -2461, 58),
                (351, 424, -2189, 51),
                (274, 549, -2014, 45),
                (84, 634, -1929, 14),
            ],
            48,
            X,
            res=(28, 31),
        )
        line(
            "coaming",
            b,
            "flute",
            [
                (169, 214, -2521, 7),
                (369, 322, -2138, 49),
                (402, 328, -1713, 69),
                (366, 503, -1340, 72),
                (294, 684, -1041, 28),
            ],
            62,
            Y,
            res=(32, 34),
        )
        for j in range(5):
            p = V([371 + 11 * cos(j), 382, -1994 + j * 90])
            lens("lamp", b, "eye" if j == 2 else "pewter", p, (17, 18, 29), Y, F, (16, 11))
    form.side = 1
    # Coaxial trim vanes behind the tail needle.
    for s in (-1, 1):
        form.side = s
        line(
            "tail return",
            b,
            "frame",
            [
                (164, -52, 2067, 8),
                (311, -149, 2374, 91),
                (232, -143, 2779, 98),
                (98, -66, 3079, 41),
                (17, -41, 3236, 2),
            ],
            48,
            X,
            lip=14,
            res=(26, 27),
        )
        line(
            "tail light",
            b,
            "beacon",
            [
                (341, 597, 1356, 3),
                (352, 722, 1912, 23),
                (251, 822, 2498, 27),
                (96, 1032, 3381, 12),
                (56, 1089, 3818, 1),
            ],
            17,
            X,
            res=(20, 34),
        )
    form.side = 1
    jewel("exhaust port", b, (0, 74, 2921), Y, -F, 142, 216, "steel")
    lens("ion", b, "beacon", (0, 52, 3018), (68, 99, 40), Y, F, (32, 20))
    # Gimballed iris under the forward keel.
    p = V([0, -733, -1033])
    lens("well", b, "onyx", p, (363, 124, 363), -Y, F, (56, 26))
    for d, r, k, w in [
        (45, 344, "frame", 32),
        (101, 297, "steel", 37),
        (121, 245, "beacon", 16),
        (143, 207, "frame", 18),
    ]:
        circlet("band", b, k, p - Y * d, Y, r, w)
    tube = bone("collector", b, p)
    for i in range(3):
        circlet("crown", tube, ("steel", "beacon", "frame")[i], p + Y * (159 - i * 96), Y, 184, 27)
    sweep(
        "core",
        tube,
        "eye",
        [(0, y, -1033, r, r) for y, r in [(-492, 77), (-643, 127), (-811, 82), (-930, 7)]],
        F,
        axis=-Y,
        res=(42, 32),
    )
    lens("collector", tube, "beacon", p - Y * 126, (191, 98, 191), Y, F, (40, 25))
    cut_stone(tube, p - Y * 202, F, -Y, 100, 100)
    for i in range(12):
        n = X * sin(i * pi / 6) + F * cos(i * pi / 6)
        jewel("leaf", b, p - Y * 144 + n * 269, n, -Y, 42, 79, "brass")


def thrust(b):
    p = V([1250, 155, 3113])
    for z, r, key, w in [
        (0, 301, "steel", 42),
        (61, 275, "frame", 29),
        (119, 244, "steel", 42),
        (137, 202, "beacon", 24),
        (136, 146, "pewter", 18),
    ]:
        circlet("crown", b, key, p - F * z, F, r, w, Y)
    lens("exhaust", b, "eye", p - F * 112, (146, 69, 146), F, Y, (40, 21))
    for i in range(10):
        n = X * cos(i * pi / 5) + Y * sin(i * pi / 5)
        line(
            "petal",
            b,
            "brass",
            [
                (*(p + n * r - F * z), w, h)
                for z, r, w, h in [(-407, 323, 22, 16), (-175, 332, 73, 38), (60, 297, 69, 36), (292, 236, 4, 2)]
            ],
            33,
            n,
            axis=-F,
            lip=13,
            res=(26, 26),
        )
    for j in range(5):
        n = X * sin(j * 2 * pi / 5) + Y * cos(j * 2 * pi / 5)
        line(
            "jet fringe",
            b,
            "beacon",
            [(*(p + n * d - F * z), w) for z, d, w in [(123, 71, 4), (213, 114, 28), (343, 92, 19), (654, 54, 2)]],
            18,
            n,
            axis=-F,
            res=(18, 22),
        )
    line(
        "wake",
        b,
        "beacon",
        [(1250, 155, 3241, 42), (1254, 155, 3423, 74), (1259, 158, 3724, 32), (1264, 164, 3957, 1)],
        27,
        X,
        axis=-F,
        res=(32, 24),
    )


def feathers(b, surface, tag):
    # A gap between coaxial couplings shows the illuminated carrier.
    for x, r, key, w in [
        (968, 299, "steel", 31),
        (1004, 249, "beacon", 19),
        (1080, 257, "beacon", 19),
        (1120, 294, "frame", 32),
    ]:
        circlet("band", b, key, (x, 0, 201), X, r, w, Y)
    for top in (1, -1):
        p = V([1440, top * 464 + 107, 243])
        lens("seat ring", b, "flute", p - Y * top * 83, (311, 119, 349), Y, F, (52, 24))
        lens("bearing", b, "steel", p, (272, 64, 315), Y, F, (44, 22))
        for d, r, key, w in [
            (24, 251, "frame", 18),
            (51, 198, "onyx", 26),
            (69, 166, "pewter", 15),
            (89, 121, "beacon", 15),
        ]:
            circlet("crown", b, key, p + Y * top * d, Y, r, w)
        cut_stone(b, p + Y * top * 103, F, Y * top, 95, 113)
        for j in range(9):
            n = F * cos((j + 0.5) * pi * 2 / 9) + X * sin((j + 0.5) * pi * 2 / 9)
            line(
                "spring",
                b,
                "flute",
                [
                    (*(p + n * r + top * Y * d), w)
                    for r, d, w in [(132, 84, 1), (161, 87, 7), (192, 75, 12), (249, 36, 3)]
                ],
                10,
                Y,
                axis=n,
                res=(14, 13),
            )
        for i in range(9):
            n = F * cos(i * pi * 2 / 9) + X * sin(i * pi * 2 / 9)
            lens("pin", b, "brass", p + Y * top * 96 + n * 199, (22, 18, 26), Y, n, (18, 11))
            lens("pin seat", b, "steel", p + Y * top * 111 + n * 199, (9, 4, 10), Y, n, (12, 8))
    for sign in (1, -1):
        # Polished margin and luminous channel set back from the cutting edge.
        chase(
            surface,
            "beacon",
            [
                (0.14, sign * 1.03, 2),
                (0.33, sign * 1.178, 22),
                (0.573, sign * 1.167, 15),
                (0.751, sign * 0.932, 11),
                (0.926, sign * 0.496, 1),
            ],
            offset=8,
            res=(20, 74),
        )
    for sign in (1, -1):
        chase(
            surface,
            "frame",
            [
                (0.042, sign * 0.3, 2),
                (0.26, sign * 1.35, 33),
                (0.56, sign * 1.26, 29),
                (0.79, sign * 1.11, 21),
                (0.967, sign * 0.36, 2),
            ],
            offset=7,
            res=(20, 68),
        )
        chase(
            surface,
            "beacon",
            [
                (0.08, sign * 2.12, 6),
                (0.26, sign * 1.94, 38),
                (0.54, sign * 1.98, 46),
                (0.82, sign * 2.25, 23),
                (0.94, sign * 2.48, 3),
            ],
            offset=5,
            res=(18, 63),
        )
    sweep(
        "quill",
        b,
        "frame",
        [(2327, -61, 261, 4, 6), (2632, 5, 416, 112, 94), (2795, 134, 581, 128, 101), (3049, 289, 902, 4, 3)],
        Y,
        axis=-F,
        lip=21,
        res=(32, 24),
    )
    line(
        "rail",
        b,
        "steel",
        [(1402, -269, 328, 168), (1473, -299, -355, 136), (1494, -319, -1036, 158), (1506, -341, -1436, 102)],
        153,
        Y,
        axis=F,
        lip=31,
        res=(42, 34),
    )
    for z, r in [(975, 153), (1031, 158), (1348, 122), (1422, 105)]:
        circlet("band", b, "frame", (1499, -329, -z), F, r, 22, Y)
    lens("bore", b, "beacon", (1506, -341, -1441), (74, 36, 74), F, Y, (34, 21))
    # Long, torsionally flexible ribbon. The seam and selvage follow the cloth.
    p = V([4302, -346, -2560])
    lens("spool", b, "flute", p, (113, 111, 162), Y, F, (32, 21))
    circlet("band", b, "frame", p + Y * 39, Y, 99, 13)
    parent = b
    for j in range(6):
        parent = bone("silk" + str(j) + tag, parent, p + V([16, -21, 429 * j]))

    def fold(pts, t, a):
        pts[:, :, 0] += 47 * sin(11 * t) + 14 * sin(21 * t)
        pts[:, :, 1] += 69 * sin(15 * t + 0.6) + 18 * sin(19 * t + a) + 13 * sin(6 * a + 9 * t)

    sweep(
        "ribbon",
        "silk0" + tag,
        "cloth",
        [
            (*(p + V([2 - 71 * sin(6 * q) - 121 * q, -45 - 367 * q, 2574 * q])), w * 1.6, 7)
            for q, w in [(0, 52), (0.12, 91), (0.37, 75), (0.64, 84), (0.78, 64), (0.96, 45), (1, 4)]
        ],
        Y,
        axis=-F,
        detail=fold,
        res=(48, 79),
    )
