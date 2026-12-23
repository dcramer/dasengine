"""The four sides of a fitting on the stage."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from films import *
from PIL import Image
from math import atan

folder = out / "duelist-3" / ("r" + sys.argv[1])
pack = out / "duelist-3.pack"
sets = []


def add(label, az, el, d, span, to=(0, 1.12, 0), take="rest", t=0, tint=blue):
    sets.append(
        still(
            folder / (label + ".png"),
            take,
            orbit(az, el, d, to),
            to,
            t,
            fov=2 * atan(0.5 * span / d),
            sun=orbit(az - 31, 35, 1, (0, 0, 0)),
            tint=tint,
        )
    )


def board(name, items, count, size):
    paper = Image.new("RGB", ((size + 3) * count, (size + 3) * ((len(items) + count - 1) // count)), "#141314")
    for j, key in enumerate(items):
        img = Image.open(folder / (key + ".png"))
        paper.paste(
            img.resize((size, size), Image.Resampling.LANCZOS),
            ((size + 3) * (j % count), (size + 3) * (j // count)),
        )
    paper.save(folder / (name + ".jpg"), quality=96)


def fitting():
    sides = [("front", 18, 9), ("side", 93, 6), ("back", 162, 9), ("above", -17, 59)]
    for name, a, e in sides:
        add(name, a, e, 5, 2.98)
        add("far" + name, a, e, 40, 38.64)
        add("ten" + name, a, e, 10, 6.4)
    for name, a, e, p in [
        ("grasp", 48, 4, (0.645, 1.051, -0.297)),
        ("darn", 161, 9, (-0.284, 1.248, 0.314)),
        ("border", 170, 9, (-0.433, 0.628, 0.448)),
        ("belt", 180, 5, (0.025, 1.105, 0.167)),
        ("lattice", 15, 6, (0.185, 1.626, -0.187)),
        ("chair", -20, 15, (-0.228, 1.137, -0.201)),
        ("shards", 38, 12, (0.254, 1.043, -0.222)),
        ("rivet", 52, 34, (0.646, 1.961, -0.128)),
        ("sole", 21, 17, (0.355, 0.103, -0.325)),
        ("moths", 156, 6, (-0.404, 0.818, 0.416)),
        ("quilt", 156, 3, (0.182, 0.931, 0.055)),
        ("torn", 9, 3, (0, 0.424, -0.282)),
        ("crest", 148, 4, (0, 2.071, 0.062)),
        ("knee", 29, 11, (0.262, 0.748, -0.385)),
        ("axle", 4, 9, (0.282, 1.785, -0.136)),
        ("face", 13, 4, (0, 2.045, -0.202)),
        ("gold", 16, 12, (0.171, 1.706, -0.186)),
        ("cut", -15, 13, (-0.308, 0.337, 0.233)),
        ("straps", -56, 18, (-0.714, 1.312, -0.129)),
        ("seam", 164, 9, (-0.58, 0.829, 0.394)),
        ("rings", -21, 18, (-0.337, 1.847, -0.114)),
        ("yoke", 156, 18, (0.276, 1.756, 0.164)),
    ]:
        add(name, a, e, 0.5, 0.368, p, take="rest@0")
    for clip, sec in [("attack", 0.18), ("run", 0.23), ("bow", 1.01), ("fall", 1.28), ("idle", 0.92)]:
        add(
            clip,
            -29 if clip == "idle" else 47,
            12,
            5,
            3.41,
            (0, 0.715, -0.276) if clip == "fall" else (0, 1.12, -0.294),
            clip,
            sec,
        )
    for tag, tint in [
        ("blue", blue),
        ("red", (0.94, 0.083, 0.12)),
        ("teal", (0.08, 0.79, 0.66)),
        ("yellow", (1, 0.85, 0.018)),
    ]:
        add(tag, 21, 48, 60, 2.87, tint=tint)
    run([pack], sets, (720, 720))
    board("fitting", ["front", "side", "back", "above", "attack", "run", "bow", "fall"], 4, 440)
    board("hands", "axle face gold cut straps seam rings yoke".split(), 4, 418)
    board("finish", "grasp darn border belt".split(), 4, 420)
    board("wear", "lattice chair shards rivet sole moths quilt torn".split(), 4, 420)
    board("ten", ["ten" + name for name, *_ in sides], 4, 462)
    board("distance", ["far" + name for name, *_ in sides], 4, 380)
    board("teams", "blue red teal yellow".split(), 4, 556)


def lineage():
    to = (0, 1.112, -0.19)
    run(
        [out / (k + ".pack") for k in ("duelist", "duelist-3", "duelist-2")],
        [
            still(
                folder / "lineage.png",
                "rest",
                orbit(2, 9, 9.48, to),
                to,
                fov=0.347,
                sun=(0.38, 0.73, -0.76),
                bodies=((2.93, 0, 0, 0, 1), origin, (-2.93, 0, 0, 0, 1)),
            )
        ],
        (2760, 964),
    )


def compare():
    to = (0, 1.105, -0.15)
    run(
        [out / "duelist-3-clean.pack", pack],
        [
            still(
                folder / ("clean-" + label + ".png"),
                "rest",
                orbit(0, 9, 10, to),
                to,
                fov=0.288,
                sun=(0.47 if not yaw else -0.47, 0.69, -0.8),
                bodies=((1.36, 0, 0, yaw, 1), (-1.36, 0, 0, yaw, 1)),
            )
            for label, yaw in [("tattered", 0), ("rear", 160)]
        ],
        (2150, 1100),
    )


def gallery():
    # Match the middle and far-away views with a set of level zero portraits.
    add("three-quarter", 26, 11, 5, 2.711, (0.057, 1.089, -0.197))
    add("rear", 153, 10, 5, 2.71, (0.174, 1.082, -0.105))
    add("mended", 9, 5, 0.5, 0.382, (0, 2.043, -0.184))
    add("mount", 167, 11, 0.5, 0.626, (0.392, 1.791, 0.159))
    add("salvage", 13, 12, 0.5, 0.657, (0.396, 1.764, -0.163))
    add("darning", 161, 6, 0.5, 0.232, (-0.284, 1.248, 0.314))
    add("buckle", -58, 21, 0.5, 0.428, (-0.706, 1.322, -0.103))
    add("old-light", -33, 14, 5, 2.76, (-0.07, 1.099, -0.207))
    run([pack], sets, (1360, 1360))
    board("repairs", ["mended", "mount", "darning", "buckle"], 2, 646)


if __name__ == "__main__":
    if "compare" in sys.argv:
        compare()
    elif "lineage" in sys.argv:
        lineage()
    elif "gallery" in sys.argv:
        gallery()
    else:
        fitting()
