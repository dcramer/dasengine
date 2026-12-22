"""Kite. Bowed lifting surfaces revolve about the keel, then cup the load.
Millimetres in the construction space. The cockpit faces negative Z.
"""

import sys, json
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import form
from form import *


def keel():
    bone("base", None, (0, 0, 0))
    b = bone("heart", "base", (0, 0, 0))
    bone("ring", b, (0, 0, 240))
    # World anchor for the lifted unit. Its height stays independent of bank.
    bone("load", "base", (0, -5400, -1033))
    sweep(
        "spindle",
        b,
        "steel",
        [
            (0, y, z, w, h)
            for y, z, w, h in [
                (-182, -3720, 66, 44),
                (-194, -2805, 379, 158),
                (-176, -1655, 581, 373),
                (-57, -577, 741, 563),
                (0, 87, 785, 635),
                (0, 878, 731, 576),
                (71, 1792, 616, 432),
                (54, 2461, 392, 309),
                (30, 2938, 131, 166),
            ]
        ],
        Y,
        axis=-F,
        lip=43,
        res=(92, 56),
    )
    sweep(
        "nose",
        b,
        "brass",
        [
            (0, y, z, w, h)
            for y, z, w, h in [
                (-221, -4180, 4, 6),
                (-139, -3711, 163, 129),
                (-92, -3144, 291, 201),
                (-34, -2715, 433, 274),
                (-56, -2399, 514, 257),
                (-167, -2198, 345, 145),
            ]
        ],
        Y,
        axis=-F,
        lip=41,
        res=(82, 48),
    )
    sweep(
        "runner",
        b,
        "brass",
        [
            (0, y, z, w, h)
            for y, z, w, h in [
                (-238, -3655, 2, 2),
                (-327, -2737, 204, 93),
                (-466, -1768, 417, 176),
                (-581, -803, 506, 194),
                (-611, -421, 319, 122),
                (-585, -197, 29, 16),
            ]
        ],
        -Y,
        axis=-F,
        lip=43,
        res=(76, 44),
    )
    sweep(
        "spine",
        b,
        "brass",
        [
            (0, y, z, w, h)
            for y, z, w, h in [
                (285, -1410, 156, 112),
                (387, -915, 497, 342),
                (416, -532, 519, 380),
                (362, -253, 421, 269),
                (333, 64, 32, 45),
            ]
        ],
        Y,
        axis=-F,
        lip=71,
        res=(72, 40),
    )
    sweep(
        "fin",
        b,
        "brass",
        [
            (0, y, z, w, h)
            for y, z, w, h in [
                (399, 688, 31, 14),
                (512, 1334, 339, 201),
                (712, 2071, 321, 201),
                (876, 2758, 204, 177),
                (974, 3433, 129, 117),
                (1124, 4120, 2, 3),
            ]
        ],
        Y,
        axis=-F,
        lip=39,
        res=(54, 38),
    )
    for i, (z, key, r) in enumerate(
        [(-219, "frame", 828), (-32, "steel", 862), (181, "frame", 881), (394, "steel", 843), (588, "frame", 811)]
    ):
        circlet("band", "ring", key, (0, 0, z), F, r, 45, Y)
        if i < 4:
            circlet("band", "ring", "beacon", (0, 0, z + 94), F, r - 61, 32, Y)
    if not grey:
        from aviary import cockpit

        cockpit(b)
    for s in (-1, 1):
        form.side = s
        sweep(
            "scabbard",
            b,
            "brass",
            [
                (x, y, z, w, h)
                for x, y, z, w, h in [
                    (131, -181, -3455, 4, 4),
                    (359, -93, -2844, 149, 153),
                    (543, 11, -2084, 232, 241),
                    (686, 90, -1416, 221, 316),
                    (737, 154, -884, 136, 288),
                    (712, 261, -428, 5, 6),
                ]
            ],
            (0.8, 1, 0),
            axis=-F,
            bow=0.31,
            lip=38,
            res=(62, 45),
        )
        sweep(
            "runner",
            b,
            "frame",
            [
                (x, y, z, w, h)
                for x, y, z, w, h in [
                    (319, 37, -3051, 3, 2),
                    (572, 161, -2105, 72, 102),
                    (745, 396, -1230, 99, 135),
                    (723, 533, -572, 52, 83),
                    (787, 641, -369, 4, 5),
                ]
            ],
            Y,
            axis=-F,
            lip=24,
            res=(48, 36),
        )
        engine(s)
        wing(s)
    form.side = 1


def engine(s):
    b = bone("engine" + (".r" if s == 1 else ".l"), "heart", (958, 0, 1335))
    shell = sweep(
        "runner",
        b,
        "brass",
        [
            (x, y, z, w, h)
            for x, y, z, w, h in [
                (647, 137, 1020, 26, 22),
                (867, 72, 1386, 354, 327),
                (1089, 61, 1731, 452, 421),
                (1192, 96, 2346, 414, 389),
                (1248, 133, 2944, 317, 273),
                (1251, 155, 3114, 262, 243),
            ]
        ],
        (0.45, 1, 0),
        axis=-F,
        lip=48,
        res=(72, 46),
    )
    field(shell, 0.04, 0.98, 0.93, "nacelle", 2.35)
    sweep(
        "vane",
        b,
        "frame",
        [
            (x, y, z, w, h)
            for x, y, z, w, h in [
                (1032, 99, 1051, 3, 4),
                (1382, 153, 1562, 112, 159),
                (1518, 287, 2155, 152, 166),
                (1562, 456, 2911, 107, 154),
                (1577, 611, 3752, 4, 3),
            ]
        ],
        X,
        axis=-F,
        lip=28,
        res=(52, 32),
    )
    if not grey:
        from aviary import thrust

        thrust(b)


def wing(s):
    tag = ".r" if s > 0 else ".l"
    b = bone("wing" + tag, "ring", (1158, 0, 210))
    # A broad inner chord thins and turns forward into a sickle.
    surface = sweep(
        "flight",
        b,
        "brass",
        [
            (1059, 5, 262, 301, 121),
            (1421, 21, 128, 771, 185),
            (1942, 1, -41, 1013, 208),
            (2552, -48, -341, 934, 174),
            (3092, -154, -784, 779, 134),
            (3631, -271, -1412, 608, 95),
            (4113, -342, -2183, 387, 69),
            (4394, -369, -2878, 196, 42),
            (4500, -377, -3317, 3, 1),
        ],
        Y,
        axis=X,
        lip=39,
        res=(104, 82),
    )
    field(surface, 0.007, 0.986, 1.16, "pinion", 2.15)
    field(surface, 0.021, 0.976, 1.012, "underwing", 1.54)
    sweep(
        "spar",
        b,
        "brass",
        [
            (x, y, z, w, h)
            for x, y, z, w, h in [
                (1211, 82, -912, 7, 4),
                (1351, 98, -426, 232, 288),
                (1417, 109, 152, 344, 427),
                (1612, 203, 753, 274, 329),
                (1898, 377, 1221, 163, 223),
                (2194, 607, 1818, 4, 7),
            ]
        ],
        Y,
        axis=-F,
        lip=54,
        res=(62, 42),
    )
    if not grey:
        from aviary import feathers

        feathers(b, surface, tag)


def make():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.threads_mode = "FIXED"
    scene.render.threads = 6
    form.density = 6
    keel()
    # Set the total span at the outside of the curved return, including the bevel.
    from mathutils import Matrix

    span = max(max(abs(v[0]) for v in o.bound_box) for o in objects)
    scale = 4.5 / span
    for o in objects:
        o.data.transform(art.ACROSS @ Matrix.Diagonal((scale, 1, 1, 1)))
    for key, parent, p in rig:
        p[0] *= scale
    scene["skeleton"] = json.dumps(rig)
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
    path = out / "kite-grey.blend" if grey else master.parents[1] / "kite/kite.blend"
    path.parent.mkdir(exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(path), compress=True)


make()
