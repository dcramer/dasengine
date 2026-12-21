"""Looks for what makes a model look wrong: parts that hang in the air, large flat sides with nothing on them, and skins that will
be soft. `cargo das art check a.py` calls it. It paints nothing, so it takes seconds."""

import math
import os
import sys

import numpy as np

from mathutils import Vector
from mathutils.bvhtree import BVHTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import das_art

# Metres. What is nearer than this touches.
NEAR = 0.012
# A side is plain where nothing changes for this far around, in parts of the model's size, and no less than in metres.
AROUND, LEAST = 0.055, 0.05
# Pixels on a metre. Below this a model looks soft for whoever stands before it.
SOFT = 250
SAID = []


def say(text):
    SAID.append(text)
    print(f"ART {text}")


def ground(part):
    return min(v.co.y for v in part.data.vertices)


def pieces(part):
    """One part may be of several pieces that do not touch, such as the leaves that `join` made one. Each counts for itself."""
    mesh = part.data
    first = list(range(len(mesh.vertices)))

    def root(i):
        while first[i] != i:
            first[i] = first[first[i]]
            i = first[i]
        return i

    for a, b in (edge.vertices for edge in mesh.edges):
        first[root(a)] = root(b)
    own = {}
    for face in mesh.polygons:
        own.setdefault(root(face.vertices[0]), []).append(list(face.vertices))
    made = []
    for faces in own.values():
        used = sorted({i for face in faces for i in face})
        number = {old: new for new, old in enumerate(used)}
        points = [mesh.vertices[i].co.copy() for i in used]
        low = Vector(map(min, *points)) if len(points) > 1 else points[0]
        high = Vector(map(max, *points)) if len(points) > 1 else points[0]
        tree = BVHTree.FromPolygons(points, [[number[i] for i in face] for face in faces])
        made.append((part, points, low, high, tree))
    return made


def touch(a, b):
    if any(a[2][i] > b[3][i] + NEAR or b[2][i] > a[3][i] + NEAR for i in range(3)):
        return False
    if a[4].overlap(b[4]):
        return True
    for points, other in ((a[1], b), (b[1], a)):
        step = max(1, len(points) // 400)
        for at in points[::step]:
            spot, normal, _, far = other[4].find_nearest(at)
            if spot is not None and (far < NEAR or (at - spot).dot(normal) < 0):
                return True
    return False


def plain(name, parts):
    """Looks at it from five sides, with one ray for each small square, and counts those around which all is flat."""
    points, faces = [], []
    for part in parts:
        first = len(points)
        points += [v.co.copy() for v in part.data.vertices]
        faces += [[first + i for i in face.vertices] for face in part.data.polygons]
    tree = BVHTree.FromPolygons(points, faces)
    low, high = Vector(map(min, *points)), Vector(map(max, *points))
    size = high - low
    step = max(size) / 90
    reach = max(2, math.ceil(max(LEAST, max(size) * AROUND) / step))
    all_seen = all_plain = 0
    worst = []
    for side, axis, sign in (("front", 2, -1), ("back", 2, 1), ("left", 0, -1), ("right", 0, 1), ("top", 1, 1)):
        u, v = [i for i in range(3) if i != axis]
        wide, tall = int(size[u] / step) + 1, int(size[v] / step) + 1
        # How far away each point is, and which way it faces. What misses is far behind.
        seen = np.full((wide, tall, 4), 1e3)
        way = Vector([0, 0, 0])
        way[axis] = -sign
        for i in range(wide):
            for j in range(tall):
                start = low.copy()
                start[u] += (i + 0.5) * step
                start[v] += (j + 0.5) * step
                start[axis] = (high[axis] + 1) if sign > 0 else (low[axis] - 1)
                at, normal, _, far = tree.ray_cast(start, way)
                if at is not None:
                    seen[i, j] = (far, *normal)
        hit = seen[..., 0] < 1e3
        flat = hit.copy()
        for a, b in [(a, b) for a in range(-reach, reach + 1) for b in range(-reach, reach + 1) if (a, b) != (0, 0) and max(abs(a), abs(b)) in (1, reach // 2, reach)]:
            if abs(a) >= wide or abs(b) >= tall:
                flat[:] = False
                break
            moved = np.full_like(seen, 1e3)
            moved[max(0, -a):wide - max(0, a), max(0, -b):tall - max(0, b)] = seen[max(0, a):wide - max(0, -a), max(0, b):tall - max(0, -b)]
            flat &= np.abs(moved[..., 1:] - seen[..., 1:]).max(axis=2) < 0.03
            # A rib faces the same way as what is behind it.
            straight = np.abs(seen[..., 1 + axis]) > 0.99
            flat &= ~straight | (np.abs(moved[..., 0] - seen[..., 0]) < 0.012)
        all_seen += int(hit.sum())
        all_plain += int(flat.sum())
        if flat.any():
            i, j = [int(value) for value in np.argwhere(flat).mean(axis=0)]
            worst.append((int(flat.sum()) / max(1, int(hit.sum())), side, low[u] + i * step, low[v] + j * step, "xyz"[u], "xyz"[v]))
    share = 100 * all_plain / max(1, all_seen)
    say(f"{name}: {share:.0f}% of what can be seen is flat and empty")
    for part, side, a, b, u, v in sorted(worst, reverse=True)[:2]:
        if part > 0.15:
            say(f"{name}: its {side} is {100 * part:.0f}% flat and empty, most of it around {u} {a:.2f}, {v} {b:.2f}")


def sharp(name, solid):
    """About how many pixels a metre of it gets. Half of a surface is mostly inside of other parts and gets none."""
    for skin in sorted({part["skin"] for part in solid}):
        own = [part for part in solid if part["skin"] == skin]
        surface = sum(face.area for part in own for face in part.data.polygons) * 0.6
        pixels = das_art.SKIN * math.sqrt(0.6 / max(surface, 1e-6))
        about = f", which is soft. Split it with skin(...), or put up_close around its materials" if pixels < SOFT else ""
        say(f"{name}, skin {skin}: about {pixels:.0f} pixels a metre{about}")


def loose(name, solid, details, triangles, margin):
    every = [piece for part in solid for piece in pieces(part)]
    group = list(range(len(every)))

    def root(i):
        while group[i] != i:
            i = group[i]
        return i

    for i in range(len(every)):
        for j in range(i):
            if root(i) != root(j) and touch(every[i], every[j]):
                group[root(i)] = root(j)
    of = {}
    for i, piece in enumerate(every):
        of.setdefault(root(i), []).append(piece)
    size = lambda own: sum((piece[3] - piece[2]).length for piece in own)
    largest = max(of.values(), key=size)
    floor = min(piece[2].y for piece in every)
    top = max(piece[3].y for piece in every)
    # What hangs from a ceiling has its foot above.
    hangs = lambda own: abs(top) < 0.06 and max(piece[3].y for piece in own) > top - 0.06
    found = [own for own in of.values() if own is not largest and min(piece[2].y for piece in own) > floor + 0.03 and not hangs(own)]
    for own in sorted(found, key=size, reverse=True)[:12]:
        low = Vector([min(piece[2][i] for piece in own) for i in range(3)])
        high = Vector([max(piece[3][i] for piece in own) for i in range(3)])
        middle, wide = (low + high) / 2, high - low
        stuff = own[0][0].data.materials[0].name if own[0][0].data.materials else "?"
        say(f"{name}: in the air at {middle.x:.2f}, {middle.y:.2f}, {middle.z:.2f}: {len(own)} pieces, {wide.x:.2f} x {wide.y:.2f} x {wide.z:.2f} m, {stuff}")
    say(f"{name}: {len(found)} loose of {len(every)} pieces, {len(solid)} parts")
    plain(name, solid + details)
    sharp(name, solid)
    das_art.MADE.append((name, 0))
    with open(os.path.join(das_art.OUT, f"{name}.txt"), "w") as file:
        file.write("\n".join(SAID) + "\n")
    SAID.clear()


das_art._export = loose
