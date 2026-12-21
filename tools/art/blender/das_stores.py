"""What lies on shelves, pallets and tables, so that nobody fills them with boxes: sacks, cartons, moulded cases, cans, and coils of
hose. `from das_stores import *`. `games/lowlight/client/art/stock.py` shows all of them."""

import random

import bmesh
from mathutils import Euler

from das_art import *
from das_art import _mesh, _new


def dents(thing, seed, high=0.010, size=0.40):
    """It has been dropped, more than once. Before any `cut`, `recess` or `words` on it: dents after them tear the edges of what was cut."""
    return rough_up(thing, high, size, seed=seed, levels=2, detail=2)


def _group(at, turn, build):
    """Moves everything that `build` makes, as one."""
    before = {thing.name for thing in bpy.data.objects}
    build()
    bpy.context.view_layer.update()
    spin = Matrix.Translation(at) @ Matrix.Rotation(math.radians(turn), 4, "Y")
    for thing in [thing for thing in bpy.data.objects if thing.name not in before]:
        thing.matrix_world = spin @ thing.matrix_world
    bpy.context.view_layer.update()


def sack(at, size, stuff, turn=0, seed=0):
    """A full sack on its side: a pillow with folds towards its corners. `at` is the middle of what it lies on."""
    wide, high, deep = size

    def build():
        middle = (0, high * 0.5, 0)
        forms = [ball((wide * 0.92, high, deep * 0.90), at=middle, sides=36), box((wide * 0.88, high * 0.55, deep * 0.84), at=middle, round=min(high, deep) * 0.24, steps=4)]
        forms += [limb((x * wide * 0.36, high * 0.46, z * deep * 0.34), (x * wide * 0.48, high * 0.40, z * deep * 0.46), high * 0.20, high * 0.07) for x in (-1, 1) for z in (-1, 1)]
        whole = merge(forms, soft=high * 0.09, voxel=max(0.007, wide * 0.018), stuff=stuff)
        hold = [((x * wide * 0.48, high * 0.40, z * deep * 0.46), high * 0.42) for x in (-1, 1) for z in (-1, 1)]
        fold(whole, grow=0.075, hold=hold, stiff=2, smooth=3, steps=20)
        dents(whole, seed, high * 0.10, wide * 0.5)

    _group(at, turn, build)


def carton(at, size, turn, stuff, tape, seed=0, open_=False):
    """A box of card that has been stacked under others: soft edges, a seam under tape, and flaps if it is open."""
    wide, high, deep = size

    def build():
        body = box((wide, high, deep), at=(0, high / 2, 0), round=0.010, steps=3, stuff=stuff)
        if open_:
            cut(body, box((wide - 0.016, high, deep - 0.016), at=(0, high * 0.62, 0), round=0.004), round=0.002)
            for side in (-1, 1):
                box((wide * 0.96, 0.006, deep * 0.42), at=(0, high - deep * 0.10, side * deep * 0.66), turn=(side * 34, 0, 0), round=0.002, stuff=stuff)
                box((wide * 0.36, 0.006, deep * 0.94), at=(side * wide * 0.655, high - wide * 0.045, 0), turn=(0, 0, -side * 24), round=0.002, stuff=stuff)
        else:
            groove([(-wide / 2, high, 0), (wide / 2, high, 0)], (0, 1, 0), on=body, wide=0.004, deep=0.004)
            box((wide + 0.003, 0.003, 0.050), at=(0, high + 0.0008, 0), round=0.001, stuff=tape)
            for side in (-1, 1):
                box((0.003, high * 0.24, 0.050), at=(side * (wide / 2 + 0.0008), high * 0.88, 0), round=0.001, stuff=tape)
        dents(body, seed, 0.007, 0.16)

    _group(at, turn, build)


def moulded(at, size, turn, stuff, metal, grip):
    """A case of hard plastic, with ribs, latches and a handle."""
    wide, high, deep = size

    def build():
        body = box((wide, high, deep), at=(0, high / 2, 0), round=min(0.045, high * 0.2), steps=5, stuff=stuff)
        cut(body, box((wide * 1.1, 0.010, deep * 1.1), at=(0, high * 0.62, 0), round=0.0), round=0.003)
        for i in (-0.32, -0.11, 0.11, 0.32):
            box((wide * 0.065, high * 0.98, deep * 1.025), at=(wide * i, high / 2, 0), round=0.014, steps=4, stuff=stuff)
        for i in (-0.21, 0.21):
            box((wide * 0.09, high * 0.24, 0.026), at=(wide * i, high * 0.62, -deep / 2 - 0.008), round=0.008, stuff=metal)
        y, z, half = high * 0.42, -deep / 2, wide * 0.10
        pipe([(-half, y, z), (-half, y, z - 0.042), (half, y, z - 0.042), (half, y, z)], 0.011, bend=0.022, stuff=grip)

    _group(at, turn, build)


def can(at, radius, high, stuff, metal, seed=0, lies=None):
    """A can with beads around it and a cap. `lies` turns it on its side, that many degrees around Y."""
    edge = radius * 1.05
    line = [(0, 0), (radius * 0.96, 0), (edge, 0.010), (radius, 0.028), (radius, high * 0.32), (edge, high * 0.345), (radius, high * 0.37), (radius, high * 0.63), (edge, high * 0.655),
            (radius, high * 0.68), (radius, high - 0.028), (edge, high - 0.010), (radius * 0.96, high), (radius * 0.88, high - 0.016), (0, high - 0.016)]

    def build():
        body = lathe(line, sides=40, round=0.002, stuff=stuff)
        dents(body, seed, radius * 0.05, radius * 1.1)
        tube(radius * 0.17, 0.026, at=(radius * 0.5, high - 0.006, 0), sides=18, round=0.004, stuff=metal)
        if lies is not None:
            bpy.context.view_layer.update()

    if lies is None:
        _group(at, seed * 47, build)
        return
    before = {thing.name for thing in bpy.data.objects}
    build()
    bpy.context.view_layer.update()
    spin = Matrix.Translation(Vector(at) + Vector((0, edge, 0))) @ Matrix.Rotation(math.radians(lies), 4, "Y") @ Matrix.Rotation(math.radians(90), 4, "X") @ Matrix.Translation((0, -high / 2, 0))
    for thing in [thing for thing in bpy.data.objects if thing.name not in before]:
        thing.matrix_world = spin @ thing.matrix_world
    bpy.context.view_layer.update()


def coil(at, radius, thick, turns, stuff, seed=0, turn=(0, 0, 0)):
    """A hose or cable that somebody wound up in a hurry."""
    rng = random.Random(seed)
    points = []
    for i in range(turns * 10 + 1):
        a = math.tau * i / 10
        own = radius * (1 + 0.07 * math.sin(i * 0.9 + seed)) - rng.uniform(0, radius * 0.08)
        points.append(Vector((math.cos(a) * own, thick * (1 + 1.55 * (i / 10)) + rng.uniform(-0.3, 0.3) * thick, math.sin(a) * own)))
    points.append(points[-1] + Vector((radius * 0.6, -thick * 1.4, radius * 0.5)))
    spin = Euler([math.radians(v) for v in turn]).to_matrix()
    return hose([Vector(at) + spin @ p for p in points], thick, sides=12, stuff=stuff, smooth=3)


def strapped(from_, to, thick, stuff, wide=0.040, steps=26):
    """A strap that was pulled over whatever lies between two points, and hangs where there is nothing. After everything under it."""
    bpy.context.view_layer.update()
    scene, graph = bpy.context.scene, bpy.context.evaluated_depsgraph_get()
    a, b = Vector(from_), Vector(to)
    high = []
    for i in range(steps + 1):
        at = a.lerp(b, i / steps)
        hit, place, *_ = scene.ray_cast(graph, Vector((at.x, at.y + 6, at.z)), Vector((0, -1, 0)), distance=6)
        high.append(max(place.y if hit else at.y, at.y))
    # Tight: no lower than the straight line between any two points that hold it.
    tight = [max(high[i] if j == k else high[j] + (high[k] - high[j]) * (i - j) / (k - j) for j in range(i + 1) for k in range(i, steps + 1) if j != k or j == i) for i in range(steps + 1)]
    points = [a.lerp(b, i / steps) for i in range(steps + 1)]
    points = [Vector((p.x, y + thick * 0.6, p.z)) for p, y in zip(points, tight)]
    across = (b - a).cross(Vector((0, 1, 0))).normalized() * wide / 2

    def build(form):
        rows = [[form.verts.new(p + side + Vector((0, up, 0))) for side, up in ((-across, 0), (across, 0), (across, thick), (-across, thick))] for p in points]
        for low, up in zip(rows, rows[1:]):
            for i in range(4):
                form.faces.new((low[i], low[(i + 1) % 4], up[(i + 1) % 4], up[i]))
        form.faces.new(rows[0][::-1])
        form.faces.new(rows[-1])
        bmesh.ops.recalc_face_normals(form, faces=form.faces)

    return _new(_mesh(build), stuff, None, "strap")
