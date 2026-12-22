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
    vertices, remap = np.unique(triangles, return_inverse=True)
    horns = BVHTree.FromPolygons(p[vertices].tolist(), remap.reshape(-1, 3).tolist(), all_triangles=True)
    for key, radius in [("wheel", 2.80), ("glory", 4.90)]:
        i = joints[key]
        if key == "glory" and "wide" not in sys.argv:
            continue
        basis = rot[i][:, [0, 1 if key == "wheel" else 2]]
        relative = p[owner == i] - at[i]
        radial = relative @ basis
        axial = relative - radial @ basis.T
        bound = np.hypot(np.linalg.norm(radial, axis=1) - radius, np.linalg.norm(axial, axis=1)).max()
        # Subtract half the station spacing too.
        theta = np.linspace(0, 2 * np.pi, 721)
        stations = at[i] + radius * np.stack([np.cos(theta), np.sin(theta)], -1) @ basis.T
        gap = min(horns.find_nearest(v)[-1] for v in stations) - bound - radius * np.pi / 720
        print(key, "swept clearance estimate", round(gap, 4), "m")
tree = BVHTree.FromPolygons(p.tolist(), contact.order.tolist(), all_triangles=True)
for path in (nave, side):
    worst = 10.0
    worst_floor = 0.0
    for step in range(241):
        x, y, z = follow(path, step / 240)
        # A 2.3 m fighter at 0.4 m radius.
        foot = tree.ray_cast((x, y + 0.3, z), (0, -1, 0), 1)[0]
        if foot is None:
            assert z < -7.94 or x < -9.94, (x, y, z)
            continue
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
for xyz in [(-6.9, 2.72, 3.9), (0, 2.72, -5.9)]:
    v = Vector(xyz)
    impact = tree.ray_cast(v, (Vector((1.86, 3.12, 4.91)) - v).normalized())[0]
    assert impact is not None and (impact - Vector((1.86, 3.12, 4.91))).length > 1.4
    print("Shot from", xyz, "intercepted at", impact)
