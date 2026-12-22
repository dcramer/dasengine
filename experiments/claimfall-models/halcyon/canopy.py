"""The watch housing, blink plume, and fluted lance."""

import form
from form import *


def clockwork(b, hood, eye, lance, root, d, plume):
    # Waist bellows between the steering yoke and suspended hood.
    for i in range(5):
        p = [0, 1215 + 43 * i, 59]
        circlet("fold", b, "seal", p, Y, 238 - 14 * i, 19)
    for side in (1, -1):
        form.side = side
        sweep(
            "cheek",
            hood,
            "steel",
            [
                (47, 1316, -611, 3, 2),
                (117, 1488, -631, 92, 51),
                (183, 1676, -647, 97, 100),
                (191, 1932, -491, 89, 93),
                (120, 2177, -332, 15, 11),
            ],
            (0.55, 0.1, -1),
            axis=Y,
            bow=0.4,
            lip=16,
            res=(42, 33),
        )
        line(
            "orbital",
            hood,
            "silver",
            [
                (0, 1621, -797, 2),
                (85, 1634, -796, 17),
                (164, 1680, -745, 19),
                (205, 1798, -697, 26),
                (172, 1928, -671, 12),
                (138, 2048, -587, 1),
            ],
            10,
            X,
            res=(20, 38),
        )
        lid = sweep(
            "lid",
            hood,
            "steel",
            [
                (2, 1761, -810, 5, 5),
                (92, 1786, -766, 56, 46),
                (180, 1823, -687, 43, 63),
                (225, 1893, -530, 21, 42),
                (230, 1991, -440, 1, 1),
            ],
            Y,
            axis=(1, 0.35, 0.9),
            lip=11,
            res=(34, 26),
        )
        for a in (-0.68, -0.4):
            chase(
                lid,
                "silver",
                [(0.06, a * 0.4, 0.2), (0.22, a, 3.6), (0.39, a * 1.2, 2.1), (0.59, a * 0.7, 0.3)],
                offset=1,
                res=(14, 26),
            )
        line(
            "lash",
            hood,
            "frame",
            [
                (2, 1745, -823, 1),
                (56, 1747, -817, 7),
                (127, 1741, -781, 8),
                (174, 1772, -739, 4),
                (198, 1790, -692, 0.5),
            ],
            4,
            Y,
            res=(14, 27),
        )
        sweep(
            "temple",
            hood,
            "pewter",
            [
                (109, 1797, -644, 2, 2),
                (160, 2010, -557, 113, 83),
                (161, 2247, -436, 131, 91),
                (119, 2440, -239, 116, 85),
                (66, 2620, 20, 64, 41),
                (50, 2760, 359, 1, 1),
            ],
            (0.59, 0.1, -1),
            axis=Y,
            bow=0.42,
            lip=14,
            res=(42, 38),
        )
        # Nested scales bridge the socket at the base of the lance.
        sweep(
            "yoke",
            b,
            "pewter",
            [
                (76, 724, -42, 2, 2),
                (204, 890, -153, 111, 67),
                (249, 1080, -134, 129, 119),
                (216, 1196, -54, 104, 64),
                (284, 1418, 41, 1, 1),
            ],
            (0.9, 0, -1),
            axis=Y,
            lip=13,
            bow=0.39,
            res=(38, 27),
        )
        for i in range(3):
            sweep(
                "shutter",
                hood,
                "steel",
                [
                    (20, 1456 + 196 * i, 245 + 42 * i, 3, 3),
                    (113, 1598 + 196 * i, 331 + 39 * i, 112, 44),
                    (195, 1763 + 196 * i, 346 + 46 * i, 119, 66),
                    (240, 1962 + 186 * i, 284 + 42 * i, 2, 2),
                ],
                (0.24, 0, 1),
                axis=Y,
                bow=0.5,
                lip=12,
                res=(40, 24),
            )
    form.side = 1
    sweep(
        "visor",
        hood,
        "steel",
        [
            (0, 1763, -778, 2, 2),
            (0, 1871, -742, 109, 69),
            (0, 2042, -643, 149, 89),
            (0, 2223, -515, 104, 83),
            (0, 2407, -331, 56, 57),
            (0, 2583, -90, 1, 1),
        ],
        F,
        axis=Y,
        bow=0.34,
        lip=14,
        res=(46, 34),
    )
    jewel("forehead", hood, (0, 2024, -725), (0, 0.88, 0.48), (0, 0.48, -0.88), 64, 151)
    lens("orbit", hood, "onyx", (0, 1699, -742), (168, 103, 76), res=(48, 24))
    lens("lens", eye, "crystal", (0, 1698, -774), (142, 85, 46), res=(44, 25))
    # Radial divisions are leaves under the outer race. The slit sits
    # above the light so the entire optic can retract into the socket.
    lens("pupil", eye, "onyx", (0, 1694, -828), (18, 48, 10), res=(36, 22))
    lens("catchlight", eye, "silver", (-6, 1713, -837), (3, 14, 2), res=(16, 12))
    for key, w, h, z, r in [
        ("onyx", 119, 65, -806, 13),
        ("pewter", 114, 62, -815, 6),
        ("frame", 108, 57, -817, 2.6),
    ]:
        line(
            "iris ring",
            eye,
            key,
            [(w * cos(a), 1694 + h * sin(a), z) for a in np.linspace(0, 2 * pi, 33)],
            r,
            F,
            loop=True,
            res=(14, 60),
        )
    for i in range(22):
        a = i * 2 * pi / 22
        line(
            "iris leaf",
            eye,
            "steel",
            [
                (*(V([0, 1694, -799]) + V([w * cos(a + o), h * sin(a + o), z])), r)
                for w, h, o, z, r in [
                    (148, 80, 0.29, 20, 1),
                    (132, 73, 0.21, -1, 7),
                    (125, 68, 0.094, -10, 6),
                    (115, 60, 0, -13, 2),
                ]
            ],
            4,
            F,
            res=(12, 14),
        )
    for side in (-1, 1):
        line(
            "mandible",
            hood,
            "pewter",
            [
                (side * x, y, z, w, h)
                for x, y, z, w, h in [
                    (182, 1679, -712, 2, 2),
                    (121, 1624, -750, 22, 35),
                    (61, 1562, -754, 32, 34),
                    (29, 1447, -699, 20, 24),
                    (13, 1313, -575, 2, 2),
                ]
            ],
            5,
            F,
            res=(24, 24),
        )
    sweep(
        "stern",
        b,
        "pewter",
        [
            (0, 749, 213, 3, 2),
            (0, 904, 349, 177, 82),
            (0, 1039, 403, 223, 99),
            (0, 1144, 357, 162, 83),
            (0, 1292, 241, 18, 8),
        ],
        -F,
        axis=Y,
        bow=0.37,
        lip=17,
        res=(42, 30),
    )
    jewel("bearing cover", b, (0, 1015, 495), Y, -F, 70, 133)
    # Inset access plate behind the mantle, keyway under the latch.
    sweep(
        "hatch",
        hood,
        "pewter",
        [
            (0, 1533, 288, 5, 4),
            (0, 1768, 376, 175, 73),
            (0, 2074, 443, 264, 102),
            (0, 2329, 435, 230, 97),
            (0, 2533, 433, 147, 54),
            (0, 2721, 441, 2, 2),
        ],
        -F,
        axis=Y,
        lip=19,
        bow=0.35,
        res=(56, 42),
    )
    jewel("latch", hood, (0, 2080, 537), Y, -F, 97, 303)
    for z, r in [(387, 159), (423, 142), (465, 123)]:
        circlet("choke", lance, "steel" if z != 423 else "frame", root + d * (z - 220), d, r, 15, Y)
    up = unit(np.cross(d, X))
    for n in range(3):
        a = n * 2 * pi / 3
        face = cos(a) * up + sin(a) * X
        shell = sweep(
            "lancet",
            lance,
            "steel",
            [
                (*(root + d * z + face * h), r, w)
                for z, h, r, w in [
                    (157, 111, 4, 4),
                    (306, 102, 73, 49),
                    (513, 80, 62, 41),
                    (699, 98, 59, 38),
                    (833, 92, 42, 19),
                    (1050, 68, 2, 2),
                ]
            ],
            face,
            axis=d,
            bow=0.43,
            lip=10,
            res=(36, 33),
        )
        chase(
            shell,
            "silver",
            [(0.055, 0.12, 1), (0.34, 0.42, 8), (0.64, -0.31, 7), (0.94, 0, 0.4)],
            offset=1,
            res=(12, 30),
        )
        jewel("fork", lance, root + face * 128 + d * 563, d, face, 32, 169, "crystal")
        for side in (-1, 1):
            chase(
                shell,
                "pewter",
                [
                    (0.16, 0.19 * side, 0.3),
                    (0.28, 0.64 * side, 4),
                    (0.45, 0.83 * side, 6),
                    (0.63, 0.73 * side, 5),
                    (0.77, 0.29 * side, 1.6),
                    (0.873, 0.14 * side, 0.15),
                ],
                offset=1,
                res=(14, 30),
            )
            for i in range(3):
                t = 0.19 + i * 0.045
                chase(
                    shell,
                    "onyx",
                    [(t, 0.77 * side, 1), (t + 0.03, 0.61 * side, 3), (t + 0.04, 0.32 * side, 0.3)],
                    res=(10, 10),
                )
    # Quill and overlaid vanes bend together using rest Z along the feather.
    line(
        "rachis",
        plume,
        "silver",
        [(0, 2656, 311, 21), (0, 2837, 446, 14), (0, 2967, 692, 11), (0, 2988, 876, 8), (0, 2933, 1166, 0.2)],
        9,
        X,
        res=(18, 32),
    )
    for s in (-1, 1):
        for i in range(13):
            z = 486 + 41 * i
            t = (z - 400) / 720
            y = 2807 + 151 * sin(pi * t * 0.746)
            reach = 0.71 + 0.4 * sin(t * pi)
            sweep(
                "barb",
                plume,
                "pewter" if i % 3 == 0 else "steel",
                [
                    (s * x * reach, y + v * reach, z + k * reach, w * reach, h)
                    for x, v, k, w, h in [
                        (3, -14, 0, 3, 3),
                        (62, 9, 51, 34, 11),
                        (108, -18, 124, 29, 9),
                        (128, -39, 201, 14, 6),
                        (118, -42 + 24 * t, 249, 1, 1),
                    ]
                ],
                Y,
                axis=(s * 0.42, -0.12, 1),
                lip=4,
                res=(20, 14),
            )


def mantle(shell):
    # Long paired rails form the lip on each valve. One vent cluster
    # in the trailing return, leaving most of the side field calm.
    for side in (-1, 1):
        path = [
            (0.038, side * 0.21, 1),
            (0.18, side * 0.99, 22),
            (0.393, side * 1.34, 33),
            (0.623, side * 1.28, 28),
            (0.79, side * 0.82, 14),
            (0.971, side * 0.28, 1),
        ]
        chase(shell, "steel", path, offset=4, res=(24, 52))
        chase(shell, "silver", [(t, a, w * 0.38) for t, a, w in path], offset=23, res=(14, 52))
    # Narrowing tongue between the pearl field and the cold outer rail.
    for sign in (-1, 1):
        track = [(0.105, 0.36, 1), (0.27, 0.96, 27), (0.488, 1.136, 39), (0.664, 1.03, 25), (0.852, 0.46, 2)]
        chase(shell, "pewter", [(t, sign * a, w) for t, a, w in track], offset=3, res=(20, 44))
        chase(shell, "onyx", [(t, sign * (a - 0.09), w * 0.23) for t, a, w in track], offset=8, res=(14, 44))
    for i in range(5):
        t = 0.36 + i * 0.041
        path = [(t - 0.048, 1.811, 1), (t - 0.015, 1.665, 12), (t, 1.551, 16), (t + 0.011, 1.39, 1)]
        chase(shell, "onyx", path, offset=1, res=(12, 14))
    sweep(
        "fin",
        "hood",
        "steel",
        [
            (104, 1368, 276, 2, 2),
            (251, 1643, 312, 146, 74),
            (313, 1895, 368, 178, 102),
            (335, 2189, 382, 128, 67),
            (246, 2459, 384, 65, 44),
            (156, 2672, 518, 3, 3),
        ],
        (0.89, 0, 1),
        axis=Y,
        lip=14,
        bow=0.31,
        res=(42, 36),
    )
