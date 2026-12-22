"""The Glut's tall spine thrower. The controls are in millimetres, nose towards -Z."""

from pathlib import Path
import sys
import json

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from carve import (
    art,
    bpy,
    np,
    read,
    swatch,
    skin,
    noise,
    paint,
    mix,
    ramp,
    bell,
    colour,
    sin,
    cos,
    spline,
    sweep,
    tooth,
    bundle,
)
from needler_rig import coil, sides, station, suffix, skeleton, reach, low_guard
from orbit import eye

master = Path.home() / ".local/share/claimfall-models/needler/needler.blend"


def anatomy():
    lumps = []

    def place(rows, s=1, shape=""):
        lumps.append(sweep("marrow", rows, side=s, shape=shape))

    place(coil, shape="coil")
    place(
        [
            (0, 69, 68, 155, 146),
            (0, 202, -32, 221, 239),
            (0, 381, -97, 186, 204),
            (0, 614, -58, 150, 157),
            (0, 859, 56, 142, 149),
            (0, 1112, 94, 189, 213),
            (0, 1348, 48, 265, 264),
            (0, 1510, -122, 249, 222),
            (0, 1555, -313, 176, 159),
            (0, 1510, -479, 147, 139),
            (0, 1468, -622, 130, 106),
            (0, 1442, -767, 89, 57),
            (0, 1431, -835, 37, 27),
            (0, 1437, -851, 9, 6),
        ]
    )
    place([(0, 1460, -391, 112, 74), (0, 1390, -484, 115, 81), (0, 1348, -544, 88, 63), (0, 1322, -590, 48, 31)])
    for s in sides:
        # Bands descending from the occiput into the intercostals.
        place(
            [
                (67, 1483, -535, 56, 69),
                (134, 1541, -360, 83, 106),
                (134, 1528, -98, 104, 146),
                (118, 1382, 100, 109, 143),
                (74, 1130, 201, 64, 91),
                (39, 776, 166, 26, 43),
            ],
            s,
        )
        place(
            [
                (107, 1452, -598, 34, 58),
                (105, 1432, -682, 31, 48),
                (82, 1419, -764, 27, 31),
                (38, 1414, -819, 21, 26),
                (4, 1413, -822, 9, 21),
            ],
            s,
        )
        place(
            [
                (52, 1442, -798, 17, 18),
                (110, 1461, -718, 29, 34),
                (146, 1492, -614, 30, 33),
                (153, 1520, -506, 23, 43),
            ],
            s,
        )
        # Scapula to elbow, wrist flexors, deltoid and ulnar cord.
        place(
            [
                (133, 1488, -106, 93, 110),
                (242, 1410, -48, 131, 133),
                (349, 1268, -6, 91, 102),
                (451, 1043 + 53 * s, 88 - 64 * s, 69, 83),
                (483, 1020 + 86 * s, -71 - 84 * s, 58, 69),
                (528, 1068 + 135 * s, -290 - 92 * s, 47, 59),
                (568, 1113 + 152 * s, -426 - 102 * s, 56, 58),
            ],
            s,
        )
        place(
            [
                (110, 1359, 144, 61, 90),
                (243, 1445, 69, 91, 119),
                (328, 1358, 62, 86, 104),
                (405, 1201 + 33 * s, 73 - 42 * s, 62, 68),
                (450, 1070 + 50 * s, 74 - 59 * s, 27, 35),
            ],
            s,
        )
        place(
            [
                (233, 1451, -138, 47, 52),
                (321, 1347, -107, 63, 62),
                (388, 1223, -50, 60, 78),
                (420, 1101 + 47 * s, 4 - 64 * s, 22, 32),
            ],
            s,
        )
        place(
            [
                (442, 1084 + 53 * s, 85 - 64 * s, 20, 28),
                (510, 1040 + 93 * s, -45 - 84 * s, 48, 59),
                (548, 1063 + 129 * s, -244 - 94 * s, 26, 28),
                (567, 1114 + 152 * s, -415 - 102 * s, 17, 21),
            ],
            s,
        )
        for j in range(6):
            y = 917 + 82 * j
            w = 115 + 17 * j
            place(
                [
                    (w * 0.41, y + 59, 163, 26, 40),
                    (w, y + 44, 102, 49, 73),
                    (w * 0.89, y - 35, -31 - 16 * j, 45, 42),
                    (55, y - 69, -86 - 28 * j, 24, 24),
                ],
                s,
            )

    body = art.merge(lumps, voxel=0.00146, soft=0.006, stuff=swatch("hide"))
    body.name = "anatomy"
    body["bone"], body["skin"] = "axial", "body"
    data = body.data
    # Work in chunks to keep the displacement independent of the surface area.
    p = read(data.vertices, "co", 3) * 1000
    n = read(data.vertices, "normal", 3)
    colours = np.empty_like(p)
    film = np.empty(len(p), np.float32)
    for i in range(0, len(p), 290000):
        part = slice(i, i + 290000)
        p[part], colours[part], film[part] = hide(p[part], n[part])
    p[:, 1] = np.maximum(6, p[:, 1])
    data.vertices.foreach_set("co", np.ascontiguousarray(p * 0.001).ravel())
    data.update()
    paint(body, colours, film)


def hide(p, n):
    x, y, z = p.T
    side = np.sign(x)
    X = abs(x)
    stain, grain, pores = [noise(p, scale, j) for j, scale in enumerate((44, 8.7, 1.9))]
    warp = 6 * (stain - 0.5) + 2.2 * (grain - 0.5)
    muscle = np.zeros_like(x)
    pale = muscle.copy()
    blood = muscle.copy()
    for cross, t, width, mask in [
        (X - 118 + 0.18 * (y - 1542) + 0.17 * (z + 380), (-z + 35) / 612, 92, ramp(y, 1345, 1521)),
        (y - 1466 + 0.16 * z - 0.5 * (X - 160), (-z + 118) / 641, 121, ramp(X, 79, 166)),
        (z + 33 + 0.32 * (y - 1330) + 0.16 * side * (1402 - y), (y - 993 - 50 * side) / 487, 102, ramp(X, 219, 317)),
        (X - 335 + 0.55 * (y - 1294), (y - 952 - 50 * side) / 515, 92, ramp(z, 110, -113) * ramp(X, 172, 271)),
        (y - 1056 - 113 * side + 0.26 * (z + 218 + 91 * side), (-z + 112 - 62 * side) / 567, 67, ramp(X, 387, 456)),
        (z - 91 - 0.25 * (y - 914) + 0.23 * (X - 151), (y - 364) / 1025, 151, ramp(X, 51, 129) * ramp(X, 321, 239)),
        (X - 77 + 0.078 * (y - 1211), (y - 700) / 771, 62, ramp(z, 123, 241)),
    ]:
        add, cord, vessel = bundle(cross, t, width, mask, grain, warp)
        muscle += add
        pale += cord
        blood += vessel
    belly = bell((y - 1112) / 287) * ramp(X, 58, 145) * ramp(X, 323, 218)
    rib = (y - 0.34 * z - 0.12 * X + warp) * 0.081
    muscle += belly * (5.6 * sin(rib) - 3 * bell((sin(rib) + 0.87) * 8))
    hollow = bell((y - 1052 - 56 * side) / 74) * ramp(X, 290, 411) * bell((z - 62 + 62 * side) / 108)
    throat = bell((z + 354) / 179) * ramp(y, 1510, 1359) * ramp(y, 1232, 1322)
    waist = (bell((y - 482) / 59) + 0.61 * bell((y - 837) / 51)) * ramp(z, 153, 7)
    joint = hollow + throat + waist * 0.55
    fold = 0.0
    for mask, across in [
        (hollow, y - 0.54 * z - 46 * side),
        (throat, z + 0.31 * y),
        (waist, y + 0.44 * z + 7 * stain),
    ]:
        phase = across + 1.45 * warp + 6 * sin(X * 0.031 + z * 0.028)
        fold += mask * (bell(sin(0.131 * phase) * 3.9) + 0.75 * bell(sin(0.077 * phase + 1) * 4.5))
    # Fan from the line of the spine to the outer tread. The long
    # lateral flexors gather where turns are tightest.
    low = ramp(y, 467, 238)
    flanks = ramp(abs(n[:, 1]), 0.89, 0.19) * low
    along = y + 0.052 * z + 0.023 * x + warp
    cord = bell((along - 106) / 15) + 0.73 * bell((along - 152) / 19) + 0.42 * bell((along - 69) / 9)
    muscle += flanks * (6.2 * cord - 4.7 * bell((along - 129) / 6))
    pale += 0.46 * cord * flanks
    blood += flanks * bell((along - 91 + 6 * sin(z * 0.025)) / 3.3)
    scales = ramp(y, 1340, 1445) * ramp(z, -442, -661)
    pore = ramp(pores, 0.66, 0.92)
    bumps = ramp(noise(p + warp[:, None] * 0.25, [6, 4, 8], 19), 0.39, 0.78)
    nasal = bell((X - 36 + 0.34 * (y - 1446)) / 9) * bell((y - 1447) / 15) * ramp(z, -788, -822)
    relief = muscle + 2 * blood - 2.62 * fold + 0.68 * scales * bumps + grain + 0.51 * pores - 0.47 * pore
    relief += -15 * nasal + 3.4 * bell((nasal - 0.19) / 0.11)
    orbit = bell((X - 141) / 45) * bell((z + 699) / 57) * bell((y - 1464) / 27)
    relief -= 17 * orbit
    dry = ramp(stain + 0.29 * grain - 0.25 * joint, 0.3, 0.91)
    rgb = mix(colour("hide"), (0.074, 0.041, 0.023), 0.11 + 0.58 * dry)
    rgb = mix(rgb, (0.083, 0.067, 0.058), dry * grain * 0.49)
    rgb = mix(rgb, colour("taut"), ramp(pale + 0.025 * muscle, 0.23, 1.47) * (0.43 + 0.24 * grain))
    rgb = mix(rgb, (0.104, 0.008, 0.009), joint * 0.52)
    rgb = mix(
        rgb,
        (0.021, 0.005, 0.007),
        0.59 * ramp(-muscle + fold * 4 + 1.8 * grain, -1, 4.2) + 0.52 * blood + 0.51 * pore,
    )
    dirt = ramp(y + stain * 43, 342, 97)
    rgb = mix(rgb, (0.025, 0.017, 0.012), dirt * (0.52 + 0.39 * grain))
    rgb = mix(rgb, (0.017, 0.003, 0.005), scales * ramp(y, 1435, 1398) * 0.87 + nasal * 2)
    rough = (0.31 + 0.086 * grain + 0.041 * dry + 0.063 * dirt - 0.094 * fold - 0.067 * joint - 0.08 * nasal).clip(
        0.16, 0.49
    )
    # Exposed triceps dry first, while the cords running into the elbow stay wet.
    triceps = ramp(X, 277, 382) * ramp(y, 1068, 1241) * ramp(y, 1486, 1304)
    rough += triceps * (0.099 * dry + 0.04)
    rgb = mix(rgb, (0.047, 0.022, 0.016), triceps * (0.24 + 0.38 * dry))
    return p + n * relief[:, None], rgb, rough


def face():
    jaw = sweep(
        "dentary",
        [
            (0, 1380, -451, 87, 58),
            (0, 1308, -537, 108, 73),
            (0, 1276, -662, 96, 48),
            (0, 1276, -762, 74, 31),
            (0, 1291, -808, 42, 21),
            (0, 1304, -825, 7, 6),
        ],
    )
    forks = [jaw]
    for s in sides:
        forks.append(
            sweep(
                "jaw hinge",
                [
                    (99, 1423, -500, 39, 47),
                    (109, 1341, -579, 40, 62),
                    (94, 1293, -671, 28, 35),
                    (64, 1281, -771, 20, 21),
                    (22, 1293, -815, 17, 15),
                ],
                side=s,
            )
        )
    jaw = art.merge(forks, voxel=0.0011, soft=0.0035, stuff=swatch("lip"))
    jaw["bone"], jaw["skin"] = "jaw", "chin"
    skin(jaw, "lip")
    sweep(
        "tongue",
        [
            (0, 1302, -807, 13, 8),
            (0, 1308, -744, 50, 15),
            (0, 1319, -660, 76, 25),
            (0, 1342, -573, 78, 43),
            (0, 1370, -515, 60, 47),
        ],
        "heart",
        1,
        "jaw",
        "bite",
    )
    for up, bone in [(-1, "head"), (1, "jaw")]:
        gums = []
        for s in sides:
            line = (
                [
                    (104, 1391, -544, 14, 11),
                    (102, 1384, -647, 15, 9),
                    (84, 1387, -743, 13, 9),
                    (54, 1391, -797, 12, 9),
                    (0, 1394, -825, 11, 8),
                ]
                if up < 0
                else [
                    (94, 1344, -543, 12, 11),
                    (91, 1321, -642, 14, 11),
                    (73, 1306, -744, 12, 10),
                    (46, 1306, -791, 13, 8),
                    (0, 1309, -815, 9, 7),
                ]
            )
            gums.append(sweep("gingiva", line, side=s))
            points = spline(line, np.linspace(0.06, 0.967, 14) + 0.012 * up)
            for j, (x, y, z, _, _) in enumerate(points):
                if (j, s, up) in [(6, -1, 1), (10, 1, -1), (3, -1, -1)]:
                    continue
                age = 0.5 + 0.5 * cos(1.85 * j + 2.65 * up + s * 0.91)
                length = 26 + 29 * age + 16 * (j in ([5, 9, 12] if up < 0 else [7, 11]))
                r = 6 + 3 * age
                tip = 0.24
                if (j + 3 * s + up) % 11 == 0:
                    length, r, tip = 17, 7, 3.7
                if j < 4:
                    length *= 0.76
                if j == 13:
                    x = max(8, x)
                gums.append(
                    tooth(
                        (max(x - (4 if up > 0 else 0), 7), y, z + (5 if up > 0 else 0)),
                        s,
                        up,
                        bone,
                        "bite",
                        length,
                        r,
                        2.5 + 3.8 * sin(j * 2.34 + up + s),
                        age,
                        tip,
                        6 * sin(j * 3.5 + s),
                    )
                )
        band = art.merge(gums, voxel=0.00088, soft=0.0027, stuff=swatch("velvet"))
        band["bone"], band["skin"] = bone, "bite"
        skin(band, "velvet")
    for s in sides:
        eye(s, (137, 1462, -697), 1.17)
        sweep(
            "orbital arch",
            [
                (39, 1455, -821, 3, 4),
                (109, 1484, -747, 19, 18),
                (159, 1500, -674, 30, 27),
                (171, 1534, -563, 26, 36),
                (201, 1599, -454, 1, 2),
            ],
            "thorn",
            s,
            "head",
            "eyes",
        )
        sweep(
            "orbital floor",
            [
                (82, 1429, -758, 7, 8),
                (124, 1433, -718, 16, 13),
                (158, 1442, -667, 19, 15),
                (177, 1453, -621, 11, 22),
                (179, 1458, -588, 2, 4),
            ],
            "thorn",
            s,
            "head",
            "cheek",
        )
        sweep(
            "cheek",
            [
                (105, 1411, -705, 12, 15),
                (154, 1449, -611, 37, 55),
                (164, 1480, -506, 41, 82),
                (175, 1527, -425, 29, 65),
                (223, 1578, -368, 1, 2),
            ],
            "shell",
            s,
            "head",
            "cheek",
            "fin",
        )
        sweep(
            "face hook",
            [
                (145, 1479, -520, 31, 35),
                (164, 1392, -597, 28, 39),
                (162, 1349, -664, 17, 27),
                (147, 1330, -727, 3, 5),
            ],
            "thorn",
            s,
            "head",
            "cheek",
            "blade",
        )
        sweep(
            "ramus",
            [
                (48, 1272, -799, 12, 14),
                (87, 1262, -738, 27, 34),
                (122, 1298, -623, 33, 51),
                (142, 1375, -533, 18, 42),
                (135, 1425, -510, 2, 3),
            ],
            "shell",
            s,
            "jaw",
            "chin",
            "blade",
        )
        sweep(
            "mandibular spur",
            [
                (104, 1307, -667, 16, 22),
                (139, 1277, -733, 23, 25),
                (152, 1273, -793, 16, 20),
                (149, 1306, -843, 8, 14),
                (138, 1340, -859, 1, 1),
            ],
            "talon",
            s,
            "jaw",
            "chin",
            "blade",
        )
    sweep(
        "keel",
        [(0, 1282, -830, 27, 10), (0, 1252, -788, 73, 47), (0, 1239, -649, 69, 31), (0, 1262, -528, 18, 19)],
        "thorn",
        1,
        "jaw",
        "chin",
    )


def hood():
    # The longitudinal split is an occluded second bite. The lip is
    # continuous down to the nasal ridge. The two valves can hinge apart.
    line = [
        (0, 1492, -812, 8, 17),
        (0, 1528, -737, 59, 64),
        (0, 1614, -616, 115, 101),
        (0, 1741, -487, 164, 118),
        (0, 1862, -355, 192, 123),
        (0, 1969, -243, 176, 103),
        (0, 2050, -138, 129, 72),
        (0, 2088, -62, 52, 39),
        (0, 2107, -14, 3, 5),
    ]
    for s in sides:
        k = suffix(s)
        b = "hood" + k
        rows = [(w + 8, y, z, w, h) for _, y, z, w, h in line]
        sweep(
            "maxillary shield",
            rows,
            "crown",
            s,
            b,
            "hood" + k,
            "valve",
            (447, 351),
            webs=[("hood" + k, 0.09 * s, 1.28, 0.104, 0.91)],
        )
        sweep(
            "labrum",
            [(16, y + 0.03 * h, z, 12 + min(w * 0.076, 14), 0.43 * h + 2) for _, y, z, w, h in line],
            "thorn",
            s,
            b,
            "seam",
            resolution=(375, 89),
        )
        sweep(
            "lip of hood",
            [(16, y + 0.36 * h, z, 5 + min(w * 0.052, 7), 0.18 * h + 2) for _, y, z, w, h in line],
            "heart",
            s,
            b,
            "seam",
            resolution=(384, 61),
        )
        for i, (_, y, z, w, h) in enumerate(spline(line, np.linspace(0.193, 0.806, 13) + 0.012 * s)):
            age = sin(i * 3.68 + s)
            sweep(
                "palatal barb",
                [
                    (23, y + 0.49 * h, z, 7, 8),
                    (14, y + 0.57 * h, z - 2, 7, 8),
                    (6, y + 0.68 * h + age * 4, z + 1, 4, 5),
                    (-3 + 4 * age, y + 0.68 * h + age * 6, z + 9, 0.4, 0.4),
                ],
                "fang",
                s,
                b,
                "seam",
                "cross",
            )
        sweep(
            "wing of palate",
            [
                (98, 1609, -622, 4, 6),
                (165, 1743, -546, 23, 33),
                (260, 1866, -410, 33, 43),
                (338, 1966, -259, 36, 51),
                (367, 2064, -167, 20, 32),
                (365, 2144, -139, 1, 2),
            ],
            "thorn",
            s,
            b,
            "rim" + k,
            "fin",
            (329, 157),
        )
        sweep(
            "costa",
            [
                (56, 1502, -767, 16, 19),
                (146, 1577, -592, 38, 36),
                (259, 1711, -420, 53, 59),
                (366, 1830, -266, 48, 73),
                (421, 1926, -132, 43, 67),
                (478, 2021, -54, 31, 49),
                (499, 2146, -38, 1, 1),
            ],
            "fin",
            s,
            b,
            "rim" + k,
            "fin",
        )
        sweep(
            "pinna",
            [
                (226, 1683, -429, 21, 28),
                (329, 1748, -281, 47, 52),
                (414, 1787, -128, 37, 56),
                (471, 1823, -30, 19, 37),
                (549, 1915, 41, 1, 2),
            ],
            "thorn",
            s,
            b,
            "rim" + k,
            "blade",
        )
        sweep(
            "cusp",
            [
                (287, 1917, -198, 27, 41),
                (327, 2002, -125, 52, 65),
                (328, 2096, -48, 36, 51),
                (301, 2162, -14, 15, 26),
                (282, 2197, -22, 1, 1),
            ],
            "thorn",
            s,
            b,
            "rim" + k,
            "fin",
        )
    sweep(
        "nasal",
        [
            (0, 1443, -853, 5, 6),
            (0, 1491, -800, 47, 34),
            (0, 1551, -728, 62, 39),
            (0, 1608, -661, 28, 32),
            (0, 1655, -607, 3, 4),
        ],
        "shell",
        1,
        "head",
        "eyes",
    )


def arm(s):
    k = suffix(s)
    shoulder, elbow, hook = "upper" + k, "fore" + k, "hook" + k

    def limb(name, rows, kind, bone, group, shape="blade"):
        # Y and Z offsets diminish from wrist to shoulder.
        sweep(
            name, [(x, y + s * a, z - s * b, w, h) for x, y, z, w, h, a, b in rows], kind, s, bone, group + k, shape
        )

    limb(
        "clavicle",
        [
            (166, 1504, -190, 37, 58, 0, 0),
            (252, 1451, -144, 97, 120, 0, 0),
            (324, 1363, -91, 82, 107, 0, 0),
            (374, 1288, -63, 52, 74, 15, 12),
            (421, 1243, -78, 2, 3, 26, 22),
        ],
        "shell",
        shoulder,
        "upper",
        "fin",
    )
    limb(
        "elbow spur",
        [
            (369, 1220, 28, 24, 37, 35, 39),
            (452, 1077, 65, 73, 94, 53, 64),
            (490, 986, 69, 62, 84, 56, 67),
            (505, 929, 80, 27, 53, 59, 71),
            (495, 867, 113, 1, 1, 62, 71),
        ],
        "thorn",
        shoulder,
        "upper",
    )
    limb(
        "foreguard",
        [
            (456, 1046, 86, 54, 70, 54, 64),
            (499, 1038, -29, 79, 97, 83, 73),
            (535, 1086, -225, 72, 91, 122, 93),
            (566, 1126, -383, 46, 64, 152, 102),
            (588, 1125, -465, 1, 2, 152, 102),
        ],
        "shell",
        elbow,
        "guard",
    )
    limb(
        "carpus",
        [
            (489, 970, -74, 25, 33, 85, 77),
            (543, 1018, -177, 46, 58, 110, 84),
            (570, 1086, -282, 38, 51, 129, 92),
            (610, 1194, -370, 2, 3, 148, 102),
        ],
        "thorn",
        elbow,
        "guard",
    )
    limb(
        "socket",
        [
            (546, 1099, -319, 41, 38, 145, 102),
            (567, 1112, -434, 73, 87, 152, 102),
            (591, 1084, -546, 82, 98, 174, 116),
            (607, 1024, -634, 54, 76, 216, 151),
            (604, 933, -705, 2, 2, 243, 186),
        ],
        "shell",
        hook,
        "socket",
    )
    limb(
        "striking lip",
        [
            (559, 1168, -429, 22, 31, 152, 102),
            (583, 1153, -527, 49, 68, 174, 119),
            (615, 1087, -621, 47, 54, 212, 140),
            (631, 1044, -712, 12, 21, 236, 181),
            (629, 1042, -751, 1, 1, 251, 209),
        ],
        "thorn",
        hook,
        "socket",
        "fin",
    )
    limb(
        "sickle",
        [
            (580, 1092, -485, 37, 57, 163, 100),
            (588, 1027, -615, 57, 83, 192, 146),
            (572, 902, -746, 47, 68, 209, 207),
            (536, 745, -831, 33, 51, 196, 251),
            (487, 604, -856, 17, 33, 166, 267),
            (423, 516, -751, 0.7, 0.9, 129, 273),
        ],
        "horn",
        hook,
        "blade",
    )
    for j in range(2):
        z = -493 + 99 * j
        limb(
            "catch",
            [
                (538, 1082, z, 21, 32, 155, 102),
                (527, 994, z - 23, 28, 34, 152, 110),
                (507, 895 + 22 * j, z - 46, 12, 22, 152, 124),
                (468, 835 + 42 * j, z - 61, 1, 1, 151, 146),
            ],
            "horn",
            hook,
            "blade",
        )
    for j in range(2):
        limb(
            "spur",
            [
                (574, 1154, -501 + 94 * j, 15, 25, 157, 102),
                (608, 1181, -475 + 97 * j, 28, 35, 161, 102),
                (631, 1250 - 24 * j, -425 + 101 * j, 1, 1, 164, 102),
            ],
            "thorn",
            hook,
            "socket",
        )


def battery(s):
    k = suffix(s)
    gate = "gate" + k
    # Quills incline independently of the overhanging covers.
    for j in range(6):
        x = 268 + j * 39
        y = 1479 - 23 * j
        for row in range(2):
            z = 201 - 54 * row + 10 * sin(j + s)
            reach = 355 + 57 * cos(1.6 * j + s) - 63 * row
            # Paired soft follicles sit proud of the quill sac, so that
            # the roots are still seated when the lid has folded away.
            sweep(
                "follicle",
                [
                    (x - 83, y - 67, z + 61, 19, 29),
                    (x - 35, y - 28, z + 37, 31, 41),
                    (x, y, z, 33, 38),
                    (x + 18, y + 20 + 27 * row, z - 45, 30, 34),
                    (x + 26, y + 32 + 42 * row, z - 69, 16, 18),
                ],
                "heart",
                s,
                "barbs" + k,
                "collar",
                "cross",
                (96, 103),
            )
            sweep(
                "lance",
                [
                    (x - 54, y - 45, z + 48, 19, 23),
                    (x, y, z, 26, 32),
                    (x + 34, y + 41 + row * 55, z - 92, 20, 25),
                    (x + 56, y + 69 + row * 58, z - 0.73 * reach, 11, 16),
                    (x + 73 + 11 * j, y + 126 - 7 * j + row * 59, z - reach, 0.45, 0.55),
                ],
                "talon" if row == 0 else "horn",
                s,
                "barbs" + k,
                "rack" + k,
                "blade",
            )
    sweep(
        "bursa",
        [
            (157, 1428, 122, 50, 84),
            (222, 1421, 193, 96, 119),
            (316, 1389, 223, 93, 99),
            (395, 1361, 204, 73, 86),
            (460, 1311, 151, 24, 36),
        ],
        "heart",
        s,
        "barbs" + k,
        "rack" + k,
        "cross",
    )
    for j in range(3):
        # The posterior lip of the opening is grown into the quill sac.
        x = 179 + j * 62
        sweep(
            "quill collar",
            [
                (x - 71, 1487 - j * 23, 170, 31, 48),
                (x - 13, 1481 - j * 23, 249, 54, 63),
                (x + 38, 1450 - j * 21, 286, 51, 61),
                (x + 96, 1442 - j * 26, 324, 23, 36),
                (x + 129, 1461 - j * 22, 369, 1, 1),
            ],
            "shell",
            s,
            "barbs" + k,
            "collar",
            "fin",
            (146, 180),
        )
        x = 202 + 68 * j
        sweep(
            "rack buttress",
            [
                (x - 32, 1428 - 18 * j, 146, 23, 51),
                (x, 1393 - 22 * j, 235, 42, 57),
                (x + 37, 1378 - 24 * j, 285, 51, 43),
                (x + 96, 1364 - 18 * j, 301, 27, 35),
                (x + 139, 1371 - 14 * j, 339, 1, 1),
            ],
            "thorn",
            s,
            "barbs" + k,
            "rack" + k,
            "cross",
            resolution=(123, 115),
        )
    sweep(
        "lid",
        [
            (138, 1517, -52, 41, 59),
            (258, 1571, -6, 116, 117),
            (363, 1547, 112, 130, 125),
            (424, 1502, 229, 91, 106),
            (476, 1451, 372, 36, 56),
            (492, 1450, 459, 1, 1),
        ],
        "shell",
        s,
        gate,
        "gate" + k,
        "fin",
        resolution=(262, 341),
    )
    for j in range(3):
        x = 243 + 78 * j
        y = 1638 - 39 * j
        z = 65 * j
        sweep(
            "shutter",
            [
                (x - 46, y - 92, z - 83, 18, 24),
                (x, y - 8, z, 55, 68),
                (x + 42, y + 2, z + 129, 52, 71),
                (x + 62, y - 1, z + 235, 31, 53),
                (x + 73, y + 27, z + 348 - 35 * j, 1, 1),
            ],
            "thorn",
            s,
            gate,
            "shutter" + k,
            "fin",
            resolution=(156, 154),
        )


def armour():
    for s in sides:
        sweep(
            "nuchal flange",
            [
                (71, 1653, -218, 44, 51),
                (105, 1676, -94, 66, 82),
                (127, 1656, 41, 79, 111),
                (151, 1614, 164, 46, 80),
                (107, 1589, 276, 1, 2),
            ],
            "shell",
            s,
            "chest",
            "shutter" + suffix(s),
            "fin",
            (195, 208),
        )
    # The chest scutes ride independently of the flexible ribs underneath.
    for j, (y, z, w, h) in enumerate(
        [
            (159, -256, 174, 86),
            (278, -293, 190, 77),
            (404, -293, 166, 68),
            (521, -251, 155, 62),
            (640, -201, 139, 52),
            (750, -143, 138, 53),
            (866, -92, 147, 54),
            (978, -96, 156, 58),
            (1092, -130, 173, 59),
            (1206, -191, 204, 71),
            (1322, -260, 220, 83),
        ]
    ):
        bone = "root" if j < 3 else ("lumbar" if j < 7 else "chest")
        key = "breast" if j >= 7 else ("belly" if j > 2 else "grip")
        sweep(
            "scute",
            [
                (0, y - 99, z + 18, 4, 7),
                (0, y - 52, z - 7, w * 0.69, h * 0.71),
                (0, y + 5, z, w, h),
                (0, y + 70, z + 11, w * 0.91, h * 0.78),
                (0, y + 116, z + 54, w * 0.48, 16),
            ],
            "shell",
            1,
            bone,
            key,
            "scute",
            (135, 247),
            webs=[("ventral" if j < 6 else "sternum", 0, 1.31, 0.09, 0.836)] if 1 < j < 10 else (),
        )
    for i, (y, z, w, h) in enumerate(
        [
            (331, 81, 186, 107),
            (516, 101, 148, 84),
            (692, 148, 129, 91),
            (874, 203, 151, 101),
            (1057, 272, 187, 125),
            (1244, 302, 227, 147),
            (1422, 257, 203, 134),
            (1550, 104, 190, 126),
            (1624, -118, 179, 118),
        ]
    ):
        bone = "root" if i == 0 else ("lumbar" if i < 4 else "chest")
        sweep(
            "vertebra",
            [
                (0, y + 97, z - 46, 53, 26),
                (0, y + 47, z - 5, w * 0.83, h * 0.81),
                (0, y - 41, z, w, h),
                (0, y - 136, z + 17, w * 0.62, h * 0.66),
                (0, y - 208, z + 57, 1, 2),
            ],
            "shell",
            1,
            bone,
            "spine" + str(i // 3),
            "fin",
            (145, 212),
        )
        for s in sides:
            sweep(
                "costal hook",
                [
                    (w * 0.39, y + 33, z + 18, 29, 37),
                    (w * 0.79, y - 19, z - 11, 48, 66),
                    (w * 0.98, y - 61, z - 92, 33, 56),
                    (w * 1.08, y - 113, z - 178, 7, 12),
                ],
                "thorn",
                s,
                bone,
                "ribs" + suffix(s),
                "fin",
                (112, 98),
            )


def tail():
    # The scutes wrap the smooth, weight-bearing belly. Downward edges
    # flatten against the substrate. Ridges taper with the vertebrae.
    for j, t in enumerate(np.linspace(0.053, 0.952, 25)):
        (x, y, z, w, h), frame = station(t)
        b = "coil" + str(min(12, round(13 * t)))

        def local(p, d):
            return p @ frame + [x, y, z], d @ frame

        length = 249 - 106 * t
        for dorsal in [False, True]:
            height = h * (0.78 if dorsal else -0.78)
            rows = [
                (0, height * 0.84, -0.43 * length, 0.62 * w, 0.22 * h),
                (0, height, -0.18 * length, w * 1.135, 0.59 * h),
                (0, height * 0.97, 0.32 * length, 1.09 * w, 0.57 * h),
                (0, height * 1.07, 0.63 * length, 0.59 * w, 0.41 * h),
                (0, height * 1.13, 0.87 * length, 1, 1),
            ]
            sweep(
                "caudal" if dorsal else "tread",
                rows,
                "shell" if dorsal else "thorn",
                1,
                b,
                "tail" + str(int(np.searchsorted([4, 9, 15], j, side="right"))) if dorsal else "pads",
                "gripping" if dorsal else "pad",
                (108, 163),
                turn=local,
            )


def finish():
    # Recover ground contact on the grips and preserve the original scale.
    parts = art._all()
    for part in parts:
        # The near arm must also clear the jaw and breast in projection.
        bone = part["bone"]
        if bone in ("fore.r", "hook.r", "fore.l", "hook.l", "axial"):
            p = read(part.data.vertices, "co", 3)
            if bone == "axial":
                x, y, z = p.T
                f = ramp(x, 0.328, 0.434) * ramp(y, 0.51, 0.79) * ramp(z, 0.055, -0.108)
                take = f > 0
                p[take] += f[take, None] * (reach(p[take]) - p[take])
                f = ramp(-x, 0.337, 0.452) * ramp(y, 0.44, 0.79) * ramp(z, 0.159, 0.061)
                take = f > 0
                p[take] += f[take, None] * (low_guard(p[take]) - p[take])
            else:
                turn = reach if bone.endswith(".r") else low_guard
                p = turn(p).astype(np.float32)
            part.data.vertices.foreach_set("co", p.ravel())
        if bone.startswith("coil"):
            p = read(part.data.vertices, "co", 3)
            y = p[:, 1]
            y[:] = np.where(y < 0.021, 0.001 + 0.02 * np.exp(np.minimum(0, (y - 0.021) / 0.02)), y)
            part.data.vertices.foreach_set("co", p.ravel())
        part.data.shade_smooth()
        part.data.transform(art.ACROSS)
    bpy.context.scene["skeleton"] = json.dumps(skeleton())
    bpy.context.scene["creature"] = "needler"
    print(
        "Sculpt", sum(len(o.data.loops) - 2 * len(o.data.polygons) for o in parts), "triangles", len(parts), "parts"
    )
    master.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.outliner.orphans_purge(do_recursive=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(master), compress=True)


bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.preferences.edit.use_global_undo = False
anatomy()
face()
hood()
armour()
tail()
for side in sides:
    arm(side)
    battery(side)
finish()
