"""Test the two skins on each sail across all authored keyframes."""

import numpy as np
from flight import clips, skeleton, pose


def inspect(sails, names, mouth):
    from mathutils.bvhtree import BVHTree

    fangs = BVHTree.FromPolygons(*mouth["head"], all_triangles=True)
    feathers, vanes = mouth["jaw"]
    # Check coincident vertices across map cuts and UV seams, including
    # tiny triangles at bites. The two membrane faces share the perimeter.
    p, joints, weights, faces = [], [], [], []
    start = 0
    for points, indices, share, tri in sails:
        p.append(points * [-1, 1, -1])
        joints.append(indices)
        weights.append(share)
        # GLB primitives can each have 16-bit indices. The combined
        # vertex list can exceed 65535 even on a single pair of wings.
        faces.append(tri.astype(np.int64) + start)
        start += len(points)
    p, joints, weights, faces = map(np.vstack, (p, joints, weights, faces))
    _, remap = np.unique(p, axis=0, return_inverse=True)
    remap = remap.ravel()
    indices = remap[faces]
    edges = np.vstack([indices[:, [i, (i + 1) % 3]] for i in range(3)])
    edges, count = np.unique(np.sort(edges, axis=1), axis=0, return_counts=True)
    print("Membrane edges", len(edges), "open", int(sum(count == 1)))
    assert (count == 2).all(), "Repair holes or nonmanifold edges in the reduced membrane"
    table = np.zeros((len(p), len(names)), np.float32)
    for i in range(weights.shape[1]):
        table[np.arange(len(p)), joints[:, i]] += weights[:, i]
    # Equal skin weights make the two copies move together at all times.
    first = np.zeros(remap.max() + 1, int)
    first[remap] = np.arange(len(p))
    assert np.allclose(table, table[first[remap]], atol=1.0e-5)
    p = p[first]
    table = table[first]
    parts = [(key, w > 0, w[w > 0, None]) for key, w in zip(names, table.T) if w.max() > 0]

    def lengths(points):
        return np.linalg.norm(points[edges[:, 0]] - points[edges[:, 1]], axis=1)

    rest = lengths(p)
    chosen = rest > 0.01
    tree = [(a, b, np.asarray(c) * 0.001) for a, b, c in skeleton()]
    for name, frames in clips:
        worst = 0.0
        smallest = 1.0
        for i in range(frames + 1):
            moves = pose(name, i / frames, tree)
            relative = np.array(moves["head"].inverted() @ moves["jaw"])
            plume = feathers @ relative[:3, :3].T + relative[:3, 3]
            fan = BVHTree.FromPolygons(plume, vanes, all_triangles=True)
            assert not fangs.overlap(fan), f"Move the feathers clear of the fang in {name} at frame {i}"
            q = np.zeros_like(p)
            for key, use, w in parts:
                m = np.array(moves[key])
                q[use] += w * (p[use] @ m[:3, :3].T + m[:3, 3])
            ratio = lengths(q)[chosen] / rest[chosen]
            worst = max(worst, np.max(ratio))
            smallest = min(smallest, np.min(ratio))
        print(
            name, "longest relative stretch above 1 cm", round(float(worst), 3), "minimum", round(float(smallest), 3)
        )
