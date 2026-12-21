"""What makes three rooms places where people were: the forum in the middle of the wheel, the greenhouse, and the laboratory."""

import random

import bpy

from das_art import *
from das_art import _new
from das_gear import *


CREAM = paint((0.50, 0.47, 0.40), rough=0.42, wear=0.45, dirt=0.7)
CLEAN = paint((0.60, 0.63, 0.64), rough=0.30, wear=0.25, dirt=0.45)
DARK = paint((0.040, 0.044, 0.050), rough=0.45, wear=0.5, dirt=0.5)
WOOD = stone((0.20, 0.105, 0.050), rough=0.55)
STEEL = bare((0.42, 0.42, 0.44), rough=0.30, brushed="Y")
WORN = bare((0.20, 0.20, 0.21), rough=0.40, dirt=0.6)
BRASS = bare((0.55, 0.34, 0.14), rough=0.28, dirt=0.35)
RUBBER = plastic((0.022, 0.022, 0.024), rough=0.7)
PAD = cloth((0.16, 0.055, 0.040), dirt=0.6, folds=0.8)
SOIL = stone((0.050, 0.034, 0.022), rough=0.95)
LEAF = plastic((0.040, 0.150, 0.028), rough=0.38, dirt=0.25)
LEAF_2 = plastic((0.085, 0.190, 0.032), rough=0.42, dirt=0.25)
DEAD = plastic((0.150, 0.085, 0.030), rough=0.7, dirt=0.4)
STEM = plastic((0.060, 0.110, 0.030), rough=0.5, dirt=0.3)
PANE = glass((0.012, 0.020, 0.028), rough=0.05)
FLESH = hide((0.125, 0.026, 0.028), under=(0.20, 0.052, 0.036), scale=0.050, wet=0.9, veins=1.0, spots=(0.085, 0.018, 0.026))
WARM = light((1.0, 0.76, 0.46), 1.0)
SKY = light((0.35, 0.72, 1.0), 0.9)
POD = light((0.18, 1.0, 0.62), 0.85)
AMBER = light((1.0, 0.42, 0.06), 1.0)
SIDES = (-1, 1)


def leaf(at, way, long, wide, droop, stuff, share):
    """One leaf that bends down towards its tip, with a fold along its middle."""
    way = Vector(way).normalized()
    side = way.cross(Vector((0, 1, 0))).normalized()
    rows = []
    for i in range(5):
        part = i / 4
        middle = Vector(at) + way * long * part + Vector((0, math.sin(part * 1.6) * long * 0.22 - droop * long * part * part, 0))
        half = wide * 0.5 * math.sin(math.pi * min(0.97, 0.10 + part * 0.90)) + 0.002
        rows.append((middle + side * half + Vector((0, half * 0.35, 0)), middle, middle - side * half + Vector((0, half * 0.35, 0))))
    share.setdefault(id(stuff), (stuff, []))[1].append(rows)


def grown(share):
    """All leaves of a plant as one mesh for each material, with a front and a back."""
    for stuff, all_rows in share.values():
        points, faces = [], []
        for rows in all_rows:
            for back in (0.0, -0.003):
                first = len(points)
                points.extend(point + Vector((0, back, 0)) for row in rows for point in row)
                for i in range(len(rows) - 1):
                    for k in range(2):
                        a = first + i * 3 + k
                        face = (a, a + 1, a + 4, a + 3)
                        faces.append(face if back == 0.0 else face[::-1])
        mesh = bpy.data.meshes.new("leaves")
        mesh.from_pydata([tuple(point) for point in points], [], faces)
        mesh.update()
        _new(mesh, stuff, None)


wear_size(1.6)
with asset("halo", triangles=26000):
    # It hung over the middle of the forum and told everybody the time, the way and the news. One side of it has come down.
    with skin("ring"):
        outer = tube(2.75, 0.42, at=(0, 1.55, 0), turn=(4, 0, 7), hole=2.42, sides=72, round=0.05, steps=3, stuff=CREAM)
        rough_up(outer, 0.012, 0.5, seed=4, levels=1, detail=2)
        ring(2.40, 0.045, at=(0, 1.55, 0), turn=(4, 0, 7), sides=72, stuff=WARM)
        ring(2.585, 0.050, at=(0, 1.33, 0), turn=(4, 0, 7), flat=0.6, sides=72, stuff=WARM)
        for i in range(18):
            a = math.radians(i * 20)
            at = turned((math.sin(a) * 2.58, 0.235, math.cos(a) * 2.58), (4, 0, 7)) + Vector((0, 1.55, 0))
            box((0.10, 0.07, 0.30), at=at, turn=(4, i * 20, 7), round=0.014, stuff=WORN)
    with skin("screens"):
        # Four screens that look to all sides, one of them torn off its hinge.
        for i in range(4):
            a = i * 90 + 45
            low = i == 2
            tilt = (-16, a, 24 if low else 0)
            way = turned((0, 0, -1), (0, a, 0))
            at = way * (1.12 if not low else 1.30) + Vector((0, 0.95 if not low else 0.45, 0))
            shell = box((1.75, 1.02, 0.13), at=at, turn=tilt, round=0.035, steps=3, stuff=DARK)
            front = turned((0, 0, -0.068), tilt)
            box((1.58, 0.86, 0.012), at=at + front, turn=tilt, round=0.006, stuff=PANE)
            for k, long in enumerate((1.05, 0.62, 0.84, 0.40)):
                if low and k > 1:
                    continue
                line = turned((-0.72 + long / 2, 0.30 - k * 0.15, -0.078), tilt)
                box((long, 0.050, 0.008), at=at + line, turn=tilt, round=0.003, stuff=SKY if k else WARM)
            if not low:
                ring(0.15, 0.012, at=at + turned((0.52, -0.12, -0.080), tilt), turn=(90 - 16, a, 0), flat=0.4, sides=32, stuff=SKY)
            limb((0, 1.75, 0), at + Vector((0, 0.30, 0)), 0.030, sides=12, stuff=WORN)
    with skin("hub"):
        lathe([(0, 1.40), (0.26, 1.40), (0.34, 1.50), (0.34, 2.05), (0.22, 2.18), (0.10, 2.20), (0.10, 2.9), (0, 2.9)], sides=40, round=0.02, stuff=CREAM)
        for i in range(6):
            a = math.radians(i * 60 + 8)
            end = turned((math.sin(a) * 2.58, 0.24, math.cos(a) * 2.58), (4, 0, 7)) + Vector((0, 1.55, 0))
            if i == 4:
                hose([end, end + Vector((0.1, -0.6, 0.0)), end + Vector((0.0, -1.3, 0.1))], 0.016, stuff=RUBBER)
                continue
            limb((math.sin(a) * 0.12, 2.86, math.cos(a) * 0.12), end, 0.011, sides=10, stuff=STEEL)
        rng = random.Random(3)
        for i in range(9):
            a, far = rng.uniform(0, math.tau), rng.uniform(0.3, 1.7)
            top = Vector((math.sin(a) * 0.25, 1.9, math.cos(a) * 0.25))
            out = Vector((math.sin(a) * far, 1.35 - rng.uniform(0.0, 0.8), math.cos(a) * far))
            hose([top, top.lerp(out, 0.5) + Vector((0, 0.12, 0)), out, out + Vector((0.05, -rng.uniform(0.2, 0.7), 0.03))], rng.choice((0.010, 0.016, 0.022)), stuff=RUBBER)
        # What came in with the ice has begun to climb down it.
        roots_ = [horn([(0.2 * math.sin(k), 2.7, 0.2 * math.cos(k)), (0.36 * math.sin(k + 0.5), 2.0, 0.36 * math.cos(k + 0.5)), (0.6 * math.sin(k + 1.0), 1.35, 0.6 * math.cos(k + 1.0)), (1.1 * math.sin(k + 1.3), 1.05, 1.1 * math.cos(k + 1.3))], 0.075, tip=0.012, sides=10) for k in (0.2, 1.5, 2.6, 4.4)]
        rough_up(merge(roots_, soft=0.012, voxel=0.018, stuff=FLESH), 0.022, 0.12, seed=2)

wear_size(1.1)
with asset("forum-seat", triangles=24000):
    # A bench of wood that bends around a bed of plants. Nobody has watered it for months.
    bed = box((4.3, 0.72, 0.74), at=(0, 0.36, 0.20), round=0.07, steps=3, stuff=CREAM)
    rough_up(bed, 0.010, 0.5, seed=8, levels=1, detail=2)
    cut(bed, box((4.06, 0.3, 0.52), at=(0, 0.68, 0.22), round=0.03))
    soil = box((4.06, 0.16, 0.52), at=(0, 0.58, 0.22), round=0.03, stuff=SOIL)
    rough_up(soil, 0.05, 0.16, seed=5, levels=4)
    for i in range(6):
        gone = i == 3
        z = -0.24 - i * 0.090
        plank = box((4.2 if not gone else 2.3, 0.045, 0.078), at=(0 if not gone else -0.95, 0.455, z), turn=(0, 0, 0 if not gone else 1.6), round=0.012, stuff=WOOD)
        rough_up(plank, 0.006, 0.25, seed=i, levels=1, detail=2)
    for i in range(3):
        plank = box((4.2, 0.075, 0.035), at=(0, 0.60 + i * 0.11, -0.185 + i * 0.022), turn=(-12, 0, 0), round=0.010, stuff=WOOD)
        rough_up(plank, 0.006, 0.25, seed=i + 9, levels=1, detail=2)
    for x in (-1.9, -0.65, 0.65, 1.9):
        pipe([(x, 0.02, -0.66), (x, 0.42, -0.70), (x, 0.42, -0.20)], 0.022, bend=0.06, sides=14, stuff=WORN)
        box((0.10, 0.02, 0.16), at=(x, 0.012, -0.66), round=0.005, stuff=WORN)
    box((4.1, 0.02, 0.03), at=(0, 0.055, -0.18), round=0.005, stuff=WARM)
    bag((1.25, 0.572, -0.46), 0.52, 0.12, PAD, turn=14, seed=6)
    tube(0.040, 0.13, at=(-1.30, 0.545, -0.52), sides=28, round=0.010, stuff=CLEAN)
    with skin("plants"):
        rng, share = random.Random(12), {}
        for i in range(26):
            at = Vector((rng.uniform(-1.95, 1.95), 0.62, rng.uniform(0.04, 0.40)))
            dead = rng.random() < 0.45
            for k in range(rng.randint(5, 9)):
                a = rng.uniform(0, math.tau)
                leaf(at, (math.sin(a), rng.uniform(0.6, 2.2), math.cos(a)), rng.uniform(0.28, 0.62), rng.uniform(0.05, 0.12), rng.uniform(0.2, 0.9), DEAD if dead else rng.choice((LEAF, LEAF_2)), share)
        grown(share)

wear_size(2.0)
with asset("canopy", triangles=30000):
    # Hangs from the glass of the greenhouse: a frame for lamps and water, long since lost to vines. Its top is at 0.
    with skin("frame"):
        for x in SIDES:
            pipe([(x * 0.8, -0.55, -2.3), (x * 0.8, -0.60, 2.3)], 0.030, bend=0.05, sides=12, stuff=STEEL)
            for z in (-2.1, 2.1):
                limb((x * 0.8, -0.56, z), (x * 0.7, 0.0, z), 0.008, sides=8, stuff=WORN)
        for z in (-2.0, -0.7, 0.7, 2.0):
            limb((-0.8, -0.56, z), (0.8, -0.58, z), 0.022, sides=10, stuff=STEEL)
            lathe([(0, -0.74), (0.05, -0.72), (0.03, -0.60), (0, -0.60)], at=(0, 0, z), sides=16, round=0.004, stuff=BRASS)
        hose([(0.0, 0.0, -2.2), (0.05, -0.4, -2.1), (0.0, -0.62, -1.6), (0.0, -0.60, 0.0), (0.0, -0.62, 1.9)], 0.024, stuff=RUBBER)
    with skin("vines"):
        rng, share = random.Random(31), {}
        for i in range(30):
            top = Vector((rng.choice((-0.8, 0.8, rng.uniform(-0.8, 0.8))), -0.56, rng.uniform(-2.3, 2.3)))
            long = rng.choice((0.7, 1.2, 1.8, 2.6, 3.1)) * rng.uniform(0.8, 1.1)
            points = [top + Vector((rng.uniform(-0.10, 0.10) * k, -long * k / 5, rng.uniform(-0.10, 0.10) * k)) for k in range(6)]
            hose(points, 0.009 if i % 3 else 0.016, sides=6, stuff=STEM)
            for k in range(int(long * 11)):
                part = rng.uniform(0.02, 1.0) * 4.99
                at = points[int(part)].lerp(points[int(part) + 1], part % 1)
                a = rng.uniform(0, math.tau)
                leaf(at, (math.sin(a), rng.uniform(-0.6, 0.2), math.cos(a)), rng.uniform(0.12, 0.27), rng.uniform(0.07, 0.15), rng.uniform(0.3, 1.0), DEAD if rng.random() < 0.12 else rng.choice((LEAF, LEAF, LEAF_2)), share)
            if i % 4 == 0:
                # Something else has learned to grow here, and it shines.
                ball((0.085, 0.13, 0.085), at=points[-1] + Vector((0, -0.05, 0)), sides=16, stuff=POD)
                for k in range(4):
                    a = k * 1.57
                    leaf(points[-1] + Vector((0, 0.03, 0)), (math.sin(a), -1.2, math.cos(a)), 0.17, 0.08, 0.2, LEAF, share)
        grown(share)

with asset("fern", triangles=20000):
    # As high as a person, and wide. It broke out of its bed and grows from the floor.
    rng, share = random.Random(17), {}
    root = [ball((0.62, 0.24, 0.58), at=(0, 0.05, 0), sides=20)]
    root += [horn([(0, 0.10, 0), (math.sin(k * 1.1) * 0.5, 0.10, math.cos(k * 1.1) * 0.5), (math.sin(k * 1.1 + 0.2) * 0.95, -0.03, math.cos(k * 1.1 + 0.2) * 0.95)], 0.07, tip=0.012, sides=8) for k in range(6)]
    rough_up(merge(root, soft=0.012, voxel=0.016, stuff=WOOD), 0.03, 0.10, seed=1)
    for i in range(17):
        a, long, high = i * 2.4 + rng.uniform(-0.2, 0.2), rng.uniform(0.8, 1.35), rng.uniform(0.5, 1.7)
        way = Vector((math.sin(a), 0, math.cos(a)))
        points = [Vector((0, 0.12, 0)), way * long * 0.25 + Vector((0, high * 0.7, 0)), way * long * 0.65 + Vector((0, high, 0)), way * long + Vector((0, high * 0.72, 0))]
        hose(points, 0.013, sides=7, stuff=STEM)
        side = way.cross(Vector((0, 1, 0)))
        for k in range(15):
            part = (0.22 + 0.78 * k / 14) * 2.99
            at = points[int(part)].lerp(points[int(part) + 1], part % 1)
            size = 0.34 * math.sin(math.pi * (0.15 + 0.80 * k / 14)) + 0.05
            for s in SIDES:
                leaf(at, side * s + way * 0.55 + Vector((0, 0.10, 0)), size, 0.075, 0.45, DEAD if i % 6 == 5 else (LEAF if i % 2 else LEAF_2), share)
    for k in range(5):
        a = k * 1.3 + 0.4
        at = Vector((math.sin(a) * 0.36, 0.0, math.cos(a) * 0.36))
        hose([at, at + Vector((0.02, 0.16, 0)), at + Vector((0.05, 0.28 + 0.05 * k, 0.02))], 0.010, sides=7, stuff=STEM)
        ball((0.07, 0.09, 0.07), at=at + Vector((0.05, 0.32 + 0.05 * k, 0.02)), sides=14, stuff=POD)
    grown(share)

wear_size(0.8)
with asset("lab-bench", triangles=30000):
    # Two people worked here, and left in a hurry.
    top = box((3.6, 0.06, 0.86), at=(0, 0.93, 0), round=0.012, stuff=CLEAN)
    for x in (-1.25, 1.25):
        body = box((1.00, 0.84, 0.74), at=(x, 0.46, 0.02), round=0.015, stuff=CLEAN)
        for y in (0.24, 0.50, 0.74):
            recess(body, (0, 0, -1), (x, y, -0.35), 0.86, 0.20, deep=0.012, stuff=CLEAN)
            pipe([(x - 0.16, y + 0.03, -0.35), (x - 0.16, y + 0.03, -0.39), (x + 0.16, y + 0.03, -0.39), (x + 0.16, y + 0.03, -0.35)], 0.007, bend=0.015, sides=8, stuff=STEEL)
    box((3.5, 0.58, 0.03), at=(0, 1.22, 0.40), round=0.008, stuff=DARK)
    box((3.4, 0.03, 0.26), at=(0, 1.50, 0.30), round=0.006, stuff=STEEL)
    box((3.3, 0.022, 0.05), at=(0, 1.478, 0.22), round=0.005, stuff=SKY)
    with skin("tools"):
        rng = random.Random(8)
        # A microscope.
        box((0.22, 0.045, 0.28), at=(-1.2, 0.985, -0.06), round=0.015, stuff=DARK)
        pipe([(-1.2, 1.0, 0.05), (-1.2, 1.34, 0.07), (-1.2, 1.38, -0.05)], 0.028, bend=0.06, sides=16, stuff=CLEAN)
        tube(0.032, 0.20, at=(-1.2, 1.24, -0.07), sides=24, round=0.006, stuff=DARK)
        tube(0.022, 0.16, at=(-1.2, 1.43, -0.11), turn=(-38, 0, 0), sides=20, round=0.005, stuff=DARK)
        box((0.14, 0.012, 0.18), at=(-1.2, 1.10, -0.05), round=0.003, stuff=STEEL)
        box((0.05, 0.10, 0.05), at=(-1.2, 1.05, 0.02), round=0.008, stuff=DARK)
        # Two screens, one fallen on its face.
        for x, turn in ((0.05, (-6, 8, 0)), (0.72, (-64, -20, 6))):
            y = 1.23 if turn[0] > -30 else 1.02
            box((0.54, 0.36, 0.035), at=(x, y, 0.10 if turn[0] > -30 else -0.05), turn=turn, round=0.010, stuff=DARK)
            at = Vector((x, y, 0.10 if turn[0] > -30 else -0.05))
            box((0.50, 0.32, 0.006), at=at + turned((0, 0, -0.019), turn), turn=turn, round=0.003, stuff=PANE)
            if turn[0] > -30:
                for k, long in enumerate((0.34, 0.20, 0.40, 0.28, 0.12)):
                    box((long, 0.014, 0.004), at=at + turned((-0.22 + long / 2, 0.11 - k * 0.045, -0.023), turn), turn=turn, round=0.001, stuff=POD)
                limb((x, 0.96, 0.18), (x, 1.12, 0.13), 0.018, sides=12, stuff=WORN)
        # A centrifuge.
        lathe([(0, 0.96), (0.19, 0.96), (0.21, 1.00), (0.20, 1.16), (0.15, 1.21), (0, 1.22)], at=(1.42, 0, 0.02), sides=36, round=0.010, stuff=CLEAN)
        ring(0.12, 0.010, at=(1.42, 1.215, 0.02), sides=32, stuff=WORN)
        box((0.10, 0.03, 0.012), at=(1.42, 1.06, -0.19), round=0.003, stuff=AMBER)
        # Flasks and tubes, some with what they were after.
        for i in range(11):
            x, z = rng.uniform(-0.86, -0.28), rng.uniform(-0.28, 0.26)
            wide, high = rng.uniform(0.025, 0.055), rng.uniform(0.10, 0.22)
            lathe([(0, 0.96), (wide, 0.96), (wide * 1.05, 0.98), (wide * 0.9, 0.96 + high * 0.5), (0.014, 0.96 + high * 0.75), (0.014, 0.96 + high), (0, 0.96 + high)], at=(x, 0, z), sides=20, round=0.002, stuff=PANE)
            if i % 2 == 0:
                lathe([(0, 0.965), (wide * 1.07, 0.968), (wide * 1.07, 0.975 + high * 0.22), (0, 0.98 + high * 0.22)], at=(x, 0, z), sides=20, round=0.001, stuff=POD if i % 4 else AMBER)
        for i in range(14):
            high = rng.uniform(0.12, 0.24)
            box((rng.uniform(0.03, 0.10), high, 0.18), at=(-1.55 + i * 0.105, 1.513 + high / 2, 0.30), turn=(0, 0, rng.uniform(-4, 4)), round=0.004, stuff=rng.choice((PAD, CLEAN, DARK, BRASS)))
        for i in range(7):
            box((0.21, 0.002, 0.29), at=(rng.uniform(0.2, 1.1), 0.963 + i * 0.002, rng.uniform(-0.28, 0.05)), turn=(0, rng.uniform(-50, 50), 0), round=0.0005, stuff=CREAM)
        limb((0.98, 1.50, 0.30), (1.10, 1.86, 0.10), 0.012, sides=10, stuff=WORN)
        lathe([(0, 0.04), (0.05, 0.04), (0.11, -0.05), (0.10, -0.05), (0.045, 0.03), (0, 0.03)], at=(1.12, 1.86, 0.06), turn=(24, 0, 10), sides=24, round=0.003, stuff=DARK)
        ball((0.07, 0.08, 0.07), at=(1.118, 1.850, 0.052), sides=14, stuff=WARM)

wear_size(1.2)
with asset("cell", triangles=34000):
    # A cell of thick glass on a machine. It was made to keep something in, and it has been opened from inside.
    base = box((2.3, 0.46, 2.3), at=(0, 0.23, 0), round=0.05, steps=3, stuff=CLEAN)
    rough_up(base, 0.010, 0.5, seed=6, levels=1, detail=2)
    for turn in range(4):
        way = turned((0, 0, -1), (0, turn * 90, 0))
        louvres(way * 1.15 + Vector((0, 0.20, 0)), way, 1.1, 4, stuff=WORN)
    lid = box((2.3, 0.40, 2.3), at=(0, 2.60, 0), round=0.05, steps=3, stuff=CLEAN)
    rough_up(lid, 0.010, 0.5, seed=7, levels=1, detail=2)
    for x in SIDES:
        for z in SIDES:
            box((0.15, 1.98, 0.15), at=(x * 1.02, 1.44, z * 1.02), round=0.020, stuff=DARK)
            bolts([(x * 1.02, y, z * 1.097) for y in (0.62, 1.10, 1.80, 2.26)], (0, 0, z), on=lid, size=0.020)
        pipe([(x * 0.7, 2.78, 0.9), (x * 0.7, 3.02, 0.9), (x * 0.7, 3.02, 0.2), (x * 0.4, 3.30, 0.2)], 0.055, bend=0.10, sides=20, stuff=STEEL)
    for z in (0.95, -0.95):
        box((1.9, 0.03, 0.05), at=(0, 2.385, z), round=0.006, stuff=POD)
    board = box((0.9, 0.17, 0.03), at=(0, 2.60, -1.16), round=0.010, stuff=DARK)
    words("DO NOT OPEN", at=(0, 2.60, -1.177), facing=(0, 0, -1), on=board, high=0.085, color=(0.95, 0.30, 0.10))
    box((0.34, 0.20, 0.16), at=(0.62, 0.46, -1.13), round=0.02, stuff=DARK)
    desk = box((0.50, 0.30, 0.10), at=(0.62, 0.62, -1.20), turn=(-24, 0, 0), round=0.015, stuff=DARK)
    box((0.42, 0.20, 0.012), at=(0.62, 0.635, -1.255), turn=(-24, 0, 0), round=0.004, stuff=AMBER)
    with skin("glass"):
        rng = random.Random(14)
        for turn in range(4):
            for i in range(7):
                x = -0.86 + i * 0.287
                full = turn == 2 or i in (0, 6)
                high = 1.90 if full and turn != 0 else rng.uniform(0.18, 0.85)
                out = [(-0.145, 0), (0.145, 0), (0.145, high * (1 if full else 0.72)), (0.03, high), (-0.145, high * (1 if full else 0.88))]
                plate(out, 0.030, at=turned((x, 0.47, -1.02), (0, turn * 90, 0)), turn=(0, turn * 90, 0), along="Z", round=0.002, stuff=PANE)
    with skin("nest"):
        # What it left: a skin that it has grown out of, on a bed of its own.
        lumps = [ball((1.5, 0.34, 1.4), at=(0, 0.48, 0.1), sides=24), ball((0.62, 0.95, 0.60), at=(0.05, 0.92, 0.25), turn=(14, 0, 10), sides=24)]
        for k in range(11):
            a = k * 0.571
            far = 1.05 if k % 3 else 1.5
            lumps.append(horn([(0.2 * math.sin(a), 0.75, 0.2 * math.cos(a) + 0.2), (0.6 * math.sin(a), 0.72 + 0.2 * (k % 2), 0.6 * math.cos(a)), (far * 0.8 * math.sin(a), 0.52, far * 0.8 * math.cos(a)), (far * math.sin(a + 0.2), 0.10 if far > 1.2 else 0.50, far * math.cos(a + 0.2))], 0.085, tip=0.014, sides=10))
        for k in range(6):
            a = k * 1.05
            lumps.append(horn([(0.22 * math.sin(a), 1.15, 0.25 + 0.22 * math.cos(a)), (0.36 * math.sin(a), 1.60, 0.25 + 0.36 * math.cos(a)), (0.30 * math.sin(a + 0.3), 2.05 - 0.12 * (k % 3), 0.25 + 0.3 * math.cos(a + 0.3))], 0.060, tip=0.008, sides=9))
        rough_up(merge(lumps, soft=0.016, voxel=0.016, stuff=FLESH), 0.026, 0.11, seed=9)
        for k in range(9):
            a = rng.uniform(0, math.tau)
            ball((0.10, 0.15, 0.10), at=(0.58 * math.sin(a), 0.625, 0.1 + 0.54 * math.cos(a)), sides=16, stuff=AMBER)
