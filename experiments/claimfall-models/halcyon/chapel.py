"""Carved courses, processional aisle, portal and gimballed halo."""

import form
from form import *

B = "base"
sides = [(-1, ".l"), (1, ".r")]
centre = V([480, 11780, 840])
works = V([1860, 3060, 4910])
palette.update(
    {
        "travertine": "c4af93",
        "runner": "45365f",
        "halo": "a6edff",
        "lens": "72d6eb",
        "aether": "389dcb",
        "basalt": "525665",
    }
)


def block(name, key, p, d, b=B, bevel=35, res=(28, 8), power=10):
    # A continuous rolled joint between the top, long edge, and underside.
    # Map each edge separately so a long thin slab still gets round corners.
    n, m = res
    k = 1 if grey else form.density
    cols = round(n * k / 4) * 4
    a = np.arange(-cols // 2, cols // 2) * 2 * pi / cols
    u, v = sin(a), cos(a)
    den = (abs(u) ** power + abs(v) ** power) ** (-1 / power)
    w, h, l = V(d) * 0.5
    r = min(bevel, w * 0.8, h * 0.8, l * 0.8)
    angle = np.linspace(-pi / 2, pi / 2, m * k + 1)[:, None]
    hh = (h - r) * np.sign(angle) + r * sin(angle)
    rr = 1 - cos(angle)
    x = (w - rr * r) * u * den
    z = -(l - rr * r) * v * den
    points = V(p) + np.stack(np.broadcast_arrays(x, hh, z), axis=-1)
    obj = grid(name, b, key, points, n, m)
    obj["block"] = True
    return obj


def band(name, b, key, at, r, radius, width, start=0, end=2 * pi, axis=F, steps=92):
    # Elongated oval section, round the axis. In the horizontal plane the
    # starting direction is right and the positive angle turns towards the front.
    n = 16 if radius >= 55 else 12
    k = 1 if grey else form.density
    loop = abs(end - start - 2 * pi) < 0.0001
    a = np.linspace(start, end, steps * k + int(not loop), endpoint=not loop)[:, None]
    t = np.arange(-n * k // 2, n * k // 2)[None, :] * 2 * pi / (n * k)
    tangent = unit(np.cross(X, axis))
    radial = cos(a)[..., None] * X + sin(a)[..., None] * tangent
    span = (r + radius * sin(t))[..., None]
    pts = at + span * radial + (width * cos(t))[..., None] * axis
    # At +X the path points up and the section tangent points right.
    return grid(name, b, key, pts, n, steps, loop)


def foundations():
    block("podium", "basalt", (0, 430, 1110), (13560, 860, 12700), bevel=150, power=7)
    block("paving", "travertine", (0, 847, 1110), (13300, 178, 12520), bevel=50)
    for j in range(6):
        z = -7945 + 475 * j
        block("rise", "stone", (0, 80 * (j + 1), z + 390), (7880 - 90 * j, 160 * (j + 1), 780), bevel=21, power=24)
        block("nose line", "frame", (0, 160 * (j + 1) - 39, z + 52), (7800 - 90 * j, 26, 58), bevel=9, power=20)
    # A private stair into the west aisle, behind the tall horn.
    for j in range(6):
        x = -10000 + 555 * j
        block("postern steps", "travertine", (x + 332, 80 * (j + 1), 3900), (664, 160 * (j + 1), 2010), bevel=23)
    for s, tag in sides:
        for z, length in [(-1540, 8960), (6605, 2790)]:
            if z < 0:
                z = -1660
            block("shoe plinth", "basalt", (s * 7430, 277, z), (5140, 554, length), bevel=90, power=4)
            block("shoe upper", "brass", (s * 7470, 730, z), (4710, 485, length - 160), bevel=77, power=4)
        # Split the west outside wall at the postern.
        runs = [(-5100, 3100), (4700, 6980)] if s < 0 else [(-5100, 6980)]
        for start, end in runs:
            block("wall", "travertine", (s * 6500, 3230, (start + end) / 2), (680, 4620, end - start), bevel=58)
        if s < 0:
            block("postern lintel", "brass", (-6500, 4460, 3900), (680, 2200, 1660), bevel=45)
        block("portal jamb", "brass", (s * 5170, 3190, -5080), (3140, 4600, 550), bevel=88)
        block("leaf pocket", "steel", (s * 5170, 3190, -4130), (3140, 4600, 420), bevel=55)
    # The backing ends below the clerestory. The slits admit real sky.
    block("apse", "basalt", (0, 2270, 7080), (13010, 2660, 750), bevel=95)
    for j in range(-7, 8):
        block("clerestory", "brass", (j * 890, 4580, 7080), (696, 2260, 592), bevel=58, power=7)
    block("roof core", "brass", (0, 5980, 1080), (12140, 500, 11820), bevel=120, power=7)
    block("crown lintel", "flute", (0, 5620, -4970), (7720, 495, 710), bevel=80)


def gate():
    for s, tag in sides:
        b = "door" + tag
        block("leaf", "steel", (s * 1790, 3150, -4590), (3580, 4400, 245), b, 48, power=24)
        block("door cheek", "brass", (s * 1780, 3160, -4754), (3360, 4180, 119), b, 41, power=8)
        block("meeting light", "beacon", (s * 51, 3140, -4743), (68, 4270, 78), b, 25)
        sweep(
            "verge",
            B,
            "frame",
            [
                (s * x, y, z, w, h)
                for x, y, z, w, h in [
                    (3980, 721, -5131, 480, 400),
                    (3960, 2150, -5099, 368, 316),
                    (3760, 4160, -5040, 210, 322),
                    (3360, 5170, -5210, 344, 302),
                    (1980, 5830, -5290, 581, 461),
                    (15, 6460, -4680, 160, 262),
                ]
            ],
            lip=50,
            res=(44, 42),
        )
        for z, r in [(-6420, 760), (-5180, 1180)]:
            lens("shoulder", B, "brass", (s * 5260, 1370, z), (1100, 1320, r), res=(36, 24))
    # A single strip across each tread and riser, stowed in the open state.
    for j in range(6):
        z = -7985 + 475 * j
        block("carpet", "runner", (0, 160 * (j + 1) + 13, z + 238), (2710, 28, 490), "runner", 6, (40, 6), 28)
        block("riser", "runner", (0, 160 * j + 83, z), (2710, 166, 30), "runner", 8, (40, 6), 24)
    block("carpet", "runner", (0, 969, -2750), (2710, 24, 4820), "runner", 7, (40, 6), 28)
    line("roll", "roll", "runner", [(-1380, 510, -3800), (1380, 510, -3800)], 225, axis=X, res=(44, 8))


def sanctuary():
    # High central screen cuts sightlines from the gate to the free crystal.
    block("reredos", "basalt", (310, 3260, 1810), (4760, 4700, 420), bevel=120, power=6)
    block("baffle", "travertine", (-1490, 3210, 5070), (440, 4500, 2860), bevel=130, power=5)
    block("altar", "stone", (500, 1410, 780), (5500, 900, 810), bevel=99)
    block("rail", "frame", (500, 1950, 780), (5610, 198, 980), bevel=74)
    for s, tag in sides:
        for z in (-2220, 1260, 5460):
            x = (5130 if s == 1 and z == 1260 else 4650) * s
            block("pew", "stone", (x, 1600, z), (1670, 1300, 1070), bevel=120, power=4)
            sweep(
                "rib",
                B,
                "brass",
                [
                    (s * x, y, z, w, h)
                    for x, y, w, h in [
                        (5420, 963, 577, 529),
                        (5520, 2130, 396, 427),
                        (5630, 3910, 290, 376),
                        (5010, 5110, 475, 351),
                        (3560, 5510, 590, 220),
                    ]
                ],
                lip=51,
                res=(32, 25),
            )
    lens("font", B, "brass", (1860, 1120, 4910), (1430, 265, 1430), res=(48, 18))
    gem("heart", works, 740, 1370)
    for y in (1360, 5110):
        band("receiver", B, "frame", (1860, y, 4910), 983, 131, 101, axis=Y)
        band("cold rim", B, "beacon", (1860, y, 4910), 821, 56, 66, axis=Y)


def vault():
    # A continuous convex roof and four overlapping shoulders.
    sweep(
        "nave",
        B,
        "brass",
        [
            (0, y, z, r, h)
            for y, z, r, h in [
                (5580, -5580, 119, 170),
                (5680, -5140, 3600, 711),
                (6210, -3120, 6410, 950),
                (6510, 210, 6940, 1190),
                (6350, 3710, 6580, 930),
                (5850, 6520, 5210, 630),
                (5400, 7810, 212, 80),
            ]
        ],
        Y,
        axis=-F,
        lip=137,
        res=(84, 58),
    )
    for s, tag in sides:
        form.side = s
        b = "mantle" + tag
        shell = sweep(
            "roof leaf",
            b,
            "brass",
            [
                (4780, 1680, -7440, 48, 53),
                (5250, 2810, -6410, 1341, 764),
                (5780, 5000, -4730, 2156, 1173),
                (5530, 6040, -2730, 2450, 1105),
                (4420, 6820, -210, 2270, 866),
                (3910, 6520, 3030, 1970, 801),
                (5200, 5310, 6300, 1810, 720),
                (6510, 3740, 7520, 50, 65),
            ],
            (0.53, 1, -0.47),
            axis=-F,
            lip=135,
            res=(80, 56),
        )
        field(shell, 0.012, 0.965, 1.19, "pinion", 5.1)
        for z in (-3350, 6230):
            sweep(
                "haunch",
                B,
                "brass",
                [
                    (7480, 180, z, 1670, 1260),
                    (7910, 1210, z, 1980, 1300),
                    (7990, 2920, z + 180, 1660, 1180),
                    (7640, 4460, z + 300, 1440, 1120),
                    (6500, 5850, z + 300, 790, 651),
                    (5310, 6470, z + 250, 154, 103),
                ],
                (1, 0, -0.3),
                axis=Y,
                lip=110,
                res=(56, 37),
            )
    form.side = 1
    for y, r, w, key in [(6990, 3840, 332, "flute"), (7210, 3550, 233, "frame"), (7380, 3150, 153, "beacon")]:
        band("socket", B, key, (480, y, 840), r, w, w, axis=Y, steps=112)


def spires():
    for s, tag in sides:
        form.side = s
        # One great recurved horn, balanced by a lower opposing spur.
        points = [
            (7280, 850, 870, 1850, 1630),
            (7780, 3790, 1080, 1900, 1700),
            (7530, 6220, 920, 1690, 1490),
            (7140, 8450, 840, 1390, 1210),
            (7060, 11050, 840, 1120, 997),
            (6660, 13200, 840, 890, 826),
            (5300, 15080, 770, 541, 588),
            (4010, 16000, 720, 21, 24),
        ]
        if s == 1:
            points = [
                (x + (y / 16000) ** 3 * 3110, y if y < 6000 else 6000 + (y - 6000) * 0.45, z, r, d)
                for x, y, z, r, d in points
            ]
        horn = sweep("spire", B, "brass", points, (0.51, 0, -1), axis=Y, lip=166, res=(76, 64))
        field(horn, 0.12, 0.97, 1.07, "pinion", 4.25)
        for a, key, width in [(1.62, "frame", 117), (1.98, "beacon", 104), (2.26, "steel", 148)]:
            chase(
                horn,
                key,
                [(0.29, a, 12), (0.5, a, width), (0.65, a, width), (0.84, a, width * 0.77), (0.97, a, 4)],
                offset=12,
                res=(18, 49),
            )
    form.side = 1


def wheel():
    for r, rad, w, key, b in [
        (3600, 248, 325, "brass", "wheel"),
        (3310, 165, 201, "beacon", "wheel"),
        (3070, 96, 110, "halo", "pulse"),
        (2830, 46, 59, "beacon", "pulse"),
    ]:
        band("halo rim", b, key, centre, r, rad, w, steps=158)
    for i in range(8):
        a = pi * i / 4
        band("rim guard", "wheel", "frame", centre, 3870, 121, 182, a, a + 0.56, steps=24)
    gem("lamp", centre, 1170, 1940)


def gem(b, p, r, h):
    # A double-ended, translucent-looking cut with long alternating facets.
    a = np.arange(12) * pi / 6
    sections = [(-1, 0.02), (-0.41, 0.78), (-0.12, 1), (0.31, 0.79), (0.68, 0.54), (1, 0.012)]
    pts = np.array(
        [p + np.stack((r * w * sin(a), np.full_like(a, y * h), -r * w * cos(a)), axis=-1) for y, w in sections]
    )
    grid("prism", b, "aether", pts, 12, 5)
