"""Halcyon strider. Dimensions in mm. The two valves close around a suspended pilot light."""

import sys, json
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import form
from form import *
from joints import bearing, gait
from canopy import clockwork, mantle


def body():
    bone("stage", None, (0, 60, 0))
    bone("base", "stage", (0, 0, 0))
    b = bone("body", "base", (0, 1010, 0))
    hood = bone("hood", b, (0, 1470, 45))
    sweep(
        "keel",
        b,
        "steel",
        [
            (0, 698, 95, 8, 8),
            (0, 834, 34, 212, 302),
            (0, 1028, 12, 356, 435),
            (0, 1143, 66, 274, 352),
            (0, 1398, 56, 168, 207),
            (0, 1643, -25, 222, 234),
            (0, 1876, -18, 5, 5),
        ],
        axis=Y,
        lip=20,
        res=(56, 40),
    )
    sweep(
        "capsule",
        hood,
        "suit",
        [
            (0, 1230, 83, 10, 7),
            (0, 1463, 25, 199, 284),
            (0, 1710, -82, 324, 458),
            (0, 2018, -124, 409, 542),
            (0, 2320, -84, 344, 450),
            (0, 2560, 102, 229, 320),
            (0, 2724, 312, 8, 7),
        ],
        axis=Y,
        res=(56, 38),
    )
    sweep(
        "brow",
        hood,
        "pewter",
        [
            (0, 1392, -465, 1, 1),
            (0, 1579, -578, 185, 133),
            (0, 1786, -608, 247, 179),
            (0, 1972, -547, 211, 175),
            (0, 2203, -465, 144, 129),
            (0, 2450, -214, 75, 88),
            (0, 2580, -98, 2, 2),
        ],
        axis=Y,
        bow=0.34,
        lip=22,
        res=(60, 44),
    )
    eye = bone("eye", hood, (0, 1694, -718))
    lens("iris", eye, "beacon", (0, 1694, -769), (128, 72, 61), res=(48, 26))
    lance = bone("lance", b, (0, 1100, -275))
    d = unit(V([0, -0.375, -1]))
    root = V([0, 1100, -275])
    sweep(
        "lance",
        lance,
        "pewter",
        [
            (*(root + d * i), w, h)
            for i, w, h in [
                (0, 104, 80),
                (138, 159, 133),
                (325, 113, 92),
                (479, 60, 77),
                (715, 77, 97),
                (1150, 32, 39),
                (1360, 0.8, 0.8),
            ]
        ],
        Y,
        axis=d,
        lip=12,
        res=(48, 42),
    )
    plume = bone("plume", hood, (0, 2578, 263))
    tip = bone("pennon", plume, (0, 2895, 728))
    sweep(
        "plume",
        plume,
        "crystal",
        [
            (0, 2578, 263, 66, 41),
            (0, 2750, 402, 87, 64),
            (0, 2887, 657, 95, 88),
            (0, 2936, 905, 71, 52),
            (0, 2930, 1172, 0.7, 0.7),
        ],
        Y,
        axis=-F,
        lip=7,
        res=(42, 36),
    )
    if not grey:
        clockwork(b, hood, eye, lance, root, d, plume)


def valves():
    shell = sweep(
        "valve",
        "hood",
        "pewter",
        [
            (272, 1260, -476, 1, 1),
            (302, 1510, -253, 269, 96),
            (320, 1825, -79, 493, 172),
            (339, 2118, -76, 585, 211),
            (301, 2356, -47, 495, 164),
            (215, 2575, 74, 371, 134),
            (137, 2751, 331, 217, 77),
            (92, 2830, 663, 3, 3),
        ],
        front=(1, 0.24, -0.36),
        axis=Y,
        lip=24,
        bow=0.32,
        res=(80, 58),
    )
    field(shell, 0.127, 0.911, 1.066, "carapace", 1.54)
    if not grey:
        mantle(shell)


def leg(s, fore):
    # Local radial and bearing directions for this corner of the chassis.
    suffix = (".fore" if fore else ".aft") + (".r" if s > 0 else ".l")
    radial = unit(V([1, 0, -0.94 if fore else 0.696]))
    axle = np.cross(Y, radial)
    hip = radial * 314 + Y * 1002
    elbow = radial * 768 + Y * 851
    knee = radial * (1168 if fore else 1300) + Y * (1452 if fore else 1545)
    toe = radial * (1650 if fore else 1810)
    b = bone("hip" + suffix, "body", hip)
    c = bone("elbow" + suffix, b, elbow)
    e = bone("knee" + suffix, c, knee)
    for j, loc, r in [(b, hip, 159), (c, elbow, 124), (e, knee, 149)]:
        lens("pivot", j, "onyx", loc, (r, r * 0.81, r), axle, Y, (32, 18))
        if not grey:
            bearing(j, loc, r, axle)
    for j, start, end, up in [(b, hip, elbow, Y), (c, elbow, knee, radial)]:
        sweep(
            "lever",
            j,
            "steel",
            [
                (*(start + (end - start) * u + up * k), w, h)
                for u, w, h, k in [
                    (0, 99, 75, 0),
                    (0.19, 117, 112, 6),
                    (0.52, 68, 61, -28),
                    (0.80, 101, 93, -10),
                    (1, 87, 78, 0),
                ]
            ],
            up,
            axis=end - start,
            lip=13,
            res=(40, 30),
        )
    tip = sweep(
        "stilt",
        e,
        "steel",
        [
            (*(toe + (knee - toe) * u + radial * k), w, h)
            for u, w, h, k in [
                (0, 0.28, 0.28, 0),
                (0.113, 65, 65, 19),
                (0.287, 97, 88, 53),
                (0.52, 79, 91, 66),
                (0.739, 122, 124, 54),
                (0.89, 167, 154, 22),
                (1, 109, 90, 0),
            ]
        ],
        radial,
        axis=knee - toe,
        lip=14,
        res=(48, 48),
    )
    cap = sweep(
        "knee shield",
        e,
        "pewter",
        [
            (*(knee + radial * k + Y * y), w, h)
            for y, k, w, h in [
                (-480, 292, 2, 2),
                (-307, 221, 128, 67),
                (-104, 144, 224, 115),
                (70, 102, 211, 104),
                (282, 8, 105, 78),
                (382, -39, 46, 38),
                (462, 36, 2, 2),
            ]
        ],
        radial,
        axis=Y,
        bow=0.41,
        lip=16,
        res=(56, 42),
    )
    field(cap, 0.083, 0.931, 1.13, "shield", 0.98)
    if not grey:
        gait(b, c, e, hip, elbow, knee, toe, radial, axle, tip, cap)


def make():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.threads_mode = "FIXED"
    scene.render.threads = 6
    form.density = 5
    body()
    for s in (1, -1):
        form.side = s
        valves()
        for fore in (True, False):
            leg(s, fore)
    for o in objects:
        o.data.transform(art.ACROSS)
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
    path = out / "strider-grey.blend" if grey else master.parents[1] / "strider/strider.blend"
    path.parent.mkdir(exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(path), compress=True)


make()
