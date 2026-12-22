"""The Glut. Run in Blender from the repository root."""

import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import json
from orbit import eye
from carve import read, ramp
from carve import art, bpy, cos, master, np, sin, skin, swatch, sweep, spline, tooth

sides = (-1, 1)
joints = [
    ("stage", "", (0, 22.4, 0)),
    ("base", "stage", (0, 0, 0)),
    ("pelvis", "base", (0, 480, 330)),
    ("thorax", "pelvis", (0, 500, 90)),
    ("neck", "thorax", (0, 541, -234)),
    ("head", "neck", (0, 445, -372)),
]
for i, at in enumerate([(0, 490, 462), (19, 452, 605), (78, 320, 774), (164, 262, 945), (292, 332, 1144)]):
    joints.append((f"tail{i}", f"tail{i - 1}" if i else "pelvis", at))


def label(s):
    return ".l" if s < 0 else ".r"


def sickle_turn(s):
    a, b = np.deg2rad((-2, -4) if s > 0 else (-11, 18))
    rot = np.array([[1, 0, 0], [0, cos(a), -sin(a)], [0, sin(a), cos(a)]]) @ np.array(
        [[cos(b), 0, sin(b)], [0, 1, 0], [-sin(b), 0, cos(b)]]
    )
    pivot = np.array([s * 161, 544, -221])
    return lambda p, d: ((p - pivot) @ rot.T + pivot, d @ rot.T)


def skeleton(s):
    f = 85 * s

    def joint(name, parent, x, y, z, arm=False):
        at = (s * x, y, z)
        if arm:
            at = sickle_turn(s)(np.array(at), np.zeros(3))[0]
        joints.append(
            (name + label(s), parent if parent in ("pelvis", "thorax", "head") else parent + label(s), list(at))
        )

    joint("jaw", "head", 93, 351, -471)
    joint("femur", "pelvis", 147, 487, 353)
    joint("tibia", "femur", 219, 294, 163 - f * 0.64)
    joint("heel", "tibia", 246, 215, 407 - f)
    joint("pastern", "heel", 252, 125, 334 - f)
    joint("pad", "pastern", 254, 55, 365 - f)
    joint("upper", "thorax", 169, 523, -222)
    joint("fore", "upper", 239, 330, -108 + 0.4 * f)
    joint("wrist", "fore", 275, 134, -309 + f)
    joint("palm", "wrist", 279, 65, -346 + f)
    joint("lift", "thorax", 173, 553, -215, True)
    joint("hook", "lift", 360, 1017, -42, True)
    joint("knife", "hook", 482, 904, -615, True)


def flesh():
    lumps = []

    def lay(name, pts, s=1, turn=None):
        lumps.append(sweep(name, pts, side=s, turn=turn))

    lay(
        "trunk",
        [
            (0, 383, -695, 16, 12),
            (0, 395, -658, 76, 38),
            (0, 409, -562, 121, 62),
            (0, 457, -420, 144, 105),
            (0, 523, -222, 184, 191),
            (0, 521, -37, 176, 163),
            (0, 506, 164, 110, 116),
            (0, 472, 335, 160, 139),
            (0, 487, 476, 113, 102),
            (0, 491, 540, 42, 45),
            (0, 491, 547, 5, 6),
        ],
    )
    lay("bridge", [(0, 386, -699, 9, 8), (0, 394, -683, 32, 23), (0, 411, -658, 43, 35), (0, 422, -612, 31, 28)])
    lay("gullet", [(0, 407, -399, 98, 70), (0, 363, -462, 104, 60), (0, 327, -507, 71, 38), (0, 317, -533, 9, 13)])
    muscle = [
        [(37, 657, -310, 18, 1), (81, 671, -215, 34, 18), (89, 678, -84, 29, 11), (52, 668, -23, 25, 2)],
        [(158, 489, -340, 26, 4), (193, 459, -272, 45, 17), (228, 363, -166, 33, 6)],
        [(11, 319, -190, 15, 1), (63, 340, -197, 43, 16), (129, 391, -236, 34, 6)],
        [(54, 406, 196, 29, 3), (102, 395, 302, 39, 17), (104, 395, 413, 25, 6)],
        [(14, 449, -677, 9, 3), (65, 459, -595, 14, 9), (87, 488, -533, 11, 3)],
    ]
    for j in range(6):
        z = -122 + 43 * j
        r = 182 - 8 * max(j - 2, 0)
        muscle.append(
            [(r - 51, 620, z - 45, 14, 1), (r, 530, z, 18, 9), (r - 19, 450, z + 5, 17, 8), (90, 383, z - 41, 12, 2)]
        )
    veins = []
    for s in sides:
        f = s * 85
        # The tissue above the bite is part of the snout. Only a thin line of
        # dark mucosa peeks out between enamel and the edge of the jaw.
        lay(
            "maxilla",
            [
                (91, 384, -523, 23, 22),
                (102, 377, -582, 20, 21),
                (81, 373, -632, 17, 18),
                (48, 373, -672, 17, 15),
                (12, 371, -688, 16, 13),
                (0, 374, -686, 8, 11),
            ],
            s,
        )
        lay(
            "masseter",
            [(84, 419, -398, 50, 65), (109, 400, -490, 47, 63), (113, 378, -551, 32, 30), (89, 372, -619, 12, 13)],
            s,
        )
        lay(
            "fold",
            [
                (78, 401, -651, 3, 5),
                (111, 395, -617, 12, 11),
                (139, 404, -572, 15, 12),
                (149, 434, -533, 15, 23),
                (140, 451, -506, 3, 3),
            ],
            s,
        )
        lay(
            "canthus",
            [(59, 403, -673, 7, 9), (87, 425, -632, 23, 19), (113, 456, -576, 26, 24), (132, 479, -534, 15, 20)],
            s,
        )
        lay(
            "triceps",
            [
                (129, 594, -205, 67, 74),
                (191, 493, -236, 87, 96),
                (221, 385, -153 + 0.27 * f, 67, 68),
                (237, 324, -106 + 0.4 * f, 49, 57),
                (249, 276, -158 + 0.61 * f, 51, 63),
                (260, 218, -229 + 0.79 * f, 46, 54),
                (272, 134, -309 + f, 28, 31),
                (277, 95, -306 + f, 31, 32),
                (279, 59, -350 + f, 44, 41),
            ],
            s,
        )
        lay(
            "scapula",
            [
                (95, 639, -102, 41, 57),
                (161, 546, -154, 85, 79),
                (212, 441, -126 + 0.29 * f, 69, 66),
                (241, 343, -106 + 0.4 * f, 22, 25),
            ],
            s,
        )
        lay(
            "haunch",
            [
                (91, 541, 361, 71, 97),
                (163, 458, 340, 108, 121),
                (198, 383, 250 - 0.3 * f, 89, 95),
                (219, 294, 163 - 0.64 * f, 66, 65),
                (233, 258, 239 - 0.79 * f, 52, 63),
                (239, 246, 305 - f, 40, 46),
                (246, 215, 407 - f, 33, 33),
                (250, 183, 395 - f, 26, 29),
                (252, 125, 334 - f, 22, 21),
                (254, 89, 362 - f, 25, 26),
                (254, 53, 365 - f, 31, 37),
            ],
            s,
        )
        lay(
            "hamstring",
            [
                (128, 548, 397, 43, 62),
                (202, 442, 380, 82, 74),
                (214, 326, 271 - 0.5 * f, 57, 58),
                (215, 301, 196 - 0.61 * f, 21, 29),
            ],
            s,
        )
        lay(
            "gastroc",
            [
                (196, 475, 431, 31, 27),
                (224, 419, 370 - 0.19 * f, 58, 58),
                (248, 354, 275 - 0.49 * f, 41, 46),
                (233, 317, 191 - 0.61 * f, 18, 21),
            ],
            s,
        )
        lay(
            "tarsal",
            [
                (239, 258, 320 - f, 31, 36),
                (262, 220, 418 - f, 21, 22),
                (268, 159, 378 - f, 10, 14),
                (261, 118, 340 - f, 13, 11),
            ],
            s,
        )
        lay(
            "lifter",
            [
                (158, 529, -230, 57, 58),
                (223, 649, -232, 64, 69),
                (283, 750, -180, 52, 52),
                (315, 833, -114, 35, 40),
                (351, 967, -39, 27, 33),
                (364, 1022, -42, 39, 42),
                (375, 1030, -90, 31, 37),
            ],
            s,
            sickle_turn(s),
        )
        for x, z in [(279, -349 + f), (254, 350 - f)]:
            lay(
                "flexor",
                [
                    (x, 119, z + 26, 16, 15),
                    (x + 21, 87, z + 28, 22, 19),
                    (x + 29, 73, z + 8, 22, 20),
                    (x + 12, 63, z - 14, 13, 14),
                ],
                s,
            )
            lay(
                "cushion",
                [(x, 58, z + 47, 20, 25), (x, 53, z + 8, 61, 47), (x, 49, z - 36, 72, 40), (x, 45, z - 65, 38, 22)],
                s,
            )
            for j in (-1, 0, 1):
                lay(
                    "extensor",
                    [
                        (x + 7 * j, 98, z + 31, 9, 12),
                        (x + 17 * j, 90, z + 2, 13, 12),
                        (x + 37 * j, 87, z - 29, 13, 11),
                        (x + 51 * j, 74, z - 58, 11, 12),
                    ],
                    s,
                )
                lay(
                    "knuckle",
                    [
                        (x + 24 * j, 53, z + 2, 23, 30),
                        (x + 43 * j, 57, z - 26, 28, 36),
                        (x + 53 * j, 46, z - 59 + 7 * abs(j), 27, 35),
                        (x + 57 * j, 41, z - 86 + 7 * abs(j), 21, 22),
                    ],
                    s,
                )
            veins.append(
                [
                    (s * (x + 17), 79, z + 7, 3, 1),
                    (s * (x + 26), 83, z - 15, 3, 2),
                    (s * (x + 41), 88, z - 33, 2.5, 1.7),
                    (s * (x + 52), 79, z - 56, 1, 0),
                ]
            )
        if s > 0:
            for j in (-1, 0, 1):
                muscle += [
                    [
                        (277 + 16 * j, 303, -136 + 0.46 * f + 22 * j, 12, 2),
                        (306, 224, -212 + 0.75 * f + 26 * j, 15, 9),
                        (299, 130, -295 + f + 12 * j, 9, 5),
                        (305, 86, -327 + f, 7, 1),
                    ],
                    [
                        (262, 455, 348 + 35 * j, 31, 2),
                        (289, 400, 288 + 37 * j - 0.24 * f, 25, 12),
                        (264, 336, 235 + 15 * j - 0.54 * f, 18, 7),
                        (245, 303, 198 - 0.66 * f, 14, 1),
                    ],
                ]
        veins += [
            [
                (s * 247, 463, -253, 3, 1),
                (s * 275, 491, -301, 4, 3),
                (s * 284, 515, -248, 3, 2),
                (s * 259, 541, -211, 2, 1),
                (s * 244, 563, -199, 1, 0),
            ],
            [
                (s * 86, 661, -159, 3, 2),
                (s * 97, 639, -106, 4, 4),
                (s * 111, 650, -42, 3, 2),
                (s * 103, 653, 7, 3, 2),
                (s * 79, 638, 59, 1, 0),
            ],
            [
                (s * 221, 677, -284, 3, 1),
                (s * 246, 704, -258, 4, 3),
                (s * 285, 748, -221, 2, 1),
                (s * 292, 769, -183, 1, 0),
            ],
        ]
        veins += [
            [
                (s * 270, 309, -134 + f * 0.5, 3, 1),
                (s * 304, 237, -192 + f * 0.75, 4, 3),
                (s * 308, 212, -205 + f * 0.84, 3, 2),
                (s * 301, 166, -267 + f * 0.96, 2, 1),
            ],
            [(s * 88, 363, 43, 3, 2), (s * 123, 399, 79, 3, 2), (s * 156, 475, 80, 2, 1)],
        ]
    print("Fusing", len(lumps), "volumes")
    base = art.merge(lumps, voxel=0.00135, soft=0.0054, stuff=swatch("hide"))
    base.name = "anatomy"
    base["skin"], base["bone"] = "body", "flex"
    print("Carving", len(base.data.vertices), "samples")
    skin(base, "hide", muscle, veins)


def armour():
    for i, (z, y, w, h, length, lean) in enumerate(
        [
            (-535, 451, 167, 140, 379, 145),
            (-317, 547, 224, 199, 362, 83),
            (-105, 592, 212, 202, 322, 9),
            (102, 571, 192, 165, 305, -52),
            (310, 519, 186, 159, 277, -25),
        ]
    ):
        rows = [
            (0, y + lean * a, z + length * a, w * b, h * c)
            for a, b, c in [
                (-0.436, 0.12, 0.135),
                (-0.32, 0.57, 0.52),
                (-0.144, 0.89, 0.81),
                (0.063, 1, 1),
                (0.29, 0.91, 0.96),
                (0.49, 0.69, 0.84),
                (0.632, 0.39, 0.68),
                (0.747, 0.125, 0.41),
                (0.804, 0.009, 0.025),
            ]
        ]
        bone = ["head", "neck", "thorax", "thorax", "pelvis"][i]
        group = ["brow", "collar", "ridge", "saddle", "rump"][i]
        if i == 0:
            # Bury the front of the brow behind the nasal bridge.
            rows[0] = (0, 407, -675, 15, 18)
            rows[1] = (0, 417, -648, 88, 68)
        sweep(
            "mantle",
            rows,
            "crown" if i == 0 else "shell",
            1,
            bone,
            group,
            "mantle",
            resolution=(226, 302),
            webs=[("crest", 0.62 * s, 0.557, 0.052, 0.691) for s in sides] if 0 < i < 5 else (),
        )
        for s in sides:
            # A second, narrower lamina fans off each cheek of the shield.
            sweep(
                "barb",
                [
                    (w * 0.54, y + 0.35 * h, z - 0.14 * length, 19, 21),
                    (w * 0.78, y + 0.49 * h, z + 0.11 * length, 29, 42),
                    (w * 0.91, y + 0.45 * h, z + 0.38 * length, 23, 39),
                    (w * 0.96, y + 0.4 * h, z + 0.58 * length, 11, 23),
                    (w * 0.97, y + 0.45 * h, z + 0.74 * length, 1, 1),
                ],
                "thorn",
                s,
                bone,
                group,
                "fin",
            )
    # Paired spinal flanges. Their shoulders cover the root of the next
    # plate, with space for flexion over the exposed side of the trunk.
    for s in sides:
        for j, (z, y, w, h) in enumerate(
            [(-246, 657, 111, 61), (-75, 681, 117, 69), (82, 636, 94, 51), (224, 595, 89, 39)]
        ):
            sweep(
                "flange",
                [
                    (w * 0.48, y + 5, z - 117, 9, 15),
                    (w * 0.68, y + h * 0.4, z - 62, 33, 46),
                    (w, y + h * 0.3, z - 3, 42, 54),
                    (w * 1.06, y + 5, z + 54, 33, 49),
                    (w * 0.91, y - 6, z + 93, 16, 29),
                    (w * 0.76, y + 4, z + 136, 1, 2),
                ],
                "thorn",
                s,
                ["neck", "thorax", "thorax", "pelvis"][j],
                "flange" + label(s),
                "fin",
            )
    sweep(
        "whip",
        [
            (0, 494, 455, 74, 69),
            (21, 459, 594, 49, 55),
            (71, 344, 742, 32, 29),
            (153, 259, 927, 21, 22),
            (273, 303, 1123, 13, 15),
            (345, 468, 1193, 0.4, 0.6),
        ],
        "thorn",
        1,
        "whip",
        "tail",
        resolution=(487, 156),
    )


def fins(s):
    for i, (z, y, h, lean, x) in enumerate(
        [
            (-199, 520, 399, 212, 296),
            (-48, 551, 517 + 22 * s, 392, 341),
            (144, 466, 471, 365, 318),
            (287, 430, 317, 306, 351),
        ]
    ):
        sweep(
            "vane",
            [
                (129, y, z, 43, 46),
                (182, y + 0.16 * h, z + 0.046 * lean, 44, 72),
                (216, y + 0.38 * h, z + 0.167 * lean, 44, 81),
                (242, y + 0.64 * h, z + 0.362 * lean, 27, 53),
                (x * 0.895, y + 0.84 * h, z + 0.625 * lean, 18, 35),
                (x, y + h, z + lean, 0.6, 1),
            ],
            "fin",
            s,
            "thorax" if i < 2 else "pelvis",
            "vanes" + str(i // 2) + label(s),
            "fin",
            resolution=(260, 160),
            webs=[(label(s), 1.47 * s, 1.357, 0.046, 0.89), ("inner", -1.44 * s, 1.29, 0.14, 0.844)],
        )


def sickles(s):
    k = label(s)

    def make(name, rows, material, bone, group):
        sweep(name, rows, material, s, bone + k, group + k, "blade", turn=sickle_turn(s))

    # The anterior edge of the lifting muscle runs under a pair of overlapping
    # guards. Their rear edges are open to let the shoulder swing.
    make(
        "scapular lip",
        [
            (153, 494, -279, 17, 32),
            (186, 534, -294, 44, 55),
            (227, 586, -284, 55, 69),
            (239, 635, -295, 34, 42),
            (257, 699, -326, 1, 2),
        ],
        "fin",
        "lift",
        "lever",
    )
    make(
        "coracoid",
        [
            (183, 509, -207, 29, 45),
            (231, 537, -212, 55, 68),
            (258, 575, -223, 47, 56),
            (281, 606, -206, 32, 48),
            (299, 655, -175, 1, 1),
        ],
        "thorn",
        "lift",
        "lever",
    )
    make(
        "ulna",
        [
            (217, 625, -230, 49, 71),
            (264, 705, -200, 67, 73),
            (313, 838, -104, 39, 49),
            (347, 961, -29, 33, 40),
            (351, 1064, 13, 0.5, 0.5),
        ],
        "shell",
        "lift",
        "lever",
    )
    make(
        "reaper",
        [
            (363, 1012, -8, 32, 36),
            (383, 1034, -126, 53, 67),
            (415, 1019, -303, 42, 55),
            (454, 1003, -471, 61, 80),
            (477, 956, -588, 68, 86),
            (483, 876, -651, 42, 39),
            (482, 844, -670, 8, 12),
        ],
        "shell",
        "hook",
        "sickle",
    )
    make(
        "spine",
        [
            (397, 1049, -184, 23, 30),
            (429, 1060, -352, 31, 44),
            (459, 1061, -484, 30, 53),
            (476, 1096, -519, 13, 24),
            (491, 1126, -527, 1, 1),
        ],
        "thorn",
        "hook",
        "sickle",
    )
    make(
        "socket keel",
        [
            (425, 1021, -363, 19, 32),
            (468, 1031, -487, 54, 58),
            (496, 994, -582, 55, 61),
            (509, 940, -636, 37, 54),
            (505, 878, -683, 22, 39),
            (501, 815, -713, 0.65, 1),
        ],
        "thorn",
        "hook",
        "sickle",
    )
    make(
        "spur",
        [(453, 1034, -465, 27, 41), (491, 1052, -517, 38, 43), (513, 1081, -554, 21, 24), (519, 1120, -562, 0.7, 1)],
        "thorn",
        "hook",
        "sickle",
    )
    make(
        "blade",
        [
            (481, 944, -596, 35, 41),
            (487, 836, -658, 47, 66),
            (464, 712, -678, 33, 46),
            (427, 638, -649, 18, 28),
            (396, 591, -596, 0.4, 0.5),
        ],
        "horn",
        "knife",
        "blade",
    )
    for j in range(3):
        x, y, z = 445 - j * 24, 981 + j * 13, -434 + j * 96
        size = 1 - 0.245 * j
        make(
            "tooth",
            [
                (x, y, z, 23 * size, 43 * size),
                (x + 4, y - 96 * size, z - 24 * size, 21 * size, 29 * size),
                (x - 15, y - 178 * size, z - 9 * size, 9 * size, 17 * size),
                (x - 28, y - 210 * size, z + 16 * size, 0.4, 0.4),
            ],
            "horn",
            "hook",
            "blade",
        )


def stride(s):
    k, f = label(s), 85 * s
    for x, z, bone in [(279, -349 + f, "palm"), (254, 350 - f, "pad")]:
        for j in (-1, 0, 1):
            a, b = x + 55 * j, z + 15 * abs(j) - 7 + 4 * sin(s + j + z)
            sweep(
                "claw",
                [
                    (a, 48, b - 52, 19, 22),
                    (a + 3 * j, 56, b - 88, 24, 31),
                    (a + 12 * j, 46, b - 126, 17, 23),
                    (a + 18 * j, 23, b - 149, 9, 15),
                    (a + 19 * j, 2, b - 155, 0.8, 1),
                ],
                "talon",
                s,
                bone + k,
                "feet" + k,
                "blade",
            )
            sweep(
                "quick",
                [
                    (a, 53, b - 39, 16, 22),
                    (a, 59, b - 66, 29, 33),
                    (a + 2 * j, 59, b - 87, 27, 33),
                    (a + 3 * j, 52, b - 109, 5, 5),
                ],
                "thorn",
                s,
                bone + k,
                "feet" + k,
            )
        sweep(
            "dewclaw",
            [
                (x + 15, 104, z + 26, 11, 12),
                (x + 32, 95, z + 43, 17, 21),
                (x + 48, 79, z + 60, 11, 13),
                (x + 59, 54, z + 60, 1, 1),
            ],
            "talon",
            s,
            bone + k,
            "feet" + k,
        )
    sweep(
        "tarsal blade",
        [
            (247, 222, 405 - f, 19, 21),
            (266, 191, 408 - f, 23, 28),
            (272, 155, 376 - f, 16, 22),
            (265, 123, 355 - f, 7, 17),
            (262, 108, 357 - f, 1, 1),
        ],
        "thorn",
        s,
        "heel" + k,
        "guards" + k,
    )
    sweep(
        "haunch",
        [
            (150, 501, 352, 23, 44),
            (205, 494, 417, 60, 80),
            (229, 454, 436, 62, 68),
            (268, 398, 395, 32, 62),
            (275, 358, 359, 1, 1),
        ],
        "shell",
        s,
        "femur" + k,
        "thigh" + k,
        "fin",
    )
    sweep(
        "bracer",
        [
            (232, 314, -116 + f * 0.4, 36, 48),
            (258, 263, -166 + f * 0.72, 65, 72),
            (277, 206, -254 + f * 0.85, 63, 69),
            (288, 145, -322 + f, 40, 51),
            (292, 116, -357 + f, 14, 31),
            (296, 94, -385 + f, 0.9, 0.9),
        ],
        "shell",
        s,
        "fore" + k,
        "guards" + k,
        "scale",
    )
    sweep(
        "spur",
        [
            (244, 263, 284 - f, 34, 39),
            (253, 243, 381 - f, 48, 47),
            (268, 222, 435 - f, 31, 43),
            (279, 229, 467 - f, 14, 21),
            (282, 245, 495 - f, 0.5, 0.5),
        ],
        "thorn",
        s,
        "tibia" + k,
        "guards" + k,
        "fin",
    )
    sweep(
        "greave",
        [
            (225, 493, 301, 64, 78),
            (249, 444, 304 - 0.17 * f, 83, 125),
            (268, 380, 263 - 0.42 * f, 62, 106),
            (265, 316, 197 - 0.63 * f, 33, 55),
            (253, 275, 149 - 0.68 * f, 0.6, 0.9),
        ],
        "fin",
        s,
        "femur" + k,
        "thigh" + k,
        "scale",
        webs=[("joint", 1.44 * s, 1.16, 0.038, 0.89)],
    )
    sweep(
        "elbow",
        [
            (202, 495, -199, 71, 95),
            (247, 438, -174 + 0.15 * f, 78, 104),
            (269, 385, -115 + 0.28 * f, 61, 77),
            (272, 341, -61 + 0.38 * f, 31, 48),
            (282, 309, -8 + 0.4 * f, 1, 1),
        ],
        "fin",
        s,
        "upper" + k,
        "shoulder" + k,
        "fin",
        webs=[("joint", 1.44 * s, 1.16, 0.038, 0.89)],
    )


def mouth_floor():
    # The hyoid pulls the tongue back while the dentaries splay. The two
    # outside margins disappear into their forks, leaving a split at the tip.
    sweep(
        "gular pouch",
        [
            (0, 276, -676, 6, 4),
            (0, 279, -657, 48, 10),
            (0, 276, -627, 76, 19),
            (0, 283, -584, 91, 30),
            (0, 303, -542, 90, 36),
            (0, 330, -508, 87, 41),
            (0, 351, -465, 68, 28),
            (0, 357, -441, 32, 16),
        ],
        "heart",
        1,
        "floor",
        "bite",
        resolution=(210, 262),
    )


def face(s):
    k = label(s)
    # The lower forks have pleated gular skin on the inside and a growing edge over the chin.
    jaw = "jaw" + k
    bones = [
        sweep(
            "jaw",
            [
                (78, 364, -442, 38, 47),
                (95, 312, -501, 52, 53),
                (103, 271, -594, 36, 30),
                (78, 269, -655, 30, 27),
                (43, 272, -682, 24, 25),
                (19, 275, -691, 16, 22),
                (8, 277, -691, 4, 16),
            ],
            side=s,
        )
    ]
    for j in range(4):
        t = 0.25 * j
        bones.append(
            sweep(
                "pleat",
                [
                    (88 + t * 24, 374, -458 - 81 * t, 26, 22),
                    (93 + t * 26, 326, -469 - 81 * t, 22, 26),
                    (97 + t * 19, 285, -511 - 85 * t, 14, 17),
                ],
                side=s,
            )
        )
    fork = art.merge(bones, voxel=0.001, soft=0.0036, stuff=swatch("lip"))
    fork["skin"], fork["bone"] = "chin", jaw
    skin(
        fork,
        "lip",
        vessels=[
            [
                (s * 140, 309, -522, 3, 1),
                (s * 146, 289, -577, 3, 2),
                (s * 139, 278, -621, 2, 1.5),
                (s * 106, 274, -670, 1, 0),
            ]
        ],
    )
    # A broken triangular ridge sweeps around the hinge towards the fang.
    sweep(
        "malar ridge",
        [
            (113, 382, -474, 9, 14),
            (154, 369, -504, 29, 35),
            (185, 339, -551, 23, 34),
            (201, 315, -582, 12, 21),
            (215, 320, -631, 1, 1),
        ],
        "thorn",
        s,
        "head",
        "cheek",
        "fin",
    )
    sweep(
        "cuticle",
        [
            (83, 246, -593, 13, 18),
            (109, 256, -647, 21, 31),
            (72, 265, -680, 18, 25),
            (38, 273, -694, 14, 19),
            (6, 260, -705, 1, 1),
        ],
        "thorn",
        s,
        jaw,
        "chin",
    )
    sweep(
        "chin keel",
        [
            (133, 332, -511, 13, 23),
            (135, 275, -562, 23, 42),
            (116, 250, -626, 23, 30),
            (84, 255, -676, 16, 21),
            (43, 284, -706, 1, 1),
        ],
        "thorn",
        s,
        jaw,
        "chin",
    )
    for up, bone in [(1, jaw), (-1, "head")]:
        path = (
            [
                (86, 311, -510, 10, 7),
                (96, 299, -566, 12, 7),
                (85, 294, -629, 11, 8),
                (53, 292, -670, 11, 7),
                (10, 294, -692, 9, 5),
            ]
            if up == 1
            else [
                (93, 366, -521, 11, 8),
                (101, 361, -580, 12, 7),
                (80, 359, -635, 11, 7),
                (46, 360, -670, 10, 6),
                (0, 360, -687, 9, 7),
            ]
        )
        gums = [sweep("periodontium", path, side=s)]
        # Stagger the rows and turn their hooks inward. Broken and newly
        # erupted teeth have different cross-sections as well as lengths.
        roots = spline(path, np.linspace(0.064, 0.956, 11) + up * 0.018)
        for j, (x, y, z, _, _) in enumerate(roots):
            age = 0.5 + 0.5 * cos(8.31 * j + up * 2.3 + s * 0.62)
            # Different eruption sequences on each ramus. A pair of lost
            # teeth leave open gaps. The stumps still have broad roots.
            lengths = {
                (-1, -1): [33, 22, 53, 39, 30, 47, 61, 25, 36, 58, 32],
                (-1, 1): [38, 28, 46, 33, 22, 56, 36, 0, 60, 27, 45],
                (1, -1): [26, 35, 24, 50, 16, 22, 0, 57, 31, 39, 23],
                (1, 1): [31, 18, 32, 51, 40, 24, 20, 46, 28, 55, 21],
            }
            length = lengths[up, s][j]
            if length == 0:
                continue
            broken = (up, s, j) in [(-1, -1, 7), (-1, 1, 4), (1, -1, 4), (1, 1, 6)]
            r = 4.2 + 0.069 * length + 1.25 * age
            tip = 0.22
            if broken:
                r, tip = 7.6, 3.7
            bend = 1.4 + 4.8 * sin(2.67 * j + 0.81 * s + 1.12 * up)
            rake = 6.4 * cos(3.41 * j + up * 1.4 + 0.41 * s)
            x -= 1 if up < 0 else 7
            z += (0 if up < 0 else 8) * j / 10
            y += up * (age - 1) * 2
            gums.append(tooth((x, y, z), s, up, bone, "bite", length, r, bend, age, tip, rake))
        if up == -1 and s < 0:
            arch.extend(gums)
        else:
            gum = art.merge(gums + (arch if up < 0 else []), voxel=0.00076, soft=0.0028, stuff=swatch("velvet"))
            gum["skin"], gum["bone"] = "bite", bone
            skin(gum, "velvet")
    sweep(
        "malar",
        [
            (107, 405, -452, 37, 47),
            (145, 360, -509, 46, 53),
            (177, 309, -562, 47, 45),
            (185, 299, -608, 37, 34),
            (197, 293, -634, 7, 12),
        ],
        "shell",
        s,
        "head",
        "cheek",
    )
    sweep(
        "catch",
        [
            (153, 343, -522, 33, 38),
            (183, 296, -586, 46, 44),
            (215, 277, -655, 33, 34),
            (232, 294, -715, 18, 23),
            (233, 344, -754, 0.6, 0.7),
        ],
        "horn",
        s,
        "head",
        "cheek",
    )

    def feature(name, rows, kind):
        sweep(name, rows, kind, s, "head", "eyes")

    feature(
        "facial spur",
        [
            (65, 422, -653, 9, 12),
            (84, 456, -621, 14, 21),
            (91, 513, -554, 16, 34),
            (114, 563, -464, 19, 29),
            (123, 607, -402, 1, 1),
        ],
        "thorn",
    )
    eye(s)
    feature(
        "brow",
        [
            (61, 404, -669, 1, 3),
            (101, 438, -630, 15, 12),
            (142, 464, -576, 22, 20),
            (151, 482, -523, 25, 30),
            (165, 512, -455, 7, 14),
            (170, 527, -436, 1, 1),
        ],
        "thorn",
    )


bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.preferences.edit.use_global_undo = False
flesh()
mouth_floor()
arch = []
for side in sides:
    skeleton(side)
    face(side)
    stride(side)
    fins(side)
    sickles(side)
armour()
parts = art._all()
sculpt = sum(len(o.data.loops) - 2 * len(o.data.polygons) for o in parts)
# Flatten the anterior vault towards the nose. Apply the same taper to
# teeth, eyes, lids, overlying horn and the part of the neck that carries it.
for part in parts:
    if part["bone"] in ("head", "floor") or part["bone"].startswith("jaw.") or part.name == "anatomy":
        p = read(part.data.vertices, "co", 3)
        x, y, z = p.T
        nose = ramp(z, -0.355, -0.698) * ramp(y, 0.17, 0.255) * ramp(abs(x), 0.29, 0.24)
        x *= 1 - 0.112 * nose
        y -= nose * (0.011 + 0.18 * (y - 0.34))
        y -= ramp(y, 0.461, 0.626) * ramp(z, -0.272, -0.50) * 0.038
        part.data.vertices.foreach_set("co", p.ravel())
        part.data.update()
for part in parts:
    part.data.shade_smooth()
    part.data.transform(art.ACROSS @ art.Matrix.Diagonal((1.0, 1.0, 0.964, 1.0)))
bpy.context.scene["skeleton"] = json.dumps([(j, parent, [x, y, z * 0.964]) for j, parent, (x, y, z) in joints])
print("Sculpt", sculpt, "triangles", len(parts), "parts")
master.parent.mkdir(exist_ok=True, parents=True)
bpy.ops.outliner.orphans_purge(do_recursive=True)
bpy.ops.wm.save_as_mainfile(filepath=str(master), compress=True)
