"""Four-beat walk. Work in metres, Y up. The skull faces -Z."""

from math import cos, sin, pi
import numpy as np
import bpy
from mathutils import Matrix, Vector
from carve import art, ramp

legs = {}
for side, hand in ((1, "r"), (-1, "l")):
    for front, row in ((True, "fore"), (False, "hind")):
        x = side * (1.73 if front else 1.53)
        z = -1.84 if front else 2.04
        legs[row + "." + hand] = np.array(
            [
                (x * 0.87, 4.04 if front else 3.62, z + (0.33 if front else -0.27)),
                (x * 1.19, 2.28 if front else 2.09, z + (0.88 if front else -0.92)),
                (x * 1.14, 0.59, z),
            ]
        )

stride = 2.78
duration = 2.4
offset = {"fore.r": 0, "hind.l": 0.25, "fore.l": 0.5, "hind.r": 0.75}
sides = ((-1, ".l"), (1, ".r"))


def skeleton():
    chain = [
        ("base", "", (0, 0, 0)),
        ("trunk", "base", (0, 3.68, 0)),
        ("shoulders", "trunk", (0, 4.02, -1.1)),
        ("neck", "shoulders", (0, 3.82, -2.19)),
        ("head", "neck", (0, 3.53, -3.17)),
        ("jaw", "head", (0, 3.03, -3.67)),
        ("rump", "trunk", (0, 3.56, 1.56)),
    ]
    for name, joints in legs.items():
        parent = "shoulders" if name.startswith("fore") else "rump"
        for part, pivot in zip(("thigh.", "shin.", "foot."), joints):
            chain.append((part + name, parent, pivot))
            parent = part + name
    for side, k in sides:
        chain.extend(
            [
                ("saddle" + k, "shoulders", (1.42 * side, 4.14, -1.67)),
                ("great" + k, "saddle" + k, (2.67 * side, 2.77, -2.43)),
                ("small" + k, "saddle" + k, (2.24 * side, 3.73, -2.48)),
                ("gill" + k, "shoulders", (1.61 * side, 4.9, -0.36)),
                ("tine" + k, "jaw", (0.6 * side, 2.76, -3.88)),
            ]
        )
    return [(a, b, list(map(float, p))) for a, b, p in chain]


def deform(bone, x, y, z):
    if bone == "barrel":
        haunch = ramp(z, 0.48, 1.87)
        chest = ramp(z, -0.24, -1.44)
        neck = ramp(z, -1.91, -2.84)
        return {"rump": haunch, "trunk": 1 - haunch - chest, "shoulders": chest - neck, "neck": neck}
    if bone.startswith("limb."):
        name = bone[5:]
        knee = legs[name][1, 1]
        thigh = ramp(y, knee - 0.94, knee + 1.03)
        pad = ramp(y, 1.31, 0.17)
        return {"thigh." + name: thigh, "shin." + name: 1 - pad - thigh, "foot." + name: pad}
    if bone == "skull":
        head = ramp(z, -2.71, -3.63)
        return {"head": head, "neck": 1 - head}


T = Matrix.Translation


def tilt(x=0, y=0, z=0):
    return Matrix.Rotation(y, 4, "Y") @ Matrix.Rotation(x, 4, "X") @ Matrix.Rotation(z, 4, "Z")


def planted(phase):
    # The entire sole holds for 2/3 cycle. Match horizontal velocity at both ends.
    if phase < 2 / 3:
        return Vector((0, 0, stride * (phase - 1 / 3)))
    u = 3 * phase - 2
    swing = u * u * (3 - 2 * u)
    return Vector((0, 0.415 * sin(pi * u) ** 2, stride * (phase - 1 / 3 - swing)))


def solve(joints, hip, ankle, pole=None):
    # Two links with fixed lengths. Project the preferred bend into the
    # perpendicular plane, so the front and rear knees fold opposite ways.
    a, b, c = map(Vector, joints)
    line = ankle - hip
    d = line.length
    direction = line.normalized()
    h = ((b - a).length_squared - (c - b).length_squared + d * d) / (2 * d)
    radius2 = (b - a).length_squared - h * h
    if radius2 <= 0:
        raise ValueError("Foot beyond reach. Shorten the step or lower the pelvis.")
    if pole is None:
        pole = b - a
    knee = hip + direction * h + (pole - direction * pole.dot(direction)).normalized() * radius2**0.5
    return (
        T(hip) @ (b - a).rotation_difference(knee - hip).to_matrix().to_4x4() @ T(-a),
        T(knee) @ (c - b).rotation_difference(ankle - knee).to_matrix().to_4x4() @ T(-b),
        T(ankle - c),
    )


def pose(action, f, tree):
    # World-space skin matrices measured from the bind pose.
    charge = action == "charge"
    walking = action == "walk"
    beat = f * 2 * pi
    breath = sin(beat)
    moving = 1 if walking else 0
    wind = cut = 0
    if action == "sweep":

        def ease(a, b):
            u = min(1, max(0, (f - a) / (b - a)))
            return u * u * (3 - 2 * u)

        wind = ease(0, 0.32) - ease(0.32, 0.61)
        cut = ease(0.32, 0.64) - ease(0.66, 1)
    root = Vector((0, 0, -stride * f if walking else 0))
    if charge:
        root.z = -6.8 * f
    slide = Vector(
        (
            0.106 * sin(beat + 0.46) * moving,
            0.028 * breath - moving * (0.054 + 0.053 * cos(beat * 4)) - 0.19 * cut,
            0.14 * wind - 0.24 * cut + 0.036 * moving * sin(2 * beat),
        )
    )
    turns = {
        "trunk": tilt(
            0.017 * breath + 0.044 * wind - 0.05 * cut,
            0.031 * breath * moving + 0.11 * (wind - cut),
            -0.026 * moving * cos(beat),
        ),
        "shoulders": tilt(-0.012 * sin(beat * 2), 0.035 * moving * cos(beat) + 0.135 * (wind - cut)),
        "neck": tilt(0.03 * cos(beat * 2) - 0.12 * cut, 0.14 * (wind - cut)),
        "head": tilt(0.019 * breath + 0.09 * cut, 0.02 * breath),
        "jaw": tilt(-0.056 * (1 + sin(beat - 0.9)) - 0.29 * cut),
        "rump": tilt(0, -0.038 * moving * cos(beat)),
    }
    for side, k in sides:
        turns["gill" + k] = tilt(0, 0, side * (0.05 * (1 + breath) + 0.19 * wind))
        turns["saddle" + k] = tilt(0.026 * sin(beat + side) - 0.033 * wind, side * (-0.14 * wind + 0.059 * cut))
        turns["great" + k] = tilt(0.045 * cos(2 * beat + side) + 0.13 * cut, side * (-0.21 * wind + 0.10 * cut))
        turns["small" + k] = tilt(
            0.037 * sin(2 * beat + side) + 0.19 * wind - 0.16 * cut, side * (-0.16 * wind + 0.095 * cut)
        )
        turns["tine" + k] = tilt(0, -side * (0.042 * breath + 0.14 * cut))
    if charge:
        slide = Vector((0.115 * sin(beat), -0.148 - 0.081 * cos(beat * 2 - 1.41), 0.059 * sin(beat * 2)))
        turns.update(
            trunk=tilt(0.055 * sin(beat), 0.042 * cos(beat), -0.069 * sin(beat - 0.55)),
            shoulders=tilt(0.024 * sin(beat + 0.4), -0.03 * cos(beat)),
            neck=tilt(-0.045 + 0.041 * cos(beat)),
            rump=tilt(-0.03 * sin(beat), -0.052 * cos(beat)),
        )
        for side, k in sides:
            lag = sin(beat - 1.19 + 0.21 * side)
            turns["saddle" + k] = tilt(0.064 - 0.046 * lag, -0.058 * side)
            turns["great" + k] = tilt(0.052 + 0.044 * sin(beat - 1.85), side * 0.065 * lag)
            turns["small" + k] = tilt(0.082 * lag, side * 0.084 * sin(beat - 1.6))
    world = {"base": T(root)}
    for name, parent, at in tree[1:]:
        if name.startswith("thigh."):
            key = name[6:]
            joints = legs[key]
            hip = world[parent] @ Vector(joints[0])
            ankle = Vector(joints[2]) + root
            if walking:
                ankle += planted((f + offset[key]) % 1)
            if charge:
                # Seven frames planted, diagonal pairs slightly staggered.
                phase = (f * 24 + {"fore.r": 0, "fore.l": 12, "hind.l": 1, "hind.r": 13}[key]) % 24
                swing = max(0, (phase - 7) / 17)
                ankle.z += 6.8 * ((phase - 3.5) / 24 - swing * swing * (3 - 2 * swing))
                ankle.y += 0.69 * sin(pi * swing) ** 2
            world[name], world["shin." + key], world["foot." + key] = solve(joints, hip, ankle)
        elif name not in world:
            c = Vector(at)
            world[name] = world[parent] @ T(slide if name == "trunk" else Vector()) @ T(c) @ turns[name] @ T(-c)
    return world


def animate(rig, tree=None, clips=None, sample=pose):
    scene = bpy.context.scene
    scene.render.fps = 30
    tree = tree or skeleton()
    bind = {b.name: b.matrix_local.copy() for b in rig.data.bones}
    for action, n in clips or [("stand", 96), ("walk", 72), ("sweep", 54), ("charge", 24)]:
        for i in range(n + 1):
            world = sample(action, i / n, tree)
            for name, parent, _ in tree:
                turn = world[name]
                if parent:
                    turn = world[parent].inverted() @ turn
                m = bind[name].inverted() @ art.ACROSS @ turn @ art.ACROSS @ bind[name]
                bone = rig.pose.bones[name]
                q = m.to_quaternion()
                if q.dot(bone.rotation_quaternion) < 0:
                    q.negate()
                bone.rotation_quaternion = q
                bone.location = m.translation
                bone.keyframe_insert("location", frame=i + 1)
                bone.keyframe_insert("rotation_quaternion", frame=i + 1)
        data = rig.animation_data
        clip = data.action
        clip.name = action
        data.action = None
        row = data.nla_tracks.new()
        row.name = action
        strip = row.strips.new(action, 1, clip)
        strip.action_slot = clip.slots[0]
        row.mute = True
    scene.frame_set(1)
