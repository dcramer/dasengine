"""Threshold. Processional lamps, chancel screen, folded roofs and halo jewels."""

from chapel import *


def shaft(p, h, b=B, width=100):
    x, y, z = p
    sweep(
        "standard lamp",
        b,
        "brass",
        [
            (x, y + t * h, z, r * width, r * width)
            for t, r in [(0, 1.32), (0.08, 1), (0.6, 0.44), (0.8, 0.61), (0.91, 1.22), (1, 0.51)]
        ],
        res=(20, 17),
    )
    lens("pearl bulb", b, "halo", (x, y + h, z), (0.65 * width, 1.26 * width, 0.65 * width), res=(16, 10))


def frame_gate():
    for s, tag in sides:
        b = "door" + tag
        for i in range(3):
            x = 174 + i * 566
            line(
                "seal arc",
                b,
                "frame" if i != 1 else "flute",
                [
                    (s * (x + u), y, -4840, r)
                    for y, u, r in [
                        (1120, 1550, 15),
                        (1700, 814, 81),
                        (2610, 170, 111),
                        (3710, 495, 86),
                        (4580, 1490, 158),
                        (5100, 2010, 6),
                    ]
                ],
                90,
                F,
                res=(24, 34),
            )
        setting(b, (s * 951, 3270, -4930), 400, 720)
        for j in range(5):
            z = -7640 + 590 * j
            h = 160 + 190 * j
            shaft((s * 3340, h, z), 871, width=77)
        line(
            "handrail",
            B,
            "frame",
            [
                (s * 3340, 1040, -7870, 26),
                (s * 3340, 1190, -7560, 54),
                (s * 3340, 1930, -5260, 54),
                (s * 3340, 1950, -4860, 25),
            ],
            45,
            Y,
            res=(16, 23),
        )
        for z, y in [(-4750, 963), (-2250, 963)]:
            line("inlaid guide", B, "frame", [(s * 1580, y, z), (s * 1580, y, z + 2200)], 22, Y, res=(10, 6))
    setting(B, (0, 5860, -5740), 550, 690)
    for j in range(36):
        x = (j - 17.5) * 73
        line(
            "fringe",
            "runner",
            "frame" if j % 3 == 0 else "runner",
            [(x, 173, -7930, 13), (x, 179, -7971, 18), (x + 11, 68, -7980, 9)],
            12,
            X,
            res=(8, 6),
        )


def choir():
    # Pitched chancel, recessed light behind vertical leaves.
    for j in range(-5, 6):
        x = 290 + j * 417
        h = 2020 - 87 * abs(j)
        p = V([x, 3410, 1480])
        lens("lancet", B, "beacon", p, (195, h, 73), res=(24, 16))
        sweep(
            "finial",
            B,
            "brass",
            [
                (x + 195, y, 1320, w, r)
                for y, w, r in [
                    (2020, 194, 146),
                    (2930, 65, 99),
                    (4050, 55, 112),
                    (5170, 173, 277),
                    (5490, 284, 321),
                ]
            ],
            lip=19,
            res=(20, 17),
        )
    setting(B, (320, 3540, 949), 680, 1230)
    for x in (-1970, 2990):
        shaft((x, 2015, 751), 628, width=117)
    for j in range(-6, 7):
        x = 500 + j * 397
        block("baluster", "flute", (x, 1430, 359), (145, 830, 171), bevel=39, res=(16, 7))
        jewel("sight", B, (x, 1650, 255), Y, F, 53, 109, "beacon")
    for s, tag in sides:
        for z in (-2220, 1260, 5460):
            x = (5130 if s == 1 and z == 1260 else 4650) * s
            block("choir ledge", "brass", (x, 2232, z), (1750, 149, 1190), bevel=63)
            shaft((x, 2300, z), 917, width=142)
            for delta, key in [(-210, "frame"), (0, "beacon"), (210, "frame")]:
                line(
                    "groin",
                    B,
                    key,
                    [
                        (s * x, y, z + delta, r)
                        for x, y, r in [
                            (5210, 2200, 38),
                            (5100, 3850, 69),
                            (4350, 4770, 125),
                            (2760, 5160, 82),
                            (75, 5410, 62),
                        ]
                    ],
                    74,
                    F,
                    res=(16, 31),
                )
        for i in range(6):
            z = -3580 + i * 1750
            if s < 0 and z > 2410:
                continue
            block("louver", "beacon", (s * 6150, 3440, z), (85, 2920, 650), bevel=41)
            for k in (-1, 1):
                sweep(
                    "flank",
                    B,
                    "frame",
                    [
                        (s * 6040, y, z + k * w, r, 83)
                        for y, w, r in [(1540, 0, 186), (2600, 260, 136), (3770, 210, 54), (5120, 0, 202)]
                    ],
                    X,
                    axis=Y,
                    res=(16, 18),
                )
    for x in range(-5, 6):
        block("joint", "frame", (x * 1000, 960, 1030), (22, 8, 11930), bevel=3, res=(12, 5))
    for i in range(11):
        block("joint", "flute", (0, 960, -4060 + 1000 * i), (12000, 9, 21), bevel=4, res=(12, 5))
    for i in range(12):
        a = i * pi / 6
        x, z = cos(a) * 987 + 1860, sin(a) * 987 + 4910
        for sign, y in ((1, 1370), (-1, 5130)):
            p = V([x, y, z])
            direction = V([cos(a), 0, sin(a)])
            sweep(
                "claw rest",
                B,
                "brass",
                [
                    (*(p + direction * u + Y * sign * h), w, w * 0.8)
                    for u, h, w in [(120, -211, 155), (62, 4, 151), (-65, 288, 98), (-301, 657, 6)]
                ],
                direction,
                axis=sign * Y,
                res=(18, 14),
            )
            lens("spark", B, "halo", p + Y * sign * 155 - direction * 94, (58, 76, 58), res=(12, 8))
    for r, w, key in [(1670, 55, "frame"), (1790, 18, "halo"), (1990, 66, "flute")]:
        band("foot ring", B, key, (1860, 967, 4910), r, w, 17, axis=Y, steps=86)


def back():
    for j in range(-6, 7):
        x = j * 890
        h = 1770 - 78 * abs(j)
        lens("window", B, "beacon", (x, 3290, 7470), (382, h, 177), res=(28, 18))
        for s, tag in sides:
            sweep(
                "blind",
                B,
                "brass",
                [
                    (x + s * w, y, 7570, r, d)
                    for y, w, r, d in [
                        (605, 243, 267, 249),
                        (1790, 260, 217, 280),
                        (3000, 423, 119, 158),
                        (4290, 287, 120, 177),
                        (5380, 13, 369, 312),
                    ]
                ],
                -F,
                axis=Y,
                lip=28,
                res=(26, 19),
            )
    for j in (-1, 1):
        block("side frame", "frame", (-6860, 2130, 3900 + j * 855), (200, 2500, 151), bevel=57)
        line("side strip", B, "beacon", [(-6970, 1250, 3900 + j * 855), (-6970, 3340, 3900 + j * 855)], 28, X)
    block("side canopy", "frame", (-7070, 3470, 3900), (1190, 241, 2310), bevel=64)
    jewel("lock", B, (-6900, 4030, 3900), Y, -X, 300, 479, "halo")


def orbitals():
    for i in range(8):
        a = i * pi * 0.25
        p = centre + V([cos(a) * 3605, sin(a) * 3605, -226])
        normal = V([cos(a), sin(a), 0])
        jewel("clutch", "wheel", p, normal, F, 211, 349, "lens")
        band("blade", "wheel", "halo", centre + F * 138, 3104, 95, 81, a + 0.134, a + 0.665, steps=22)
        band("bright sector", "glory", "halo", V([480, 361, 840]), 4960, 155, 115, a, a + 0.733, axis=Y, steps=32)
        band(
            "wide collar",
            "glory",
            "frame",
            V([480, 361, 840]),
            5290,
            104,
            152,
            a + 0.15,
            a + 0.782,
            axis=Y,
            steps=29,
        )
    band("new light", "glory", "beacon", V([480, 361, 840]), 4510, 364, 168, axis=Y, steps=144)
    band("heart light", "pulse", "halo", centre, 3340, 112, 98, steps=147)
    for i in range(12):
        a = pi * i / 6
        radial = V([cos(a), 0, sin(a)])
        for b, p, w, h in [("heart", works, 740, 1370), ("lamp", centre, 1170, 1940)]:
            line(
                "vein of light",
                b,
                "halo",
                [
                    (*(p + radial * (w * r + 6) + Y * y * h), width)
                    for y, r, width in [
                        (-0.95, 0.08, 2),
                        (-0.41, 0.78, 6),
                        (-0.12, 1, 12),
                        (0.31, 0.79, 8),
                        (0.68, 0.54, 7),
                        (0.99, 0.02, 1),
                    ]
                ],
                14,
                radial,
                axis=Y,
                res=(10, 24),
            )


def dress():
    enrich()
    complete()
    polish()
    collars()
    courses()
    frame_gate()
    choir()
    back()
    orbitals()


def enrich():
    # Radial crown plates and a second circle of glass slivers.
    for i in range(16):
        a = i * pi / 8
        band("arris", "wheel", "steel", centre + F * 181, 3710, 175, 145, a, a + 0.33, steps=19)
        band("plating", "wheel", "frame", centre + F * 257, 3720, 122, 105, a + 0.024, a + 0.314, steps=19)
        band("inset", "wheel", "lens", centre + F * 340, 3720, 64, 58, a + 0.067, a + 0.256, steps=16)
        band("inner fire", "pulse", "beacon", centre, 2660, 55, 51, a + 0.015, a + 0.38, steps=17)
        band("work crown", B, "frame", (480, 7421, 840), 3480, 203, 147, a + 0.014, a + 0.384, axis=Y, steps=16)
    for s, tag in sides:
        # Light slots in the ceiling break between three courses.
        for i in range(3):
            x = s * (626 + 1280 * i)
            block("ceiling slot", "beacon", (x, 5430, -1300), (312, 50, 7390), bevel=22, res=(18, 6))
            for j in (-1, 1):
                sweep(
                    "truss",
                    B,
                    "brass",
                    [
                        (x + j * w, y, z, r, d)
                        for w, y, z, r, d in [
                            (25, 5260, -4970, 152, 165),
                            (325, 5180, -3420, 213, 124),
                            (318, 5260, -1070, 216, 182),
                            (175, 5300, 1440, 109, 186),
                            (56, 5280, 2400, 98, 148),
                        ]
                    ],
                    -Y,
                    axis=-F,
                    lip=35,
                    res=(22, 19),
                )
    # Fluted apse and an offset wall hiding the works from the private stair.
    for j in range(-6, 7):
        x = j * 890
        lens("apse light", B, "beacon", (x, 3260, 6701), (347, 2105, 98), res=(22, 14))
        for s, _ in sides:
            line(
                "frame",
                B,
                "frame",
                [
                    (x + s * u, y, 6550, d)
                    for y, u, d in [
                        (974, 136, 73),
                        (2120, 345, 98),
                        (3020, 426, 69),
                        (4250, 313, 112),
                        (5310, 54, 103),
                    ]
                ],
                82,
                res=(14, 19),
            )
    for x in (-1790, -1190):
        for z in (4060, 5010, 5990):
            jewel("chapel stud", B, (x, 2930, z), Y, X * (-1 if x < -1400 else 1), 294, 1340, "lens")
    for z in (2110, 6600):
        block("skirting", "brass", (310, 1140, z), (4640, 386, 212), bevel=51)
        block("tracer", "beacon", (310, 1340, z), (4640, 25, 199), bevel=10)


def complete():
    for i in range(19):
        x = (i - 9) * 272 + 500
        jewel("rail stud", B, (x, 1950, 272), Y, F, 57, 74, "crystal")
        if i % 2 == 0:
            band("rail band", B, "frame", (x, 1963, 738), 152, 26, 31, axis=Y, steps=27)
    line("rail light", B, "beacon", [(-2190, 1890, 296), (3190, 1890, 296)], 17, Y, res=(12, 19))
    # A second succession of arcs below the upper receiver.
    for i in range(8):
        a = i * pi * 0.25
        band("collector", B, "brass", (1860, 4930, 4910), 1040, 163, 130, a + 0.02, a + 0.749, axis=Y, steps=18)
        band("collector", B, "halo", (1860, 4880, 4910), 873, 62, 71, a + 0.13, a + 0.62, axis=Y, steps=17)


def polish():
    for x in (-2050, 2680):
        sweep(
            "pier",
            B,
            "brass",
            [
                (x, y, 1790, w, d)
                for y, w, d in [
                    (974, 262, 287),
                    (1460, 223, 220),
                    (3600, 136, 158),
                    (4890, 222, 253),
                    (5420, 464, 428),
                ]
            ],
            res=(28, 26),
        )
        for y in (1240, 5050):
            band("capital", B, "frame", (x, y, 1790), 255, 63, 81, axis=Y, steps=37)
    for y in (1320, 2100, 4570):
        block("ogee", "frame", (300, y, 2040), (4350, 94, 119), bevel=41, res=(22, 7))
    for s, tag in sides:
        x = s * 5650
        for j in range(4):
            z = -3390 + j * 1770
            line(
                "pillar",
                B,
                "frame",
                [
                    (x, 990, z, 41),
                    (x + s * 240, 2440, z, 146),
                    (x + s * 73, 4640, z, 121),
                    (x - s * 630, 5390, z, 10),
                ],
                37,
                F,
                res=(18, 24),
            )
    # Slender lines act as an aperture. The translating lit band reappears
    # between them once per cycle.
    for r in (3200, 3460):
        band("mask", "wheel", "frame", centre + F * 184, r, 62, 47, steps=143)
    for j in range(6):
        a = pi * j / 3
        key, r = "halo", 13
        pts = []
        for t in np.linspace(0, 1, 15):
            radius = 1250 + 535 * t
            theta = a + t * 0.79
            p = centre + V([radius * cos(theta), radius * sin(theta), 190 * sin(2 * pi * t)])
            pts.append((*p, 1 + r * sin(pi * t)))
        line("corona", "wheel", key, pts, 14, F, res=(10, 27))
    # Tack the cords down with fine loops on the last tread.
    for j in range(17):
        x = (j - 8) * 151
        line(
            "corded hem",
            "runner",
            "frame",
            [(x - 67, 184, -7925, 4), (x - 16, 189, -7855, 9), (x + 25, 188, -7845, 8), (x + 67, 184, -7925, 4)],
            8,
            Y,
            res=(10, 14),
        )


def collars():
    # Tied roll with a pair of brass ferrules. Hide in the plinth at rest.
    for x in (-1240, -870, 870, 1240):
        circlet("band", "roll", "frame", (x, 510, -3800), X, 221, 27, Y)
    for s, tag in sides:
        form.side = s
        x = 1400
        lens("end stop", "roll", "brass", (x, 510, -3800), (226, 87, 226), X, Y, res=(24, 12))
        cut_stone("roll", V([x + 88, 510, -3800]), Y, X, 108, 108)
    form.side = 1


def courses():
    # Individual pieces of cut stone under the inlaid grid. The centres are
    # two metres apart so a repeated material stays crisp along the aisle.
    for j in range(-3, 4):
        for k in range(-2, 4):
            x = 2000 * j
            block(
                "flagstone",
                "travertine",
                (x if abs(j) < 3 else 5530 * np.sign(j), 937, k * 2000 - 60),
                (1992 if abs(j) < 3 else 1052, 46, 1992),
                bevel=11,
                res=(20, 6),
                power=22,
            )
    for s, tag in sides:
        for j in range(5):
            # Ferrules on the lamp standards.
            z = -7640 + 590 * j
            for delta, r in [(390, 51), (712, 74)]:
                band("lamp ferrule", B, "frame", (s * 3340, 160 + 190 * j + delta, z), r, 18, 22, axis=Y, steps=18)
    for x in (-1970, 2990):
        for height, r in [(2380, 61), (2450, 74), (2530, 108)]:
            band("cup", B, "frame", (x, height, 751), r, 24, 19, axis=Y, steps=29)
    # A pierced backing to the counter, with a dark raised stone on each facet.
    for j in range(11):
        x = 290 + j * 417 - 2085
        lens("stop", B, "steel", (x, 2350, 1386), (99, 232, 102), res=(18, 12))
        cut_stone(B, V([x, 2350, 1291]), Y, F, 65, 124)
