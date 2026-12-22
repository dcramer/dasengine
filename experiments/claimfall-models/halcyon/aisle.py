"""True-size passage checks on level zero in a packed gate pose. Run in Blender."""

import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))
from mathutils.bvhtree import BVHTree
from mathutils import Vector
import numpy as np
from route import nave, side, follow
import contact

bones, takes, p, owner = contact.unpack_model()
frames, _, turns, shifts = takes["open-gate" if "wide" in sys.argv else "gate"]
j = frames // 2
at = []
rot = []
for i, (_, parent, rest) in enumerate(bones):
    q = turns[i]
    turn = np.array(contact.Quaternion(q[min(j, len(q) - 1)]).normalized().to_matrix())
    data = shifts.get(i, [np.zeros(3)])
    pos = rest + data[min(len(data) - 1, j)]
    if parent >= 0:
        pos = at[parent] + rot[parent] @ (pos - bones[parent][2])
        turn = rot[parent] @ turn
    at.append(pos)
    rot.append(turn)
    ids = owner == i
    p[ids] = (p[ids] - rest) @ turn.T + pos
if sys.argv[-1] == "threshold":
    # Both states hold their pitch throughout the wheel rotation. Test
    # the envelope of each full revolution against the spread of the horns.
    joints = {name: i for i, (name, _, _) in enumerate(bones)}
    triangles = contact.order[np.isin(owner[contact.order[:, 0]], [joints["mantle.l"], joints["mantle.r"]])]
    for key in ("wheel", "glory"):
        if key == "glory" and "wide" not in sys.argv:
            continue
        i = joints[key]
        # Enclose the packed vertices and every point of every triangle in a
        # solid cylinder about the spin axis. A radial separating plane for
        # each horn triangle gives a lower bound even between sampled poses.
        axes = [0, 1, 2] if key == "wheel" else [0, 2, 1]
        basis = rot[i][:, axes]
        volume = (p[owner == i] - at[i]) @ basis
        radius = np.linalg.norm(volume[:, :2], axis=1).max()
        half = abs(volume[:, 2]).max()
        faces = (p[triangles] - at[i]) @ basis
        z = faces[:, :, 2]
        xy = faces[:, :, :2]
        direction = xy.mean(axis=1)
        direction /= np.maximum(np.linalg.norm(direction, axis=1, keepdims=True), 1e-9)
        radial = (xy * direction[:, None]).sum(axis=2).min(axis=1) - radius
        axial = np.maximum(z.min(axis=1), -z.max(axis=1)) - half
        margin = np.maximum(radial, axial).min()
        print(key, "swept clearance bound", round(margin, 4), "m")
        assert margin > 0, "Horn meets the swept cylinder. Open the return or widen its socket."
tree = BVHTree.FromPolygons(p.tolist(), contact.order.tolist(), all_triangles=True)
sight = [(-6.9, 2.72, 3.9), (0, 2.72, -5.9)]
target = Vector((1.86, 3.12, 4.91))
if sys.argv[-1].startswith("sanctum"):
    from route import court as nave, west as side

    sight = [(-10.5, 1.79, -3.4), (0, 1.79, -11.5)]
    target = Vector((0, 3.18, 5.93))
for path in (nave, side):
    worst = 10.0
    worst_floor = 0.0
    for step in range(241):
        x, y, z = follow(path, step / 240)
        # A 2.3 m fighter at 0.4 m radius.
        foot = tree.ray_cast((x, y + 0.3, z), (0, -1, 0), 1)[0]
        if foot is None:
            assert x < -9.64 if sys.argv[-1].startswith("sanctum") else (z < -7.94 or x < -9.94), (x, y, z)
            if not sys.argv[-1].startswith("sanctum"):
                continue
        else:
            worst_floor = max(worst_floor, abs(foot.y - y))
        for height in np.linspace(0.56, 1.90, 12):
            pt = (x, y + height, z)
            loc, n, index, d = tree.find_nearest(pt)
            if d < worst:
                worst, where = d, (pt, tuple(loc))
    assert worst >= 0.4 and worst_floor < 0.17, (worst, worst_floor, where)
    print(
        "Smallest radial clearance", round(worst, 4), "m at", where, "largest ground change", round(worst_floor, 4)
    )
for xyz in sight:
    v = Vector(xyz)
    impact = tree.ray_cast(v, (target - v).normalized())[0]
    assert impact is not None and (impact - target).length > 1.4
    print("Shot from", xyz, "intercepted at", impact)
