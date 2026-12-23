"""Kinematics in the accepted Nipper's bind frame. Keep its two travelling takes."""

import numpy as np
from graft import V, at, bones, mix, move, rot, tau, unit
from numpy import cos, sin
from scipy.spatial.transform import Rotation

flip = np.diag([-1.0, 1.0, -1.0, 1.0])


def frame(name, i, n):
    f = i / n
    w = f * tau
    idle = name == "idle"
    scratch = mix(f, 16 / 108, 0.34) * mix(f, 92 / 108, 0.673) if idle else 0
    rub = sin(11 * w) * scratch
    fall = mix(f, 0.115, 0.78) if name == "fall" else 0
    curl = mix(f, 0.11, 0.45) * mix(f, 0.824, 0.49) if name == "fall" else 0
    hit = name == "attack"
    brace = mix(f, 0, 0.19) * mix(f, 1, 0.64) if hit else 0
    drop = -0.015 * brace - 0.187 * fall - 0.008 * fall * cos(w * 2) - 0.014 * scratch
    m = {k: np.eye(4) for k in bones}
    m["pelvis"] = at(
        "pelvis",
        rot(0.016 * sin(w) + 0.058 * scratch, 0, -0.146 * scratch - 0.69 * fall),
        V([-0.051 * scratch - 0.045 * fall, drop, -0.049 * brace]),
    )
    m["thorax"] = at(
        "thorax",
        rot(
            -0.146 * brace - 0.118 * fall,
            0.025 * sin(w) - 0.309 * scratch,
            -0.35 * fall,
        ),
        parent=m["pelvis"],
    )
    m["neck"] = at(
        "neck",
        rot(
            0.038 * brace + 0.145 * scratch + 0.093 * fall,
            -0.217 * scratch,
            0.19 * scratch,
        ),
        parent=m["thorax"],
    )
    m["head"] = at(
        "head",
        rot(
            0.049 * cos(w * 2) + 0.067 * scratch + 0.086 * rub,
            0.076 * sin(w) - 0.425 * scratch,
            -0.18 * scratch + 0.056 * rub,
        ),
        parent=m["neck"],
    )
    for j in range(5):
        k = "tail" + str(j)
        m[k] = at(
            k,
            rot(
                -0.08 * sin(2 * w - 0.47 * j) - 0.156 * fall,
                0.118 * cos(w - j * 0.72) + 0.103 * curl,
            ),
            parent=m["pelvis" if j == 0 else "tail" + str(j - 1)],
        )
    for s, end in [(-1, ".l"), (1, ".r")]:
        m["jaw" + end] = at(
            "jaw.l",
            rot(-0.041 - 0.033 * sin(3 * w) - 0.206 * brace - 0.086 * fall),
            parent=m["head"],
        )
        lift = "lift" + end
        hook = "hook" + end
        tip = "knife" + end
        beat = 0.447 if s < 0 else 0.736
        draw = mix(f, 0, beat - 0.236) * mix(f, beat, beat - 0.211) if hit else 0
        bite = (
            mix(f, beat - 0.23, beat) * mix(f, 0.864 if s < 0 else 1, beat + 0.015)
            if hit
            else 0
        )
        m[lift] = at(
            lift,
            rot(
                0.044 * cos(w + s) - 0.357 * bite + 0.155 * draw + 0.74 * fall,
                0,
                s * (0.15 * scratch + 0.312 * fall),
            ),
            parent=m["thorax"],
        )
        m[hook] = at(
            hook,
            rot(
                0.051 * cos(2 * w + s)
                + 0.325 * draw
                - (0.165 if s < 0 else 0.636) * bite
                + 0.21 * fall,
                s * 0.12 * bite,
                -0.163 * bite if s > 0 else 0,
            ),
            parent=m[lift],
        )
        m[tip] = at(tip, rot(0.105 * draw + 0.112 * bite), parent=m[hook])
        # Toe controls are children of the stage. Move the knee around the
        # planted point, then let one hind leg swing up to the collar.
        for front, chain in [
            (True, ["upper", "fore", "wrist", "palm"]),
            (False, ["femur", "tibia", "heel", "pastern", "pad"]),
        ]:
            a, b, c, *rest = [part + end for part in chain]
            hip = move(bones[a], m["thorax" if front else "pelvis"])
            ankle = bones[c].copy()
            reach = scratch if not front and s == 1 else 0
            goal = move(V([0.181, 0.382, -0.418]), m["neck"])
            # The bent hock puts the tip of the longest toe against the band.
            endrot = rot(0.647 * reach, 0.381 * reach, -0.15 * reach)
            claw = V([0.255, 0.041, 0.127])
            towards = goal - endrot @ (claw - bones[c]) + V([0.053, 0.049 * rub, 0])
            ankle += (towards - ankle) * reach
            ankle[0] += 0.177 * sin(np.pi * reach)
            ankle[1] += 0.207 * sin(np.pi * reach)
            if fall:
                ankle[0] += s * 0.178 * fall
                ankle[2] += (-0.125 if front else 0.121) * fall
                ankle[1] += fall * (0.052 if front else -0.029)
                endrot = rot(0.28 * fall, 0, s * 0.393 * fall)
            ab, bc = bones[b] - bones[a], bones[c] - bones[b]
            line = ankle - hip
            norm = np.linalg.norm(line)
            direction = unit(line)
            height = (ab @ ab - bc @ bc + norm**2) / (2 * norm)
            pole = V([s * (0.33 + reach * 0.72), 0.29 * reach, 1.0 if front else -1.0])
            knee = (
                hip
                + height * direction
                + unit(pole - direction * (pole @ direction))
                * np.sqrt(max(0.0001, ab @ ab - height**2))
            )
            for key, base, source, target in [
                (a, hip, ab, knee - hip),
                (b, knee, bc, ankle - knee),
            ]:
                q = Rotation.align_vectors(target, source)[0]
                m[key] = at(key, q.as_matrix(), base - bones[key])
            m[c] = at(c, endrot, ankle - bones[c])
            for k in rest:
                m[k] = m[c]
    return m


def rig(model):
    data = model.data
    nodes = data["nodes"]
    skin = data["skins"][0]
    ids = skin["joints"]
    inv = model.array(skin["inverseBindMatrices"]).reshape(-1, 4, 4).copy()
    bind = {i: np.linalg.inv(q.T) for i, q in zip(ids, inv)}
    parents = {c: i for i in ids for c in nodes[i].get("children", [])}
    for i in ids:
        bones[nodes[i]["name"]] = (flip @ bind[i])[:3, 3]
    for name, n in [("idle", 108), ("attack", 14), ("fall", 42)]:
        poses = [frame(name, i, n) for i in range(n + 1)]
        absolute = {
            i: flip @ V([p[nodes[i]["name"]] for p in poses]) @ flip @ bind[i]
            for i in ids
        }
        samplers, channels = [], []
        times = model.channel(np.arange(n + 1) / 30, "SCALAR")
        for i in ids:
            m = absolute[i]
            if i in parents:
                m = np.linalg.inv(absolute[parents[i]]) @ m
            q = Rotation.from_matrix(m[:, :3, :3]).as_quat()
            for j in range(1, len(q)):
                if q[j] @ q[j - 1] < 0:
                    q[j] *= -1
            for prop, val, kind in [
                ("rotation", q, "VEC4"),
                ("translation", m[:, :3, 3], "VEC3"),
            ]:
                channels.append(
                    {"sampler": len(samplers), "target": {"node": i, "path": prop}}
                )
                samplers.append({"input": times, "output": model.channel(val, kind)})
        data["animations"].append(
            {"name": name, "samplers": samplers, "channels": channels}
        )
    data["animations"].insert(0, data["animations"].pop(2))
