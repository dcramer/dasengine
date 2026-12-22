"""Bulwark. A shrine carried on four bent legs, with two recoil carriages.
All distances are millimetres. The forward direction is negative Z.
"""

import sys, json
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import form
from form import *
from reliquary import strut, hub, tower, batteries


def hull():
    bone("base", None, (0, 0, 0))
    b = bone("hull", "base", (0, 1450, 0))
    t = bone("turret", b, (0, 1690, 16))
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
    tower(b, t)


def weapon(s):
    tag = ".r" if s > 0 else ".l"
    batteries(s, tag)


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
    # Lower chassis with a narrower shield under the high gun yoke.
    from mathutils import Matrix

    for o in objects:
        if o["bone"].startswith(("gun", "slide", "flash")):
            o.data.transform(Matrix.Translation((0.117 * o["sign"], 0, 0)))
        part = o["bone"].split(".")[0]
        if part in ("thigh", "shin", "sole", "hull"):
            x = 0.52 if o.name.startswith(("prow", "apron", "collet", "table")) and part == "hull" else 0.835
            o.data.transform(Matrix.Diagonal((x, 0.804, 0.825, 1)))
        o.data.transform(art.ACROSS)
    for key, parent, p in rig:
        if key.startswith(("gun", "slide", "flash")):
            p[0] += 117 if p[0] > 0 else -117
        if key.split(".")[0] in ("thigh", "shin", "sole", "hull"):
            p[:] = (V(p) * [0.835, 0.804, 0.825]).tolist()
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
