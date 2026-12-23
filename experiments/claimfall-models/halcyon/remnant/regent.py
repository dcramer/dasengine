"""Contact paths and two alternating strokes per 0.9 second attack."""

from math import pi, sin, cos
from mathutils import Vector
from march import translated, pivot, solve
from pace import charge

support = {}


def ease(x):
    x = max(0, min(1, x))
    return x * x * (3 - 2 * x)


def move(clip, i, n, p):
    t = i / n
    a = t * 2 * pi

    def pulse(start, at, end, release):
        return ease((t - start) / (at - start)) * ease((release - t) / (release - end))

    tidy = pulse(0.075, 0.34, 0.581, 0.91) if clip == "idle" else 0
    pull = pulse(0.34, 0.558, 0.60, 0.79) if clip == "idle" else 0
    bow = pulse(0.04, 0.436, 0.56, 0.968) if clip == "bow" else 0
    hit = pulse(0, 0.202, 0.24, 0.518) if clip == "attack" else 0
    parry = pulse(0.49, 0.702, 0.74, 1) if clip == "attack" else 0
    fall = ease(t / 0.699) if clip == "fall" else 0
    tuck = ease((t - 0.26) / 0.62) if clip == "fall" else 0
    travel = clip in ("walk", "run")
    run = clip == "run"
    if travel:
        r = charge(clip, i, n, p)
        if run:
            # Swing wide of the curtain and stream it to the inside of the elbow.
            shoulder = r["chest"] @ p["arm.l"]
            clear = pivot(shoulder, -22, "Z")
            for key in ("arm.l", "fore.l"):
                r[key] = clear @ r[key]
            # The short sash carries heavy metal. Dampen the last fold.
            r["sash2"] = r["sash1"] @ pivot(p["sash2"], -12 + 3 * sin(2 * a - 1.4), "X")
    else:
        stab = hit + parry
        root = translated()
        hip = translated(
            0.075 * (hit - parry),
            -0.158 * stab - 0.043 * bow - 0.4824 * fall,
            -0.221 * stab + 0.066 * bow - 0.132 * fall,
        )
        lean = -17 * stab - 26 * bow - 29 * tuck + 6 * sin(fall * pi) + 1.4 * sin(a)
        spine = hip @ pivot(p["spine"], lean, "X") @ pivot(p["spine"], 9 * (hit - parry), "Y")
        chest = (
            spine
            @ pivot(p["chest"], -17 * tuck - 13 * bow, "X")
            @ pivot(p["chest"], 16 * (hit - parry) + 9 * tidy + 5 * tuck, "Y")
        )
        r = dict(
            stage=root,
            base=root,
            hips=hip,
            spine=spine,
            chest=chest,
            neck=chest
            @ pivot(p["neck"], 10 * stab - 13 * bow - 31 * tuck - 8 * tidy, "X")
            @ pivot(p["neck"], -20 * (hit - parry) + 14 * tidy, "Y"),
        )
        for j, s in enumerate([".r", ".l"]):
            sign = 1 - 2 * j
            h, k, heel, ankle = [p[key + s] for key in ["thigh", "shin", "heel", "foot"]]
            leg = hip @ h
            r["thigh" + s], r["shin" + s] = solve(h, k, heel, leg, heel)
            r["heel" + s] = r["foot" + s] = root
            strike, guard = (hit, parry) if not j else (parry, hit)
            arm = (
                chest
                @ pivot(p["arm" + s], 73 * strike - 8 * guard - 4 * bow + 13 * tuck, "X")
                @ pivot(p["arm" + s], sign * (17 * bow + 7 * tuck + 7 * guard), "Z")
            )
            fore = (
                arm
                @ pivot(p["fore" + s], -33 * strike + 36 * guard + 32 * tuck + 7 * bow, "X")
                @ pivot(p["fore" + s], sign * 15 * strike, "Y")
            )
            if j and tidy > 0:
                hand = p["hand.l"]
                target = hand.lerp(Vector((-0.432 - 0.096 * pull, 1.454 - 0.073 * pull, -0.385)), tidy)
                arm, fore = solve(
                    p["arm.l"],
                    p["fore.l"],
                    hand,
                    p["arm.l"],
                    target,
                    (p["fore.l"] - p["arm.l"]).lerp(Vector((-0.68, -1, 0.11)), tidy),
                )
                arm, fore = chest @ arm, chest @ fore
                # Take hold of the velvet from the outside. Keep the closed
                # finger joints together and rotate the wrist around its grip.
                r["hand.l"] = (
                    translated(*(fore @ hand - hand)) @ pivot(hand, tidy * 184, "X") @ pivot(hand, -tidy * 16, "Y")
                )
            r["arm" + s] = arm
            r["fore" + s] = fore
        r["sash0"] = hip @ pivot(p["sash0"], -63 * fall + 9 * stab, "X")
    tail = r["chest"] @ pivot(p["cape"], -12 * pull + 8 * tidy + 9 * run, "Z")
    # The upper eyelets slide along the bare shoulder under the hand.
    tail = translated(0.036 * tidy - 0.069 * pull, -0.035 * pull, 0) @ tail
    r["cape"] = tail
    for j in range(1, 4):
        key = "train" + str(j)
        tail = tail @ pivot(p[key], (3 if run else 2) * sin(a - 0.71 * j) - 3 * run + 4 * bow + 3 * tuck, "X")
        if clip == "fall":
            # The ringed edge catches first. The lower folds overtake it,
            # twist out and drop back under their own weight.
            phase = ease((t - 0.19 - 0.089 * j) / 0.45)
            tail = (
                tail
                @ pivot(p[key], (5 + 0.68 * j) * sin(pi * phase) + 4 * phase, "X")
                @ pivot(p[key], (4 * j - 8) * sin(pi * phase) + j * 1.3 * phase, "Y")
            )
        r[key] = tail
    return r


score = {"duelist-3": (move, [("idle", 72), ("walk", 30), ("run", 14), ("attack", 27), ("bow", 60), ("fall", 42)])}


def hang(obj, o):
    # The front tab cannot follow the long train through the arm.
    from form import art, np

    if o["bone"] != "cape":
        return

    def weights(x, y, z):
        a = np.clip((1.79 - y) * 2.5, 0, 3)
        a = np.where(z < 0.025, 0, a)
        return {b: np.maximum(0, 1 - abs(a - j)) for j, b in enumerate(("cape", "train1", "train2", "train3"))}

    obj.vertex_groups.clear()
    art.hang(obj, weights)
