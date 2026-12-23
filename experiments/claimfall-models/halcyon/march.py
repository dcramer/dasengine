"""World-space two-link solve and 30 Hz actions for the Halcyon."""

from math import pi, sin, cos, radians
import bpy
from mathutils import Matrix, Vector
from form import art


def translated(x=0, y=0, z=0):
    return Matrix.Translation((x, y, z))


def pivot(p, a, axis):
    return Matrix.Translation(p) @ Matrix.Rotation(radians(a), 4, axis) @ Matrix.Translation(-p)


def solve(h, k, a, hh, aa, pole=None):
    # Intersect spheres about the hip and ankle, then pull the knee
    # towards the high side of the original leg plane.
    upper = (k - h).length
    lower = (a - k).length
    d = (aa - hh).length
    assert abs(upper - lower) < d < upper + lower, "Shorten the stride to keep the links in reach."
    axis = (aa - hh).normalized()
    u = (d * d + upper**2 - lower**2) / (2 * d)
    pole = k - h if pole is None else pole
    kk = hh + axis * u + (pole - axis * pole.dot(axis)).normalized() * (upper**2 - u**2) ** 0.5

    def link(p, q, new, other):
        turn = (q - p).rotation_difference(other - new)
        return Matrix.Translation(new) @ turn.to_matrix().to_4x4() @ Matrix.Translation(-p)

    return link(h, k, hh, kk), link(k, a, kk, aa)


def pose(clip, frame, duration, rest):
    running = clip == "run"
    walking = clip in ("walk", "run")
    t = frame / duration
    a = 2 * pi * t
    stride = 6.5 * duration / 30 if running else 1.36 if walking else 0
    root = translated(z=-stride * t)
    recoil = max(0, 1 - abs(frame - 6) / (2 if frame < 6 else 14)) ** 2 if clip == "shot" else 0
    sway = 0.073 * sin(a) if walking else 0
    bob = 0.032 * cos(a * 4) if walking else 0.011 * sin(a)
    if running:
        bob = -0.054 - 0.061 * cos(2 * a - 1.72)
        sway = 0.033 * sin(a)
    body = root @ translated(sway, bob - 0.059 * recoil, 0.088 * recoil)
    yaw = 2.4 * sin(a) if walking else 4.2 * sin(a) if clip == "stand" else -2 * recoil
    top = body @ pivot(rest["turret"], yaw, "Y") @ pivot(rest["turret"], 4 * recoil, "X")
    transforms = {"base": root, "hull": body, "turret": top}
    for side in (".r", ".l"):
        gun = "gun" + side
        kick = recoil if side == ".r" else 0
        transforms[gun] = top @ pivot(rest[gun], 1.6 * sin(a) + 3 * kick, "X")
        transforms["slide" + side] = transforms[gun] @ translated(z=0.218 * kick)
    transforms["flash"] = transforms["slide.r"] @ translated(
        z=-0.784 * max(0, 1 - abs(frame - 6) / 2) if clip == "shot" else 0
    )
    for i, tag in enumerate((".fore.r", ".aft.l", ".fore.l", ".aft.r")):
        h, k, ank = [rest[key + tag] for key in ("thigh", "shin", "sole")]
        # Each pad carries weight for three quarters of a cycle.
        phase = (t + 0.25 * i) % 1
        u = max(0, (phase - 0.75) * 4)
        s = u**3 * (10 + u * (-15 + 6 * u))
        travel = stride * (phase - 0.375 - s)
        foot = root @ translated(y=0.286 * sin(pi * u) ** 2 if walking else 0, z=travel)
        if running:
            from pace import swing

            z, lift, u = swing((t + (i // 2) * 0.5) % 1, 6 / duration, stride)
            foot = root @ translated(y=0.402 * lift, z=z)
        transforms["thigh" + tag], transforms["shin" + tag] = solve(h, k, ank, body @ h, foot @ ank)
        transforms["sole" + tag] = foot
    return transforms


def gesture(clip, skeleton, rest):
    # Preserve the original inspection poses after separating foot controls.
    from pose import step, stride

    moves = {}
    for item in (step if clip == "step" else stride).strip(";").split(";"):
        name, angles = item.split(":")
        moves[name] = [float(a) for a in angles.split(",")]
    result = {None: Matrix.Identity(4)}
    for name, parent, _ in skeleton:
        m = result[parent]
        for axis, angle in zip("XYZ", moves.get(name, ())):
            m = pivot(m @ rest[name], angle, axis) @ m
        result[name] = m
    return result


def actions(rig, model, skeleton, program=None):
    from pace import charge, scuttle
    from flight import soar
    from ritual import ritual

    hall = (ritual, [(name, 60) for name in ("idle", "passage", "gate", "open", "open-gate")])
    from services import services

    motion, clips = (
        program
        or {
            **services,
            "threshold-solid": hall,
            "threshold": hall,
            "kite": (soar, [("hover", 60), ("flight", 30), ("lift", 60)]),
            "bulwark": (pose, [("stand", 60), ("walk", 60), ("shot", 30), ("run", 18)]),
            "duelist": (charge, [("walk", 30), ("run", 14)]),
            "strider": (scuttle, [("walk", 36), ("run", 14)]),
        }[model]
    )

    scene = bpy.context.scene
    scene.render.fps = 30
    scene.frame_start, scene.frame_end = 1, 61
    basis = art.ACROSS
    rest = {key: Vector(p) for key, _, p in skeleton}
    if model in ("duelist", "strider"):
        clips.append(("step" if model == "strider" else "lunge", 3))
    for clip, frames in clips:
        prev = {}
        for frame in range(frames + 1):
            matrices = (
                gesture(clip, skeleton, rest)
                if not program and clip in ("step", "lunge")
                else motion(clip, frame, frames, rest)
            )
            for key, parent, _ in art.BONES:
                if key not in matrices:
                    matrices[key] = matrices[parent]
                move = matrices[key]
                if parent:
                    move = matrices[parent].inverted() @ move
                b = rig.pose.bones[key]
                at = b.bone.matrix_local
                delta = at.inverted() @ basis @ move @ basis.inverted() @ at
                q = delta.to_quaternion()
                if key in prev and q.dot(prev[key]) < 0:
                    q.negate()
                prev[key] = q
                b.rotation_mode = "QUATERNION"
                b.location = delta.translation
                b.rotation_quaternion = q
                b.keyframe_insert("location", frame=frame + 1)
                b.keyframe_insert("rotation_quaternion", frame=frame + 1)
        data = rig.animation_data
        action = data.action
        action.name = clip
        data.action = None
        track = data.nla_tracks.new()
        track.name = clip
        strip = track.strips.new(clip, 1, action)
        strip.action_slot = action.slots[0]
        track.mute = True
    for b in rig.pose.bones:
        b.matrix_basis = Matrix.Identity(4)
    scene.frame_set(1)
