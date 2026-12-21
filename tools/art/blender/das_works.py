"""What heavy industry and mines are full of, so that nobody has to stand in for it with boxes: broken rock, wheels with teeth,
motors, crust on a melt. `from das_works import *`. `games/lowlight/client/art/smelter.py` shows all of them."""

import random

import bmesh

from das_art import *
from das_art import _mesh, _new, _place


def rock(at, size, seed, stuff):
    """A broken lump, no two alike."""
    rng = random.Random(seed)
    lump = ball((size * rng.uniform(0.8, 1.2), size * rng.uniform(0.6, 0.9), size * rng.uniform(0.8, 1.3)), at=at, turn=[rng.uniform(0, 360) for _ in range(3)], sides=14, stuff=stuff)
    rough_up(lump, size * 0.30, size * 0.55, seed=seed)
    return lump


def shard(at, size, turn, seed, stuff=None, corners=11):
    """A piece that broke off along flat faces: ice, glass, slate, concrete. `at` is its middle, and `size` how large it is each way.
    Fewer `corners` make larger faces."""
    rng, (wide, high, deep) = random.Random(seed), size

    def build(form):
        for i in range(corners):
            # Spread evenly over a ball and then pushed out towards the corners of its box, or it would look like a pebble.
            up = 1 - 2 * (i + 0.5) / corners
            around, flat = i * 2.39996 + rng.uniform(-0.5, 0.5), math.sqrt(1 - up * up)
            way = [math.cos(around) * flat, up, math.sin(around) * flat]
            way = [math.copysign(abs(v) ** 0.45, v) * rng.uniform(0.80, 1.0) for v in way]
            form.verts.new((way[0] * wide / 2, way[1] * high / 2, way[2] * deep / 2))
        bmesh.ops.convex_hull(form, input=form.verts)
        loose = [v for v in form.verts if not v.link_faces]
        bmesh.ops.delete(form, geom=loose, context="VERTS")
        bmesh.ops.recalc_face_normals(form, faces=form.faces)

    return _place(_new(_mesh(build), stuff, None, "shard"), at, turn)


def gear(radius, wide, teeth, at, stuff):
    """A wheel with teeth around X, with a rim, arms and a hub."""
    tube(radius, wide, at=at, along="X", hole=radius * 0.80, sides=56, round=0.006, stuff=stuff)
    tube(radius * 0.24, wide * 1.5, at=at, along="X", sides=28, round=0.010, stuff=stuff)
    for i in range(5):
        a = i * math.tau / 5 + 0.3
        limb(Vector(at) + Vector((0, math.sin(a), math.cos(a))) * radius * 0.15, Vector(at) + Vector((0, math.sin(a), math.cos(a))) * radius * 0.86, wide * 0.32, sides=10, stuff=stuff)
    for i in range(teeth):
        a = i * 360 / teeth
        away = Vector((0, math.cos(math.radians(a)), math.sin(math.radians(a)))) * (radius + 0.022)
        box((wide, 0.065, math.tau * radius / teeth * 0.46), at=Vector(at) + away, turn=(a, 0, 0), round=0.005, stuff=stuff)


def motor(at, radius, long, stuff, end, along="Z"):
    """An electric motor with ribs that cool it, and a cap over its fan."""
    at, turn = Vector(at), {"X": 90, "Z": 0}[along]
    tube(radius, long, at=at, along=along, sides=32, round=0.025, stuff=stuff)
    for i in range(14):
        a = i * math.tau / 14
        way = Vector((math.sin(a) * (radius + 0.013), math.cos(a) * (radius + 0.013), 0))
        way = Vector((0, way.y, -way.x)) if along == "X" else way
        lean = (math.degrees(a), 0, 0) if along == "X" else (0, 0, -math.degrees(a))
        box((long * 0.74, 0.040, 0.012) if along == "X" else (0.012, 0.040, long * 0.74), at=at + way, turn=lean, round=0.003, stuff=stuff)
    out = Vector((1, 0, 0)) if along == "X" else Vector((0, 0, 1))
    tube(radius * 0.92, 0.07, at=at + out * (long / 2 + 0.03), along=along, sides=32, round=0.012, stuff=end)
    box((radius * 0.9, radius * 0.7, radius * 0.9), at=at + Vector((0, radius * 1.05, 0)), round=0.015, stuff=stuff)


def crust(at, radius, thick, stuff, seed=0, open_at=()):
    """What freezes on a melt: a round sheet that broke into plates, with gaps in which something can glow. It lies flat, and
    `open_at` says which plates of the outer ring are missing."""
    rng, plates = random.Random(seed), []
    for ringed, (near, far, many) in enumerate(((0.04, 0.35, 4), (0.38, 0.67, 8), (0.70, 1.0, 12))):
        for i in range(many):
            if ringed == 2 and i in open_at:
                continue
            a, b = (i + 0.06) / many * math.tau + ringed, (i + 0.95) / many * math.tau + ringed
            line = []
            for k in range(6):
                turn, out = a + (b - a) * k / 5, (far + rng.uniform(-0.030, 0.0)) * radius
                line.append((math.sin(turn) * out, math.cos(turn) * out))
            for k in range(4):
                turn, out = b + (a - b) * k / 3, (near + rng.uniform(-0.008, 0.025)) * radius
                line.append((math.sin(turn) * out, math.cos(turn) * out))
            plates.append(plate(line, thick, at=at, turn=(90 + rng.uniform(-2.5, 2.5), 0, rng.uniform(-2, 2)), along="Z", round=0.008, stuff=stuff))
    for part in plates:
        rough_up(part, thick * 0.45, radius * 0.075, seed=rng.randrange(99), levels=2)
    return plates
