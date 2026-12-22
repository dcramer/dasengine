"""Halcyon duelist. Curves run up from the toes, along the ribs, over the crown."""

import sys, json
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import form
from form import *
from finery import *


def trunk():
    bone("stage", None, (0, 44, 0))
    bone("base", "stage", (0, 0, 0))
    bone("hips", "base", (0, 1090, 0))
    bone("spine", "hips", (0, 1250, 12))
    b = bone("chest", "spine", (0, 1450, 0))
    bone("neck", b, (0, 1780, -30))
    bone("head", "neck", (0, 1930, -95))
    sweep(
        "corset",
        "spine",
        "suit",
        [
            (0, 959, 21, 4, 4),
            (0, 1020, 18, 163, 122),
            (0, 1110, 19, 196, 141),
            (0, 1240, 28, 147, 117),
            (0, 1330, 18, 133, 107),
            (0, 1470, 0, 191, 145),
            (0, 1600, -4, 278, 180),
            (0, 1710, -9, 310, 176),
            (0, 1795, 0, 228, 119),
            (0, 1840, 10, 4, 4),
        ],
        axis=Y,
        res=(52, 42),
    )
    line(
        "neck",
        "neck",
        "skin",
        [(0, 1720, 0, 129), (0, 1820, -30, 108), (0, 1940, -102, 81), (0, 2000, -110, 64)],
        90,
    )
    glass = sweep(
        "looking glass",
        b,
        "mirror",
        [
            (0, 1405, -162, 1, 1),
            (0, 1460, -185, 110, 34),
            (0, 1540, -196, 251, 56),
            (0, 1640, -195, 320, 78),
            (0, 1733, -170, 296, 59),
            (0, 1786, -148, 210, 30),
            (0, 1810, -123, 1, 1),
        ],
        axis=Y,
        bow=0.47,
        lip=15,
        res=(76, 42),
    )
    if not grey:
        gorget()
        relief(glass)
        # Set the old repair low enough to show below the shoulder arch.
        path = [
            (0.182, 0.208, 0.25),
            (0.225, 0.327, 2.1),
            (0.26, 0.37, 3.5),
            (0.274, 0.432, 2.3),
            (0.32, 0.484, 4.2),
            (0.339, 0.548, 3.1),
            (0.38, 0.598, 1.9),
            (0.421, 0.667, 0.23),
        ]
        chase(glass, "flute", [(t, u, w * 1.58) for t, u, w in path], res=(14, 48))
        chase(glass, "scar", path, offset=4.1, res=(14, 48))
        jewel("pride", b, (0, 1596, -267), Y, F, 62, 136, "side")
        jewel("keystone", b, (0, 1628, 237), Y, -F, 68, 161)
        jewel("clasp", "hips", (0, 1114, -198), Y, F, 41, 103)
    sweep(
        "mantle",
        b,
        "brass",
        [
            (0, 1370, 130, 1, 1),
            (0, 1510, 159, 215, 45),
            (0, 1670, 173, 301, 73),
            (0, 1760, 147, 272, 57),
            (0, 1842, 101, 6, 3),
        ],
        front=-F,
        axis=Y,
        bow=0.43,
        lip=16,
        res=(56, 32),
    )
    # The cuirass is articulated along a chevron. Each leaf tucks up
    # under the next, leaving a narrow reveal at its lower edge.
    for i, (w, z) in enumerate([(123, -114), (147, -139), (186, -165)]):
        y = 1193 + i * 86

        def chevron(p, t, a):
            p[:, :, 1] += abs(sin(a)) ** 1.45 * 61 + sin(a) ** 2 * 14
            p[:, :, 2] += 17 * abs(sin(a)) ** 1.45 - 9 * bell(sin(a) / 0.19) * ramp(cos(a), 0, 1)

        shield = sweep(
            "lamella",
            "spine",
            "brass",
            [
                (0, y, z - 21, 3, 1),
                (0, y + 20, z - 22, w * 0.53, 12),
                (0, y + 31, z - 16, w * 0.9, 17),
                (0, y + 57, z - 9, w, 16),
                (0, y + 91, z + 6, w * 0.82, 11),
                (0, y + 114, z + 21, w * 0.22, 4),
            ],
            axis=Y,
            bow=0.54,
            lip=7,
            res=(52, 23),
            detail=chevron,
        )
        if grey:
            continue
        for k in (-1, 1):
            chase(
                shield,
                "frame",
                [
                    (0.045, 0, 0.3),
                    (0.18, k * 0.61, 4),
                    (0.32, k * 0.94, 6),
                    (0.43, k * 1.27, 5),
                    (0.67, k * 1.42, 1),
                ],
                res=(12, 26),
            )
            line(
                "gusset",
                "spine",
                "seal",
                [
                    (k * 50, y + 48, z + 5, 9),
                    (k * 107, y + 92, z + 34, 12),
                    (k * (w + 4), y + 135, z + 99, 11),
                    (k * (w - 9), y + 145, z + 148, 4),
                ],
                9,
                front=X,
                res=(12, 18),
            )
        if i:
            line(
                "vent",
                "spine",
                "onyx",
                [(k * 79, y + 35 * abs(k) - 3, z - 13 + 30 * k * k, 7) for k in np.linspace(-1, 1, 11)],
                7,
                res=(12, 28),
            )
            line(
                "spark",
                "spine",
                "eye",
                [
                    (k * 63, y + 29 * abs(k) - 4, z - 20 + 20 * k * k, 2.1 * (1 - abs(k)) + 0.2)
                    for k in np.linspace(-1, 1, 11)
                ],
                2,
                res=(10, 28),
            )
    sweep(
        "vow",
        "hips",
        "brass",
        [
            (0, 971, -156, 2, 1),
            (0, 1080, -175, 81, 27),
            (0, 1160, -151, 119, 36),
            (0, 1228, -113, 68, 22),
            (0, 1250, -97, 3, 2),
        ],
        axis=Y,
        bow=0.52,
        lip=12,
    )
    sash = sweep(
        "train",
        "sash0",
        "cloth",
        [
            (-41, 337, -267, 80, 6),
            (-2, 493, -286, 98, 8),
            (6, 680, -269, 94, 11),
            (-22, 872, -220, 75, 12),
            (0, 1100, -161, 70, 12),
        ],
        axis=Y,
        detail=train,
        res=(68, 48),
    )
    if not grey:
        trophies(sash)


def portrait():
    b = "head"
    sweep(
        "visage",
        b,
        "face",
        [
            (0, 1880, -190, 1, 1),
            (0, 1900, -175, 37, 52),
            (0, 1950, -147, 68, 89),
            (0, 1995, -143, 90, 103),
            (0, 2050, -124, 100, 109),
            (0, 2114, -103, 88, 92),
            (0, 2160, -82, 58, 59),
            (0, 2170, -70, 1, 1),
        ],
        axis=Y,
        detail=brow,
        res=(124, 108),
    )
    crown = sweep(
        "diadem",
        b,
        "brass",
        [
            (0, 2030, -252, 1, 1),
            (0, 2080, -202, 86, 36),
            (0, 2130, -126, 113, 53),
            (0, 2145, -19, 93, 43),
            (0, 2148, 101, 61, 32),
            (0, 2134, 201, 32, 19),
            (0, 2112, 259, 1, 1),
        ],
        front=Y,
        bow=0.53,
        lip=10,
        res=(56, 38),
    )

    if not grey:
        chase(
            crown,
            "stone",
            [(0.06, 0, 2), (0.26, 0, 18), (0.52, 0, 20), (0.77, 0, 9), (0.97, 0, 1)],
            offset=-11,
            res=(24, 40),
        )
        jewel("meridian", b, (0, 2067, -247), (0, 1, 0.5), F, 17, 44)


def shoulder(s):
    b = "chest"
    vault = sweep(
        "vault",
        b,
        "brass",
        [
            (137, 1640, -213, 17, 23),
            (202, 1776, -219, 66, 48),
            (209, 1935, -151, 54, 40),
            (258, 2050, -58, 49, 38),
            (329, 2079, 63, 43, 37),
            (352, 2011, 163, 36, 31),
            (296, 1820, 206, 52, 48),
            (232, 1653, 144, 24, 24),
        ],
        front=X,
        bow=0.18,
        lip=9,
        res=(44, 48),
    )
    if not grey:
        bridle(vault)
    dome = sweep(
        "pauldron",
        b,
        "brass",
        [
            (337, 1540, -12, 2, 2),
            (405, 1592, 0, 161, 91),
            (420, 1680, 2, 219, 150),
            (392, 1798, 14, 209, 148),
            (376, 1890, 51, 141, 106),
            (403, 1994, 127, 2, 2),
        ],
        front=X,
        axis=Y,
        bow=0.14,
        lip=12,
        res=(72, 40),
    )
    field(dome, 0.115, 0.97, 1.78, "standard")
    if not grey:
        sweep(
            "eave",
            b,
            "brass",
            [
                (350, 1544, 17, 3, 2),
                (473, 1577, 12, 190, 41),
                (537, 1613, 4, 205, 44),
                (586, 1657, 6, 116, 32),
                (615, 1727, 50, 2, 1),
            ],
            front=X,
            axis=Y,
            bow=0.45,
            lip=11,
            res=(42, 25),
        )


def field(o, start, end, span, name):
    # The panel and its seating follow the same turns, even over a double curvature.
    for mat, scale in [("frame", 1), ("onyx", 0.956), ("side", 0.89)]:
        if grey and mat != "side":
            continue
        n, m = (76, 42) if mat == "side" else (56, 34)
        count = 24 if grey else n * 4
        t = np.linspace(0, 1, 17 if grey else m * 4 + 1)[:, None]
        a = np.arange(-count // 2, count // 2)[None, :] * (2 * pi / count)
        w = np.maximum(0.012, sin(pi * t)) ** 0.56 * (1.16 - 0.34 * t)
        u = span * w * sin(a) * scale
        v = (start + end) / 2 + (t - 0.5) * (end - start) * scale
        # Bilinear interpolation of the host, raised along the local normal.
        data = o.data
        rows, cols, *_ = o["grid"]

        def read(key):
            p = np.empty(len(data.vertices) * 3, "f")
            data.vertices.foreach_get(key, p)
            p = p.reshape(rows, cols, 3) * [o["sign"], 1, 1]
            i, j = v * (rows - 1), cols * (0.5 + u / (2 * pi))
            r, c = i.astype(int), j.astype(int)

            def at(k):
                return p[k, c] * (1 - j % 1)[..., None] + p[k, c + 1] * (j % 1)[..., None]

            return at(r) * (1 - i % 1)[..., None] + at(r + 1) * (i % 1)[..., None]

        # The lip crests 15 mm above the recessed enamel. An ebony
        # backing is visible along the bevel, where the stone falls away.
        front = ramp(cos(a), 0, 0.16)
        if mat == "frame":
            d = (
                3
                + 5 * w * cos(a)
                + front
                * (
                    20 * bell((abs(sin(a)) - 0.95) / 0.085) * w
                    + 16 * bell((t - 0.043) / 0.041)
                    + 12 * bell((t - 0.944) / 0.04)
                )
            )
        elif mat == "onyx":
            d = 6 + 5 * w * cos(a) + 7 * w * front * bell((abs(sin(a)) - 0.94) / 0.092)
        else:
            x = sin(a) - 0.27 * sin(2 * pi * t - 0.65)
            plane = np.maximum(0, 0.93 - abs(x))
            recess = bell((abs(x) - 0.43) / 0.048)
            d = 10 + 4 * w * cos(a) + front * w * (14 * plane - 4 * recess + 4 * ramp(x, 0.46, 0.53))
        pts = read("co") * 1000 + read("normal") * d[..., None]
        grid(name, o["bone"], mat, pts, n, m)


def arm(s):
    suffix = ".r" if s > 0 else ".l"
    shoulder = V([353, 1720, 0])
    elbow = V([510, 1404, 48])
    wrist = V([628, 1160, -213])
    b = bone("arm" + suffix, "chest", shoulder)
    line("deltoid", b, "suit", [shoulder, (410, 1580, 41, 118), (467, 1500, 40, 113), (*elbow, 84)], 95)
    f = bone("fore" + suffix, b, elbow)
    line("cubit", f, "suit", [(*elbow, 81), (561, 1320, -52, 103), (*wrist, 64)], 81)
    sweep(
        "cannon",
        f,
        "brass",
        [
            (521, 1516, 72, 3, 2),
            (558, 1430, 28, 131, 110),
            (612, 1340, -62, 154, 136),
            (658, 1230, -187, 117, 107),
            (681, 1151, -240, 71, 60),
            (671, 1124, -249, 2, 2),
        ],
        front=(1, 0, 0),
        lip=15,
        res=(52, 28),
    )
    hand = bone("hand" + suffix, f, wrist)
    if not grey:
        sleeves(b, f, elbow, wrist)
        fingers(hand, wrist, suffix)
    lens("mitt", hand, "skin", (637, 1092, -274), (81, 117, 62), (0.08, -1, -1), X)
    pos = V([773, 1172, -252])
    d = unit(V([0.52, -0.64, -0.68]))
    line("torch", f, "frame", [pos - d * 190, pos - d * 60, pos], 64, front=X)
    blade = bone("blade" + suffix, f, pos)
    if not grey:
        emitter(f, pos, d)
        flame(blade, pos, d)
    sweep(
        "flame",
        blade,
        "blade",
        [(*(pos + d * i), r, r * 0.45) for i, r in [(0, 31), (92, 53), (427, 38), (823, 17), (991, 0.2)]],
        front=(1, 0, 0.6),
        res=(24, 25),
    )


def leg(s):
    suffix = ".r" if s > 0 else ".l"
    hip = V([125, 1090, 22])
    knee = V([238, 685, -152 - s * 100])
    hock = V([291, 379, 128 - s * 123])
    ankle = V([319, 117, -5 - s * 137])
    b = bone("thigh" + suffix, "hips", hip)
    c = bone("shin" + suffix, b, knee)
    e = bone("heel" + suffix, c, hock)
    foot = bone("foot" + suffix, e, ankle)
    line(
        "haunch",
        b,
        "suit",
        [(*hip, 119), (*(hip * 0.66 + knee * 0.34), 146), (*(hip * 0.35 + knee * 0.65), 118), (*knee, 82)],
        115,
    )
    thigh = sweep(
        "cuisse",
        b,
        "brass",
        [
            (210, 748, knee[2] + 31, 3, 3),
            (235, 844, -128 - s * 75, 133, 108),
            (209, 994, -81 - s * 35, 166, 133),
            (184, 1098, -40, 142, 113),
            (242, 1199, 0, 79, 68),
            (293, 1272, 35, 1, 1),
        ],
        axis=Y,
        front=(0.8, 0, -1),
        lip=14,
        res=(48, 34),
    )
    field(thigh, 0.07, 0.95, 1.38, "pennant")
    if not grey:
        footwear(c, e, foot, knee, hock, ankle, s)
    if not grey:
        greave_detail(c, ankle, hock, knee)
    line("calf", c, "suit", [(*hock, 82), (*(knee * 0.54 + hock * 0.46), 109), (*knee, 91)], 90)
    sweep(
        "poleyn",
        c,
        "brass",
        [
            (x + 238, y, knee[2] + z, w, h)
            for x, y, z, w, h in [
                (17, 527, 0, 2, 1),
                (9, 617, -69, 103, 64),
                (0, 698, -89, 139, 86),
                (0, 782, -81, 96, 59),
                (0, 862, -68, 1, 1),
            ]
        ],
        axis=Y,
        lip=12,
        res=(44, 28),
    )
    line("pastern", e, "suit", [(*ankle, 55), (*hock, 49)], 79)
    sweep(
        "greave",
        e,
        "brass",
        [
            (*ankle, 109, 99),
            (*(ankle * 0.79 + hock * 0.21), 124, 109),
            (*(ankle * 0.36 + hock * 0.64), 86, 99),
            (*hock, 98, 90),
            (*(hock + [0, 101, 76]), 1, 1),
        ],
        axis=Y,
        lip=12,
        res=(44, 24),
    )
    lens("instep", foot, "flute", ankle + [0, -23, -33], (134, 92, 145))
    for i in (-1, 1):
        toe = bone(("inner" if i < 0 else "outer") + suffix, foot, ankle + [57 * i, -56, -91])
        talon = sweep(
            "toe",
            toe,
            "brass",
            [
                (319 + i * x, y, ankle[2] + z, w, h)
                for x, y, z, w, h in [
                    (104, 17, -326, 1, 1),
                    (90, 41, -266, 46, 38),
                    (79, 60, -205, 70, 60),
                    (63, 66, -137, 69, 63),
                    (48, 62, -71, 46, 49),
                    (44, 58, -48, 1, 1),
                ]
            ],
            axis=-F,
            front=Y,
            lip=8,
            res=(36, 24),
        )
        if not grey:
            for k in (-1, 1):
                chase(
                    talon,
                    "flute",
                    [
                        (0.11, 0.10 * k, 0.16),
                        (0.26, 0.42 * k, 1.3),
                        (0.34, 0.64 * k, 3),
                        (0.43, 1.08 * k, 5),
                        (0.47, 1.51 * k, 6),
                        (0.55, 1.89 * k, 4),
                        (0.63, 2.26 * k, 1),
                    ],
                    res=(12, 22),
                )
                chase(
                    talon,
                    "frame",
                    [
                        (0.11, 0.09 * k, 0.16),
                        (0.26, 0.33 * k, 1.3),
                        (0.36, 0.55 * k, 2),
                        (0.45, 0.99 * k, 4),
                        (0.5, 1.39 * k, 4),
                        (0.58, 1.88 * k, 4),
                        (0.66, 2.22 * k, 1),
                    ],
                    offset=1,
                    res=(12, 36),
                )


def make():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.threads_mode = "FIXED"
    bpy.context.scene.render.threads = 6
    trunk()
    portrait()
    for s in (1, -1):
        form.side = s
        if not grey:
            mask()
            orbit()
            fauld(s)
        shoulder(s)
        arm(s)
        leg(s)
    for o in objects:
        o.data.transform(art.ACROSS)
    bpy.context.scene["skeleton"] = json.dumps(rig)
    print(
        "Master",
        len(objects),
        "pieces",
        len(rig),
        "bones",
        sum(len(o.data.loop_triangles) for o in objects),
        "triangles",
    )
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(out / "grey.blend" if grey else master), compress=True)


make()
