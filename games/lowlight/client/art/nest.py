"""What the brood grows: heart, root, womb and spiker. Bones and spots are in the .model files of the same names."""

from das_art import *

FLESH = hide((0.23, 0.050, 0.048), under=(0.16, 0.030, 0.040), scale=0.050, wet=0.9, veins=1.0, spots=(0.10, 0.020, 0.028))
MUSCLE = hide((0.17, 0.045, 0.042), under=(0.22, 0.060, 0.040), scale=0.030, wet=0.7, veins=1.0)
GLOW = hide((0.62, 0.17, 0.030), under=(0.34, 0.05, 0.010), scale=0.045, wet=1.0, veins=1.0, glow=(1.0, 0.26, 0.05))
EGG = hide((0.52, 0.20, 0.060), under=(0.30, 0.06, 0.020), scale=0.028, wet=1.0, veins=1.0, glow=(0.60, 0.19, 0.045))
SHELL = chitin((0.034, 0.018, 0.022), edge=(0.30, 0.13, 0.08))
BONE = tusk((0.55, 0.46, 0.30), stain=(0.09, 0.030, 0.016))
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


def rib(way, near, wide, top, thick, end, lean=0.0):
    """A bone that stands in the ground and closes over what is inside, with knobs where it bends."""
    side = Vector((way.z, 0, -way.x)) * lean
    line = [way * near, way * wide * 0.97 + side * 0.5 + Vector((0, top * 0.30, 0)), way * wide + side + Vector((0, top * 0.55, 0)),
            way * wide * 0.66 + side + Vector((0, top * 0.86, 0)), way * end + side * 0.4 + Vector((0, top, 0))]
    horn(line, thick, tip=0.010, sides=20, rings=0.35, flat=0.82, stuff=BONE)
    lift = Vector((0, -0.03, 0))
    collar = lathe([(thick * 0.8, -0.10), (thick * 1.75, -0.04), (thick * 1.55, 0.09), (thick * 1.12, 0.17), (thick * 0.9, 0.18), (thick * 0.8, -0.10)],
                   at=line[0] + lift, sides=24, round=0.012, stuff=SHELL)
    rough_up(collar, 0.012, 0.08, seed=int(wide * 100))
    for part in (0.35, 0.70):
        at = line[1].lerp(line[2], part) if part < 0.5 else line[2].lerp(line[3], 0.35)
        out = way * thick * 0.8
        horn([at + out * 0.4, at + out * 1.8 + Vector((0, thick * 0.9, 0)), at + out * 2.3 + Vector((0, thick * 2.4, 0))], thick * 0.42, tip=0.003, sides=12, rings=0.4, stuff=BONE)


wear_size(2.2)
skeleton("../models/heart.model")
with asset("heart", triangles=30000):
    with bone("beat"):
        with skin("flesh"):
            chambers = [ball((1.80, 2.05, 1.70), at=(0, 1.66, 0)), ball((1.40, 1.15, 1.30), at=(-0.10, 1.16, 0.22))]
            for x, y, z, w, h in ((0.52, 2.08, -0.12, 1.05, 1.10), (-0.54, 2.00, -0.04, 1.00, 1.20), (0.34, 1.50, 0.52, 0.80, 1.10), (-0.40, 1.60, 0.50, 0.70, 0.90)):
                chambers.append(ball((w, h, w), at=(x, y, z)))
            # Great vessels that leave it at the top and dive back in.
            for a, b, c, thick in (((0.18, 2.45, 0.10), (0.34, 3.00, 0.20), (0.72, 2.50, 0.42), 0.150), ((-0.20, 2.45, 0.02), (-0.30, 2.96, -0.10), (-0.78, 2.35, -0.20), 0.135),
                                   ((0.0, 2.50, -0.12), (0.10, 2.90, -0.42), (0.26, 2.30, -0.72), 0.110)):
                chambers.append(hose([a, b, c], thick, sides=20, smooth=10))
            for i, way in ways(9, 12):
                low, high = way * (0.55 + 0.08 * math.sin(i * 4)) + Vector((0, 0.60, 0)), way * 0.86 + Vector((0, 1.10 + 0.2 * math.sin(i * 2.1), 0))
                chambers.append(hose([low, high, way * 0.83 + Vector((0, 1.75 + 0.25 * math.sin(i * 3.7), 0))], 0.050 + 0.018 * math.sin(i * 5), sides=14, smooth=8))
            rough_up(merge(chambers, soft=0.045, voxel=0.026, stuff=FLESH), 0.028, 0.22, seed=3)
        with skin("glow"):
            for i, (x, y, z, w, h, d) in enumerate(((0.42, 1.55, -0.62, 0.52, 0.66, 0.46), (-0.42, 1.52, -0.62, 0.50, 0.60, 0.46), (0.02, 2.12, -0.70, 0.46, 0.52, 0.44),
                                                    (0.12, 1.82, 0.82, 0.60, 0.70, 0.44), (0.0, 1.10, -0.60, 0.36, 0.40, 0.36))):
                sack = merge([ball((w, h, d), at=(x, y, z)), ball((w * 0.7, h * 0.6, d), at=(x * 1.1 + 0.05, y - h * 0.22, z * 1.02))], soft=0.02, voxel=0.018, stuff=GLOW)
                rough_up(sack, 0.012, 0.11, seed=i)
                # A lip of flesh holds each of them.
                out = Vector((x, (y - 1.65) * 0.6, z)).normalized()
                lip = lathe([(w * 0.44, -0.07), (w * 0.60, -0.02), (w * 0.57, 0.05), (w * 0.47, 0.06), (w * 0.42, 0.0), (w * 0.44, -0.07)], sides=36, round=0.012, stuff=MUSCLE)
                rough_up(lip, 0.016, 0.09, seed=i + 9)
                _place_out = Vector((x, y, z)) + out * 0.04
                lip.matrix_world = Matrix.Translation(_place_out) @ Vector((0, 1, 0)).rotation_difference(out).to_matrix().to_4x4() @ Matrix.Diagonal((1, 1, h / w, 1))
    with bone("root"):
        with skin("base"):
            parts = [lathe([(1.00, 0.0), (0.96, 0.18), (0.78, 0.42), (0.62, 0.66), (0.40, 0.80), (0, 0.84)], sides=48, round=0)]
            for i, way in ways(7, 25):
                parts += foot(way, 0.55, 1.62, 0.26, 0.34, i)
            rough_up(merge(parts, soft=0.035, voxel=0.022, stuff=SHELL), 0.026, 0.15, seed=5)
        with skin("ribs"):
            for i, way in ways(6, 30):
                rib(way, 1.10, 1.46 + 0.10 * math.sin(i * 2.0), 3.22 + 0.10 * math.sin(i * 3.0), 0.150, 0.14, lean=0.16 * math.sin(i * 1.7))

wear_size(1.4)
skeleton("../models/root.model")
with asset("root", triangles=16000):
    with bone("beat"):
        with skin("flesh"):
            bulb = [ball((0.88, 1.05, 0.88), at=(0, 1.45, 0)), ball((0.62, 0.60, 0.62), at=(0, 1.02, 0)), ball((0.55, 0.50, 0.55), at=(0.10, 1.82, 0.06))]
            for i, way in ways(5, 40):
                bulb.append(hose([way * 0.26 + Vector((0, 0.80, 0)), way * 0.45 + Vector((0, 1.22, 0)), way * 0.40 + Vector((0, 1.72, 0)), way * 0.10 + Vector((0, 1.98, 0))], 0.032, sides=12, smooth=8))
            rough_up(merge(bulb, soft=0.025, voxel=0.014, stuff=FLESH), 0.014, 0.12, seed=1)
            for i, (x, y, z, w) in enumerate(((0.0, 1.56, -0.36, 0.36), (0.33, 1.36, 0.20, 0.32), (-0.33, 1.42, 0.20, 0.32))):
                rough_up(ball((w, w * 1.3, w), at=(x, y, z), stuff=GLOW), 0.008, 0.07, seed=i)
    with bone("root"):
        with skin("base"):
            parts = [lathe([(0.50, 0.0), (0.46, 0.20), (0.34, 0.45), (0.30, 0.80), (0.36, 0.96), (0, 1.0)], sides=40, round=0)]
            for i, way in ways(6, 10):
                parts += foot(way, 0.26, 0.86, 0.135, 0.30, i + 2)
            rough_up(merge(parts, soft=0.020, voxel=0.013, stuff=SHELL), 0.014, 0.085, seed=7)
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
            rough_up(merge(bowl, soft=0.020, voxel=0.013, stuff=MUSCLE), 0.018, 0.10, seed=4)
        with skin("ribs"):
            for i, way in ways(6, 0):
                rib(way, 0.66, 0.84, 1.36 + 0.10 * math.sin(i * 2.2), 0.075, 0.40, lean=0.05 * math.sin(i * 3.1))
            for i, way in ways(12, 15):
                plate = carapace((0.30, 0.06, 0.24), at=way * 0.735 + Vector((0, 0.24 + 0.06 * (i % 2), 0)), turn=(-62, math.degrees(math.atan2(way.x, way.z)) + 180, 0), ribs=3, lip=0.2, stuff=SHELL)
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
                hose([a, Vector((x, y - h * 0.12, z)) + way * w * 0.485, Vector((x, y + h * 0.20, z)) + way * w * 0.45], 0.010, sides=10, stuff=FLESH)

wear_size(0.8)
skeleton("../models/spiker.model")
with asset("spiker", triangles=15000):
    with bone("root"), skin("base"):
        parts = [lathe([(0.24, 0.0), (0.22, 0.10), (0.14, 0.28), (0.11, 0.55), (0.13, 0.78), (0.10, 0.88), (0, 0.90)], sides=32, round=0)]
        for i, way in ways(3, 0):
            parts.append(hose([way * 0.17 + Vector((0, 0.05, 0)), way.lerp(Vector((way.z, 0, -way.x)), 0.4) * 0.15 + Vector((0, 0.42, 0)), Vector((way.z, 0, -way.x)) * 0.10 + Vector((0, 0.84, 0))], 0.045, sides=14, smooth=8))
        for i, way in ways(6, 30):
            parts += foot(way, 0.12, 0.50, 0.075, 0.16, i)
        rough_up(merge(parts, soft=0.012, voxel=0.008, stuff=SHELL), 0.008, 0.05, seed=2)
    with bone("head"):
        with skin("head"):
            rough_up(merge([ball((0.42, 0.40, 0.44), at=(0, 1.02, 0.05)), ball((0.30, 0.28, 0.30), at=(0, 1.05, 0.20)), ball((0.24, 0.22, 0.20), at=(0, 0.88, 0.05))], soft=0.014, voxel=0.008, stuff=FLESH), 0.008, 0.06, seed=6)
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
