"""Keeper of small scratches. Millimetres, facing -Z."""

from chapel import *
from facade import cut

eye = V([0, 904, -337])


def make():
    bone("heart", B, (0, 927, 0))
    bone("focus", "heart", eye)
    bone("impeller", "heart", (0, 924, 313))
    lens("core", "heart", "steel", (0, 921, 8), (332, 297, 433), res=(68, 54))
    # Pointed chin shields the polishing carriage.
    sweep(
        "jaw",
        "heart",
        "brass",
        [
            (0, 751, -466, 4, 5),
            (0, 707, -345, 161, 60),
            (0, 645, -195, 174, 84),
            (0, 671, 58, 233, 90),
            (0, 779, 332, 153, 64),
            (0, 849, 431, 4, 5),
        ],
        -Y,
        lip=16,
        res=(60, 43),
    )
    crest = sweep(
        "crown",
        "heart",
        "brass",
        [
            (0, 1051, -512, 3, 5),
            (0, 1118, -365, 143, 73),
            (0, 1210, -107, 186, 87),
            (0, 1326, 136, 103, 83),
            (0, 1450, 334, 34, 37),
            (0, 1492, 428, 2, 3),
        ],
        Y,
        lip=16,
        res=(72, 63),
    )
    sweep(
        "awl",
        "heart",
        "frame",
        [(0, 1112, -318, 77, 58), (0, 1149, 31, 184, 96), (0, 1123, 325, 122, 91), (0, 1057, 608, 2, 3)],
        Y,
        res=(52, 42),
    )
    # The rotating iris is carried inside an unmoving cowl.
    lens("iris", "focus", "aether", (0, 904, -418), (174, 116, 174), F, Y, res=(70, 40))
    for z, r, w, h, key in [
        (-359, 200, 50, 68, "brass"),
        (-405, 185, 29, 27, "frame"),
        (-437, 171, 16, 25, "steel"),
        (-451, 163, 8, 17, "beacon"),
        (-503, 99, 13, 19, "flute"),
        (-514, 83, 8, 13, "frame"),
    ]:
        band("bezels", "focus", key, (0, 904, z), r, w, h, steps=80)
    lens("pupil", "focus", "onyx", (0, 904, -519), (76, 34, 76), F, Y, res=(52, 30))
    lens("star", "focus", "halo", (0, 904, -547), (31, 9, 50), F, Y, res=(48, 24))
    for s, tag in sides:
        form.side = s
        b = bone("fin" + tag, "heart", (311, 855, 12))
        lens("rotor", "heart", "steel", (281, 899, 14), (225, 93, 225), X, Y, res=(56, 40))
        wing = sweep(
            "vane",
            b,
            "brass",
            [
                (275, 889, -91, 82, 45),
                (396, 809, -102, 139, 67),
                (505, 724, -144, 122, 54),
                (547, 653, -212, 68, 36),
                (576, 600, -312, 3, 4),
            ],
            unit(Y + X),
            lip=9,
            res=(56, 44),
        )
        shell = sweep(
            "hood",
            "heart",
            "brass",
            [
                (119, 996, -415, 7, 6),
                (232, 1044, -301, 112, 94),
                (243, 1063, -70, 172, 119),
                (241, 1054, 144, 143, 109),
                (223, 1040, 332, 85, 67),
                (211, 1096, 480, 2, 3),
            ],
            unit(Y + 0.76 * X),
            lip=11,
            res=(64, 50),
        )
        for x, r, w, key in [
            (338, 164, 30, "flute"),
            (365, 151, 26, "brass"),
            (386, 129, 15, "frame"),
            (402, 101, 14, "lens"),
        ]:
            circlet("bearing", "heart", key, (x, 916, 0), X, r, w, Y)
        lens("pivot", "heart", "brass", (394, 916, 0), (94, 45, 94), X, Y, res=(42, 24))
        if not grey:
            field(shell, 0.064, 0.956, 1.12, "pinion", 0.39)
            for j in (-1, 1):
                chase(
                    shell,
                    "frame",
                    [(0.09, 0.15 * j, 1), (0.28, 0.93 * j, 8), (0.66, 1.11 * j, 7), (0.936, 0.38 * j, 1)],
                    offset=6,
                    res=(16, 34),
                )
            for j in range(4):
                t = 0.27 + j * 0.085
                chase(wing, "flute", [(t, -0.83, 0.5), (t + 0.007, -0.61, 5), (t + 0.012, -0.31, 0.5)], offset=1)
            for j in range(5):
                chase(
                    shell,
                    "steel",
                    [(0.38 + 0.067 * j, 1.344, 1), (0.389 + 0.067 * j, 1.55, 5), (0.402 + 0.067 * j, 2.12, 2)],
                    offset=1,
                    res=(12, 16),
                )
            for k in (-1, 1):
                chase(
                    wing,
                    "frame",
                    [(0.045, k * 0.81, 2), (0.38, k * 1.02, 9), (0.71, k * 0.78, 6), (0.953, k * 0.08, 0.4)],
                    offset=1.6,
                )
            chase(wing, "lens", [(0.18, 0, 2), (0.35, 0.12, 14), (0.74, -0.14, 7), (0.927, 0, 0.6)], offset=2)
            cut_stone("heart", V([436, 916, 0]), Y, X, 41, 68)
            for i in range(7):
                a = pi * 0.37 + i * 0.24
                p = V([373, 916 + 154 * cos(a), 154 * sin(a)])
                lens("pawl", "heart", "steel", p, (9, 19, 11), X, Y, res=(14, 9))
    form.side = 1
    if grey:
        return
    for sign in [-1, 1]:
        chase(
            crest,
            "frame",
            [
                (0.012, sign * 0.09, 0.6),
                (0.29, sign * 0.91, 13),
                (0.64, sign * 0.73, 8),
                (0.974, sign * 0.12, 0.3),
            ],
            offset=2,
            res=(18, 38),
        )
        chase(
            crest,
            "flute",
            [(0.067, sign * 0.12, 0.3), (0.32, sign * 0.73, 5), (0.81, sign * 0.34, 1)],
            offset=0.35,
            res=(16, 42),
        )
    chase(crest, "frame", [(0.018, 0, 2), (0.364, 0, 9), (0.885, 0, 2)], offset=1)
    for sign in [-1, 1]:
        for j in range(5):
            t = 0.37 + 0.065 * j
            chase(
                crest,
                "steel",
                [(t, sign * 1.30, 1), (t + 0.014, sign * 1.63, 7), (t + 0.038, sign * 2.40, 1)],
                offset=1,
            )
    for i in range(18):
        a = i * pi / 9
        band("iris facets", "focus", "beacon", (0, 904, -532), 64, 9, 9, a, a + 0.26, steps=7)
    for i in range(24):
        a = pi * i / 12
        band(
            "iris tooth", "focus", "frame" if i % 3 else "halo", (0, 904, -485), 134, 16, 6, a, a + 0.119, steps=8
        )
    for i in range(8):
        a = i * pi / 4
        band("rotor foil", "impeller", "frame", (0, 927, 347), 220, 33, 35, a, a + 0.69, steps=20)
        band("efflux", "impeller", "beacon", (0, 927, 371), 181, 20, 21, a, a + 0.58, steps=19)
    for z, r, w, key in [
        (376, 157, 20, "steel"),
        (400, 139, 14, "brass"),
        (428, 111, 10, "lens"),
        (446, 83, 13, "frame"),
    ]:
        band("tail", "heart", key, (0, 927, z), r, w, 27, steps=66)
    lens("turbine", "impeller", "aether", (0, 927, 429), (77, 29, 77), F, Y)
    # Three nested slides and a felt buff on a separate eccentric.
    for i in range(3):
        b = bone("slide" + str(i), "heart", (0, 688, -311))
        line(
            "slide",
            b,
            "steel" if i % 2 else "frame",
            [(0, 688, -233), (0, 688, -403)],
            54 - i * 12,
            Y,
            res=(32, 16),
        )
        band("collar", b, "brass", (0, 688, -393), 56 - 12 * i, 8, 14, steps=42)
    b = bone("buff", "heart", (0, 688, -437))
    for z, r, w, key in [(-418, 72, 14, "flute"), (-435, 90, 18, "frame"), (-451, 93, 9, "beacon")]:
        band("ferrule", b, key, (0, 688, z), r, w, 17, steps=53)
    lens("felt", b, "stone", (0, 688, -462), (107, 28, 107), F, Y, res=(44, 18))
    for i in range(32):
        a = i * pi / 16
        line(
            "nap",
            b,
            "travertine",
            [(r * sin(a), 688 + r * cos(a), z) for r, z in [(73, -450), (97, -481), (103, -491)]],
            8,
            Y,
            res=(10, 8),
        )
    b = bone("summons", "heart", (0, 887, -42))
    for i in range(6):
        a = pi * i / 3
        band("summoning arc", b, "beacon", (0, 887, -42), 193, 7, 9, a, a + 0.92, axis=Y, steps=32)
        band("summoning glint", b, "halo", (0, 898, -42), 153, 5, 7, a + 0.21, a + 0.81, axis=Y, steps=28)
    for i in range(7):
        b = bone("ray" + str(i), "heart", (0, 783, -152))
        line(
            "light",
            b,
            "halo" if i % 2 == 0 else "beacon",
            [(0, 783, -152), (0, 783, -330)],
            10 + i,
            Y,
            res=(18, 12),
        )
        band("focus band", b, "beacon", (0, 783, -269), 18 + i, 4, 9, steps=24)
