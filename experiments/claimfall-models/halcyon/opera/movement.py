"""The court salute, the extension and the crossing steps. Metres, 30 Hz."""

from math import sin, cos, pi
from mathutils import Matrix, Vector
from march import solve, pivot, translated
from pace import swing
import numpy as np

support = {}


def smooth(t):
    t = max(0, min(1, t))
    return t * t * (3 - 2 * t)


def fencer(clip, i, n, p):
    t = i / n
    a = t * 2 * pi
    travel = clip in ("walk", "run")
    run = clip == "run"
    length = (6.5 if run else 1.48) * n / 30 if travel else 0
    duty = (4 if run else 18) / n
    root = translated(z=-length * t)
    thrust = smooth((t - 0.154) / 0.19) * smooth((0.93 - t) / 0.36) if clip == "lunge" else 0
    pull = sin(pi * min(1, t / 0.25)) if clip == "lunge" else 0
    bow = smooth(min(t / 0.376, (1 - t) / 0.401)) if clip == "bow" else 0
    fall = smooth(t / 0.81) if clip == "fall" else 0
    bob = cos(2 * (a - pi * duty))
    sink = (0.165 + 0.059 * bob if run else 0.082 + 0.026 * bob) if travel else 0.019 + 0.011 * cos(a)
    hip = root @ translated(
        0.027 * cos(a - pi * duty) if travel else 0.062 * thrust,
        -sink - 0.301 * thrust - 0.067 * bow - 0.053 * fall,
        0.061 * pull - 0.274 * thrust,
    )
    lean = -(24 if run else 4 if travel else 0) - bow * 53 - thrust * 21 + 9 * pull
    trunk = hip @ pivot(p["bodice"], lean, "X") @ pivot(p["bodice"], 3 * sin(a) + thrust * 19, "Y")
    r = dict(
        base=root,
        hips=hip,
        bodice=trunk,
        head=trunk
        @ pivot(p["head"], -lean * 0.66 - 34 * bow + 2 * sin(a), "X")
        @ pivot(p["head"], -12 - 7 * sin(a) - 5 * thrust, "Y"),
    )
    for j, tag in enumerate((".r", ".l")):
        s = 1 - 2 * j
        h, k, f = [p[key + tag] for key in ("upper", "boot", "slipper")]
        if travel:
            z, lift, u = swing((t + j * 0.5) % 1, duty, length)
            foot = (
                root
                @ translated(-s * 0.095, (0.403 if run else 0.212) * lift, z - f.z)
                @ pivot(f, -lift * (36 if run else 13), "X")
            )
        else:
            foot = translated(y=0.091 * sin(pi * thrust) * (1 - j), z=-0.452 * thrust * (1 - j))
        r["upper" + tag], r["boot" + tag] = solve(h, k, f, hip @ h, foot @ f, Vector((0.233 * s, 0, -1)))
        r["slipper" + tag] = foot
        shoulder = p["sleeve" + tag]
        reach = 52 * thrust - 12 * pull + 39 * bow if not j else -13 * thrust + 35 * bow
        motion = (s * (26 if run else 11) * sin(a) - (32 if run else 7)) if travel else 0
        arm = (
            trunk
            @ pivot(shoulder, reach + motion + 4 * cos(a) - 8 * fall, "X")
            @ pivot(shoulder, s * (21 * fall + 6 * bow), "Z")
        )
        fore = arm @ pivot(
            p["wrist" + tag], (18 * thrust - 31 * bow + (22 if run else 0)) if not j else -17 * bow, "X"
        )
        r["sleeve" + tag] = arm
        r["wrist" + tag] = fore
        hand = fore @ pivot(p["hand" + tag], s * (14 * thrust - 11 * pull + 7 * sin(a)), "Y")
        if not j:
            hand = hand @ pivot(
                p["hand" + tag],
                -22 * thrust
                + 48 * bow
                + 23 * fall
                + 5 * sin(a)
                + (66 - 28 * sin(a) if run else 18 if travel else 0),
                "X",
            )
        if clip == "fall":
            # Open both arms and let the points trail sideways before contact.
            origin = hand @ p["hand" + tag]
            v = Vector((0.573, -0.249, -0.819) if not j else (-0.949, 0.401, -0.236)).normalized()
            d = hand.to_3x3() @ v
            direction = d.lerp(Vector((s, 0.11, 0.28)), smooth(t / 0.35)).normalized()
            hand = (
                Matrix.Translation(origin)
                @ d.rotation_difference(direction).to_matrix().to_4x4()
                @ Matrix.Translation(-origin)
                @ hand
            )
        r["hand" + tag] = hand
        r["steel" + tag] = hand
    cloth = trunk
    for j, key in enumerate(["cape", "train1", "train2", "train3"]):
        pitch = -(3.6 if run else 2 if travel else 0) - 1.08 * sin(a - j * 0.83) - 2.5 * thrust
        if not j:
            pitch += -lean - 6 * bow + 28.2 * smooth((t - 0.61) / 0.32) * fall
        cloth = cloth @ pivot(p[key], pitch, "X") @ pivot(p[key], 2.8 * cos(a - j * 0.84), "Z")
        r[key] = cloth
    if clip == "fall":
        # Fold forward. Seat the lowest point of the blade, fan, or mask.
        roll = pivot(hip @ p["hips"], -97 * fall, "X") @ pivot(hip @ p["hips"], -18 * fall, "Z")
        for key in r:
            if key != "base":
                r[key] = roll @ r[key]
        floor = min((xyz @ np.array(r[b][1])[:3]).min() + r[b][1][3] for b, xyz in support.items())
        for key in r:
            if key != "base":
                r[key] = translated(y=-floor) @ r[key]
    return r


score = {
    "duelist-2": (fencer, [("idle", 72), ("walk", 32), ("run", 16), ("lunge", 36), ("bow", 66), ("fall", 48)])
}


def concert(clip, i, n, p):
    t = i / n
    a = 2 * pi * t
    dark = clip == "dark"
    host = pivot(p["concert"], (9 * sin(a) if dark else -360 * t), "Y")
    soul = host @ pivot(p["soul"], (1 if dark else 3.9) * sin(a * 2), "Z")
    light = translated(y=-13.35 if dark else 0)
    r = {"still": translated(), "concert": host, "soul": soul, "fire": light @ soul, "beam": light @ host}
    # Strum ripples from low strings to high, with a late false note at the back.
    for j in range(15):
        at = "note" + str(j)
        phase = (t - 0.018 * j) % 1
        offkey = j == 4 and not dark
        if offkey:
            phase = (phase - 0.151) % 1
        beat = sin(2 * pi * phase * (3 + j % 5)) * sin(pi * phase) ** 2
        bend = translated(x=(0.008 if dark else 0.053) * beat, z=(0.015 if dark else 0.121) * beat * cos(a + j))
        r[at] = host @ bend
        r["hot" + str(j)] = light @ r[at]
    return r


score["spindle-2"] = (concert, [("lit", 144), ("dark", 90)])
