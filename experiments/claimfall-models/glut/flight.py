"""Fold the wing across its span. Shared coordinates keep the ribs on the sail."""

from math import pi, sin, cos
import numpy as np
from mathutils import Vector
from hunger_rig import tilt, T, animate
from carve import ramp

sides = ((-1, ".l"), (1, ".r"))
# Body to launcher, with the last two vertebrae curled under the chest.
tail = [
    (0, 2285, 327, 354, 333),
    (17, 2192, 641, 291, 291),
    (49, 2011, 875, 244, 229),
    (86, 1726, 1056, 195, 179),
    (129, 1420, 1114, 154, 156),
    (141, 1124, 1057, 132, 135),
    (103, 824, 879, 111, 118),
    (56, 605, 616, 96, 109),
    (7, 476, 349, 91, 98),
    (-28, 414, 74, 93, 112),
    (-51, 438, -210, 136, 151),
    (-56, 506, -485, 119, 128),
    (-50, 578, -685, 41, 47),
]
# Wing knuckles, bend and leading edge. The trailing edge has a much
# larger excursion aft than the thumb.
elbows = [
    (236, 2202, -32),
    (717, 2385, 47),
    (1248, 2642, -495),
    (1616, 2730, -497),
    (2211, 2614, -223),
    (2648, 2765, 239),
    (3027, 2979, 950),
]
clips = [("hover", 22), ("flight", 14), ("throw", 38)]


def skeleton():
    joints = [
        ("base", "", (0, 0, 0)),
        ("chest", "base", (0, 2214, 112)),
        ("neck", "chest", (0, 2197, -268)),
        ("head", "neck", (0, 2154, -559)),
        ("jaw", "head", (0, 1953, -691)),
    ]
    for i, (x, y, z, *_) in enumerate(tail[:-1]):
        joints.append(("tail" + str(i), "chest" if not i else "tail" + str(i - 1), (x, y, z)))
    for s, k in sides:
        joints.append(("fork" + k, "tail10", (s * 104 - 51, 492, -355)))
        for i, (x, y, z) in enumerate(elbows[:-1]):
            joints.append(
                (
                    "wing" + str(i) + k,
                    "chest" if not i else "wing" + str(i - 1) + k,
                    (s * x, y - [0, 209, 261, 283, 265, 183][i], z),
                )
            )
    joints.append(("dart", "base", (-51, 589, -717)))
    # Fixed point below all poses. In stationary takes the importer uses
    # the lowest end joint as a foot. Neither tail nor wings are feet.
    joints.append(("clearance", "base", (0, -2800, 0)))
    return joints


def deform(bone, x, y, z):
    if bone.startswith("wingline"):
        k = bone[-2:]
        cuts = [ramp(abs(x) * 1000, p[0] - w, p[0] + w) for p, w in zip(elbows[1:-1], [279, 289, 268, 294, 250])]
        return {f"wing{i}" + k: v for i, v in enumerate(-np.diff(cuts, axis=0, prepend=1, append=0))}
    if bone == "spine":
        path = np.array(tail)[:, :3] * 0.001
        p = np.column_stack((x, y, z))
        best = np.full(len(p), np.inf)
        station = np.zeros(len(p))
        for i, (a, b) in enumerate(zip(path, path[1:])):
            d = b - a
            u = np.clip((p - a) @ d / (d @ d), 0, 1)
            r = np.square(p - a - u[:, None] * d).sum(1)
            station = np.where(r < best, i + u, station)
            best = np.minimum(best, r)
        cuts = [ramp(station, i - 0.56, i + 0.56) for i in range(1, len(path) - 1)]
        return {f"tail{i}": v for i, v in enumerate(-np.diff(cuts, axis=0, prepend=1, append=0))}
    neck = ramp(z, -0.11, -0.39)
    head = ramp(z, -0.39, -0.68)
    return dict(chest=1 - neck, neck=neck - head, head=head)


def pose(action, f, tree):
    fast = action == "flight"
    strike = action == "throw"
    beat = f * 2 * pi * (2 if strike else 1)

    def pulse(start, end):
        return sin(pi * min(1, max(0, (f - start) / (end - start)))) ** 2 if strike else 0

    wind = pulse(0.04, 0.52)
    crack = pulse(0.34, 0.82)
    root = Vector((0, 0, -35.0 * 14 / 30 * f if fast else 0))
    drift = Vector(
        (0.041 * sin(beat), (0.059 if fast else 0.139) * sin(beat - 0.8) + 0.164 * wind, 0.24 * wind - 0.21 * crack)
    )
    turns = dict(
        chest=tilt(0.037 * cos(beat) - 0.055 * crack, 0.047 * sin(beat), 0.059 * sin(beat - 0.6)),
        neck=tilt(-0.039 * cos(beat), 0.047 * cos(beat)),
        head=tilt(0.049 * sin(beat), -0.068 * sin(beat)),
        jaw=tilt(0.063 * sin(beat + 0.26) + 0.27 * wind - 0.113 * crack),
    )
    for i in range(len(tail) - 1):
        # Pull back through the root. A narrowing bend runs out toward
        # the throwing hooks, which flare at release.
        hit = pulse(0.23 + i * 0.022, 0.74 + i * 0.019)
        turns["tail" + str(i)] = tilt(
            0.032 * sin(beat - 0.41 * i)
            - 0.104 * wind
            + (0.123 if i < 7 else -0.173) * hit
            - (0.153 if fast and i < 7 else 0),
            0.037 * cos(beat - 0.35 * i),
        )
    for s, k in sides:
        turns["fork" + k] = tilt(0, -s * 0.51 * pulse(0.46, 0.9))
        for i in range(len(elbows) - 1):
            phase = beat + 0.051 * s * cos(beat - 0.31 * i)
            bend = [0.604, 0.21, 0.212, 0.192, 0.172, 0.137][i] * sin(phase - 0.58 * i) + [
                0.0,
                -0.03,
                -0.07,
                -0.035,
                0.0,
                0.0,
            ][i]
            if i >= 2:
                bend -= 0.129 * max(0, cos(phase - 0.48 * i))
            turns["wing" + str(i) + k] = tilt(
                0.03 * cos(phase - 0.48 * i),
                s * (-0.029 if fast else 0.012) * min(i, 1),
                s * bend * (0.61 if fast else 1.0),
            )
    turns["clearance"] = tilt(0)
    world = {"base": T(root)}
    for name, parent, at in tree[1:]:
        if name == "dart":
            # A single throw. The projectile separates at frame 24 and
            # leaves the view before the next dart is seated on restart.
            if strike and f > 24 / 38:
                release = pose(action, 24 / 38, tree)["tail11"]
                ahead = release.to_3x3() @ Vector((0, 0.42, -0.91))
                world[name] = T(ahead * (f * 38 - 24) * 0.61) @ release
            else:
                world[name] = world["tail11"]
            continue
        c = Vector(at)
        world[name] = world[parent] @ T(c + (drift if name == "chest" else Vector())) @ turns[name] @ T(-c)
    return world


def bake(rig):
    tree = [(a, b, np.asarray(p) * 0.001) for a, b, p in skeleton()]
    animate(rig, tree, clips, pose)
