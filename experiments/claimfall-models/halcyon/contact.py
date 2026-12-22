"""Measure planted points after the importer quantises turns and removes root motion.
Run with Blender's Python. Only reads DAS1 bones, movements and level zero positions.
"""

import gzip
from io import BytesIO
from pathlib import Path
from struct import unpack
import numpy as np
from mathutils import Quaternion


def parts():
    with gzip.open(Path("target/halcyon/bulwark.pack"), "rb") as f:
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
            assert (attrs[12] == 255).all(), "Expected rigid hardware on one joint per vertex"
            owner = attrs[8]
    return bones, takes, points, owner


def evaluate(name, take, bones, points, owner):
    frames, pace, turns, shifts = take
    feet = {i: points[owner == i] for i, (key, _, _) in enumerate(bones) if key.startswith("sole.")}
    assert len(feet) == 4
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
                contact = p[p[:, 1] < p[:, 1].min() + 0.004]
                world = (contact - rest) @ turn.T + pos - [0, 0, pace * frame / 30]
                samples[i].append(world)
    for i, path in samples.items():
        p = np.stack(path)
        height = p[:, :, 1].min(1)
        # Grounded intervals are contiguous spans below 0.5 mm.
        down = np.flatnonzero(height < 0.0005)
        groups = np.split(down, np.flatnonzero(np.diff(down) > 1) + 1)
        drift = max(np.linalg.norm(p[g] - p[g[0]], axis=2).max() for g in groups if len(g))
        print(
            name,
            bones[i][0],
            "pace",
            round(pace, 3),
            "ground samples",
            len(down),
            "/",
            len(path),
            "low, lift, drift mm",
            np.round(1000 * np.array([height.min(), height.max(), drift]), 3),
        )
        assert height.min() > -0.001 and drift < 0.003 and len(down) > 0.58 * len(path)
        if name == "walk":
            assert height.max() > 0.15 and pace > 0.4
        else:
            assert height.max() < 0.001


bones, takes, points, owner = unpack_model()
assert set(takes) == {"walk", "stand", "shot"}, "Export all three NLA tracks."
for name, take in takes.items():
    evaluate(name, take, bones, points, owner)
