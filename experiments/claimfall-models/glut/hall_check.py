"""Probe the same GLB triangles used to build the hall, in metres."""

import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))
from glb import Model
from mathutils.bvhtree import BVHTree
import numpy as np


def probe(name):
    glb = Model(Path("target/glut") / (name + ".glb"))
    pts = []
    faces = []
    ends = []
    names = []
    start = 0
    for prim in glb.data["meshes"][0]["primitives"]:
        p = glb.array(prim["attributes"]["POSITION"]) * np.array([-1.0, 1.0, -1.0])
        a = glb.data["accessors"][prim["indices"]]
        v = glb.data["bufferViews"][a["bufferView"]]
        f = np.frombuffer(glb.binary, "<u4", count=a["count"], offset=v["byteOffset"]).reshape(-1, 3)
        pts.append(p)
        faces.append(f + start)
        ends.append((ends[-1] if ends else 0) + len(f))
        names.append(glb.data["materials"][prim["material"]]["name"])
        start += len(p)
    p = np.vstack(pts)
    print(name, "bounds", p.min(0), p.max(0))
    tree = BVHTree.FromPolygons(p, np.vstack(faces), all_triangles=True)

    def hit(at, way):
        return tree.ray_cast(at, way)[3] or 100.0

    for y in (0.3, 1.7, 2.4, 3.9):
        left, right = [min((hit((0, y, z), (s, 0, 0)), z) for z in np.arange(-14.0, -8.0, 0.07)) for s in (-1, 1)]
        print("Gate y", y, "clear", round(left[0] + right[0], 3), "m at z", round(left[1], 2), round(right[1], 2))
    print(
        "Air shaft clear radius",
        min(
            hit((0, y, 0), (np.cos(a), 0, np.sin(a)))
            for a in np.arange(0, 6.28, 0.2)
            for y in np.arange(6.0, 12.0, 0.1)
        ),
    )
    path = np.array(
        [
            [0, -17],
            [0, -10],
            [1, -5],
            [2.55, -3.2],
            [4.15, -1.15],
            [5.55, 1],
            [6.45, 3.39],
            [5.6, 5.44],
            [3.38, 5.53],
            [2.16, 4.73],
        ]
    )
    # Same cubic path, every frame of the movie.
    route = []
    for i, seconds in enumerate([3, 2, 1, 1, 1, 1, 1, 1, 1]):
        a, b, c, d = path[[max(0, i - 1), i, i + 1, min(i + 2, len(path) - 1)]]
        for u in np.linspace(0, 1, 24 * seconds + 1):
            route.append(b + 0.5 * u * (c - a + u * (2 * a - 5 * b + 4 * c - d + u * (3 * (b - c) + d - a))))
    print("Path ceiling", min((hit((x, 0.25, z), (0, 1, 0)) + 0.25, x, z) for x, z in route))
    print(
        "Path floor extrema",
        np.percentile([max(0.0, 1.7 - hit((x, 1.7, z), (0, -1, 0))) for x, z in route], [0, 100]),
    )
    print(
        "Path clearance",
        min(
            (hit((x, y, z), (np.cos(a), 0, np.sin(a))), x, y, z)
            for x, z in route
            for a in np.arange(0, 6.28, 0.4)
            for y in [0.28, 1.0, 1.65, 2.3]
        ),
    )
    if name == "nest":
        for start, direction in [
            ((3.01, 0.627, -14.16), (0.27, -0.4, 0.70)),
            ((4.27, 2.19, -12.619), (0, 0, 1)),
            ((4.11, 2.11, -12.512), (0, 0, 1)),
            ((-1.46, 1.619, -1.791), (0, -0.1, 0.49)),
            ((-1.36, 0.615, -6.14), (0, -0.5, 0.01)),
            ((0.22, 2.74, 4.816), (0, 0, 1)),
        ]:
            print("Camera", start, "centre ray", hit(start, direction))
        for sign in (-1, 1):
            eye = np.array((5.6 * sign, 1.7, 5.44))
            visible = 0
            for x in np.linspace(-1.1, 1.1, 11):
                for y in np.linspace(1.55, 3.85, 11):
                    index = tree.ray_cast(eye, np.array((x, y, 6.79)) - eye)[2]
                    if index is not None and names[np.searchsorted(ends, index, side="right")] in (
                        "heart",
                        "artery",
                        "gut",
                    ):
                        visible += 1
            print("Works from chamber entry", eye, visible, "of 121 rays reach cardiac tissue")
    for start in [(0, 1.7, -17), (0, 11.0, 0)]:
        # Aim at the front of the heart.
        way = np.array((0, 2.85, 4.81)) - start
        print("To works", np.linalg.norm(way), "first obstruction", hit(start, way))


for name in ("nest", "nest-hull"):
    probe(name)
