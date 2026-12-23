"""Check deforming surfaces against the floor after quantisation, at 60 Hz."""

from pathlib import Path
import sys
from struct import unpack_from

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import contact
from contact import np, Quaternion

contact.model = "duelist-3"
bones, takes, points, owner = contact.unpack_model()
# Packed positions precede sixteen delta-encoded byte planes.
for kind, payload in contact.parts():
    buf = payload.getbuffer()
    if kind == 2 and unpack_from("<II", buf) == (0, 0):
        count = unpack_from("<I", buf, 8)[0]
        data = np.frombuffer(buf, "u1", 16 * count, 36 + 18 * count).reshape(16, count)
        attrs = np.cumsum(data, axis=1, dtype="u1")
        break
assert np.array_equal(attrs[8], owner)
assert np.all(attrs[12:].sum(0) == 255)
pieces = []
for i, (name, _, centre) in enumerate(bones):
    if name.startswith(("inner", "outer")):
        continue
    ids = np.flatnonzero(owner == i)
    if len(ids):
        mix = attrs[12, ids] != 255
        pieces.append((i, name, points[ids[~mix]] - centre, ids[mix]))
active = np.concatenate([ids for _, _, _, ids in pieces])
blend = []
for j in range(4):
    weights = attrs[12 + j, active] / 255.0
    for i, (_, _, centre) in enumerate(bones):
        rows = np.flatnonzero((weights > 0) & (attrs[8 + j, active] == i))
        if len(rows):
            blend.append((i, rows, points[active[rows]] - centre, weights[rows]))
for clip, (frames, pace, turns, shifts) in takes.items():
    worst = {}
    for tick in range(frames * 2 - 1):
        at, rot = [], []
        for i, (name, parent, rest) in enumerate(bones):

            def get(a):
                if len(a) == 1:
                    return a[0]
                return 0.5 * (a[tick // 2] + a[(tick + 1) // 2])

            turn = np.array(Quaternion(get(turns[i])).normalized().to_matrix())
            pos = rest + get(shifts.get(i, [np.zeros(3)]))
            if parent >= 0:
                pos = at[parent] + rot[parent] @ (pos - bones[parent][2])
                turn = rot[parent] @ turn
            at.append(pos)
            rot.append(turn)
        height = np.zeros(len(active))
        for i, rows, relative, w in blend:
            height[rows] += w * (relative @ rot[i][1] + at[i][1])
        k = 0
        for i, name, fixed, mixed in pieces:
            lo = min(
                np.min(fixed @ rot[i][1], initial=10) + at[i][1], np.min(height[k : k + len(mixed)], initial=10)
            )
            k += len(mixed)
            worst[name] = min(worst.get(name, (10000, 0)), (round(float(lo * 1000), 3), tick / 2))
    print(clip, sorted(worst.items(), key=lambda item: item[1])[:8])
    assert all(low >= -0.2 for low, _ in worst.values()), "Lift the sunken parts at the indicated frames."
