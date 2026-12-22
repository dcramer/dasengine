"""Bake the ground creatures' travel in their existing bind frames, in metres."""

import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from math import sin, cos, pi, atan2
import numpy as np
from mathutils import Matrix, Vector
from glb import Model
from hunger_rig import T, tilt, solve


def run(f, joints, fast):
    n, contact, speed = (10, 1, 9.0) if fast else (30, 16, 0.56)
    w = 2 * pi * f
    travel = Vector((0, 0, -speed * n / 30 * f))
    root = T(travel)
    waver = sin(2 * w - 0.54)
    drop = -0.051 - 0.035 * waver if fast else -0.032 - 0.011 * waver
    rock = 0.061 if fast else 0.023
    move = {"stage": root, "base": root}
    turns = {
        "pelvis": tilt(rock * sin(w), 0.038 * cos(w), rock * sin(w - 0.73)),
        "thorax": tilt(-rock * sin(w + 0.29), -0.076 * cos(w), -rock * cos(w)),
        "neck": tilt(0.082 * cos(w * 2), 0.052 * sin(w)),
        "head": tilt(-0.051 * sin(w * 2 - 0.45)),
    }
    for i in range(5):
        turns[f"tail{i}"] = tilt(0.064 * cos(w - i * 0.61), 0.12 * sin(w - i * 0.71))
    for side, k in ((-1, ".l"), (1, ".r")):
        turns["jaw" + k] = tilt(-0.115 - 0.087 * cos(w * 2 - 0.61), side * (0.067 + 0.046 * sin(w * 2)))
        turns["lift" + k] = tilt(0.14 * side * cos(w) - (0.12 if fast else 0), 0.075 * side)
        turns["hook" + k] = tilt(0.094 * side * sin(w - 0.48), -0.07 * side)
        turns["knife" + k] = tilt(0.08 * cos(w * 2 - 0.39))
    for name, (parent, c) in joints.items():
        if name in turns:
            drift = Vector((0.018 * cos(w), drop, 0)) if name == "pelvis" else Vector()
            move[name] = move[parent] @ T(c + drift) @ turns[name] @ T(-c)
    for fore in (True, False):
        for side, k in ((-1, ".l"), (1, ".r")):
            chain = ["upper", "fore", "wrist", "palm"] if fore else ["femur", "tibia", "heel", "pastern", "pad"]
            keys = [a + k for a in chain]
            (parent, a), (_, b), (_, c) = [joints[key] for key in keys[:3]]
            hip = move[parent] @ a
            if fast:
                offset = (0 if fore else 5) + (1 if side < 0 else 0)
            else:
                offset = (0 if fore else 8) + (15 if side < 0 else 0)
            phase = (n * f + offset) % n
            u = max(0, (phase - contact) / (n - contact))
            # A low leap. Reverse the swing immediately after lift-off.
            swing = u + 0.027 * sin(2 * pi * u) if fast else u * u * (3 - 2 * u)
            step = speed / 30 * (phase - contact * 0.5 - n * swing)
            ankle = c + travel
            ankle.z = (0.55 * a.z + 0.45 * c.z if fast else c.z) + travel.z + step
            ankle.y += (0.099 if fast else 0.064) * sin(pi * u) ** 1.4
            ankle.x += side * (0.067 if fast else 0.024) * sin(pi * u) ** 2
            first, second, foot = solve([a, b, c], hip, ankle, Vector((side * 0.43, 0, 1 if fore else -1)))
            move[keys[0]], move[keys[1]] = first, second
            for key in keys[2:]:
                move[key] = foot
    return move


def slither(f, joints, fast):
    w = 2 * pi * f
    speed, frames = (6.5, 16) if fast else (0.85, 54)
    travel = Vector((0, 0, -speed * frames / 30 * f))
    move = {"stage": T(travel), "base": T(travel)}
    move["root"] = T(travel + Vector(((0.263 if fast else 0.197) * sin(w), 0, 0)))
    turns = {
        "lumbar": tilt(-0.27 if fast else -0.078, 0.13 * cos(w), 0.115 * sin(w)),
        "chest": tilt(-0.18 if fast else -0.046, -0.06 * cos(w), -0.087 * sin(w - 0.5)),
        "neck": tilt(0.19 if fast else 0.07, -0.083 * cos(w), -0.063 * sin(w - 0.74)),
        "head": tilt(0.15 if fast else 0.04, 0.035 * cos(w - 0.4)),
        "jaw": tilt(-0.094 - 0.066 * cos(2 * w)),
    }
    for s, k in ((-1, ".l"), (1, ".r")):
        turns["upper" + k] = tilt(-0.18 + 0.161 * s * cos(w - 0.5), -0.086 * s)
        turns["fore" + k] = tilt(0.087 * s * sin(w), 0.04 * s)
        turns["gate" + k] = tilt(0, 0, s * (0.09 + 0.049 * cos(w * 2)))
        turns["hood" + k] = tilt(0.035 * cos(w * 2 - 0.54), 0.013 * s)
    for name, (parent, c) in joints.items():
        if name in move or name.startswith("coil"):
            continue
        move[name] = move[parent] @ T(c) @ turns.get(name, Matrix.Identity(4)) @ T(-c)
    from needler_rig import coil

    points = [Vector(row[:3]) * 0.001 for row in coil]
    target = move["root"] @ points[0]
    # Straighten the resting coil one link at a time. The wave travels
    # toward the tip at the ground speed, with the belly remaining level.
    along = 0
    for i, (a, b) in enumerate(zip(points, points[1:])):
        d = b - a
        heading = atan2(d.x, d.z)
        arc = (d.x * d.x + d.z * d.z) ** 0.5
        heading_new = (-0.55 if fast else -0.66) * cos(w - 2 * pi * (along + 0.5 * arc) / 3.43)
        rotate = tilt(0, heading_new - heading)
        move["coil" + str(i)] = T(target) @ rotate @ T(-a)
        target += rotate @ d
        along += arc
    return move


def add(file, creature):
    model = Model(file)
    data = model.data
    skin = data["skins"][0]
    nodes = data["nodes"]
    joint_ids = skin["joints"]
    inverse = model.array(skin["inverseBindMatrices"]).reshape(-1, 4, 4).copy()
    flip = Matrix.Diagonal((-1.0, 1.0, -1.0, 1.0))
    bind = {i: Matrix(m.T).inverted() for i, m in zip(joint_ids, inverse)}
    parents = {child: i for i in joint_ids for child in nodes[i].get("children", [])}
    # The game interpolates at 30 Hz in parent space. Solved feet must
    # interpolate in the travel frame, not swing in arcs around the knee.
    for i in joint_ids:
        if not nodes[i]["name"].startswith(("foot.", "wrist.", "palm.", "heel.", "pastern.", "pad.")):
            continue
        root = joint_ids[0]
        nodes[parents[i]]["children"].remove(i)
        if not nodes[parents[i]]["children"]:
            del nodes[parents[i]]["children"]
        parents[i] = root
        nodes[root]["children"].append(i)
        local = bind[root].inverted() @ bind[i]
        q = local.to_quaternion()
        nodes[i].update(translation=list(local.translation), rotation=[q.x, q.y, q.z, q.w], scale=[1, 1, 1])
    joints = {}
    for i in joint_ids:
        name = nodes[i]["name"]
        parent = nodes[parents[i]]["name"] if i in parents else ""
        joints[name] = (parent, (flip @ bind[i]).translation)
    assert all(not p or p in list(joints)[:i] for i, (p, _) in enumerate(joints.values()))
    clips = [("walk", 30), ("run", 10)] if creature == "nipper" else [("crawl", 54), ("slither", 16)]
    if creature == "old-hunger":
        clips = [("stand", 96), ("walk", 72), ("sweep", 54), ("charge", 24)]
    data["animations"] = []
    for name, n in clips:
        action = run if creature == "nipper" else slither
        if creature == "old-hunger":
            import hunger_rig

            tree = hunger_rig.skeleton()
            poses = [hunger_rig.pose(name, i / n, tree) for i in range(n + 1)]
        else:
            poses = [action(i / n, joints, name in ("run", "slither")) for i in range(n + 1)]
        absolute = [{i: flip @ pose[nodes[i]["name"]] @ flip @ bind[i] for i in joint_ids} for pose in poses]
        samplers, channels = [], []
        times = model.channel(np.arange(n + 1) / 30, "SCALAR")
        for i in joint_ids:
            turns, offsets = [], []
            for frame in absolute:
                m = frame[parents[i]].inverted() @ frame[i] if i in parents else frame[i]
                q = m.to_quaternion()
                vec = np.array([q.x, q.y, q.z, q.w])
                if turns and vec @ turns[-1] < 0:
                    vec = -vec
                turns.append(vec)
                offsets.append(list(m.translation))
            for prop, values, kind in [("rotation", turns, "VEC4"), ("translation", offsets, "VEC3")]:
                channels.append(dict(sampler=len(samplers), target=dict(node=i, path=prop)))
                samplers.append(dict(input=times, output=model.channel(values, kind)))
        data["animations"].append(dict(name=name, samplers=samplers, channels=channels))
    model.save(file)


if __name__ == "__main__":
    name = sys.argv[-1]
    add(Path("target/glut") / (name + ".glb"), name)
