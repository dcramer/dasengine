"""The empty stair. A four-sided terraced hall, front towards -Z."""

from chapel import *
from facade import cut, inset
from mathutils import Matrix
from contextlib import contextmanager

heart = (0, 3180, 5930)
crown = (0, 16880, 0)


def skeleton(proxy=False):
    for s, tag in sides:
        bone("leaf" + tag, B, (s * 2000, 2640, -9530))
    bone("works", B, heart)
    if not proxy:
        bone("star", B, crown)
        bone("orbit", B, (0, 15130, 0))
        bone("shaft", B, (0, 18410, 0))


@contextmanager
def quarter(i):
    start = len(objects)
    yield
    for o in objects[start:]:
        o.data.transform(Matrix.Rotation(i * pi / 2, 4, "Y"))


def layout():
    # Common structural solids. Leave the west side open between -4.3 and -2.5.
    yield "floor", (0, 32, 0), (19300, 64, 20100), B
    for s, tag in sides:
        yield "jamb", (s * 6920, 3140, -10100), (5840, 6200, 610), B
        yield "pocket", (s * 6950, 3140, -8880), (5800, 6200, 480), B
        yield "door", (s * 2000, 2590, -9530), (4020, 5070, 358), "leaf" + tag
        for z in [-5700, -100, 6200]:
            yield "bench", (s * 6710, 784, z), (2180, 1440, 1910), B
    yield "lintel", (0, 5730, -9580), (8550, 1200, 1580), B
    yield "wall", (9280, 3160, 0), (840, 6200, 19500), B
    yield "wall", (-9280, 3160, -7040), (840, 6200, 5480), B
    yield "wall", (-9280, 3160, 3650), (840, 6200, 12300), B
    yield "lintel", (-9280, 4380, -3400), (840, 3800, 1860), B
    yield "wall", (0, 3160, 9450), (18750, 6200, 860), B
    yield "vault", (0, 6530, 0), (19990, 790, 20530), B
    yield "screen", (0, 3120, 1300), (8310, 6130, 770), B
    yield "counter", (0, 630, -419), (6800, 1130, 1350), B
    yield "dais", heart, (2070, 3920, 1960), "works"


def hall():
    for role, p, d, b in layout():
        if role == "dais":
            gem(b, p, 1270, 2180)
        else:
            key = {
                "door": "steel",
                "wall": "basalt",
                "screen": "basalt",
                "bench": "travertine",
                "floor": "basalt",
                "counter": "stone",
            }.get(role, "brass")
            block(role, key, p, d, b, bevel=46, res=(32, 8), power=26)


def claw():
    # Local radial direction is -Z. Rotate the four cradles onto the diagonals.
    foot = [
        (0, 105, -14390, 2440, 3090),
        (0, 1010, -14440, 2630, 3280),
        (0, 2010, -14160, 2310, 3100),
        (0, 3770, -13320, 1260, 2140),
    ]
    cut("shoe", "brass", foot, steps=16, axis=Y)
    for a, c, key in [(0.06, 0.21, "steel"), (0.23, 0.32, "frame"), (0.59, 0.66, "flute"), (0.68, 0.723, "frame")]:
        cut("shoe edge", key, foot, steps=7, lo=a, hi=c, span=1.05, depth=1.038, axis=Y)
    arm = [
        (0, 2320, -13910, 1510, 2060),
        (0, 3830, -13560, 1740, 1910),
        (0, 6060, -13800, 1410, 1490),
        (0, 8150, -14320, 1110, 1200),
        (0, 10200, -15070, 822, 903),
        (0, 12030, -14540, 518, 579),
        (0, 13280, -11940, 18, 27),
    ]
    cut("claw core", "steel", arm, steps=42, span=0.91, depth=0.89)
    for a, c in [(0, 0.248), (0.257, 0.696), (0.707, 1)]:
        cut("claw", "brass", arm, steps=24, lo=a, hi=c)
        cut("claw rim", "frame", arm, lo=a, hi=a + 0.03, span=1.045, depth=1.03)
    inset("claw heart", arm, F, lo=0.275, hi=0.688, steps=24, span=0.79)
    for s, _ in sides:
        cut("claw keel", "frame", arm, steps=40, lo=0.03, hi=0.98, span=0.061, depth=0.098, dx=s * 0.689, dz=0.94)


def face(i):
    for j, (bottom, top, z0, z1) in enumerate(
        [(5840, 9020, 10860, 7660), (9330, 11980, 7730, 4760), (12280, 13950, 4620, 2510)]
    ):
        # Upper halves are independent shields over recessed bronze and light.
        keys = [
            (0, bottom, -z0, z0 * 0.876, 464),
            (0, (bottom + top) / 2, -(z0 + z1) / 2, (z0 + z1) * 0.435, 488),
            (0, top, -z1, z1 * 0.87, 339),
        ]
        cut("tympanum", "flute", keys, steps=16)
        for s, _ in sides:
            path = [(s * z * 0.499, y, -z * 1.131, z * 0.474, 615) for _, y, mz, z, w in keys]
            cut("mantle", "brass", path, steps=18)
            inset("roof shield", path, F, lo=0.025, hi=0.978, span=0.883, steps=16)
        cut("moulding", "frame", keys, steps=7, lo=0.013, hi=0.09, span=1.015, depth=1.49)
        block("lamp bank", "beacon", (0, top + 93, -z1), (z1 * 1.94, 183, 437), res=(24, 6), power=24)
    # A platform over the entrance. Stairways climb towards the star and stop in air.
    for j in range(30):
        block(
            "high stair",
            "travertine",
            (0, 7290 + j * 170, -11200 + j * 187),
            (2170 - j * 19, 284, 292),
            bevel=26,
            res=(16, 6),
            power=24,
        )
    for s, _ in sides:
        keys = [
            (s * 1240, 6930, -11100, 214, 296),
            (s * 1070, 9150, -8390, 176, 301),
            (s * 762, 11470, -5220, 151, 321),
            (s * 590, 12730, -4350, 8, 12),
        ]
        cut("stringer", "frame", keys, steps=24)
        cut("strake", "lens", keys, steps=21, lo=0.031, hi=0.885, span=0.27, dz=1, depth=0.127)
    if i == 0:
        for s, _ in sides:
            keys = [
                (s * 4750, 0, -11110, 871, 1580),
                (s * 4910, 2230, -10690, 672, 983),
                (s * 4480, 4360, -10310, 371, 771),
                (s * 3600, 5460, -10460, 461, 774),
                (s * 340, 6040, -10550, 131, 544),
            ]
            cut("gate arch", "brass", keys, steps=25, axis=Y)
        return
    # The side entrance takes the place of one wing of the skirting.
    for s, _ in sides:
        if i == 1 and s == 1:
            continue
        foot = [
            (s * 3920, 48, -11300, 2180, 2200),
            (s * 4060, 1220, -11120, 2130, 2240),
            (s * 4620, 2690, -10290, 1780, 1540),
            (s * 5440, 4500, -9880, 1060, 899),
            (s * 6230, 5810, -9820, 176, 430),
        ]
        cut("terrace", "brass", foot, steps=19, axis=Y)
        inset("wing", foot, F, lo=0.07, hi=0.912, span=0.739, steps=20)


def summit():
    for y, r, w, h, key in [
        (13870, 2320, 410, 306, "flute"),
        (14170, 2260, 303, 228, "frame"),
        (14380, 1940, 187, 233, "beacon"),
        (14540, 1680, 253, 201, "brass"),
    ]:
        band("summit", B, key, (0, y, 0), r, w, h, axis=Y, steps=130)
    gem("star", crown, 1730, 2360)
    line(
        "sun pillar",
        "shaft",
        "halo",
        [(0, 18120, 0, 160), (0, 19610, 0, 109), (0, 21980, 0, 31)],
        90,
        F,
        res=(46, 22),
    )
    for i in range(8):
        a = i * pi / 4
        band("float", "orbit", "frame", (0, 15130, 0), 2060, 154, 141, a, a + 0.67, axis=Y, steps=32)


def make():
    skeleton()
    hall()
    for j, (y, w, h) in enumerate(
        [(6870, 18300, 1310), (8470, 14620, 2240), (10480, 9720, 2390), (12510, 5570, 2580)]
    ):
        block("drum", "brass", (0, y, 0), (w, h, w), bevel=150, power=12)
    for i in range(4):
        with quarter(i + 0.5):
            claw()
        with quarter(i):
            face(i)
    summit()
    if not grey:
        more()
        returns()
        ornaments()


def panels():
    # Fit small tiles to the inner shell. Corners of the stone never
    # straddle the opening in the side wall.
    for role, (x, y, z), (w, h, d), b in layout():
        if role not in ("wall", "floor", "screen", "vault", "jamb"):
            continue
        horiz = role in ("floor", "vault")
        side = not horiz and w < d
        length, high = (w, d) if horiz else (d if side else w, h)
        n, m = int(np.ceil(length / 2000)), int(np.ceil(high / 2000))
        l, v = length / n, high / m
        for i in range(n):
            for j in range(m):
                u, a = (i - (n - 1) / 2) * l, (j - (m - 1) / 2) * v
                if horiz:
                    pos = (x + u, 65 if role == "floor" else 6130, z + a)
                    dim = (l - 11, 58, v - 11)
                elif side:
                    pos = (x - np.sign(x) * w * 0.5, y + a, z + u)
                    dim = (92, v - 12, l - 12)
                else:
                    pos = (x + u, y + a, z - d * 0.5)
                    dim = (l - 11, v - 12, 92)
                key = "travertine" if role in ("floor", "wall") else "brass" if role == "jamb" else "steel"
                block("ashlar", key, pos, dim, bevel=12, res=(16, 6), power=23)
    # A gold inlaid processional way to the counter, opening into a fork.
    for s, _ in sides:
        for j in range(5):
            for x, key, w in [(1380, "frame", 53), (1560, "brass", 187), (1720, "frame", 28)]:
                block("path", key, (s * x, 92, -9110 + j * 1770), (w, 11, 1740), bevel=4, res=(12, 6))
        for j in range(3):
            z = -5710 + j * 5840
            for j2 in [-1, 1]:
                keys = [
                    (s * x, y, z + j2 * 924, w, d)
                    for x, y, w, d in [
                        (7390, 176, 731, 681),
                        (7680, 1860, 407, 404),
                        (7930, 3360, 321, 354),
                        (7210, 4940, 511, 457),
                        (5220, 5860, 558, 478),
                        (1820, 6010, 289, 213),
                    ]
                ]
                cut("flying rib", "brass", keys, front=-s * X, steps=23)
                cut("chancel rail", "frame", keys, -s * X, steps=26, span=0.272, depth=0.092, dz=1)
                cut("vein", "lens", keys, -s * X, steps=25, lo=0.171, hi=0.914, span=0.106, depth=0.073, dz=1.092)
            for k in [-1, 0, 1]:
                keys = [
                    (s * 8760, y, z + k * 465, w, 94)
                    for y, w in [(1520, 81), (2040, 178), (3920, 171), (5450 - 591 * abs(k), 13)]
                ]
                cut("inner lancet", "brass", keys, -s * X, steps=12)
                cut(
                    "inner slit",
                    "lens",
                    keys,
                    -s * X,
                    steps=12,
                    lo=0.04,
                    hi=0.93,
                    span=0.712,
                    dz=1.067,
                    depth=0.38,
                )
            block("bench cap", "frame", (6710 * s, 1510, z), (2210, 96, 1920), bevel=41)
    # Counter and screen in the public court. A sun rises behind the officer.
    block("desk", "frame", (0, 1230, -419), (7050, 158, 1530), bevel=56)
    for i in range(-8, 9):
        x = i * 376
        keys = [(x, 84, -1130, 62, 83), (x, 716, -1110, 141, 105), (x, 1150, -1120, 103, 80)]
        cut("desk course", "brass", keys, steps=9)
        cut("teller", "steel", keys, steps=8, lo=0.097, hi=0.93, span=0.52, dz=1, depth=0.14)
        cut_stone(B, V([x, 685, -1230]), Y, F, 71, 172)
    for s, _ in sides:
        for j in range(8):
            x = s * (1800 + j * 275)
            h = 5210 - 226 * j
            line(
                "reed", B, "frame", [(x, 870, 782, 86), (x, h - 200, 779, 118), (x, h, 774, 15)], 97, res=(16, 19)
            )
            line("chord", B, "lens", [(x, 1420, 672, 29), (x, h - 317, 667, 43)], 32, res=(12, 12))
    setting(B, (0, 3620, 503), 1190, 2150)
    for r, w, z, key in [(1530, 29, 454, "beacon"), (1700, 136, 540, "brass"), (1880, 49, 612, "frame")]:
        band("nimbus", B, key, (0, 3610, z), r, w, w, steps=109)
    # The hidden pumping chamber.
    for sign, y in [(1, 301), (-1, 6010)]:
        for r, w, key in [(2120, 206, "brass"), (1820, 93, "frame"), (1580, 63, "beacon"), (1390, 97, "steel")]:
            band("receiver", B, key, (0, y, 5930), r, w, w * 1.38, axis=Y, steps=86)
        for j in range(10):
            a = j * pi / 5
            u = V([cos(a), 0, sin(a)])
            keys = [
                (*(V([0, y, 5930]) + u * r + Y * h * sign), w, d)
                for r, h, w, d in [(2110, 35, 260, 212), (1880, 936, 160, 158), (1580, 1670, 9, 21)]
            ]
            cut("conductor", "brass", keys, u, steps=14)
            cut("field line", "lens", keys, u, steps=12, lo=0.112, hi=0.956, span=0.264, dz=1, depth=0.111)
    for j in range(-7, 8):
        x = j * 617
        for key, y, h, w, z in [
            ("frame", 3160, 5770, 392, 8960),
            ("beacon", 3170, 4270 - 361 * abs(j), 212, 8850),
        ]:
            block("apse", key, (x, y, z), (w, h, 161), res=(18, 7))
    for x in [-4300, 4300]:
        for z in [-4720, 4260]:
            band("lantern", B, "halo", (x, 5810, z), 912, 103, 143, axis=Y, steps=61)
            for sign in [-1, 1]:
                line("stem", B, "frame", [(x + sign * 912, 6160, z), (x + sign * 912, 5700, z)], 67, res=(16, 8))


def embellish(i):
    for s, tag in sides:
        if i == 0:
            b = "leaf" + tag
            path = [
                (s * x, y, -9748, w, 58)
                for x, y, w in [(1280, 200, 191), (2030, 1840, 1640), (1870, 3810, 1610), (1240, 5020, 23)]
            ]
            cut("leaf", "brass", path, F, b, steps=29, axis=Y)
            for k in [-1, 1]:
                cut("tracery", "frame", path, F, b, steps=27, dx=k * 0.731, span=0.063, depth=0.47, dz=1, axis=Y)
            block("leaf light", "lens", (s * 37, 2620, -9734), (47, 4910, 61), b)
            for j in range(5):
                cut_stone(b, V([s * 1110, 1380 + j * 611, -9820]), Y, F, 142, 239)
            for j in range(5):
                x = s * (5920 + j * 538)
                block("slit", "steel", (x, 2950, -10420), (432, 4830, 292))
                lens("window", B, "lens", (x, 2940, -10520), (114, 1940 - 209 * j, 127), res=(21, 15))
            for j in range(3):
                x = s * (4240 + j * 458)
                line(
                    "lamp",
                    B,
                    "brass",
                    [(x, 0, -12550, 175), (x, 1340, -12550, 84), (x, 2150, -12550, 143)],
                    81,
                    res=(18, 18),
                )
                lens("flame", B, "halo", (x, 2190, -12550), (122, 258, 119))
            continue
        if i == 1 and s == 1:
            continue
        for j in range(7):
            x = s * (712 + j * 966)
            block("sill", "flute", (x, 4550, -9790), (780, 2490, 396), res=(22, 7))
            for k in [-1, 1]:
                block("window", "lens", (x + k * 173, 4670, -10000), (197, 1450, 118), res=(16, 6))
    for s, _ in sides:
        for j in range(3):
            x = s * (1410 + j * 634)
            cut_stone(B, V([x, 8840, -8460]), unit(Y - F), unit(Y + F), 131, 243)


def more():
    panels()
    for i in range(4):
        with quarter(i):
            embellish(i)
        with quarter(i + 0.5):
            setting(B, (0, 1520, -18234), 1150, 1390)
            for s, _ in sides:
                post = [
                    (s * 1910, 0, -15300, 461, 661),
                    (s * 1880, 2190, -14710, 367, 482),
                    (s * 1350, 3870, -13420, 242, 372),
                    (s * 761, 5110, -12950, 48, 61),
                ]
                cut("talon", "frame", post, steps=23, axis=Y)
    for j in range(7):
        a = 2 * pi * j / 7
        line(
            "pillar glint",
            "shaft",
            "beacon",
            [
                (cos(a) * 381, 17700, sin(a) * 381, 8),
                (cos(a + 0.43) * 212, 20200, sin(a + 0.43) * 212, 25),
                (cos(a + 0.84) * 141, 22000, sin(a + 0.84) * 141, 2),
            ],
            21,
            F,
            res=(12, 23),
        )


def returns():
    for i in range(4):
        with quarter(i + 0.5):
            # The toe returns in a second, smaller hook on the outside.
            keys = [
                (0, 521, -16660, 1930, 907),
                (0, 1600, -17300, 1980, 828),
                (0, 2960, -16470, 1430, 942),
                (0, 3970, -14120, 1210, 817),
                (0, 5450, -13960, 715, 610),
                (0, 6830, -14870, 28, 46),
            ]
            cut("sabot", "brass", keys, steps=27)
            for s, _ in sides:
                cut(
                    "sabot lip",
                    "frame",
                    keys,
                    steps=24,
                    lo=0.02,
                    hi=0.986,
                    dx=0.703 * s,
                    span=0.053,
                    dz=0.97,
                    depth=0.094,
                )
                cut(
                    "sabot incision",
                    "flute",
                    keys,
                    steps=24,
                    lo=0.065,
                    hi=0.953,
                    dx=0.581 * s,
                    span=0.039,
                    dz=1,
                    depth=0.048,
                )
            inset("toe reserve", keys, F, lo=0.237, hi=0.93, span=0.589, steps=21)
            # Lock the four corners to the upper courses with a flowing rib.
            spine = [
                (0, 5730, -12950, 1730, 1350),
                (0, 7760, -11590, 1240, 750),
                (0, 10180, -8940, 960, 660),
                (0, 12670, -5960, 512, 472),
                (0, 13940, -3530, 184, 290),
            ]
            cut("dorsal", "brass", spine, steps=29)
            inset("saddle", spine, F, span=0.63, steps=26)
            for s, _ in sides:
                cut(
                    "spring",
                    "frame",
                    spine,
                    steps=29,
                    lo=0.06,
                    hi=0.962,
                    dx=s * 0.68,
                    dz=0.969,
                    depth=0.094,
                    span=0.043,
                )
            for y, z, w in [(3600, -16580, 1440), (6150, -14180, 1140), (9880, -15010, 880)]:
                band("cuff", B, "frame", (0, y, z), w, 78, 107, axis=Y, steps=58)
        with quarter(i):
            for j in range(30):
                block(
                    "step nose",
                    "frame",
                    (0, 7396 + j * 170, -11339 + j * 187),
                    (2130 - j * 19, 33, 51),
                    bevel=12,
                    res=(12, 6),
                    power=24,
                )
            for s, _ in sides:
                for j in range(5):
                    x = s * (1200 - j * 91)
                    y, z = 7320 + j * 1020, -11110 + j * 1122
                    line(
                        "stand",
                        B,
                        "frame",
                        [(x, y - 310, z, 77), (x, y + 570, z, 47), (x, y + 702, z, 85)],
                        53,
                        res=(12, 8),
                    )
                    lens("wick", B, "lens", (x, y + 751, z), (61, 113, 61), res=(12, 8))
                line("rail", B, "brass", [(s * 1200, 7920, -11110), (s * 742, 13010, -5450)], 77, Y, res=(16, 11))
                for j in range(6):
                    x = s * (2200 + j * 853)
                    block("skylight", "lens", (x, 5830, -10570), (520, 184, 317), bevel=34, res=(12, 6))
    for sign in [-1, 1]:
        x = -9950
        z = -3400 + sign * 968
        cut(
            "postern jamb",
            "frame",
            [(x, 80, z, 170, 412), (x, 1420, z, 137, 306), (x, 2620, z, 108, 217)],
            -X,
            axis=Y,
        )
    block("postern cap", "frame", (-9930, 2670, -3400), (723, 359, 2250))
    block("postern light", "beacon", (-10280, 2670, -3400), (161, 107, 1910))


def ornaments():
    # Ashlar facing around the little door. The backing is one structural wall.
    for a, b in [(-8530, -4330), (-2470, 6800)]:
        n = int(np.ceil((b - a) / 1750))
        for j in range(n):
            z = a + (j + 0.5) * (b - a) / n
            for k in range(4):
                block(
                    "postern lining",
                    "travertine",
                    (-9740, 798 + 1540 * k, z),
                    (120, 1529, (b - a) / n - 14),
                    bevel=22,
                    res=(16, 6),
                )
            for y, key in [(194, "basalt"), (410, "brass"), (3310, "frame"), (3510, "brass")]:
                block("sill", key, (-9830, y, z), (171, 182, (b - a) / n - 27), bevel=29, res=(16, 6))
            cut_stone(B, V([-9810, 2230, z]), Y, -X, 273, 576)
    for j in range(2):
        block("headstone", "stone", (-9740, 3240 + j * 1630, -3400), (210, 1610, 1870), bevel=39)
    setting(B, (0, 5630, -11335), 493, 624)
    for s, _ in sides:
        x = -10110
        z = -3400 + s * 1220
        keys = [
            (x, y, z + s * dx, w, d)
            for dx, y, w, d in [
                (130, 15, 251, 310),
                (60, 1510, 163, 163),
                (0, 2450, 156, 179),
                (-490, 3190, 198, 210),
                (-1180, 3680, 35, 41),
            ]
        ]
        cut("little arch", "brass", keys, -X, steps=21, axis=Y)
        cut("key light", "lens", keys, -X, lo=0.136, hi=0.866, steps=16, span=0.26, depth=0.12, dz=1)
    for i in range(4):
        with quarter(i):
            # Two armour courses over a deep cleft, with a pitched return.
            for s, tag in sides:
                for j, (bottom, top, z0, z1) in enumerate(
                    [(5840, 9020, 10860, 7660), (9330, 11980, 7730, 4760), (12280, 13950, 4620, 2510)]
                ):
                    path = [
                        (s * z * 0.438, y, -z * 0.986, z * 0.413, 615)
                        for y, z in [(bottom, z0), ((bottom + top) / 2, (z0 + z1) / 2), (top, z1)]
                    ]
                    for key, span, dz in [("flute", 0.056, 1.119), ("frame", 0.025, 1.158)]:
                        cut(
                            "armour chase",
                            key,
                            path,
                            F,
                            steps=23,
                            lo=0.084,
                            hi=0.953,
                            dx=0.076 * s,
                            dz=dz,
                            depth=0.045,
                            span=span,
                            ogive=True,
                        )
                    cut("corner cap", "frame", path, F, steps=7, lo=0.04, hi=0.107, depth=1.26, span=0.996)
                    cut("border", "brass", path, F, steps=7, lo=0.055, hi=0.088, depth=1.293, span=0.85)
                for j in range(4):
                    x = s * (2730 + j * 1043)
                    path = [(x, 5790, -10930, 402, 161), (x, 6140, -10890, 389, 202), (x, 6460, -10480, 173, 126)]
                    cut("cornice", "brass", path, F, steps=9)
                    cut("reveal", "steel", path, F, steps=8, lo=0.19, hi=0.781, span=0.743, depth=0.168, dz=1)
                    cut("gallery", "beacon", path, F, steps=8, lo=0.29, hi=0.66, span=0.594, depth=0.13, dz=1.156)
        with quarter(i + 0.5):
            blade = [
                (0, 7260, -13800, 1250, 1390),
                (0, 8990, -14680, 1040, 1180),
                (0, 10760, -15160, 841, 962),
                (0, 12720, -14340, 474, 618),
                (0, 13980, -11830, 19, 41),
            ]
            cut("claw cap", "brass", blade, steps=25)
            for side in [-1, 1]:
                cut(
                    "claw bank",
                    "frame",
                    blade,
                    steps=26,
                    lo=0.033,
                    hi=0.986,
                    dx=side * 0.72,
                    span=0.07,
                    dz=0.954,
                    depth=0.106,
                )
                cut(
                    "sidelight",
                    "beacon",
                    blade,
                    steps=19,
                    lo=0.069,
                    hi=0.549,
                    dx=side,
                    span=0.039,
                    dz=0.144,
                    depth=0.314,
                    ogive=True,
                )
            inset("crest panel", blade, F, lo=0.081, hi=0.87, span=0.641, steps=18, key="flute")
            cut(
                "boss",
                "crystal",
                blade,
                F,
                steps=21,
                lo=0.293,
                hi=0.75,
                span=0.339,
                dz=1.09,
                depth=0.153,
                ogive=True,
            )
    for side in [-1, 1]:
        for j in range(6):
            z = -5710 + (j // 2) * 5840 + (1 if j % 2 else -1) * 451
            keys = [
                (side * 5610, 109, z, 281, 83),
                (side * 5610, 717, z, 395, 111),
                (side * 5610, 1390, z, 208, 53),
            ]
            cut("pew carving", "frame", keys, -side * X, steps=12)
            cut("pew reserve", "steel", keys, -side * X, steps=12, lo=0.087, hi=0.94, depth=0.211, dz=1, span=0.78)
