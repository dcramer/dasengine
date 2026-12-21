"""The large things that tell the outer sectors apart: a ship, beds of plants, crucibles, a scanner, glass with something in it, a
telescope and freight containers. Each has its foot at 0 and is as large as its solid box in shared/src/map.rs."""

import random

from das_art import *

HULL = paint((0.42, 0.43, 0.43), rough=0.42, wear=0.55, dirt=0.7)
GREY = paint((0.20, 0.215, 0.23), rough=0.48, wear=0.5, dirt=0.65)
DARK = paint((0.040, 0.044, 0.050), rough=0.45, wear=0.5, dirt=0.5)
AMBER = paint((0.66, 0.30, 0.03), rough=0.5, wear=0.6, dirt=0.6)
CLEAN = paint((0.60, 0.63, 0.64), rough=0.30, wear=0.2, dirt=0.35)
RED = paint((0.36, 0.055, 0.035), rough=0.55, wear=0.65, dirt=0.75)
TEAL = paint((0.035, 0.17, 0.18), rough=0.5, wear=0.6, dirt=0.7)
STEEL = bare((0.42, 0.42, 0.44), rough=0.32, brushed="Y")
WORN = bare((0.20, 0.20, 0.21), rough=0.40, dirt=0.6)
BRASS = bare((0.55, 0.34, 0.14), rough=0.28, dirt=0.35)
SCORCHED = bare((0.10, 0.075, 0.065), rough=0.55, dirt=0.8)
RUBBER = plastic((0.022, 0.022, 0.024), rough=0.7)
PANE = glass((0.012, 0.020, 0.028), rough=0.05)
SOIL = stone((0.050, 0.034, 0.022), rough=0.95)
LEAF = plastic((0.045, 0.155, 0.030), rough=0.42, dirt=0.2)
LEAF_2 = plastic((0.090, 0.190, 0.035), rough=0.45, dirt=0.2)
LEAF_3 = plastic((0.120, 0.060, 0.090), rough=0.42, dirt=0.2)
BARK = stone((0.115, 0.075, 0.045), rough=0.9)
FABRIC = cloth((0.30, 0.36, 0.38), folds=0.4)
STAIN = cloth((0.18, 0.045, 0.035), folds=0.4)
FLESH = hide((0.125, 0.026, 0.028), under=(0.20, 0.052, 0.036), scale=0.060, wet=0.9, veins=1.0, spots=(0.085, 0.018, 0.026))
GROW = light((1.0, 0.30, 0.78), 1.0)
MELT = light((1.0, 0.34, 0.05), 1.0)
GREEN = light((0.25, 1.0, 0.62), 0.55)
COLD = light((0.62, 0.84, 1.0), 0.9)
LAMP = light((1.0, 0.78, 0.50), 1.0)
RED_LIGHT = light((1.0, 0.07, 0.03), 1.0)
SIDES = (-1, 1)
FRONT, BACK = (0, 0, -1), (0, 0, 1)

wear_size(3.0)
with asset("shuttle", triangles=30000):
    # A blunt ship for freight and people, 6 by 4 by 13 m. Its nose looks to -Z, and its ramp is down behind.
    body = plate([(-1.9, 1.0), (-2.2, 1.5), (-2.2, 2.7), (-1.5, 3.5), (1.5, 3.5), (2.2, 2.7), (2.2, 1.5), (1.9, 1.0)], 8.4, at=(0, 0, 0.9), along="Z", round=0.10, steps=3, stuff=HULL)
    nose = plate([(-5.1 + 1.8, 1.15), (-6.2, 1.55), (-6.35, 1.95), (-5.3, 2.75), (-4.1, 3.42), (-3.2, 3.5), (-3.2, 1.0)], 3.5, at=(0, 0, 0), along="X", round=0.16, steps=4, stuff=HULL)
    for side in SIDES:
        # Cheeks beside the nose.
        plate([(-5.7, 1.5), (-5.7, 2.0), (-4.9, 2.6), (-3.2, 2.8), (-3.2, 1.25), (-4.4, 1.25)], 0.42, at=(side * 1.92, 0, 0), along="X", round=0.10, steps=3, stuff=GREY)
    # The windows of the pilots, with frames.
    for i in range(4):
        x = (i - 1.5) * 0.78
        box((0.66, 0.80, 0.06), at=(x, 2.86, -5.10), turn=(-52, 0, 0), round=0.03, stuff=PANE)
        box((0.07, 0.98, 0.10), at=(x + 0.39, 2.86, -5.12), turn=(-52, 0, 0), round=0.015, stuff=DARK)
    for side in SIDES:
        box((0.06, 0.52, 0.95), at=(side * 1.78, 2.72, -4.1), turn=(0, 0, side * 6), round=0.03, stuff=PANE)
    # Seams, hatches and plates.
    for z in (-2.6, -0.9, 0.9, 2.7, 4.4):
        for side in SIDES:
            box((0.030, 1.16, 0.05), at=(side * 2.205, 2.10, z), round=0.006, stuff=DARK)
        box((3.0, 0.03, 0.05), at=(0, 3.505, z), round=0.006, stuff=DARK)
    door = box((0.06, 1.55, 1.05), at=(-2.21, 2.05, -1.75), round=0.04, stuff=AMBER)
    door = box((0.06, 1.55, 1.05), at=(2.21, 2.05, -1.75), round=0.04, stuff=AMBER)
    for side in SIDES:
        box((0.05, 0.40, 0.40), at=(side * 2.24, 2.45, -1.75), round=0.05, stuff=PANE)
        board = box((0.04, 0.72, 2.9), at=(side * 2.215, 2.10, 1.8), round=0.02, stuff=GREY)
        words("KESTREL 07", at=(side * 2.24, 2.10, 1.8), facing=(side, 0, 0), on=board, high=0.42, color=(0.85, 0.87, 0.88), worn=0.4)
        box((0.045, 0.16, 7.6), at=(side * 2.22, 1.50, 0.8), round=0.01, stuff=AMBER)
        # Engines on short wings, which turn to land.
        plate([(-1.6, 0), (1.4, 0), (1.0, 0.9), (-0.9, 0.9)], 0.24, at=(side * 2.2, 2.75, 2.7), turn=(0, 90, 90 * side), along="Z", round=0.05, stuff=GREY)
        for z in (3.6,):
            tube(0.62, 3.3, at=(side * 2.36, 2.85, z), along="Z", hole=0.48, sides=40, round=0.08, steps=3, stuff=HULL)
            tube(0.50, 0.9, at=(side * 2.36, 2.85, z + 1.45), along="Z", hole=0.36, sides=40, round=0.03, stuff=SCORCHED)
            tube(0.35, 0.2, at=(side * 2.36, 2.85, z + 1.1), along="Z", sides=32, round=0.02, stuff=COLD)
            for i in range(9):
                box((0.030, 0.42, 0.20), at=(side * 2.36 + 0.22 * math.sin(i * math.tau / 9), 2.85 + 0.22 * math.cos(i * math.tau / 9), z - 1.4), turn=(0, 0, -i * 40), round=0.005, stuff=WORN)
            ball((0.26, 0.26, 0.5), at=(side * 2.36, 2.85, z - 1.4), sides=24, stuff=DARK)
            for k in (-0.8, 0.5):
                band(0.63, 0.12, 0.03, at=(side * 2.36, 2.85, z + k), turn=(90, 0, 0), sides=40, stuff=AMBER)
        # Legs with wide feet.
        for z in (-3.4, 3.6):
            limb((side * 1.45, 1.2, z), (side * 1.95, 0.14, z), 0.13, 0.10, sides=20, stuff=STEEL)
            limb((side * 1.2, 1.1, z - 0.5), (side * 1.85, 0.35, z), 0.06, sides=12, stuff=DARK)
            plate([(-0.42, -0.30), (0.42, -0.30), (0.30, 0.30), (-0.30, 0.30)], 0.13, at=(side * 1.95, 0.07, z), turn=(90, 0, 0), along="Z", round=0.03, stuff=GREY)
        # A tail.
        plate([(3.3, 3.3), (5.4, 3.3), (5.9, 3.98), (4.9, 3.98)], 0.14, at=(side * 1.35, 0, 0), along="X", round=0.03, stuff=HULL)
        ball((0.12, 0.10, 0.16), at=(side * 1.35, 3.94, 5.4), sides=12, stuff=RED_LIGHT)
    # The open back: a dark hold with a lamp, and the ramp.
    box((3.3, 1.9, 0.10), at=(0, 2.1, 5.12), round=0.02, stuff=DARK)
    box((2.6, 0.07, 0.05), at=(0, 2.95, 5.18), round=0.01, stuff=LAMP)
    ramp = box((2.9, 0.12, 2.1), at=(0, 0.62, 5.6), turn=(32, 0, 0), round=0.02, stuff=GREY)
    for i in range(7):
        box((2.6, 0.03, 0.05), at=(0, 1.08 - i * 0.145, 4.86 + i * 0.245), turn=(32, 0, 0), round=0.005, stuff=WORN)
    # Tanks, pipes and vents on its back, and lamps before its nose.
    for side in SIDES:
        tube(0.24, 2.5, at=(side * 0.75, 3.60, 1.6), along="Z", sides=28, round=0.10, steps=3, stuff=BRASS)
        hose([(side * 0.75, 3.7, 0.3), (side * 0.6, 3.74, -0.4), (side * 0.3, 3.6, -1.0)], 0.05, sides=12, stuff=RUBBER)
        box((0.36, 0.18, 0.10), at=(side * 0.95, 1.72, -6.05), round=0.03, stuff=LAMP)
    louvres((0, 3.53, -1.6), (0, 1, 0), 1.7, 8, apart=0.10, stuff=DARK)
    limb((0.9, 3.5, -2.6), (0.9, 3.98, -2.3), 0.02, sides=8, stuff=STEEL)

wear_size(1.2)


LEAVES = {}


def leaf(at, way, long, wide, droop, stuff):
    """A leaf that bends down towards its tip. `leaves` joins all of one kind, since each by itself takes long to paint."""
    flat = Vector((way.x, 0, way.z)).normalized() if way.length else Vector((1, 0, 0))
    side = Vector((-flat.z, 0, flat.x))
    angle = math.degrees(math.atan2(flat.x, flat.z))
    outline = [(-0.02, 0), (-wide * 0.42, long * 0.30), (-wide * 0.5, long * 0.55), (-wide * 0.25, long * 0.85), (0, long), (wide * 0.25, long * 0.85), (wide * 0.5, long * 0.55), (wide * 0.42, long * 0.30), (0.02, 0)]
    LEAVES.setdefault(id(stuff), []).append(plate(outline, 0.008, at=at, turn=(90 + droop, angle, 0), along="Z", round=0, steps=1, stuff=stuff))


def leaves():
    for kind in LEAVES.values():
        join(kind)
    LEAVES.clear()


def plant(rng, at, high, kind):
    """One plant: big leaves, a bush with fruit, or a tall one tied to a string."""
    stuff = (LEAF, LEAF_2, LEAF_3)[kind]
    at = Vector(at)
    for i in range((9, 14, 12)[kind]):
        angle = rng.uniform(0, math.tau)
        way = Vector((math.sin(angle), 0, math.cos(angle)))
        up = rng.uniform(0.05, 1.0) * high if kind else rng.uniform(0.0, 0.25) * high
        long = (0.42, 0.24, 0.30)[kind] * rng.uniform(0.7, 1.25)
        leaf(at + Vector((0, up, 0)), way, long, long * (0.42, 0.55, 0.30)[kind], rng.uniform(-55, 5) if kind == 0 else rng.uniform(-30, 30), stuff)
    if kind:
        LEAVES.setdefault("stem", []).append(limb(at, at + Vector((rng.uniform(-0.05, 0.05), high, rng.uniform(-0.05, 0.05))), 0.012, 0.006, sides=6, stuff=LEAF))
    if kind == 1:
        for i in range(4):
            LEAVES.setdefault("fruit", []).append(ball([0.055] * 3, at=at + Vector((rng.uniform(-0.14, 0.14), rng.uniform(0.2, 0.9) * high, rng.uniform(-0.14, 0.14))), sides=8, stuff=RED))


with asset("planter", triangles=22000):
    rng = random.Random(5)
    # A long trough on legs with wet soil, pipes along it and lamps above.
    tub = box((1.5, 0.46, 5.9), at=(0, 0.62, 0), round=0.03, stuff=CLEAN)
    cut(tub, box((1.32, 0.3, 5.7), at=(0, 0.80, 0), round=0.02), round=0.01)
    soil = box((1.32, 0.12, 5.7), at=(0, 0.72, 0), round=0.0, stuff=SOIL)
    for z in (-2.7, 0, 2.7):
        for side in SIDES:
            box((0.09, 0.42, 0.09), at=(side * 0.62, 0.21, z), round=0.01, stuff=DARK)
            box((0.07, 1.72, 0.07), at=(side * 0.71, 1.68, z), round=0.01, stuff=STEEL)
        box((1.5, 0.08, 0.10), at=(0, 2.52, z), round=0.01, stuff=STEEL)
    for x in (-0.36, 0.36):
        box((0.30, 0.08, 5.6), at=(x, 2.46, 0), round=0.015, stuff=DARK)
        box((0.18, 0.02, 5.5), at=(x, 2.41, 0), round=0.004, stuff=GROW)
    for side in SIDES:
        pipe([(side * 0.80, 0.50, -2.9), (side * 0.80, 0.50, 2.9)], 0.035, bend=0.05, sides=10, stuff=TEAL)
        board = box((0.03, 0.22, 0.7), at=(side * 0.765, 0.66, 1.9), round=0.01, stuff=DARK)
        words("BED 12  IRRIGATION", at=(side * 0.785, 0.66, 1.9), facing=(side, 0, 0), on=board, high=0.05)
    for i in range(15):
        z = -2.6 + i * 0.37
        kind = 0 if i < 6 else (1 if i < 11 else 2)
        for x in (-0.40, 0.02, 0.42):
            plant(rng, (x + rng.uniform(-0.05, 0.05), 0.78, z + rng.uniform(-0.08, 0.08)), rng.uniform(0.5, 1.25) if kind else rng.uniform(0.25, 0.4), kind)
    leaves()

with asset("tree", triangles=20000, bend=60):
    # It broke its tub open and grew to the glass.
    rng = random.Random(23)
    lathe([(0, 0), (0.95, 0), (1.10, 0.10), (1.15, 0.70), (1.05, 0.72), (0.98, 0.62), (0, 0.60)], sides=14, round=0.03, stuff=GREY)
    ball((1.9, 0.30, 1.9), at=(0, 0.60, 0), sides=20, stuff=SOIL)
    trunk = [Vector((0, 0.5, 0)), Vector((0.10, 1.5, 0.06)), Vector((-0.08, 2.6, 0.12)), Vector((0.05, 3.7, 0.0)), Vector((0.0, 4.6, -0.05))]
    horn(trunk, 0.20, tip=0.07, sides=14, stuff=BARK)
    for i in range(7):
        a = i * 0.9
        horn([(0.10 * math.sin(a), 0.75, 0.10 * math.cos(a)), (0.55 * math.sin(a), 0.70, 0.55 * math.cos(a)), (1.05 * math.sin(a), 0.72, 1.05 * math.cos(a)), (1.18 * math.sin(a), 0.15, 1.18 * math.cos(a))], 0.07, tip=0.02, sides=8, stuff=BARK)
    ends = []
    for i in range(15):
        a, up = i * 2.4, 2.2 + i * 0.17
        far = rng.uniform(0.7, 1.05)
        tip = Vector((math.sin(a) * far, up + rng.uniform(0.3, 0.9), math.cos(a) * far))
        horn([(0, up, 0), (math.sin(a) * far * 0.5, up + 0.35, math.cos(a) * far * 0.5), tip], 0.05, tip=0.012, sides=7, stuff=BARK)
        ends.append(tip)
    for tip in ends + [Vector((0, 4.7, 0)), Vector((0.2, 5.1, 0.1))]:
        for k in range(26):
            at = tip + Vector((rng.gauss(0, 0.24), rng.gauss(0, 0.20), rng.gauss(0, 0.24)))
            at.y = min(at.y, 5.9)
            a = rng.uniform(0, math.tau)
            leaf(at, Vector((math.sin(a), 0, math.cos(a))), rng.uniform(0.20, 0.36), rng.uniform(0.10, 0.17), rng.uniform(-60, 25), rng.choice((LEAF, LEAF, LEAF_2)))
    # Vines that hang.
    for i in range(6):
        tip = rng.choice(ends)
        points = [tip, tip + Vector((0.04, -0.8, 0.02)), tip + Vector((-0.03, -1.6, 0.03))]
        hose(points, 0.010, sides=5, stuff=LEAF)
        for k in range(7):
            a = rng.uniform(0, math.tau)
            leaf(tip + Vector((0, -0.2 - k * 0.2, 0)), Vector((math.sin(a), 0, math.cos(a))), 0.13, 0.08, -40, LEAF_2)
    leaves()

wear_size(2.2)
with asset("crucible", triangles=18000):
    # A pot of molten metal in a frame that can tip it.
    lathe([(0, 1.0), (0.95, 1.0), (1.30, 1.25), (1.52, 2.0), (1.60, 3.3), (1.72, 3.4), (1.72, 3.65), (1.50, 3.65), (1.42, 3.3), (0, 3.25)], sides=56, round=0.04, steps=3, stuff=SCORCHED)
    lathe([(0, 3.40), (1.40, 3.40), (1.40, 3.44), (0, 3.44)], sides=40, round=0, stuff=MELT)
    for y in (1.75, 2.75):
        band(1.60 if y > 2 else 1.50, 0.20, 0.06, at=(0, y, 0), sides=56, stuff=WORN)
    # It runs out below, into a channel in front.
    box((0.62, 0.34, 1.9), at=(0, 0.44, -1.0), round=0.03, stuff=SCORCHED)
    box((0.36, 0.06, 1.86), at=(0, 0.60, -1.04), round=0.0, stuff=MELT)
    box((0.20, 0.46, 0.16), at=(0, 0.82, -0.30), round=0.02, stuff=MELT)
    for side in SIDES:
        tube(0.30, 0.42, at=(side * 1.72, 2.55, 0), along="X", sides=32, round=0.04, stuff=STEEL)
        for z in SIDES:
            limb((side * 1.82, 0.05, z * 1.35), (side * 1.82, 2.75, z * 0.16), 0.13, sides=14, stuff=AMBER)
        box((0.32, 0.12, 3.5), at=(side * 1.82, 0.06, 0), round=0.02, stuff=DARK)
        box((0.36, 2.5, 0.40), at=(side * 1.80, 4.25, 0.9), round=0.03, stuff=GREY)
        ring(0.44, 0.05, at=(side * 1.98, 2.55, 0), turn=(0, 0, 90), sides=36, stuff=AMBER)
    # A hood above it, with a chimney.
    lathe([(1.75, 4.6), (1.75, 4.8), (0.75, 5.35), (0.75, 5.58), (0.62, 5.58), (0.62, 5.3), (1.62, 4.72), (1.62, 4.6)], sides=48, round=0.02, stuff=WORN)
    box((3.9, 0.30, 0.30), at=(0, 5.40, 0.9), round=0.03, stuff=AMBER)
    sign = box((1.0, 0.34, 0.05), at=(0, 5.40, 0.72), round=0.01, stuff=DARK)
    words("1540 C", at=(0, 5.40, 0.69), facing=FRONT, on=sign, high=0.18)

with asset("conveyor", triangles=12000):
    rng = random.Random(8)
    box((1.25, 0.05, 6.8), at=(0, 0.95, 0), round=0.02, stuff=RUBBER)
    for side in SIDES:
        box((0.10, 0.26, 6.9), at=(side * 0.70, 0.93, 0), round=0.02, stuff=AMBER)
        for z in (-3.0, -1.0, 1.0, 3.0):
            box((0.10, 0.85, 0.12), at=(side * 0.68, 0.42, z), round=0.01, stuff=DARK)
            box((0.24, 0.05, 0.26), at=(side * 0.68, 0.025, z), round=0.01, stuff=DARK)
    for i in range(18):
        tube(0.055, 1.28, at=(0, 0.88, -3.3 + i * 0.388), along="X", sides=14, round=0.004, stuff=STEEL)
    for z in (-3.38, 3.38):
        tube(0.11, 1.26, at=(0, 0.90, z), along="X", sides=20, round=0.01, stuff=RUBBER)
    box((0.42, 0.42, 0.62), at=(0.46, 0.45, 2.1), round=0.03, stuff=GREY)
    for i in range(13):
        size = rng.uniform(0.16, 0.34)
        rock = box((size, size * 0.8, size * 1.1), at=(rng.uniform(-0.4, 0.4), 0.97 + size * 0.38, -2.9 + i * 0.46), turn=[rng.uniform(-30, 30) for _ in range(3)], round=0.03, stuff=stone((0.14, 0.10, 0.085), seed=i) if i % 3 else BRASS)

with asset("ingots", triangles=5000):
    for z in (-0.8, 0, 0.8):
        box((1.55, 0.10, 0.14), at=(0, 0.05, z), round=0.01, stuff=DARK)
    for row in range(4):
        for i in range(5 if row % 2 == 0 else 3):
            y = 0.22 + row * 0.235
            if row % 2 == 0:
                box((0.27, 0.22, 2.2), at=((i - 2) * 0.30, y, 0), round=0.03, stuff=STEEL if (i + row) % 3 else BRASS)
            else:
                box((1.48, 0.22, 0.60), at=(0, y, (i - 1) * 0.72), round=0.03, stuff=STEEL)

wear_size(1.0)
with asset("bed", triangles=9000):
    # For the sick. Straps, a stand with a bag, and what is left of whoever lay there.
    box((0.92, 0.10, 2.1), at=(0, 0.62, 0), round=0.02, stuff=CLEAN)
    box((0.86, 0.13, 2.0), at=(0, 0.73, 0), round=0.05, steps=3, stuff=FABRIC)
    box((0.62, 0.12, 0.40), at=(0, 0.83, 0.74), turn=(-8, 0, 0), round=0.05, steps=3, stuff=CLEAN)
    box((0.60, 0.012, 0.9), at=(0.05, 0.80, -0.30), turn=(0, 14, 0), round=0.003, stuff=STAIN)
    for z in (-0.5, 0.25):
        box((0.90, 0.025, 0.07), at=(0, 0.805, z), round=0.006, stuff=RUBBER)
        for side in SIDES:
            box((0.05, 0.08, 0.10), at=(side * 0.46, 0.76, z), round=0.01, stuff=STEEL)
    for side in SIDES:
        for z in (-0.85, 0.85):
            box((0.05, 0.58, 0.05), at=(side * 0.38, 0.32, z), round=0.01, stuff=STEEL)
            tube(0.06, 0.05, at=(side * 0.38, 0.06, z), along="X", sides=20, round=0.01, stuff=RUBBER)
        pipe([(side * 0.48, 0.68, -0.3), (side * 0.48, 0.95, -0.3), (side * 0.48, 0.95, 0.7), (side * 0.48, 0.68, 0.7)], 0.014, bend=0.05, sides=10, stuff=STEEL)
    pipe([(0.46, 0.05, 1.10), (0.46, 1.27, 1.10), (0.24, 1.27, 1.10)], 0.012, bend=0.03, sides=10, stuff=STEEL)
    box((0.13, 0.20, 0.04), at=(0.26, 1.14, 1.10), round=0.02, stuff=RED)
    screen = box((0.36, 0.26, 0.05), at=(-0.36, 1.12, 1.10), turn=(0, 0, 0), round=0.012, stuff=DARK)
    box((0.31, 0.21, 0.012), at=(-0.36, 1.12, 1.068), round=0.004, stuff=GREEN)
    box((0.03, 0.5, 0.03), at=(-0.36, 0.85, 1.12), round=0.005, stuff=DARK)

with asset("scanner", triangles=14000):
    # A great ring that looks into people, and the table that slides into it.
    tube(1.28, 1.05, at=(0, 1.42, 0.5), along="Z", hole=0.52, sides=64, round=0.14, steps=5, stuff=CLEAN)
    ring(0.60, 0.035, at=(0, 1.42, -0.04), turn=(90, 0, 0), sides=56, stuff=COLD)
    box((2.3, 0.34, 1.2), at=(0, 0.17, 0.5), round=0.05, stuff=GREY)
    box((0.70, 0.62, 1.7), at=(0, 0.36, -0.82), round=0.05, stuff=GREY)
    box((0.62, 0.08, 2.9), at=(0, 1.05, -0.25), round=0.03, steps=3, stuff=CLEAN)
    box((0.54, 0.06, 2.5), at=(0, 1.11, -0.25), round=0.03, steps=3, stuff=FABRIC)
    box((0.40, 0.45, 0.5), at=(0, 0.84, -0.9), round=0.03, stuff=DARK)
    for side in SIDES:
        box((0.24, 0.34, 0.03), at=(side * 0.92, 1.75, -0.045), turn=(0, 0, side * -20), round=0.01, stuff=DARK)
        box((0.19, 0.27, 0.012), at=(side * 0.92, 1.75, -0.066), turn=(0, 0, side * -20), round=0.004, stuff=GREEN if side < 0 else RED_LIGHT)
        hose([(side * 1.0, 0.3, 1.1), (side * 1.15, 0.5, 1.4), (side * 0.8, 0.06, 1.6), (side * 0.3, 0.05, 1.66)], 0.035, sides=10, stuff=RUBBER)
    board = box((1.1, 0.16, 0.03), at=(0, 2.48, -0.05), round=0.01, stuff=DARK)
    words("DEEP SCAN", at=(0, 2.48, -0.07), facing=FRONT, on=board, high=0.09)
    # Something was in it, and did not stay.
    rng = random.Random(4)
    roots = [horn([(0, 1.1, -0.2), (rng.uniform(-0.3, 0.3), 1.12 + rng.uniform(0, 0.3), 0.2), (math.sin(a) * 0.8, 1.42 + math.cos(a) * 0.8, 0.0 + rng.uniform(-0.10, 0.0))], 0.055, tip=0.012, sides=9) for a in [i * 0.8 for i in range(8)]]
    roots.append(ball((0.42, 0.22, 0.8), at=(0, 1.16, -0.35), sides=20))
    rough_up(merge(roots, soft=0.01, voxel=0.016, stuff=FLESH), 0.02, 0.10, seed=3)

with asset("tube", triangles=12000):
    # What they kept: a tube of glass on a machine, with light from below, and something curled up in it.
    lathe([(0, 0), (0.66, 0), (0.68, 0.06), (0.68, 0.46), (0.60, 0.56), (0, 0.56)], sides=40, round=0.02, stuff=GREY)
    lathe([(0, 2.50), (0.60, 2.50), (0.68, 2.60), (0.68, 2.86), (0.50, 2.98), (0, 2.98)], sides=40, round=0.02, stuff=GREY)
    lathe([(0, 0.57), (0.50, 0.57), (0.50, 0.59), (0, 0.59)], sides=32, round=0, stuff=GREEN)
    lathe([(0, 2.47), (0.50, 2.47), (0.50, 2.49), (0, 2.49)], sides=32, round=0, stuff=GREEN)
    for i in range(6):
        a = math.radians(i * 60 + 30)
        box((0.055, 2.0, 0.055), at=(math.sin(a) * 0.58, 1.53, math.cos(a) * 0.58), turn=(0, math.degrees(a), 0), round=0.01, stuff=STEEL)
    # The broken rest of the glass.
    for i in (0, 5):
        a = math.radians(i * 60)
        high = (0.5, 0.9, 1.9, 1.9, 1.9, 0.7)[i]
        plate([(-0.27, 0), (0.27, 0), (0.27, high * 0.75), (0.06, high), (-0.10, high * 0.8), (-0.27, high * 0.95)], 0.012, at=(math.sin(a) * 0.55, 0.57, math.cos(a) * 0.55), turn=(0, math.degrees(a), 0), along="Z", round=0, stuff=PANE)
    rng = random.Random(9)
    lumps = [ball((0.42, 0.62, 0.40), at=(0, 1.35, 0.02), turn=(12, 0, 8), sides=24), ball((0.28, 0.30, 0.34), at=(0.02, 1.74, -0.12), turn=(30, 0, 0), sides=20)]
    for i in range(6):
        a = i * 1.05
        lumps.append(horn([(0.10 * math.sin(a), 1.30, 0.10 * math.cos(a)), (0.32 * math.sin(a), 1.42, 0.32 * math.cos(a)), (0.36 * math.sin(a + 0.4), 1.00, 0.36 * math.cos(a + 0.4)), (0.16 * math.sin(a), 0.74, 0.16 * math.cos(a))], 0.055, tip=0.012, sides=9))
    for i in range(5):
        a = i * 1.3
        lumps.append(horn([(0.05 * math.sin(a), 1.8, 0.05 * math.cos(a)), (0.12 * math.sin(a), 2.15, 0.12 * math.cos(a)), (0.05 * math.sin(a), 2.46, 0.05 * math.cos(a))], 0.022, tip=0.010, sides=7))
    rough_up(merge(lumps, soft=0.02, voxel=0.012, stuff=FLESH), 0.015, 0.08, seed=5)
    panel = box((0.42, 0.24, 0.06), at=(0, 0.32, -0.67), round=0.012, stuff=DARK)
    words("SPECIMEN 4", at=(0, 0.36, -0.70), facing=FRONT, on=panel, high=0.05)
    box((0.10, 0.03, 0.02), at=(0.10, 0.26, -0.70), round=0.004, stuff=RED_LIGHT)

wear_size(2.0)
with asset("telescope", triangles=18000):
    # Brass and white, and older than the station. It looks up through the dome.
    lathe([(0, 0), (1.65, 0), (1.68, 0.05), (1.68, 0.22), (1.30, 0.30), (1.10, 0.42), (0, 0.42)], sides=56, round=0.02, stuff=GREY)
    ring(1.22, 0.04, at=(0, 0.38, 0), sides=56, stuff=BRASS)
    tube(0.55, 1.3, at=(0, 1.0, 0), sides=40, round=0.05, stuff=CLEAN)
    for side in SIDES:
        plate([(-0.55, 1.5), (0.55, 1.5), (0.34, 3.05), (0.0, 3.25), (-0.34, 3.05)], 0.22, at=(side * 0.82, 0, 0), along="X", round=0.04, steps=3, stuff=CLEAN)
        tube(0.30, 0.16, at=(side * 0.98, 2.80, 0), along="X", sides=36, round=0.03, stuff=BRASS)
    box((1.9, 0.26, 1.0), at=(0, 1.62, 0), round=0.05, stuff=CLEAN)
    tilt = (-52, 0, 0)
    middle = Vector((0, 2.80, 0))
    on = lambda far, up=0.0, x=0.0: middle + turned((x, far, up), tilt)
    tube(0.62, 3.0, at=on(0.55), turn=tilt, hole=0.56, sides=48, round=0.03, stuff=CLEAN)
    tube(0.68, 0.30, at=on(1.95), turn=tilt, hole=0.58, sides=48, round=0.03, stuff=BRASS)
    tube(0.66, 0.24, at=on(-0.9), turn=tilt, sides=48, round=0.03, stuff=BRASS)
    tube(0.56, 0.04, at=on(1.80), turn=tilt, sides=40, round=0.005, stuff=PANE)
    tube(0.30, 0.7, at=on(-1.30), turn=tilt, sides=36, round=0.04, stuff=DARK)
    tube(0.12, 0.5, at=on(-1.80), turn=tilt, sides=28, round=0.03, stuff=BRASS)
    tube(0.13, 1.7, at=on(0.5, -0.80), turn=tilt, sides=24, round=0.02, stuff=BRASS)
    for far in (-0.3, 1.2):
        band(0.63, 0.12, 0.05, at=on(far), turn=tilt, sides=48, stuff=DARK)
    ring(0.48, 0.03, at=(1.16, 2.80, 0), turn=(0, 0, 90), sides=40, stuff=BRASS)
    for i in range(3):
        box((0.03, 0.94, 0.03), at=(1.16, 2.80, 0), turn=(i * 60, 0, 0), round=0.006, stuff=BRASS)
    screen = box((0.7, 0.46, 0.06), at=(0, 1.25, 0.62), turn=(-20, 0, 0), round=0.015, stuff=DARK)
    box((0.62, 0.38, 0.012), at=(0, 1.262, 0.655), turn=(-20, 0, 0), round=0.004, stuff=COLD)

with asset("seats", triangles=7000):
    for i in range(4):
        x = (i - 1.5) * 0.86
        box((0.72, 0.14, 0.62), at=(x, 0.45, -0.08), turn=(4, 0, 0), round=0.05, steps=3, stuff=STAIN if i == 2 else FABRIC)
        box((0.72, 0.62, 0.14), at=(x, 0.74, 0.30), turn=(-14, 0, 0), round=0.05, steps=3, stuff=FABRIC)
        box((0.10, 0.36, 0.40), at=(x, 0.20, 0.0), round=0.02, stuff=DARK)
        for side in SIDES:
            box((0.06, 0.05, 0.50), at=(x + side * 0.40, 0.64, -0.02), round=0.015, stuff=DARK)
    box((3.4, 0.10, 0.16), at=(0, 0.32, 0.05), round=0.02, stuff=STEEL)

with asset("freight", triangles=15000):
    # 2.6 by 2.8 by 6.4 m, with ribs of bent sheet. One wall has burst from inside.
    wide, high, long = 2.6, 2.8, 6.4
    box((wide - 0.16, high - 0.16, long - 0.16), at=(0, high / 2, 0), round=0.01, stuff=RED)
    for side in SIDES:
        for i in range(17):
            box((0.09, high - 0.36, 0.20), at=(side * (wide / 2 - 0.07), high / 2, -2.86 + i * 0.3575), round=0.03, steps=2, stuff=RED)
        for y in (0.08, high - 0.08):
            box((0.14, 0.16, long - 0.1), at=(side * (wide / 2 - 0.07), y, 0), round=0.02, stuff=RED)
        for z in SIDES:
            box((0.18, high - 0.04, 0.18), at=(side * (wide / 2 - 0.09), high / 2, z * (long / 2 - 0.09)), round=0.02, stuff=RED)
            for y in (0.09, high - 0.09):
                box((0.22, 0.18, 0.24), at=(side * (wide / 2 - 0.11), y, z * (long / 2 - 0.12)), round=0.02, stuff=DARK)
        board = box((0.03, 0.62, 2.1), at=(side * (wide / 2 - 0.012), 1.9, 1.2), round=0.01, stuff=RED)
        words("SATURN ICE CO", at=(side * (wide / 2 + 0.004), 2.02, 1.2), facing=(side, 0, 0), on=board, high=0.22, color=(0.86, 0.84, 0.78), worn=0.5)
        words("SIC 40277", at=(side * (wide / 2 + 0.004), 1.72, 1.2), facing=(side, 0, 0), on=board, high=0.12, color=(0.86, 0.84, 0.78), worn=0.5)
    for i in range(9):
        box((0.20, 0.07, long - 0.5), at=((i - 4) * 0.27, high - 0.055, 0), round=0.02, stuff=RED)
    for z, face in ((-long / 2, FRONT), (long / 2, BACK)):
        for side in SIDES:
            box((1.10, high - 0.42, 0.06), at=(side * 0.57, high / 2, z - math.copysign(0.07, z)), round=0.02, stuff=RED)
            for x in (0.30, 0.86):
                tube(0.028, high - 0.30, at=(side * x, high / 2, z - math.copysign(0.02, z)), sides=12, round=0.004, stuff=WORN)
                box((0.10, 0.07, 0.06), at=(side * x, 1.25, z - math.copysign(0.02, z)), round=0.01, stuff=WORN)
                box((0.05, 0.05, 0.05), at=(side * x, 0.30, z - math.copysign(0.02, z)), round=0.01, stuff=WORN)
            box((0.40, 0.045, 0.035), at=(side * 0.50, 1.25, z), round=0.01, stuff=WORN)
