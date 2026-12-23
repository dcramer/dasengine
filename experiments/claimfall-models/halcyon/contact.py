"""Measure planted points after the importer quantises turns and removes root motion.
Run with Blender's Python. Only reads DAS1 bones, movements and level zero positions.
"""

import gzip, sys

model = sys.argv[-1] if "--" in sys.argv else "bulwark"
from io import BytesIO
from pathlib import Path
from struct import unpack
import numpy as np
from mathutils import Quaternion


def parts():
    with gzip.open(Path(f"target/halcyon/{model}.pack"), "rb") as f:
        assert f.read(4) == b"DAS1"
        while True:
            kind, length = unpack("<BI", f.read(5))
            if kind == 9:
                return
            payload = BytesIO(f.read(length))
            if kind in (2, 3, 4):
                yield kind, payload


def unpack_model():
    takes = {}
    for kind, f in parts():

        def number():
            return unpack("<I", f.read(4))[0]

        def text():
            return f.read(number()).decode()

        def floats(count):
            return np.frombuffer(f.read(count * 4), "<f").astype(float)

        assert number() == 0
        if kind == 3:
            bones = [(text(), number() - 1, floats(3)) for _ in range(number())]
        elif kind == 4:
            name, frames, pace = text(), number(), floats(1)[0]
            turns = []
            for _ in range(number()):
                n = number()
                data = np.frombuffer(f.read(8 * n), "u1").reshape(4, 2, n).astype(int)
                q = np.cumsum(data[:, 0] + 256 * data[:, 1], axis=1).astype("int16").T
                turns.append(q[:, [3, 0, 1, 2]].astype(float) / 32767)
            shifts = {}
            for _ in range(number()):
                index = number()
                shifts[index] = floats(3 * number()).reshape(-1, 3)
            takes[name] = (frames, pace, turns, shifts)
        elif kind == 2 and number() == 0:
            count = number()
            lo, hi = floats(3), floats(3)
            rows = np.frombuffer(f.read(18 * count), "u1").reshape(9, 2, count).astype(int)
            v = rows[:3, 0] + 256 * rows[:3, 1]
            points = lo + (hi - lo) * np.cumsum((v >> 1) ^ -(v & 1), axis=1).astype("uint16").T / 65535
            attrs = np.cumsum(np.frombuffer(f.read(count * 16), "u1").reshape(16, count), axis=1).astype("uint8")

            owner = attrs[8]
            if model.startswith(("threshold", "sanctum")):
                global order
                assert (attrs[12] == 255).all()
                count = number()
                # LEB128 differences from the first as-yet unused vertex.
                raw = np.frombuffer(f.read(), "u1")
                end = raw < 128
                starts = np.r_[0, np.where(end)[0][:-1] + 1]
                offset = np.arange(len(raw)) - np.maximum.accumulate(
                    np.where(np.r_[True, end[:-1]], np.arange(len(raw)), 0)
                )
                diff = np.add.reduceat((raw & 127).astype(int) << (7 * offset), starts)
                assert len(diff) == count
                order = (np.cumsum(diff == 0) - (diff == 0) - diff).reshape(-1, 3)
                assert order.min() >= 0 and order.max() < len(points)
    return bones, takes, points, owner


def evaluate(name, take, bones, points, owner):
    frames, pace, turns, shifts = take
    prefix = {
        "duelist-2": ("slipper.",),
        "tubes": ("tin.",),
        "duelist-3": ("inner.", "outer."),
        "duelist": ("inner.", "outer."),
        "bulwark": ("sole.",),
        "strider": ("knee.",),
    }[model]
    feet = {i: points[owner == i] for i, (key, _, _) in enumerate(bones) if key.startswith(prefix)}
    assert len(feet) == (2 if model in ("duelist-2", "tubes") else 4)
    samples = {i: [] for i in feet}
    # Check halfway between stored frames too. Use the lowest real contact
    # vertices on each foot, expressed back in the travelling world.
    for sample in range(2 * frames - 1):
        frame = sample / 2

        def get(values):
            if len(values) == 1:
                return values[0]
            return 0.5 * (values[int(frame)] + values[int(frame + 0.5)])

        at = []
        rot = []
        for i, (_, parent, rest) in enumerate(bones):
            q = Quaternion(get(turns[i])).normalized()
            turn = np.array(q.to_matrix())
            pos = rest + get(shifts.get(i, [np.zeros(3)]))
            if parent >= 0:
                pos = at[parent] + rot[parent] @ (pos - bones[parent][2])
                turn = rot[parent] @ turn
            rot.append(turn)
            at.append(pos)
            if i in feet:
                p = feet[i]
                contact = p if model == "strider" else p[p[:, 1] < p[:, 1].min() + 0.004]
                world = (contact - rest) @ turn.T + pos - [0, 0, pace * frame / 30]
                samples[i].append(world)
    for i, path in samples.items():
        p = np.stack(path)
        height = p[:, :, 1].min(1)
        # The strider balances on a point. Report the motion at 4 mm
        # up the sloping blade separately from the floor contact.
        if model == "strider":
            vertices = feet[i]
            y = vertices[:, 1] - vertices[:, 1].min()
            envelope = p[:, y < 0.004]
            # Include every vertex that can meet the ground, even if
            # above the point at rest. Check the whole rotating blade.
            tip = p[:, :, 1].min(axis=0) <= 0.00025
            p = p[:, tip]
            assert tip.any()
        # Identify contact at stored frames, then include every interpolated
        # sample within those spans regardless of its distance off the floor.
        grounded = np.abs(height[::2]) < 0.0008
        mask = np.zeros(len(height), dtype=bool)
        mask[::2] = grounded
        mask[1::2] = grounded[:-1] & grounded[1:]
        down = np.flatnonzero(mask)
        groups = np.split(down, np.flatnonzero(np.diff(down) > 1) + 1)
        drift = max(np.linalg.norm(p[g] - p[g[0]], axis=2).max() for g in groups if len(g))
        if model == "strider":
            roll = max(np.linalg.norm(envelope[g] - envelope[g[0]], axis=2).max() for g in groups if len(g))
            print("4 mm envelope", round(1000 * roll, 3), "mm")
        exact = max(np.linalg.norm(p[g[::2]] - p[g[0]], axis=2).max() for g in groups if len(g))
        print(
            name,
            bones[i][0],
            "pace",
            round(pace, 3),
            "ground samples",
            len(down),
            "/",
            len(path),
            "low, lift, drift, keyed mm",
            np.round(1000 * np.array([height.min(), height.max(), drift, exact]), 3),
        )
        if name == "run":
            assert abs(pace - {"duelist-3": 6.5, "tubes": 6.5, "duelist-2": 6.5, "duelist": 6.5, "bulwark": 6.5, "strider": 8.5}[model]) < 0.001
        assert exact < 0.001 and len(down) >= 8 and drift < 0.001 and height.min() > -0.001
        if name in ("walk", "run"):
            assert height.max() > 0.15 and pace > 0.4
        else:
            assert height.max() < 0.001


def sweep_check(clip, take, bones, points, owner):
    # Bound the rotating wings against the whole centre in 25 mm slices
    # normal to the spindle. The envelope ignores azimuth deliberately.
    frames, _, rotations, shifts = take
    interior = [i for i, (key, _, _) in enumerate(bones) if key.startswith(("heart", "pilot", "helm", "engine"))]
    outside = [i for i, (key, _, _) in enumerate(bones) if key.startswith("wing.")]
    idx = [i for i, (key, _, _) in enumerate(bones) if key == "heart"][0]
    parts = {i: points[owner == i] - bones[i][2] for i in interior + outside}
    least = 100
    for frame in range(frames):
        at, rot = [], []
        inner = np.full(440, -100.0)
        outer = -inner
        for i, (_, parent, rest) in enumerate(bones):
            q = rotations[i]
            turn = np.array(Quaternion(q[min(frame, len(q) - 1)]).normalized().to_matrix())
            shift = shifts.get(i, [np.zeros(3)])
            pos = rest + shift[min(frame, len(shift) - 1)]
            if parent >= 0:
                pos = at[parent] + rot[parent] @ (pos - bones[parent][2])
                turn = rot[parent] @ turn
            rot.append(turn)
            at.append(pos)
            if i not in parts:
                continue
            v = parts[i] @ (rot[idx].T @ turn).T + rot[idx].T @ (pos - at[idx])
            bins = np.rint((v[:, 2] + 5) * 40).astype(int)
            radius = np.hypot(v[:, 0], v[:, 1])
            if i in interior:
                np.maximum.at(inner, bins, radius)
            else:
                np.minimum.at(outer, bins, radius)
        least = min(least, (outer - inner).min())
    print(clip, "minimum sampled radial margin at the hull (mm)", round(least * 1000, 1))
    assert least > 0, "Move the folding wings clear of the fuselage."


def main():
    bones, takes, points, owner = unpack_model()
    if model == "kite":
        assert set(takes) == {"hover", "flight", "lift"}
        assert abs(takes["flight"][1] - 48) < 0.001
        assert takes["lift"][1] == takes["hover"][1] == 0
        for clip, (frames, pace, rotations, shifts) in takes.items():
            print(clip, frames, "samples", pace, "m/s")
            sweep_check(clip, takes[clip], bones, points, owner)
            for rot in rotations:
                assert min(np.linalg.norm(rot[-1] - rot[0]), np.linalg.norm(rot[-1] + rot[0])) < 0.0003
            for delta in shifts.values():
                assert np.linalg.norm(delta[-1] - delta[0]) < 0.0003
        takes = {}
    else:
        assert {"walk", "run"} <= set(takes)
    if model == "bulwark":
        assert {"stand", "shot"} <= set(takes)
    if model == "strider":
        assert "straighten" in takes
    for name, take in takes.items():
        if name not in ("step", "lunge") and (model not in ("duelist-2", "tubes", "duelist-3") or name in ("walk", "run")):
            evaluate(name, take, bones, points, owner)


if __name__ == "__main__":
    main()
