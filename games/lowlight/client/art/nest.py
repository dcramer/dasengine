"""What the brood grows: heart, root, womb and spiker. Bones and spots are in the .model files of the same names."""

from das_art import *
from mathutils import bvhtree

FLESH = hide((0.23, 0.050, 0.048), under=(0.16, 0.030, 0.040), scale=0.050, wet=0.9, veins=1.0, spots=(0.10, 0.020, 0.028))
MUSCLE = hide((0.17, 0.045, 0.042), under=(0.22, 0.060, 0.040), scale=0.030, wet=0.7, veins=1.0)
GLOW = hide((0.62, 0.17, 0.030), under=(0.34, 0.05, 0.010), scale=0.045, wet=1.0, veins=1.0, glow=(1.0, 0.26, 0.05))
EGG = hide((0.52, 0.20, 0.060), under=(0.30, 0.06, 0.020), scale=0.028, wet=1.0, veins=1.0, glow=(0.60, 0.19, 0.045))
SHELL = chitin((0.030, 0.013, 0.017), edge=(0.24, 0.085, 0.050), rough=0.36)
BONE = tusk((0.30, 0.215, 0.120), stain=(0.045, 0.014, 0.010))
SINEW = hide((0.30, 0.095, 0.070), under=(0.13, 0.024, 0.026), scale=0.018, wet=1.0, veins=0.4)
SIDES = (-1, 1)


def ways(count, first=0.0):
    for i in range(count):
        angle = math.radians(first + 360 * i / count)
        yield i, Vector((math.sin(angle), 0, math.cos(angle)))


def foot(way, near, far, thick, high, seed):
    """A root that creeps outward over the ground, with a few thin ones from it."""
    side = Vector((way.z, 0, -way.x))
    bend = side * (0.12 * far * math.sin(seed * 2.3))
    line = [way * near + Vector((0, high, 0)), way * (near * 0.5 + far * 0.32) + Vector((0, high * 0.42, 0)) + bend,
            way * far * 0.72 + Vector((0, thick * 0.40, 0)) - bend * 0.5, way * far + Vector((0, 0.015, 0)) + bend]
    parts = [horn(line, thick, tip=thick * 0.12, sides=20)]
    for turn in SIDES:
        at = line[1].lerp(line[2], 0.35 + 0.2 * turn)
        parts.append(horn([at, at + way * far * 0.16 + side * turn * far * 0.13 + Vector((0, -at.y * 0.55, 0)),
                           at + way * far * 0.24 + side * turn * far * 0.27 + Vector((0, 0.01 - at.y, 0))], thick * 0.42, tip=thick * 0.06, sides=14))
    return parts


def surface(thing):
    """The nearest point on a form and which way is out there, for what grows over it."""
    form = bmesh.new()
    form.from_mesh(thing.data)
    form.transform(thing.matrix_world)
    tree = bvhtree.BVHTree.FromBMesh(form)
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
    """Strands that wind around a body from its foot to its top."""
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
    """Vessels that fork twice on their way over a body."""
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
            for lean in SIDES:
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
    place = min(part * (len(points) - 1), len(points) - 1.001)
    i = int(place)
    return points[i].lerp(points[i + 1], place - i)


def rib(way, near, wide, top, thick, end, lean=0.0):
    """A bone that stands in the ground and closes over what is inside, with knobs where it bends."""
    side = Vector((way.z, 0, -way.x)) * lean
    line = [way * near, way * wide * 0.97 + side * 0.5 + Vector((0, top * 0.30, 0)), way * wide + side + Vector((0, top * 0.55, 0)),
            way * wide * 0.66 + side + Vector((0, top * 0.86, 0)), way * end + side * 0.4 + Vector((0, top, 0))]
    rough_up(horn(line, thick * 1.12, tip=0.012, sides=24, rings=0.5, flat=0.70, stuff=BONE), thick * 0.07, thick * 0.9, seed=int(wide * 77))
    lift = Vector((0, -0.03, 0))
    collar = lathe([(thick * 0.8, -0.10), (thick * 1.75, -0.04), (thick * 1.55, 0.09), (thick * 1.12, 0.17), (thick * 0.9, 0.18), (thick * 0.8, -0.10)],
                   at=line[0] + lift, sides=24, round=0.012, stuff=SHELL)
    rough_up(collar, 0.012, 0.08, seed=int(wide * 100))
    for part in (0.35, 0.70):
        at = line[1].lerp(line[2], part) if part < 0.5 else line[2].lerp(line[3], 0.35)
        out = way * thick * 0.8
        horn([at + out * 0.4, at + out * 1.8 + Vector((0, thick * 0.9, 0)), at + out * 2.3 + Vector((0, thick * 2.4, 0))], thick * 0.42, tip=0.003, sides=12, rings=0.4, stuff=BONE)
    return line


wear_size(2.2)
skeleton("../models/heart.model")
with asset("heart", triangles=40000):
    with bone("beat"):
        with skin("flesh"):
            chambers = [ball((1.70, 1.95, 1.60), at=(0, 1.62, 0)), ball((1.20, 1.10, 1.15), at=(-0.12, 1.10, 0.18))]
            for x, y, z, w, h in ((0.50, 2.06, -0.12, 1.00, 1.10), (-0.54, 1.96, -0.04, 0.95, 1.20), (0.36, 1.46, 0.50, 0.78, 1.10), (-0.42, 1.58, 0.48, 0.70, 0.90)):
                chambers.append(ball((w, h, w), at=(x, y, z)))
            body = merge(chambers, soft=0.06, voxel=0.030)
            near = surface(body)
            parts = [body] + muscles(near, Vector((0, 0, 0)), 1.15, 0.62, 2.62, 30, 0.085, 75)
            # Great vessels leave it at the top and dive back in.
            for a, b, c, thick in (((0.16, 2.20, 0.10), (0.34, 3.02, 0.22), (0.62, 1.95, 0.42), 0.19), ((-0.22, 2.20, 0.02), (-0.36, 2.98, -0.12), (-0.70, 1.90, -0.16), 0.17),
                                   ((0.0, 2.20, -0.14), (0.12, 2.92, -0.44), (0.28, 1.90, -0.56), 0.14), ((-0.10, 2.20, 0.22), (-0.24, 2.80, 0.52), (-0.34, 1.85, 0.62), 0.12)):
                a, b, c = Vector(a), Vector(b), Vector(c)
                parts.append(horn([a, a.lerp(b, 0.62) + Vector((0, 0.10, 0)), b, c.lerp(b, 0.55) + (c - a) * 0.22, c], thick, tip=thick * 0.72, sides=24, rings=0.55))
            parts += veins(near, [((0.5, 2.3, 0.7), (0.1, -1, 0.2)), ((-0.6, 2.3, 0.5), (0.2, -1, 0.1)), ((-0.8, 2.0, -0.5), (-0.1, -1, 0.3)), ((0.9, 2.1, -0.3), (0, -1, 0.4)),
                                  ((0.1, 1.2, 0.9), (0.6, 0.5, 0)), ((0.0, 2.4, -0.7), (0.4, -1, 0)), ((-0.2, 1.4, 1.0), (-0.8, 0.3, 0))], 0.055, seed=2)
            whole = merge(parts, soft=0.020, voxel=0.020, stuff=FLESH)
            rough_up(whole, 0.016, 0.16, seed=3)
            near = surface(whole)
        with skin("glow"):
            for i, (x, y, z, w, h) in enumerate(((0.42, 1.55, -0.72, 0.50, 0.66), (-0.42, 1.52, -0.72, 0.48, 0.60), (0.02, 2.12, -0.78, 0.42, 0.50), (0.12, 1.82, 0.95, 0.56, 0.70), (0.0, 1.06, -0.66, 0.34, 0.40),
                                                 (0.98, 1.62, 0.10, 0.40, 0.52), (-0.98, 1.74, 0.16, 0.36, 0.48))):
                at, out = near((x, y, z))
                turn = Vector((0, 1, 0)).rotation_difference(out).to_matrix().to_4x4()
                sack = ball((w * 0.92, w * 0.50, h * 0.92), sides=40, stuff=GLOW)
                sack.matrix_world = Matrix.Translation(at - out * w * 0.05) @ turn
                rough_up(sack, 0.014, 0.10, seed=i)
                # Swollen flesh closes around each of them, and strings of it run across.
                lip = lathe([(w * 0.42, -0.10), (w * 0.66, -0.05), (w * 0.62, 0.05), (w * 0.50, 0.085), (w * 0.42, 0.05), (w * 0.42, -0.10)], sides=48, round=0.02, stuff=MUSCLE)
                lip.matrix_world = Matrix.Translation(at) @ turn @ Matrix.Diagonal((1, 1, h / w, 1))
                rough_up(lip, 0.030, 0.10, seed=i + 9)
                # Strings of it run across, each on its own way and never through the middle.
                for k in range(2 + i % 2):
                    lean = math.radians(20 + 74 * k + i * 47)
                    across, beside = Vector((math.cos(lean), 0, math.sin(lean))), Vector((-math.sin(lean), 0, math.cos(lean)))
                    off = (0.20 + 0.10 * math.sin(i * 3 + k)) * (1 if (i + k) % 2 else -1)
                    line = []
                    for part, high in ((-0.54, 0.03), (-0.28, 0.185), (0.02, 0.232), (0.30, 0.180), (0.52, 0.03)):
                        spot = across * part + beside * (off + 0.07 * math.sin(part * 7 + k))
                        line.append(at + turn @ Vector((spot.x * w, high * w, spot.z * h)))
                    horn(line, 0.034 - 0.008 * k, tip=0.009, sides=10, stuff=MUSCLE)
            for i, (at, many, wide, spread) in enumerate((((0.75, 2.35, 0.45), 11, 0.13, 0.26), ((-0.80, 1.25, 0.55), 13, 0.12, 0.28), ((0.72, 1.05, -0.45), 10, 0.11, 0.22), ((-0.62, 2.45, -0.35), 9, 0.12, 0.22))):
                blisters(near, at, many, wide, spread, i * 1.3, GLOW)
    with bone("root"):
        with skin("base"):
            parts = [lathe([(0.98, 0.0), (0.94, 0.16), (0.76, 0.38), (0.58, 0.62), (0.44, 0.86), (0, 0.92)], sides=48, round=0)]
            for i, way in ways(8, 25):
                parts += foot(way, 0.55, 1.62, 0.24, 0.32, i)
            trunk = merge(parts, soft=0.030, voxel=0.022)
            around = surface(trunk)
            winding = muscles(around, Vector((0, 0, 0)), 1.0, 0.10, 0.82, 26, 0.060, 40)
            rough_up(merge([trunk] + winding, soft=0.016, voxel=0.018, stuff=MUSCLE), 0.020, 0.13, seed=5)
            # Plates of shell lie over one another like those of a crab.
            for count, far, high, size, tilt, first in ((9, 0.86, 0.34, (0.66, 0.15, 0.62), -46, 5), (7, 0.62, 0.62, (0.60, 0.13, 0.50), -60, 28)):
                for i, way in ways(count, first):
                    own = 1 + 0.12 * math.sin(i * 2.9 + count)
                    shell = carapace(tuple(v * own for v in size), at=way * far + Vector((0, high + 0.03 * math.sin(i * 4), 0)), turn=(tilt, math.degrees(math.atan2(way.x, way.z)) + 180, 6 * math.sin(i * 3.3)),
                                     thick=0.022, ribs=5, lip=0.35, keel=0.12, teeth=0.09, stuff=SHELL)
                    rough_up(shell, 0.010, 0.09, seed=i + count)
        with skin("ribs"):
            lines = [rib(way, 1.10, 1.46 + 0.10 * math.sin(i * 2.0), 3.22 + 0.10 * math.sin(i * 3.0), 0.150, 0.14, lean=0.16 * math.sin(i * 1.7)) for i, way in ways(6, 30)]
        with skin("sinews"):
            # What holds the heart between its ribs, and flesh that creeps up on them.
            for i, line in enumerate(lines):
                # Fingers of flesh climb each rib, some higher than others.
                parts = []
                for k in range(7):
                    ahead = (along(line, 0.3) - line[0]).normalized()
                    side = ahead.orthogonal().normalized()
                    climb = 0.20 + 0.15 * abs(math.sin(i * 2.3 + k * 1.9))
                    points = []
                    for step in range(6):
                        part = step / 5
                        angle = k * math.tau / 7 + part * 0.9 * math.sin(i + k)
                        around_it = side * math.cos(angle) + ahead.cross(side) * math.sin(angle)
                        points.append(along(line, climb * part) + around_it * (0.150 - 0.035 * part) + Vector((0, -0.08 * (1 - part), 0)))
                    parts.append(horn(points, 0.085, tip=0.012, sides=12))
                for k, part in enumerate((0.22, 0.36, 0.47, 0.60, 0.72, 0.84)):
                    start = along(line, part)
                    lean = Vector((math.sin(i * 3 + k * 2.2), 0.6 * math.cos(i + k * 1.7), math.cos(i * 2 + k))) * 0.30
                    end, out = near(start * 0.75 + Vector((0, start.y * 0.25 - (0.25 if part > 0.5 else -0.05), 0)) + lean)
                    if (end - start).length > 1.15:
                        continue
                    thick = 0.034 + 0.016 * math.sin(i * 5 + k * 3)
                    sag = start.lerp(end, 0.5) + Vector((0, -0.06, 0))
                    parts.append(horn([start, start.lerp(sag, 0.6), sag], thick * 1.9, tip=thick * 0.62, sides=14))
                    parts.append(horn([end - out * 0.05, end.lerp(sag, 0.5), sag], thick * 2.3, tip=thick * 0.62, sides=14))
                    parts.append(ring(0.115 * (1 - part * 0.55), thick * 0.9, at=start, sides=24))
                rough_up(merge(parts, soft=0.012, voxel=0.012, stuff=SINEW), 0.008, 0.06, seed=i)

wear_size(1.4)
skeleton("../models/root.model")
with asset("root", triangles=20000):
    with bone("beat"):
        with skin("flesh"):
            bulb = [ball((0.88, 1.05, 0.88), at=(0, 1.45, 0)), ball((0.62, 0.60, 0.62), at=(0, 1.02, 0)), ball((0.55, 0.50, 0.55), at=(0.10, 1.82, 0.06))]
            for i, way in ways(5, 40):
                bulb.append(hose([way * 0.26 + Vector((0, 0.80, 0)), way * 0.45 + Vector((0, 1.22, 0)), way * 0.40 + Vector((0, 1.72, 0)), way * 0.10 + Vector((0, 1.98, 0))], 0.032, sides=12, smooth=8))
            body = merge(bulb, soft=0.030, voxel=0.016)
            near = surface(body)
            grown = muscles(near, Vector((0, 0, 0)), 0.60, 0.82, 2.02, 18, 0.046, 85)
            grown += veins(near, [((0.3, 1.8, 0.3), (0.1, -1, 0.2)), ((-0.35, 1.7, -0.2), (0.2, -1, -0.1)), ((0.1, 1.2, 0.5), (-0.7, 0.4, 0)), ((0.4, 1.7, -0.3), (0, -1, 0.3))], 0.028, seed=4)
            whole = rough_up(merge([body] + grown, soft=0.011, voxel=0.011, stuff=FLESH), 0.008, 0.09, seed=1)
            near = surface(whole)
            for i, (at, many) in enumerate((((0.30, 1.85, 0.30), 9), ((-0.38, 1.75, -0.12), 8), ((0.10, 1.05, 0.40), 9))):
                blisters(near, at, many, 0.070, 0.13, i * 1.7, GLOW)
            for i, (x, y, z, w) in enumerate(((0.0, 1.56, -0.36, 0.36), (0.33, 1.36, 0.20, 0.32), (-0.33, 1.42, 0.20, 0.32))):
                rough_up(ball((w, w * 1.3, w), at=(x, y, z), stuff=GLOW), 0.008, 0.07, seed=i)
    with bone("root"):
        with skin("base"):
            parts = [lathe([(0.50, 0.0), (0.46, 0.20), (0.34, 0.45), (0.30, 0.80), (0.36, 0.96), (0, 1.0)], sides=40, round=0)]
            for i, way in ways(6, 10):
                parts += foot(way, 0.26, 0.86, 0.135, 0.30, i + 2)
            trunk = merge(parts, soft=0.020, voxel=0.013)
            winding = muscles(surface(trunk), Vector((0, 0, 0)), 0.55, 0.06, 0.94, 15, 0.034, 70)
            rough_up(merge([trunk] + winding, soft=0.010, voxel=0.010, stuff=MUSCLE), 0.010, 0.07, seed=7)
            for count, far, high, size, tilt, first in ((7, 0.42, 0.25, (0.50, 0.11, 0.46), -58, 15), (6, 0.33, 0.54, (0.46, 0.10, 0.42), -72, 40)):
                for i, way in ways(count, first):
                    shell = carapace(size, at=way * far + Vector((0, high + 0.02 * math.sin(i * 4), 0)), turn=(tilt, math.degrees(math.atan2(way.x, way.z)) + 180, 7 * math.sin(i * 3.3)),
                                     thick=0.013, ribs=5, lip=0.35, keel=0.12, teeth=0.09, stuff=SHELL)
                    rough_up(shell, 0.005, 0.06, seed=i + count)
            for i, way in ways(4, 45):
                rib(way, 0.44, 0.60, 2.12 + 0.07 * math.sin(i * 3), 0.066, 0.10, lean=0.05 * math.sin(i * 2.6))

wear_size(1.2)
skeleton("../models/womb.model")
with asset("womb", triangles=18000):
    with bone("root"):
        with skin("base"):
            bowl = [lathe([(0.78, 0.0), (0.80, 0.12), (0.70, 0.30), (0.62, 0.46), (0.52, 0.50), (0.46, 0.40), (0.40, 0.26), (0, 0.22)], sides=48, round=0)]
            for i, way in ways(7, 5):
                bowl += foot(way, 0.60, 0.98, 0.085, 0.14, i)
            bowl = merge(bowl, soft=0.020, voxel=0.013)
            near = surface(bowl)
            winding = muscles(near, Vector((0, 0, 0)), 0.95, 0.04, 0.50, 26, 0.034, 28)
            bowl = rough_up(merge([bowl] + winding, soft=0.010, voxel=0.011, stuff=MUSCLE), 0.010, 0.08, seed=4)
            near = surface(bowl)
            for i, way in ways(5, 20):
                blisters(near, way * 0.60 + Vector((0, 0.50, 0)), 6, 0.075, 0.10, i * 1.9, GLOW)
        with skin("ribs"):
            for i, way in ways(6, 0):
                rib(way, 0.66, 0.84, 1.36 + 0.10 * math.sin(i * 2.2), 0.075, 0.40, lean=0.05 * math.sin(i * 3.1))
            for i, way in ways(12, 15):
                plate = carapace((0.42, 0.08, 0.32), at=way * 0.735 + Vector((0, 0.24 + 0.06 * (i % 2), 0)), turn=(-62, math.degrees(math.atan2(way.x, way.z)) + 180, 0), ribs=3, lip=0.2, stuff=SHELL)
                rough_up(plate, 0.004, 0.05, seed=i)
    with bone("beat"), skin("eggs"):
        for i, (x, y, z, w, h) in enumerate(((0.0, 0.76, 0.02, 0.48, 0.74), (0.31, 0.62, -0.15, 0.37, 0.56), (-0.31, 0.64, -0.14, 0.38, 0.58), (0.23, 0.63, 0.31, 0.38, 0.57),
                                             (-0.22, 0.60, 0.31, 0.37, 0.52), (0.02, 0.55, -0.37, 0.33, 0.47), (0.0, 0.52, 0.45, 0.24, 0.34))):
            egg = lathe([(w / 2 * math.sin(math.pi * k / 16) * (1.12 - 0.24 * k / 16), y - h / 2 * math.cos(math.pi * k / 16)) for k in range(17)][0:1] +
                        [(max(0.0, w / 2 * math.sin(math.pi * k / 16) * (1.12 - 0.24 * k / 16)), y - h / 2 * math.cos(math.pi * k / 16)) for k in range(1, 16)] + [(0, y + h / 2)],
                        at=(x, 0, z), turn=(-z * 22, 0, x * -22) if i else (0, 0, 0), sides=36, round=0, stuff=EGG)
            egg["smooth"] = 1
            rough_up(egg, 0.007, 0.07, seed=i)
            for k, way in ways(4, i * 20):
                a = Vector((x, y - h * 0.40, z)) + way * w * 0.26
                hose([a, Vector((x, y - h * 0.12, z)) + way * w * 0.485, Vector((x, y + h * 0.20, z)) + way * w * 0.45], 0.016, sides=10, stuff=FLESH)

wear_size(0.8)
skeleton("../models/spiker.model")
with asset("spiker", triangles=18000):
    with bone("root"), skin("base"):
        parts = [lathe([(0.24, 0.0), (0.22, 0.10), (0.14, 0.28), (0.11, 0.55), (0.13, 0.78), (0.10, 0.88), (0, 0.90)], sides=32, round=0)]
        for i, way in ways(3, 0):
            parts.append(hose([way * 0.17 + Vector((0, 0.05, 0)), way.lerp(Vector((way.z, 0, -way.x)), 0.4) * 0.15 + Vector((0, 0.42, 0)), Vector((way.z, 0, -way.x)) * 0.10 + Vector((0, 0.84, 0))], 0.045, sides=14, smooth=8))
        for i, way in ways(6, 30):
            parts += foot(way, 0.12, 0.50, 0.075, 0.16, i)
        stem = merge(parts, soft=0.012, voxel=0.008)
        winding = muscles(surface(stem), Vector((0, 0, 0)), 0.32, 0.04, 0.84, 12, 0.022, 120)
        rough_up(merge([stem] + winding, soft=0.006, voxel=0.0065, stuff=MUSCLE), 0.005, 0.04, seed=2)
        for i in range(9):
            a = math.radians(i * 137.5)
            way, high = Vector((math.sin(a), 0, math.cos(a))), 0.14 + 0.065 * i
            shell = carapace((0.29, 0.07, 0.30), at=way * (0.185 - 0.055 * min(1, i / 4)) + Vector((0, high, 0)), turn=(-74, math.degrees(a) + 180, 0), thick=0.007, ribs=5, lip=0.4, keel=0.14, teeth=0.1, stuff=SHELL)
            rough_up(shell, 0.003, 0.035, seed=i)
    with bone("head"):
        with skin("head"):
            bulb = rough_up(merge([ball((0.42, 0.40, 0.44), at=(0, 1.02, 0.05)), ball((0.30, 0.28, 0.30), at=(0, 1.05, 0.20)), ball((0.24, 0.22, 0.20), at=(0, 0.88, 0.05))], soft=0.014, voxel=0.007, stuff=FLESH), 0.006, 0.05, seed=6)
            near = surface(bulb)
            for i in range(9):
                a = math.radians(40 * i + 12)
                way = Vector((math.sin(a), math.cos(a), 0))
                strand(near, [Vector((0, 1.03, -0.10)) + way * 0.17, Vector((0, 1.03, 0.05)) + way * 0.24, Vector((0, 1.03, 0.19)) + way * 0.15, Vector((0, 1.03, 0.32)) + way * 0.03], 0.024, 0.008, stuff=SINEW)
            for i, at in enumerate(((0.20, 1.10, 0.10), (-0.19, 1.06, 0.16))):
                blisters(near, at, 6, 0.042, 0.06, i * 2.1, GLOW)
            rough_up(ball((0.23, 0.23, 0.17), at=(0, 1.02, -0.150), stuff=GLOW), 0.004, 0.04, seed=1)
            throat = lathe([(0.105, 0), (0.150, 0.015), (0.155, 0.050), (0.120, 0.075), (0.100, 0.045), (0.105, 0)], at=(0, 1.02, -0.150), turn=(-90, 0, 0), sides=36, round=0.006, stuff=MUSCLE)
            rough_up(throat, 0.008, 0.045, seed=3)
        with skin("thorns"):
            # Two rows of thorns around the throat, and leaves of shell behind them.
            for count, near, out, ahead, thick, first in ((7, 0.155, 0.36, -0.40, 0.040, 0), (7, 0.185, 0.44, -0.16, 0.034, 25.7)):
                for i in range(count):
                    a = math.radians(first + 360 * i / count)
                    way = Vector((math.sin(a), math.cos(a), 0))
                    middle = Vector((0, 1.02, 0))
                    horn([middle + way * near + Vector((0, 0, -0.03)), middle + way * (near + out) * 0.56 + Vector((0, 0, ahead * 0.30)), middle + way * out + Vector((0, 0, ahead))], thick, tip=0.002, sides=16, rings=0.5, stuff=BONE)
            for i in range(6):
                a = math.radians(-100 + 40 * i)
                way = Vector((math.sin(a), math.cos(a), 0))
                horn([Vector((0, 1.04, 0.12)) + way * 0.15, Vector((0, 1.04, 0.24)) + way * 0.30, Vector((0, 1.06, 0.46)) + way * 0.37], 0.060, tip=0.003, sides=16, flat=0.35, rings=0.3, stuff=SHELL)
