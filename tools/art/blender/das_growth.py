"""What grows: organs, trunks, roots and nests, wound of strands. `from das_growth import *`.

First comes a body of `ball`s and `lathe`s, melted with `merge`. `near = surface(body)` then knows where its skin is, and
`muscles`, `veins` and `blisters` lie on it. `games/lowlight/client/art/nest.py` shows all of them."""

from das_art import *
from mathutils.bvhtree import BVHTree


def ways(count, first=0.0):
    """Numbers and ways out from the middle, evenly around, the first at so many degrees."""
    for i in range(count):
        angle = math.radians(first + 360 * i / count)
        yield i, Vector((math.sin(angle), 0, math.cos(angle)))


def surface(thing):
    """The nearest point on a form and which way is out there, for what grows over it."""
    form = bmesh.new()
    form.from_mesh(thing.data)
    form.transform(thing.matrix_world)
    tree = BVHTree.FromBMesh(form)
    form.free()
    return lambda at: tree.find_nearest(Vector(at))[:2]


def strand(near, points, thick, tip, lift=0.35, sides=10, rings=0.0, stuff=None):
    """Something long that lies on a form: a muscle, a vein. It sticks out by `lift` of its thickness."""
    line = []
    for a, b in zip(points, points[1:]):
        for step in range(4):
            at, out = near(Vector(a).lerp(Vector(b), step / 4))
            line.append(at + out * thick * lift)
    at, out = near(points[-1])
    line.append(at - out * tip)
    return horn(line, thick, tip=tip, sides=sides, rings=rings, stuff=stuff)


def muscles(near, middle, reach, low, high, many, thick, twist):
    """Strands that wind around a body from its foot to its top, `twist` degrees far. `middle` and `reach` are a circle
    outside of it, `low` and `high` where they begin and end. Melt them into the body with `merge`."""
    parts = []
    for i, _ in ways(many):
        first, own = 360 * i / many + 9 * math.sin(i * 5.1), thick * (1 + 0.35 * math.sin(i * 2.7))
        bend = twist * (1 + 0.25 * math.sin(i * 1.9))
        points = []
        for step in range(6):
            part = step / 5
            angle = math.radians(first + bend * part + 10 * math.sin(part * 5 + i))
            points.append(middle + Vector((math.sin(angle) * reach, low + (high - low) * part, math.cos(angle) * reach)))
        parts.append(strand(near, points, own, own * 0.35))
    return parts


def veins(near, starts, thick, seed=0):
    """Vessels that fork twice on their way over a body. `starts` has (where, which way) for each."""
    parts = []

    def grow(at, way, own, left, turn):
        points = [at]
        for step in range(3):
            way = (way + Vector((math.sin(turn + step * 2.1), math.cos(turn * 1.3 + step), math.sin(turn * 0.7 - step))) * 0.35).normalized()
            points.append(near(points[-1] + way * own * 5.5)[0])
        parts.append(strand(near, points, own, own * 0.55 if left else own * 0.15, lift=0.55, sides=10))
        if left:
            side = (points[-1] - points[-2]).normalized()
            _, out = near(points[-1])
            across = side.cross(out)
            for lean in (-1, 1):
                grow(points[-1], (side + across * lean * 0.75).normalized(), own * 0.62, left - 1, turn + lean * 1.7)

    for i, (at, way) in enumerate(starts):
        grow(near(at)[0], Vector(way).normalized(), thick, 2, seed + i * 1.9)
    return parts


def blisters(near, middle, many, wide, spread, seed, stuff):
    """A patch of small glowing sacks."""
    for i in range(many):
        angle, far = i * 2.4 + seed, spread * math.sqrt((i + 0.3) / many)
        at, out = near(middle)
        side = out.orthogonal().normalized()
        at, out = near(at + side * math.cos(angle) * far + out.cross(side) * math.sin(angle) * far)
        own = wide * (1.25 - 0.8 * i / many) * (1 + 0.2 * math.sin(i * 3 + seed))
        sack = ball((own, own, own), at=at + out * own * 0.12, sides=20, stuff=stuff)
        sack["smooth"] = 1


def along(points, part):
    """The point at this part of a line, from 0 to 1."""
    place = min(part * (len(points) - 1), len(points) - 1.001)
    i = int(place)
    return points[i].lerp(points[i + 1], place - i)
