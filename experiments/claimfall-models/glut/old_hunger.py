"""Old Hunger. Sculpt in millimetres facing -Z, save the master in metres."""

from pathlib import Path
import sys
import json
import os

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from carve import art, bpy, np, swatch, paint, read, colour, noise, bell, mix, ramp, sweep, spline, skin, sin
from orbit import eye
import hunger_rig as rig
from wreck import souvenirs
from hunger_rig import sides

grade = float(os.getenv("HUNGER_SCALE", 1))
model = "old-hunger"
folder = Path("target/glut") / model
master = Path.home() / ".local/share/claimfall-models" / model / "old-hunger.blend"
if grade != 1:
    master = folder / "study.blend"


def horn(name, rows, side, bone, sheet, kind="shell", shape="fin", web=(), step=5):
    length = np.linalg.norm(np.diff(np.array(rows)[:, :3], axis=0), axis=1).sum()
    breadth = np.max(np.array(rows)[:, 3:5])
    res = (max(25, int(min(811, length / step) * grade)), max(28, int(min(459, 5 * breadth / step) * grade)))
    if name == "tusk":
        res = (int(1632 * grade), int(640 * grade))
    part = sweep(name, rows, kind, side, bone, sheet, shape, res, webs=web)
    if name == "tusk":
        layer = part.data.attributes.new("length", "FLOAT", "POINT")
        layer.data.foreach_set("value", np.linspace(0, 1, res[0], dtype=np.float32).repeat(res[1]))
    return part


def flesh(lumps, name, bone, key, voxel):
    part = art.merge(lumps, voxel=voxel / grade, soft=voxel * 3.6, stuff=swatch("hide"))
    part.name = name
    part["bone"], part["skin"] = bone, key
    data = part.data
    p = read(data.vertices, "co", 3) * 1000
    n = read(data.vertices, "normal", 3)
    rgb = np.empty_like(p)
    rough = np.empty(len(p), np.float32)
    for start in range(0, len(p), 235000):
        i = slice(start, start + 235000)
        p[i], rgb[i], rough[i] = hide(p[i], n[i], bone)
    data.vertices.foreach_set("co", np.ascontiguousarray(p * 0.001).ravel())
    data.update()
    paint(part, rgb, rough)


def hide(p, n, bone):
    x, y, z = p.T
    X = abs(x)
    mottled, grain, pore = [noise(p, w, i + 31) for i, w in enumerate([152, 22, 4.8])]
    warp = 39 * (mottled - 0.5) + 11 * (grain - 0.5)
    bend = blood = cord = fold = scar = 0.0
    if bone.startswith("limb."):
        thigh, knee, ankle = rig.legs[bone[5:]] * 1000
        forward = 1 if bone.startswith("limb.fore") else -1
        along = (z - ankle[2]) * forward
        bulk = X - abs(ankle[0])
        hollow = y - knee[1] + 0.31 * along
        bend = bell((hollow - 181) / 440) + 0.72 * bell((y - 820) / 262)
        # Thick flexures on the compressed side of each elbow.
        line = y + 0.18 * along + 0.24 * bulk + warp + 57 * sin(along * 0.005 + 0.0015 * y)
        for h, w in [
            (529, 53),
            (717, 36),
            (826, 41),
            (1266, 65),
            (1870, 58),
            (2094, 71),
            (2281, 47),
            (2560, 95),
            (2877, 86),
        ]:
            d = (line - h) / w
            fold += (bell(d) - 0.46 * bell(0.51 * d + 1.2)) * ramp(mottled + 0.32 * grain, 0.16, 0.68)
        fold *= 0.12 + 0.88 * bend
        # Bunch the skin against the lower edges of the greaves. Small
        # scale islands grow on the sides of the flexures, fading below.
        crimp = line + 16 * grain + 4 * pore - 83 * sin(0.008 * bulk + 0.005 * along)
        for pos, width in [
            (611, 13),
            (647, 7),
            (827, 12),
            (891, 17),
            (941, 11),
            (1093, 8),
            (1117, 9),
            (1480, 14),
            (1629, 8),
        ]:
            fold += 0.29 * bell((crimp - pos) / width) * ramp(mottled + 0.48 * grain, 0.24, 0.75)
        scale = noise(p + 7 * mottled[:, None], [54, 29, 55], 73)
        cord += 0.23 * ramp(scale, 0.36, 0.67) * ramp(y, 1554, 952)
        blood += 0.82 * bell((scale - 0.38) / 0.065) * ramp(y, 1884, 950)
        for scale, r in [(-0.45, 81), (0.06, 115), (0.43, 57)]:
            u = along - 0.12 * (y - 1100) - scale * 880 + warp - 510 * bell((y - 2237) / 898)
            cord += bell(u / r) * ramp(y, 490, 1223) * ramp(y, 3204, 2378)
            blood += bell((u - r + 13 * sin(y * 0.024)) / 13)
        scar = bell((y - 1470 - 0.49 * along + warp) / 31) * ramp(bulk, 304, 595)
    elif bone == "barrel":
        bend = ramp(y, 3884, 2160)
        line = z + 0.38 * y + warp + 97 * sin(y * 0.003 + 0.001 * x)
        fold = (
            sum(bell((line - k) / 76) for k in [-1312, -1030, -635, -151, 308, 791, 1249, 1622, 1960, 2271, 2544])
            * bend
        )
        cord = 0.64 * bell((y - 3016 - 0.19 * z + warp) / 133)
        scar = bell((y - 3360 + 0.37 * z + warp) / 37) * ramp(x, 628, 1312)
    else:
        bend = ramp(z, -4900, -3550)
        fold = sum(bell((z + 0.47 * y + warp - k) / 49) for k in [-2563, -2231, -1930, -1587, -1363]) * bend
        cord = bell((y - 3166 + 0.23 * (z + 4310) - 0.14 * X + warp) / 108)
        # A sloping old gash across the right orbit pulls the skin taut.
        near = ramp(z, -3600, -4500)
        track = x - 694 + 0.6 * (y - 3230) + warp * 0.46
        cut = bell(track / 14) + 0.57 * bell((track - 39) / 6)
        fold += 0.37 * cut * near
        cord += 0.41 * bell((track + 20) / 22) * near
        blood += 0.94 * cut * near
        # Each nostril sits in a raised cushion below the nasal keel.
        nares = ((X - 381 + 0.43 * (y - 3173)) / 87) ** 2 + ((y - 3173) / 42) ** 2
        fold += 1.23 * bell(nares) * near
        cord += 0.64 * bell((nares - 1.51) / 0.85) * near
        scar = bell((X - 598 + 0.47 * (y - 3350) + warp) / 21) * ramp(z, -4320, -4630)
    skin_tension = 0.65 * cord + 0.45 * grain
    mud = ramp(y + 110 * mottled + 52 * grain, 1311, 278)
    caked = ramp(mud + 0.55 * mottled + 0.27 * grain, 0.88, 1.18)
    pit = ramp(pore, 0.67, 0.86)
    crack = bell((noise(p, [47, 76, 55], 57) - 0.51) * 38) * caked
    relief = (
        43 * cord
        - 49 * fold
        + 8 * blood
        + 26 * scar
        + 11 * grain
        + 4 * pore
        - 3 * pit
        + mud * (28 * caked - 12 * crack)
    )
    tone = mix(colour("hide"), (0.054, 0.023, 0.015), ramp(mottled + grain * 0.43, 0.23, 0.87))
    tone = mix(tone, colour("taut"), 0.53 * skin_tension)
    tone = mix(tone, (0.022, 0.004, 0.007), 0.79 * fold + 0.33 * blood + 0.43 * pit)
    tone = mix(tone, (0.28, 0.118, 0.082), scar * (0.34 + 0.42 * grain))
    earth = mix(
        (0.039, 0.021, 0.014), (0.197, 0.115, 0.056), 0.51 * mottled + 0.38 * grain + 0.31 * pore - 0.57 * crack
    )
    tone = mix(tone, earth, 0.22 * mud + 0.77 * caked)
    film = (0.319 + 0.102 * grain + 0.29 * caked - 0.126 * fold - 0.046 * blood).clip(0.18, 0.73)
    return p + n * relief[:, None], tone, film


def lump(rows, side=1):
    return sweep("underhide", rows, side=side)


def barrel():
    parts = [
        lump(
            [
                (0, 3519, -3683, 740, 755),
                (0, 3620, -2651, 1240, 1230),
                (0, 3682, -1484, 1790, 1614),
                (0, 3812, -64, 1932, 1715),
                (0, 3721, 1131, 1651, 1432),
                (0, 3533, 2361, 1521, 1231),
                (0, 3461, 3262, 1105, 906),
                (0, 3411, 3678, 302, 361),
            ]
        )
    ]
    for s, k in sides:
        parts.append(
            lump(
                [
                    (501, 3451, -3193, 517, 804),
                    (885, 4152, -1839, 828, 898),
                    (983, 4271, -627, 933, 991),
                    (721, 4134, 1180, 710, 811),
                    (649, 3939, 2610, 560, 470),
                ],
                s,
            )
        )
        for i in range(6):
            z = -1780 + 515 * i
            parts.append(
                lump(
                    [
                        (773, 4466, z, 350, 370),
                        (1501, 3746, z - 61, 436, 369),
                        (1121, 2721, z + 213, 402, 266),
                        (291, 2244, z + 271, 313, 224),
                    ],
                    s,
                )
            )
    flesh(parts, "rib cage", "barrel", "belly", 0.0061)


def leg(s, k, front):
    key = ("fore" if front else "hind") + k
    row = rig.legs[key] * 1000
    x, z = abs(row[-1, 0]), row[-1, 2]
    knee = abs(row[1, 0])
    h = row[1, 1]
    f = 1 if front else -1
    a = abs(row[0, 0])
    b = row[0, 1]

    def foot(rows):
        return lump([(x + u, v, z + f * w, r, d) for u, v, w, r, d in rows], s)

    parts = [
        foot(
            [
                (a - x, b + 516, 264, 426, 472),
                (a - x, b, 321, 874, 970),
                (knee - x - 137, b - 798, 654, 815, 832),
                (knee - x, h, 896, 608, 634),
                (-11, 1489, 449, 571, 556),
                (0, 801, 93, 522, 561),
                (0, 359, -56, 697, 765),
                (0, -32, -49, 614, 608),
            ]
        ),
        foot(
            [
                (-421, b + 14, -53, 381, 561),
                (154, b - 611, -74, 532, 674),
                (233, h + 183, 333, 384, 495),
                (24, h - 317, 605, 231, 266),
            ]
        ),
        foot(
            [
                (116, h + 320, 983, 210, 345),
                (218, h - 127, 908, 381, 492),
                (319, 1295, 528, 341, 338),
                (218, 481, 224, 219, 211),
            ]
        ),
        foot(
            [
                (-292, 2189, 358, 263, 317),
                (-361, 1694, 205, 282, 268),
                (-304, 1090, -160, 241, 220),
                (-287, 461, -303, 252, 239),
            ]
        ),
    ]
    for j in (-1, 0, 1):
        parts.append(
            lump(
                [
                    (x + 290 * j, 474, z + 143, 254, 328),
                    (x + 402 * j, 312, z - 332, 317, 291),
                    (x + 473 * j, 168, z - 704 + 126 * abs(j), 282, 259),
                    (x + 493 * j, 131, z - 894 + 126 * abs(j), 142, 172),
                ],
                s,
            )
        )
    flesh(parts, "pillar " + key, "limb." + key, "hide." + key, 0.0039)
    thigh, shin, pad = [p + key for p in ("thigh.", "shin.", "foot.")]
    for j in (-1, 0, 1):
        u = x + 441 * j
        v = z + 167 * abs(j)
        horn(
            "toenail",
            [
                (u, 367, v - 362, 162, 134),
                (u + 18 * j, 391, v - 634, 261, 267),
                (u + 53 * j, 275, v - 888, 239, 227),
                (u + 128 * j, 132, v - 1091, 162, 143),
                (u + 117 * j, 56, v - 1277 + 71 * j, 47, 58),
                (u + 88 * j, 54, v - 1340 + 74 * j, 3, 5),
            ],
            s,
            pad,
            "toes." + key + str(j),
            "talon",
            "blade",
            step=3,
        )
        horn(
            "welt",
            [
                (u - 46 * j, 588, v - 275, 91, 96),
                (u, 584, v - 529, 242, 153),
                (u + 17 * j, 521, v - 721, 211, 162),
                (u + 38 * j, 435, v - 828, 85, 75),
                (u + 55 * j, 341, v - 933, 2, 2),
            ],
            s,
            pad,
            "cuff." + key,
            step=4,
        )
    for i in range(3):
        # Sliding rings around the cannon, opening at the inner ankle.
        base = 657 + i * 319
        c = z + f * (base - 552) * 0.44
        armour = horn(
            "greave",
            [
                (x - 228, base + 436, c - 251, 94, 174),
                (x + 74, base + 303, c - 370, 312, 388),
                (x + 423, base + 158, c - 331, 311, 426),
                (x + 589, base + 64, c - 113, 222, 341),
                (x + 642, base - 134, c + 241, 41, 99),
                (x + 656, base - 227, c + 384, 2, 3),
            ],
            s,
            shin,
            "shank." + key + str(i),
            "shell",
            "cross",
            step=3.3,
        )
        if i == (1 if front else 2):
            colony(armour, s, shin, key, c)
    for i in range(3):
        p = h + 462 * i
        horn(
            "cuirass",
            [
                (knee - 147, p + 646, z + f * 381, 353, 391),
                (knee + 271, p + 366, z + f * 503, 592, 737),
                (knee + 497, p + 67, z + f * 627, 443, 565),
                (knee + 597, p - 204, z + f * 643, 271, 372),
                (knee + 548, p - 481, z + f * 338, 2, 4),
            ],
            s,
            thigh,
            "knee." + key + str(i),
            "thorn",
            step=4,
        )
    horn(
        "heel claw",
        [
            (x + 202, 1116, z + 141, 179, 167),
            (x + 435, 894, z + 481, 217, 209),
            (x + 571, 656, z + 618, 128, 123),
            (x + 553, 488, z + 646, 2, 3),
        ],
        s,
        shin,
        "cuff." + key,
        "horn",
        "blade",
    )


def colony(armour, s, shin, key, z):
    # The lice lodge in a notch on a specific ring, so the whole brood
    # follows that plate even when the foot is completely off the ground.
    points = read(armour.data.vertices, "co", 3) * 1000
    points[:, 0] *= s
    x, y, w = points.T
    peak = np.argmax(x - 0.3 * abs(w - z))
    h = y[peak]
    for i, (dy, dz, r) in enumerate(
        [(0, 0, 65), (122, 41, 38), (-89, 72, 42), (78, -115, 28), (-34, -174, 53), (-47, -95, 20)]
    ):
        if s < 0 and i in (2, 3):
            continue
        d = np.hypot(y - h - dy, w - w[peak] - dz)
        a, b, c = points[np.argmax(x - 4 * d)]

        def louse(name, line, mat):
            horn(
                name,
                [(a + u * r, b + v * r, c + q * r, r * j, r * k) for u, v, q, j, k in line],
                s,
                shin,
                "lice." + key,
                mat,
                "cross",
                step=1.9,
            )

        louse(
            "burrowing louse",
            [
                (-0.64, 0.1, 0, 0.47, 0.53),
                (0.23, 0, 0, 0.98, 1.1),
                (1.11, -0.43, 0.31, 0.83, 0.77),
                (1.34, -1, 0.72, 0.53, 0.36),
                (1.29, -1.63, 0.96, 0.01, 0.02),
            ],
            "heart",
        )
        for j in (-1, 1):
            louse(
                "louse hook",
                [
                    (0.92, -0.51, j * 0.41, 0.31, 0.29),
                    (0.59, -0.84, j * 0.88, 0.25, 0.26),
                    (0.18, -0.7, j * 1.22, 0.145, 0.17),
                    (-0.38, -0.32, j * 1.38, 0.01, 0.01),
                ],
                "talon",
            )
        louse(
            "louse casque",
            [
                (0.25, 0.49, 0, 0.48, 0.61),
                (1.07, 0.21, 0.15, 0.6, 0.84),
                (1.66, -0.26, 0.32, 0.43, 0.55),
                (1.96, -0.85, 0.54, 0.02, 0.01),
            ],
            "thorn",
        )


def skull():
    parts = [
        lump(
            [
                (0, 3144, -5018, 115, 118),
                (0, 3194, -4833, 630, 352),
                (0, 3311, -4360, 894, 652),
                (0, 3511, -3691, 1183, 897),
                (0, 3705, -2861, 973, 908),
                (0, 3712, -2271, 529, 532),
            ]
        )
    ]
    for s, k in sides:
        parts.append(
            lump(
                [
                    (384, 3062, -4820, 201, 179),
                    (629, 3151, -4569, 252, 262),
                    (861, 3191, -4034, 308, 381),
                    (804, 3312, -3517, 346, 436),
                ],
                s,
            )
        )
    flesh(parts, "snout", "skull", "muzzle", 0.0026)
    for s, k in sides:
        eye(s, (849, 3422, -4546), 4.25)
        horn(
            "brow",
            [
                (270, 3420, -4964, 19, 61),
                (578, 3573, -4801, 126, 105),
                (876, 3656, -4497, 174, 149),
                (1138, 3780, -3973, 265, 284),
                (1329, 4134, -3544, 3, 6),
            ],
            s,
            "head",
            "brow" + k,
            step=2.9,
        )
        horn(
            "eye keel",
            [
                (568, 3281, -4788, 21, 27),
                (837, 3288, -4527, 111, 89),
                (1089, 3371, -4271, 148, 121),
                (1206, 3476, -4088, 3, 4),
            ],
            s,
            "head",
            "orbit" + k,
            "thorn",
            step=2.7,
        )
        horn(
            "temple",
            [
                (671, 3166, -4387, 37, 91),
                (1008, 3162, -4126, 243, 372),
                (1179, 3381, -3651, 361, 428),
                (1194, 3719, -3229, 214, 312),
                (1430, 4037, -2844, 5, 8),
            ],
            s,
            "head",
            "temple" + k,
        )
        horn(
            "cheek hook",
            [
                (913, 3381, -3814, 152, 151),
                (1095, 3091, -4141, 193, 224),
                (1152, 2868, -4417, 121, 147),
                (1089, 2621, -4655, 11, 16),
            ],
            s,
            "head",
            "hook" + k,
            "thorn",
            "blade",
        )
        horn(
            "mandible",
            [
                (723, 2943, -3591, 183, 237),
                (821, 2629, -4006, 211, 229),
                (659, 2415, -4439, 221, 223),
                (362, 2375, -4731, 144, 189),
                (24, 2411, -4823, 59, 107),
            ],
            s,
            "jaw",
            "jaw" + k,
        )
        horn(
            "burrowing spur",
            [
                (667, 2410, -4124, 121, 128),
                (929, 2364, -4486, 152, 193),
                (1046, 2432, -4807, 112, 142),
                (975, 2683, -5044, 49, 88),
                (801, 2882, -5140, 3, 6),
            ],
            s,
            "tine" + k,
            "fang" + k,
            "talon",
            "blade",
            step=2.6,
        )
        for i in range(3):
            horn(
                "beard",
                [
                    (470 + 166 * i, 2617, -4370 + 167 * i, 96, 135),
                    (579 + 124 * i, 2359, -4264 + 187 * i, 141, 151),
                    (555 + 169 * i, 2061 + 79 * i, -4209 + 211 * i, 86, 97),
                    (482 + 167 * i, 1851 + 98 * i, -4282 + 223 * i, 4, 7),
                ],
                s,
                "jaw",
                "jaw" + k,
                "thorn",
            )
    horn(
        "nasal boss",
        [
            (0, 3234, -5131, 43, 84),
            (0, 3451, -4866, 386, 232),
            (0, 3788, -4405, 576, 412),
            (0, 4092, -4020, 735, 456),
            (0, 4280, -3314, 734, 352),
            (0, 4401, -2850, 57, 95),
        ],
        1,
        "head",
        "bascinet",
        step=3.1,
    )
    horn(
        "breaker",
        [
            (0, 3674, -4447, 206, 288),
            (0, 3980, -4627, 271, 337),
            (0, 4278, -4851, 173, 224),
            (0, 4549, -4827, 87, 109),
            (0, 4774, -4708, 6, 8),
        ],
        1,
        "head",
        "breaker",
        "thorn",
        "blade",
        step=3,
    )
    horn(
        "chin",
        [
            (0, 2376, -4821, 147, 133),
            (0, 2352, -4547, 578, 274),
            (0, 2446, -4126, 691, 326),
            (0, 2694, -3581, 739, 461),
            (0, 2935, -3201, 543, 381),
        ],
        1,
        "jaw",
        "chin",
    )
    horn(
        "palate",
        [
            (0, 2501, -4696, 159, 74),
            (0, 2576, -4297, 509, 83),
            (0, 2850, -3785, 611, 271),
            (0, 3030, -3508, 584, 413),
        ],
        1,
        "jaw",
        "tongue",
        "heart",
        "",
        step=4,
    )
    for up, bone in [(-1, "head"), (1, "jaw")]:
        line = (
            [(716, 2991, -3831), (742, 2924, -4232), (618, 2911, -4591), (412, 2919, -4790), (0, 2951, -4901)]
            if up < 0
            else [(685, 2812, -3730), (653, 2618, -4092), (521, 2520, -4456), (364, 2514, -4690), (0, 2534, -4791)]
        )
        bed = []
        for s, k in sides:
            bed.append(lump([(*pt, 85, 56) for pt in line], s))
            for j, (x, y, z) in enumerate(spline(line, np.linspace(0.071, 0.966, 13))):
                if (s, up, j) in [(1, -1, 7), (-1, 1, 10), (1, 1, 4)]:
                    continue
                age = 0.5 + 0.5 * sin(j * 4.02 + up * 2.38 + s * 0.91)
                d = 111 + 128 * age + 108 * (j in (5, 9, 11))
                r = 39 + 19 * age
                broken = (j + s + up * 2) % 10 == 0
                if broken:
                    d = 93
                bed.append(
                    lump(
                        [
                            (x, y - 26 * up, z, 45, 36),
                            (x, y + 5 * up, z, 1.36 * r, 1.36 * r),
                            (x, y + up * (66 + 13 * age), z - 5, 0.95 * r, 0.91 * r),
                        ],
                        s,
                    )
                )
                horn(
                    "rasp",
                    [
                        (x, y, z, r * 0.7, r * 0.9),
                        (x + 7, y + up * 39, z - 8, r, r * 1.09),
                        (x + 21 * sin(j), y + up * d * 0.61, z - 16, 0.69 * r, 0.81 * r),
                        (
                            max(6, x - 16 + 24 * sin(4 * j + s)),
                            y + up * d,
                            z + 26 + 34 * sin(j),
                            21 if broken else 1,
                            24 if broken else 2,
                        ),
                    ],
                    s,
                    bone,
                    "teeth" + k + bone,
                    "fang",
                    "",
                    step=1.8,
                )
        gum = art.merge(bed, voxel=0.00225 / grade, soft=0.006, stuff=swatch("velvet"))
        gum["bone"], gum["skin"] = bone, "gum" + bone
        skin(gum, "velvet")


def carapace():
    # Vault of overlapping scutes. The ridge rises over the shoulders,
    # then divides into two rows of smaller flanges along the flanks.
    for j, (z, y, w) in enumerate(
        [
            (-2530, 4702, 1576),
            (-1330, 5379, 2131),
            (-102, 5934, 2241),
            (1078, 5356, 2111),
            (2180, 4841, 1721),
            (3119, 4228, 1379),
        ]
    ):
        bone = "shoulders" if j <= 1 else "trunk" if j <= 3 else "rump"
        horn(
            "ridge",
            [
                (0, y - 703, z - 1265, 163, 117),
                (0, y - 217, z - 803, 873, 477),
                (0, y, z - 37, 889, 581),
                (0, y + 143, z + 525, 517, 353),
                (0, y + 165, z + 872, 28, 43),
            ],
            1,
            bone,
            "ridge" + str(j),
            "shell",
            "mantle",
            step=5,
        )
        for s, k in sides:
            key = str(j) + k
            web = [("dome" + key, 0.14 * s, 1.53, 0.03, 0.97)] if j in (1, 2) else []
            horn(
                "vault",
                [
                    (0.38 * w, y - 459, z - 1400, 138, 184),
                    (0.52 * w, y - 86, z - 902, 0.49 * w, 461),
                    (0.61 * w, y + 44, z - 73, 0.61 * w, 589),
                    (0.66 * w, y + 38, z + 706, 0.514 * w, 460),
                    (0.8 * w, y + 54, z + 1137, 0.227 * w, 296),
                    (0.864 * w, y + 36, z + 1262, 3, 9),
                ],
                s,
                bone,
                "vault" + key,
                "shell",
                "mantle",
                web,
                step=4.2,
            )
            horn(
                "eave",
                [
                    (0.73 * w, y - 896, z - 921, 211, 231),
                    (0.886 * w, y - 525, z - 602, 591, 571),
                    (w, y - 473, z - 102, 561, 543),
                    (1.143 * w, y - 338, z + 599, 304, 351),
                    (1.238 * w, y - 201, z + 997, 4, 8),
                ],
                s,
                ("gill" + k if j == 1 else bone),
                "edge" + key,
                "thorn",
                step=5,
            )
            horn(
                "dorsal tooth",
                [
                    (w * 0.91, y - 547, z + 118, 228, 316),
                    (w * 1.091, y - 261, z + 92, 356, 398),
                    (w * 1.197, y + 92, z + 35, 211, 247),
                    (w * 1.294, y + 491, z - 103, 99, 164),
                    (w * 1.27, y + 802 + 95 * sin(2 * j + s), z - 388, 5, 6),
                ],
                s,
                bone,
                "spike" + key,
                "thorn",
                "blade",
                step=3.8,
            )
            if j in (1, 2, 3, 4):
                h = [0, 6761, 6997, 6759, 6332][j]
                horn(
                    "crest spine",
                    [
                        (443, y + 105, z + 279, 153, 212),
                        (464, y + 397, z + 381, 272, 289),
                        (531, y + 650, z + 454, 226, 287),
                        (574, h - 317, z + 462, 125, 195),
                        (571, h - 14 * (s + 1), z + 317, 3, 5),
                    ],
                    s,
                    bone,
                    "crest" + str(j),
                    "thorn",
                    "blade",
                )
            if j >= 2:
                for i in range(2):
                    c = y - 867 - 321 * i
                    horn(
                        "pleuron",
                        [
                            (w - 852, c + 183, z - 521, 201, 181),
                            (w - 295, c - 8, z - 276, 319, 517),
                            (w + 85, c - 195, z + 101, 267, 472),
                            (w + 257, c - 435, z + 373, 121, 273),
                            (w + 341, c - 523, z + 772, 8, 11),
                        ],
                        s,
                        bone,
                        "rib" + k + str(j),
                        "thorn",
                        step=5,
                    )
    for i in range(5):
        z = -3246 + i * 502
        horn(
            "apron",
            [
                (0, 3286, z - 551, 357, 163),
                (0, 2671, z - 362, 886, 302),
                (0, 2126, z, 617, 298),
                (0, 1669 + 117 * i, z + 282, 141, 217),
                (0, 1452 + 150 * i, z + 193, 3, 5),
            ],
            1,
            "neck" if i == 0 else "shoulders",
            "apron" + str(i // 2),
        )


def blades(s, k):
    mount = "saddle" + k
    horn(
        "shoulder yoke",
        [
            (1011, 4393, -1159, 521, 554),
            (1729, 4032, -1620, 829, 820),
            (2315, 3541, -1886, 797, 801),
            (2579, 3058, -2210, 731, 692),
            (2869, 2613, -2639, 431, 485),
        ],
        s,
        mount,
        "yoke" + k,
        "heart",
        "cross",
    )
    for i in range(3):
        x = 1814 + 346 * i
        y = 4311 - 414 * i
        horn(
            "shoulder arch",
            [
                (x - 816, y + 329, -1876, 308, 427),
                (x - 218, y + 241, -2286, 652, 682),
                (x + 262, y - 11, -2213, 682, 694),
                (x + 563, y - 123, -1761, 453, 534),
                (x + 686, y - 183, -1291, 223, 314),
                (x + 830, y - 46, -934, 6, 8),
            ],
            s,
            mount,
            "arch" + k + str(i),
            "shell",
            "cross",
            step=4,
        )
    for upper in [False, True]:
        key = ("small" if upper else "great") + k
        shaft = (
            [
                (2158, 3643, -2140, 254, 331),
                (2695, 3751, -2847, 429, 498),
                (3172, 3818, -3848, 303, 407),
                (3296, 3575, -4766, 221, 304),
                (3114, 3378, -5474, 146, 236),
                (2680, 3336, -6061, 93, 157),
                (2284, 3587, -6257, 44, 93),
                (1972, 4121, -6191, 2, 4),
            ]
            if upper
            else [
                (2466, 3066, -2259, 334, 437),
                (3110, 2430, -2883, 552, 627),
                (3551, 1624, -3906, 386, 526),
                (3557, 1194, -5026, 282, 413),
                (3114, 986, -6091, 221, 369),
                (2248, 1116, -6832, 193, 298),
                (1321, 1546, -7169, 132, 238),
                (968, 1982, -6962, 77, 159),
                (830, 2510, -6576, 3, 7),
            ]
        )
        horn("tusk", shaft, s, key, "ivory." + key, "horn", "blade", step=3.4)
        for j in range(3):
            points = spline(shaft, np.linspace(0.015 + j * 0.056, 0.196 + j * 0.051, 6))
            rows = []
            for i, (x, y, z, w, d) in enumerate(points):
                scale = [0.85, 1.25, 1.31, 1.17, 0.76, 0.01][i] * (1.03 - 0.084 * j)
                rows.append((x + 0.21 * w * i, y + 0.16 * d * i, z, scale * w, scale * d))
            horn("socket", rows, s, key, "socket." + key + str(j), "thorn", "blade", step=4.6)
        for i in range(4):
            x, y, z, w, d = spline(shaft, np.array([0.166 + i * 0.048]))[0]
            horn(
                "burr",
                [
                    (x, y, z, 99, 128),
                    (x + w * 0.54, y + 0.83 * d, z + 83, 157, 182),
                    (x + w * 0.79, y + d + 132, z + 146, 93, 109),
                    (x + w * 0.95, y + d + 205, z + 312, 3, 4),
                ],
                s,
                key,
                "denticles." + key,
                "thorn",
                "blade",
            )
    for i in range(4):
        x = 1461 + 223 * i
        horn(
            "lower strut",
            [
                (x, 4176 - i * 235, -1601, 212, 221),
                (x + 62, 3819 - i * 257, -2049, 211, 298),
                (x + 156, 3426 - i * 273, -2227, 161, 213),
                (x + 229, 3183 - i * 287, -2537, 5, 6),
            ],
            s,
            mount,
            "strut" + k,
            "shell",
            "blade",
        )


def save():
    parts = art._all()
    for part in parts:
        if part["bone"].startswith(("limb.", "foot.")):
            p = read(part.data.vertices, "co", 3)
            y = p[:, 1]
            y[:] = np.where(y < 0.058, 0.058 * np.exp(np.minimum(0, (y - 0.058) / 0.058)), y)
            y[y < 0.012] = 0
            part.data.vertices.foreach_set("co", p.ravel())
        part.data.shade_smooth()
        part.data.transform(art.ACROSS)
    scene = bpy.context.scene
    scene["creature"] = model
    scene["skeleton"] = json.dumps([(n, b, [v * 1000 for v in p]) for n, b, p in rig.skeleton()])
    scene.render.threads_mode = "FIXED"
    scene.render.threads = 8
    print(
        "Sculpt",
        sum(len(o.data.loops) - 2 * len(o.data.polygons) for o in parts),
        "triangles",
        len(parts),
        "parts",
        flush=True,
    )
    master.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.outliner.orphans_purge(do_recursive=True)
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(master), compress=True)


if __name__ == "__main__":
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.edit.use_global_undo = False
    for action in ("walk", "stand", "sweep"):
        for t in np.linspace(0, 1, 73):
            rig.pose(action, t, rig.skeleton())
    bpy.context.scene["aged"] = True
    barrel()
    skull()
    carapace()
    for s, k in sides:
        leg(s, k, True)
        leg(s, k, False)
        blades(s, k)
    souvenirs(grade)
    save()
