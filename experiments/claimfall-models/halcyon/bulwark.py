"""Bulwark. A shrine carried on four bent legs, with two recoil carriages.
All distances are millimetres. The forward direction is negative Z.
"""

import sys, json
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import form
from form import *
from reliquary import shrine, cannon, hub, strut


def hull():
    bone("base", None, (0, 0, 0))
    b = bone("hull", "base", (0, 1450, 0))
    t = bone("turret", b, (0, 2140, 16))
    sweep(
        "basin",
        b,
        "flute",
        [
            (0, 790, 73, 96, 112),
            (0, 963, 10, 781, 889),
            (0, 1286, 0, 1108, 1174),
            (0, 1580, 41, 1112, 1186),
            (0, 1839, 108, 933, 986),
            (0, 1983, 88, 417, 462),
        ],
        axis=Y,
        lip=67,
        res=(72, 42),
    )
    prow = sweep(
        "prow",
        b,
        "brass",
        [
            (0, 744, -1273, 62, 36),
            (0, 891, -1323, 384, 125),
            (0, 1325, -1275, 566, 206),
            (0, 1694, -1137, 731, 249),
            (0, 1918, -974, 729, 206),
            (0, 2044, -862, 328, 71),
            (0, 2050, -809, 6, 4),
        ],
        axis=Y,
        bow=0.35,
        lip=43,
        res=(68, 44),
    )
    field(prow, 0.011, 0.851, 1.26, "apron", 2)
    lens("drum", b, "steel", (0, 1970, 0), (704, 454, 789), res=(52, 28))
    sweep(
        "citadel",
        t,
        "brass",
        [
            (0, 2026, -219, 88, 102),
            (0, 2270, -170, 637, 699),
            (0, 2711, -166, 918, 847),
            (0, 3120, -116, 897, 846),
            (0, 3470, 42, 631, 609),
            (0, 3823, 152, 398, 371),
            (0, 3987, 175, 159, 152),
        ],
        axis=Y,
        lip=74,
        res=(80, 46),
    )
    sweep(
        "window",
        t,
        "beacon",
        [
            (0, 2181, -921, 25, 42),
            (0, 2428, -991, 383, 178),
            (0, 2729, -942, 476, 238),
            (0, 3109, -810, 407, 208),
            (0, 3464, -612, 216, 196),
            (0, 3831, -226, 28, 24),
        ],
        axis=Y,
        lip=24,
        res=(60, 46),
    )
    sweep(
        "diadem",
        t,
        "frame",
        [
            (0, 2277, -1149, 2, 3),
            (0, 2609, -1160, 97, 69),
            (0, 2916, -1108, 154, 104),
            (0, 3247, -894, 195, 133),
            (0, 3576, -633, 132, 92),
            (0, 3889, -218, 75, 52),
            (0, 4000, 56, 28, 23),
        ],
        axis=Y,
        bow=0.41,
        lip=24,
        res=(48, 36),
    )
    sweep(
        "pedestal",
        t,
        "stone",
        [
            (0, 2013, 670, 321, 313),
            (0, 2194, 763, 826, 658),
            (0, 2596, 787, 687, 611),
            (0, 3067, 776, 622, 524),
            (0, 3421, 775, 829, 682),
            (0, 3466, 775, 761, 604),
        ],
        axis=Y,
        res=(72, 38),
    )
    if not grey:
        shrine(b, t)


def weapon(s):
    tag = ".r" if s > 0 else ".l"
    pivot = V([1379, 3060, 24])
    b = bone("gun" + tag, "turret", pivot)
    slide = bone("slide" + tag, b, pivot + F * 883)
    lens("arm", b, "flute", (856, 2901, -39), (464, 633, 491), X, Y, (36, 26))
    shell = sweep(
        "mantlet",
        b,
        "brass",
        [
            (1348, 2843, -1101, 204, 98),
            (1404, 2892, -768, 539, 531),
            (1436, 3037, -394, 609, 675),
            (1398, 3102, 77, 653, 650),
            (1330, 3125, 677, 574, 633),
            (1202, 3175, 1112, 401, 462),
            (1110, 3371, 1526, 34, 40),
        ],
        front=(0.99, 1, 0),
        axis=-F,
        lip=64,
        res=(80, 52),
    )
    field(shell, 0.085, 0.951, 1.27, "pauldron", 2.55)
    barrel = sweep(
        "barrel",
        slide,
        "flute",
        [
            (1379, 3060, -421, 309, 301),
            (1379, 3060, -905, 422, 439),
            (1379, 3060, -1248, 383, 411),
            (1379, 3076, -1660, 331, 353),
            (1379, 3108, -1993, 357, 369),
            (1379, 3108, -2126, 317, 335),
        ],
        Y,
        axis=F,
        lip=34,
        res=(64, 42),
    )
    if s > 0:
        flash = bone("flash", slide, (1379, 3108, -2104))
        if not grey:
            for i in range(6):
                a = i * pi / 3
                ray = X * cos(a) + Y * sin(a)
                line(
                    "streamer",
                    flash,
                    "beacon",
                    [
                        (*(V([1379, 3108, z]) + ray * r), w)
                        for z, r, w in [
                            (-1152, 57, 2),
                            (-1298, 146, 18),
                            (-1516, 180, 32),
                            (-1783, 134, 14),
                            (-1924, 113, 1),
                        ]
                    ],
                    18,
                    ray,
                    axis=F,
                    res=(14, 20),
                )
            sweep(
                "flare",
                flash,
                "eye",
                [
                    (1379, 3108, z, w, w)
                    for z, w in [(-1201, 3), (-1493, 65), (-1673, 147), (-1860, 57), (-2112, 3)]
                ],
                Y,
                axis=F,
                res=(36, 25),
            )
    if not grey:
        cannon(b, slide, pivot, shell, barrel)


def leg(s, f):
    tag = (".fore" if f < 0 else ".aft") + (".r" if s > 0 else ".l")
    hip = V([750, 1340, 662 * f])
    knee = V([1564, 1788, 1340 * f])
    ankle = V([2024, 415, 1698 * f])
    ray = unit(V([0.98, 0, 0.92 * f]))
    axle = unit(np.cross(ray, Y))
    b = bone("thigh" + tag, "hull", hip)
    c = bone("shin" + tag, b, knee)
    e = bone("sole" + tag, c, ankle)
    for j, p, r in [(b, hip, 294), (c, knee, 373), (e, ankle, 254)]:
        lens("bearing", j, "steel", p, (r, r * 0.98, r), axle, Y, (36, 25))
        if not grey:
            hub(j, p, r, axle)
    sweep(
        "thigh",
        b,
        "brass",
        [
            (*(hip + (knee - hip) * t + Y * y), w, h)
            for t, y, w, h in [
                (-0.12, 0, 163, 159),
                (0.09, 16, 406, 405),
                (0.36, 17, 419, 379),
                (0.71, 69, 327, 318),
                (0.954, 163, 281, 249),
                (1.115, 344, 18, 11),
            ]
        ],
        Y,
        axis=knee - hip,
        lip=44,
        res=(48, 32),
    )
    shank = sweep(
        "shank",
        c,
        "brass",
        [
            (*(ankle + (knee - ankle) * t + ray * d), w, h)
            for t, d, w, h in [
                (-0.073, 35, 155, 104),
                (0.097, -7, 245, 228),
                (0.335, 67, 311, 323),
                (0.644, 101, 387, 364),
                (0.887, 168, 352, 299),
                (1.068, 178, 235, 183),
                (1.231, 143, 8, 6),
            ]
        ],
        ray,
        axis=knee - ankle,
        lip=38,
        res=(60, 39),
    )
    if f < 0:
        field(shank, 0.203, 0.958, 1.19, "greave", 1.73)
    # The flared sole rests on a broad horizontal pad in every stance.
    foot = sweep(
        "shoe",
        e,
        "flute",
        [
            (*(ankle + ray * d + Y * (y - 415)), w, h)
            for y, d, w, h in [
                (0, 63, 156, 221),
                (27, 71, 229, 281),
                (114, 100, 284, 374),
                (279, 34, 269, 289),
                (462, -14, 194, 221),
                (555, 0, 95, 105),
            ]
        ],
        ray,
        axis=Y,
        lip=13,
        res=(48, 27),
    )
    if not grey:
        strut(b, c, e, hip, knee, ankle, ray, axle, shank, foot, f)


def make():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.threads_mode = "FIXED"
    scene.render.threads = 6
    form.density = 5
    hull()
    for s in (1, -1):
        form.side = s
        weapon(s)
        for f in (-1, 1):
            leg(s, f)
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
    path = out / "bulwark-grey.blend" if grey else master.parents[1] / "bulwark/bulwark.blend"
    path.parent.mkdir(exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(path), compress=True)


make()
