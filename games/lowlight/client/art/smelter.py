"""The Smelter: a ladle of molten ore in its frame, belts that bring rubble, and what was cast. Each has its foot at 0 and is as
large as its solid box in shared/src/map.rs. They are in the pack `sectors`."""

import random

from das_art import *
from das_works import *

SHELL = bare((0.115, 0.095, 0.085), rough=0.52, dirt=0.9)
WORN = bare((0.20, 0.20, 0.21), rough=0.40, dirt=0.7)
STEEL = bare((0.42, 0.42, 0.44), rough=0.30, dirt=0.45)
CAST = bare((0.34, 0.345, 0.36), rough=0.46, dirt=0.35)
COPPER = bare((0.50, 0.25, 0.12), rough=0.40, dirt=0.45)
AMBER = paint((0.60, 0.27, 0.03), rough=0.5, wear=0.75, dirt=0.85)
GREY = paint((0.17, 0.185, 0.20), rough=0.48, wear=0.6, dirt=0.8)
DARK = paint((0.040, 0.044, 0.050), rough=0.5, wear=0.6, dirt=0.7)
RUBBER = plastic((0.024, 0.023, 0.023), rough=0.75, dirt=0.7)
BRICK = stone((0.20, 0.125, 0.085), rough=0.92, seed=3)
SLAG = stone((0.050, 0.040, 0.037), rough=0.72, seed=7)
ORE = stone((0.135, 0.090, 0.070), rough=0.88, seed=11)
ORE_2 = stone((0.085, 0.080, 0.082), rough=0.80, seed=12)
WOOD = stone((0.13, 0.088, 0.052), rough=0.9, seed=5)
MELT = light((1.0, 0.30, 0.04), 1.0)
RED_LIGHT = light((1.0, 0.07, 0.03), 1.0)
LAMP = light((1.0, 0.62, 0.25), 0.9)
SIDES = (-1, 1)


wear_size(2.2)
with asset("crucible", triangles=30000):
    rng = random.Random(31)
    # What it stands on: a bed of bricks in a frame of steel, with slag that ran over it.
    box((3.5, 0.10, 3.5), at=(0, 0.05, 0), round=0.02, stuff=BRICK)
    for side in SIDES:
        box((0.22, 0.20, 3.9), at=(side * 1.80, 0.10, 0), round=0.018, stuff=GREY)
        box((3.6, 0.18, 0.18), at=(0, 0.09, side * 1.80), round=0.018, stuff=GREY)
    # The ladle: a shell of thick plates, narrower below, with a lining of brick that stands over its rim.
    shell = lathe([(0, 1.02), (0.98, 1.02), (1.10, 1.08), (1.20, 1.28), (1.38, 2.55), (1.46, 3.36), (1.46, 3.44), (1.33, 3.44), (1.33, 3.05), (0, 3.02)], sides=64, round=0.014, steps=3, stuff=SHELL)
    lining = lathe([(1.36, 3.10), (1.36, 3.56), (1.30, 3.60), (1.20, 3.57), (1.17, 3.44), (1.17, 3.10)], sides=64, round=0.02, stuff=BRICK)
    rough_up(lining, 0.030, 0.16, seed=4)
    for y, r in ((1.36, 1.215), (2.18, 1.335), (3.24, 1.45)):
        band(r, 0.17, 0.060, at=(0, y, 0), sides=64, stuff=WORN)
    for i in range(16):
        a = math.tau * (i + 0.5) / 16
        way = Vector((math.sin(a), 0, math.cos(a)))
        plate([(1.18, 1.42), (1.30, 1.42), (1.44, 3.17), (1.34, 3.17)], 0.040, at=(0, 0, 0), turn=(0, math.degrees(a) - 90, 0), along="Z", round=0.006, stuff=SHELL)
        for y, r in ((2.18, 1.40), (3.24, 1.515)):
            bolts([way * r + Vector((0, y, 0))], tuple(way), on=shell, size=0.030)
    # The melt, under a crust that broke into plates.
    lathe([(0, 3.36), (1.22, 3.36), (1.22, 3.40), (0, 3.40)], sides=40, round=0, stuff=MELT)
    # Where it runs out, it stays open.
    crust((0, 3.405, 0), 1.19, 0.050, SLAG, seed=31, open_at=(5, 6))
    # The lip it runs over, and what froze on its way down.
    lip = plate([(-0.34, 0), (-0.24, -0.20), (0.24, -0.20), (0.34, 0), (0.22, 0), (0.15, -0.10), (-0.15, -0.10), (-0.22, 0)], 0.62, at=(0, 3.52, -1.42), turn=(-10, 0, 0), along="Z", round=0.015, stuff=SHELL)
    box((0.26, 0.05, 0.64), at=(0, 3.42, -1.40), turn=(-10, 0, 0), round=0.01, stuff=MELT)
    frozen = []
    for i in range(17):
        a = rng.uniform(-0.55, 0.55) + (math.pi if i < 11 else rng.uniform(-2.4, 2.4))
        long = rng.uniform(0.3, 1.5) if i < 11 else rng.uniform(0.15, 0.6)
        way = Vector((math.sin(a), 0, math.cos(a)))
        top = 3.60
        points = [way * 1.24 + Vector((0, top - 0.03, 0)), way * 1.46 + Vector((0, top - 0.08, 0)), way * (1.49 - 0.06 * long) + Vector((0, top - 0.10 - long * 0.5, 0)), way * (1.49 - 0.13 * long) + Vector((0, top - 0.12 - long, 0))]
        frozen.append(horn(points, rng.uniform(0.055, 0.10), tip=0.035, sides=9))
        frozen.append(ball([rng.uniform(0.11, 0.17)] * 3, at=points[-1], sides=10))
    rough_up(merge(frozen, soft=0.012, voxel=0.022, stuff=SLAG), 0.018, 0.07, seed=8)
    # A channel of bricks in front, half full.
    trough = box((0.92, 0.42, 1.30), at=(0, 0.31, -1.28), round=0.02, stuff=BRICK)
    cut(trough, box((0.44, 0.30, 1.40), at=(0, 0.46, -1.30), round=0.02), round=0.01)
    rough_up(trough, 0.014, 0.10, seed=6)
    box((0.46, 0.05, 1.22), at=(0, 0.40, -1.28), round=0.0, stuff=MELT)
    for i in range(12):
        rock((rng.uniform(-0.17, 0.17), 0.43, -0.75 - i * 0.095), rng.uniform(0.07, 0.15), 40 + i, SLAG)
    box((0.34, 0.80, 0.34), at=(0, 0.72, -0.40), round=0.03, stuff=BRICK)
    for i in range(16):
        a = rng.uniform(0, math.tau)
        far = rng.uniform(0.75, 1.55)
        rock((math.sin(a) * far, 0.11, math.cos(a) * far), rng.uniform(0.07, 0.24), 70 + i, SLAG)
    NOW.update(skin="frame")
    # Two stands that carry it: plates with ribs, a bearing on each, and the shaft through it.
    for side in SIDES:
        for x in (1.62, 1.90):
            stand = plate([(-0.86, 0.18), (0.86, 0.18), (0.36, 2.40), (0.30, 2.62), (-0.30, 2.62), (-0.36, 2.40)], 0.045, at=(side * x, 0, 0), along="X", round=0.006, stuff=AMBER)
            cut(stand, plate([(-0.42, 0.55), (0.42, 0.55), (0.18, 1.75), (-0.18, 1.75)], 0.3, at=(side * x, 0, 0), along="X", round=0.03), round=0.004)
            for z in (-0.68, -0.40, 0.40, 0.68):
                bolts([(side * (x + 0.024), 0.30, z)], (side, 0, 0), on=stand, size=0.032)
        for z in SIDES:
            limb((side * 1.76, 0.20, z * 0.80), (side * 1.76, 2.45, z * 0.31), 0.075, sides=10, stuff=AMBER)
        box((0.36, 0.08, 1.9), at=(side * 1.76, 0.22, 0), round=0.012, stuff=DARK)
        house = box((0.40, 0.42, 0.66), at=(side * 1.76, 2.66, 0), round=0.05, steps=3, stuff=GREY)
        tube(0.27, 0.42, at=(side * 1.76, 2.72, 0), along="X", sides=36, round=0.03, stuff=GREY)
        bolts([(side * 1.76, 2.875, z) for z in (-0.27, 0.27)], (0, 1, 0), on=house, size=0.05)
        tube(0.16, 0.80, at=(side * 1.68, 2.72, 0), along="X", sides=32, round=0.012, stuff=STEEL)
        tube(0.34, 0.12, at=(side * 1.43, 2.72, 0), along="X", sides=36, round=0.02, stuff=WORN)
    NOW.update(skin="works")
    # What tips it: a wheel with teeth on one side, a small one below, and its motor. A brake on the other.
    gear(0.52, 0.09, 36, (2.0, 2.72, 0.0), WORN)
    gear(0.15, 0.10, 11, (2.0, 2.05, 0.16), STEEL)
    box((0.40, 0.46, 0.50), at=(1.80, 2.02, 0.26), round=0.035, steps=3, stuff=GREY)
    motor((1.80, 2.02, 0.72), 0.17, 0.52, GREY, DARK)
    hose([(1.80, 2.18, 0.72), (1.86, 2.36, 0.90), (1.84, 1.60, 1.22), (1.80, 0.30, 1.30)], 0.028, sides=10, stuff=RUBBER)
    tube(0.30, 0.05, at=(-1.99, 2.72, 0), along="X", sides=40, round=0.008, stuff=STEEL)
    box((0.12, 0.30, 0.16), at=(-1.97, 2.99, 0), round=0.02, stuff=RUBBER)
    limb((-1.94, 0.30, 0.62), (-1.94, 1.62, 0.30), 0.075, sides=20, stuff=GREY)
    limb((-1.94, 1.55, 0.317), (-1.94, 2.98, 0.0), 0.040, sides=16, stuff=STEEL)
    NOW.update(skin="frame")
    # Four posts around it carry a hood that takes the smoke away.
    for x in SIDES:
        for z in SIDES:
            post = box((0.15, 4.62, 0.15), at=(x * 1.80, 2.40, z * 1.62), round=0.012, stuff=GREY)
            box((0.32, 0.04, 0.32), at=(x * 1.80, 0.21, z * 1.62), round=0.006, stuff=DARK)
            for y in (1.2, 3.3):
                box((0.19, 0.10, 0.19), at=(x * 1.80, y, z * 1.62), round=0.008, stuff=DARK)
        limb((x * 1.80, 3.4, -1.62), (x * 1.80, 4.6, -0.2), 0.035, sides=8, stuff=GREY)
        limb((x * 1.80, 3.4, 1.62), (x * 1.80, 4.6, 0.2), 0.035, sides=8, stuff=GREY)
        box((0.17, 0.22, 3.4), at=(x * 1.80, 4.62, 0), round=0.012, stuff=AMBER)
        box((3.75, 0.22, 0.17), at=(0, 4.62, x * 1.62), round=0.012, stuff=AMBER)
    hood = lathe([(1.76, 4.42), (1.80, 4.42), (1.80, 4.66), (0.70, 5.16), (0.62, 5.24), (0.62, 5.60), (0.56, 5.60), (0.56, 5.20), (1.74, 4.62)], sides=48, round=0.010, stuff=WORN)
    for i in range(12):
        a = math.tau * i / 12
        limb((math.sin(a) * 1.78, 4.68, math.cos(a) * 1.78), (math.sin(a) * 0.70, 5.17, math.cos(a) * 0.70), 0.020, sides=6, stuff=WORN)
    band(0.625, 0.07, 0.05, at=(0, 5.36, 0), sides=40, stuff=DARK)
    bolts([(math.sin(i * math.tau / 14) * 0.65, 5.40, math.cos(i * math.tau / 14) * 0.65) for i in range(14)], (0, 1, 0), on=hood, size=0.028)
    join([horn([(math.sin(a) * 1.77, 4.45, math.cos(a) * 1.77), (math.sin(a) * 1.76, 4.45 - long * 0.5, math.cos(a) * 1.76), (math.sin(a) * 1.75, 4.45 - long, math.cos(a) * 1.75)], 0.030, tip=0.006, sides=6, stuff=SLAG) for a, long in [(rng.uniform(0, math.tau), rng.uniform(0.08, 0.30)) for _ in range(20)]])
    NOW.update(skin="works")
    # Water that keeps the hood from melting, and a board that says how hot it is.
    pipe([(1.80, 0.40, 1.74), (1.80, 4.25, 1.74), (0.4, 4.25, 1.74), (0.4, 4.60, 1.74)], 0.040, bend=0.12, sides=12, stuff=COPPER)
    pipe([(1.66, 0.40, 1.74), (1.66, 4.10, 1.74), (-1.3, 4.10, 1.74), (-1.3, 4.60, 1.74)], 0.040, bend=0.12, sides=12, stuff=COPPER)
    for y in (0.9, 2.4, 3.7):
        box((0.30, 0.05, 0.12), at=(1.74, y, 1.72), round=0.006, stuff=DARK)
    board = box((1.10, 0.36, 0.07), at=(0, 4.62, -1.73), round=0.012, stuff=DARK)
    words("LADLE 2  1540 C", at=(0, 4.62, -1.77), facing=(0, 0, -1), on=board, high=0.13)
    box((0.50, 0.70, 0.22), at=(-1.72, 1.45, -1.74), round=0.02, stuff=GREY)
    panel = box((0.40, 0.42, 0.03), at=(-1.72, 1.54, -1.86), round=0.010, stuff=DARK)
    box((0.055, 0.055, 0.03), at=(-1.82, 1.62, -1.88), round=0.012, stuff=RED_LIGHT)
    box((0.055, 0.055, 0.03), at=(-1.70, 1.62, -1.88), round=0.012, stuff=LAMP)
    hose([(-1.80, 1.12, -1.74), (-1.84, 0.7, -1.76), (-1.82, 0.24, -1.70)], 0.030, sides=10, stuff=RUBBER)

wear_size(1.6)
with asset("conveyor", triangles=20000):
    rng = random.Random(8)
    # The belt lies in a trough of rollers: high at both sides, and full of what fell from the grinder.
    belt = plate([(-0.60, 1.06), (-0.34, 0.93), (0.34, 0.93), (0.60, 1.06), (0.60, 1.085), (0.33, 0.955), (-0.33, 0.955), (-0.60, 1.085)], 6.30, at=(0, 0, 0), along="Z", round=0.002, stuff=RUBBER)
    box((0.98, 0.022, 6.2), at=(0, 0.50, 0), round=0.004, stuff=RUBBER)
    for z in SIDES:
        tube(0.225, 1.06, at=(0, 0.72, z * 3.16), along="X", sides=40, round=0.012, stuff=RUBBER)
        tube(0.055, 1.50, at=(0, 0.72, z * 3.16), along="X", sides=20, round=0.006, stuff=STEEL)
        box((1.00, 0.022, 0.40), at=(0, 0.94, z * 3.08), turn=(z * 5, 0, 0), round=0.004, stuff=RUBBER)
        for side in SIDES:
            box((0.12, 0.24, 0.30), at=(side * 0.70, 0.72, z * 3.16), round=0.02, stuff=GREY)
    for side in SIDES:
        # Beams with an edge above and below.
        box((0.028, 0.24, 6.7), at=(side * 0.70, 0.84, 0), round=0.004, stuff=AMBER)
        for y in (0.73, 0.95):
            box((0.085, 0.022, 6.7), at=(side * 0.725, y, 0), round=0.004, stuff=AMBER)
        for i, z in enumerate((-2.7, -0.95, 0.95, 2.7)):
            box((0.075, 0.76, 0.095), at=(side * 0.70, 0.38, z), round=0.008, stuff=DARK)
            box((0.22, 0.024, 0.24), at=(side * 0.70, 0.012, z), round=0.004, stuff=DARK)
        for a, b in ((-2.7, -0.95), (0.95, 2.7)):
            limb((side * 0.70, 0.12, a), (side * 0.70, 0.70, b), 0.018, sides=8, stuff=DARK)
            limb((side * 0.70, 0.70, a), (side * 0.70, 0.12, b), 0.018, sides=8, stuff=DARK)
        # Boards that keep the rubble on it.
        plate([(0, 0), (0.05, 0.0), (0.12, 0.22), (0.09, 0.22)], 5.2, at=(side * 0.57, 1.05, 0.2), turn=(0, 0 if side > 0 else 180, 0), along="Z", round=0.004, stuff=WORN)
        for z in (-2.1, -0.7, 0.7, 2.1):
            box((0.10, 0.20, 0.05), at=(side * 0.67, 1.04, z), round=0.006, stuff=DARK)
        # The line that stops it.
        for z in (-2.8, 0, 2.8):
            limb((side * 0.76, 0.86, z), (side * 0.79, 1.12, z), 0.010, sides=8, stuff=STEEL)
        limb((side * 0.79, 1.11, -2.85), (side * 0.79, 1.11, 2.85), 0.006, sides=6, stuff=paint((0.5, 0.03, 0.02), rough=0.5))
    for z in (-2.7, -0.95, 0.95, 2.7):
        box((1.36, 0.06, 0.06), at=(0, 0.20, z), round=0.006, stuff=DARK)
        tube(0.040, 1.38, at=(0, 0.455, z), along="X", sides=14, round=0.004, stuff=STEEL)
    for i in range(12):
        z = -2.75 + i * 0.5
        tube(0.045, 0.66, at=(0, 0.885, z), along="X", sides=16, round=0.004, stuff=STEEL)
        for side in SIDES:
            limb((side * 0.35, 0.89, z), (side * 0.68, 1.045, z), 0.043, sides=14, stuff=STEEL)
        box((1.40, 0.05, 0.05), at=(0, 0.82, z), round=0.005, stuff=DARK)
    NOW.update(skin="load")
    # The motor hangs at one end, with a guard over its chain.
    box((0.30, 0.34, 0.36), at=(0.62, 0.42, 2.70), round=0.03, steps=3, stuff=GREY)
    tube(0.13, 0.46, at=(0.32, 0.42, 2.70), along="X", sides=28, round=0.02, stuff=GREY)
    for i in range(10):
        a = i * math.tau / 10
        box((0.34, 0.030, 0.010), at=(0.32, 0.42 + math.cos(a) * 0.14, 2.70 + math.sin(a) * 0.14), turn=(math.degrees(a), 0, 0), round=0.002, stuff=GREY)
    guard = plate([(2.52, 0.30), (2.90, 0.30), (3.36, 0.62), (3.36, 0.90), (3.06, 0.96), (2.52, 0.60)], 0.09, at=(0.775, 0, 0), along="X", round=0.02, stuff=AMBER)
    words("KEEP CLEAR", at=(0.825, 0.58, 2.86), facing=(1, 0, 0), on=guard, high=0.055, color=(0.03, 0.03, 0.03))
    hose([(0.20, 0.30, 2.70), (0.05, 0.12, 2.60), (-0.2, 0.03, 2.2), (-0.62, 0.03, 1.9)], 0.020, sides=8, stuff=RUBBER)
    NOW.update(skin="load")
    # Rubble: a low heap of small stuff, and larger pieces that lie in it.
    heap = []
    for i in range(22):
        z = -2.75 + i * 0.255
        heap.append(ball((rng.uniform(0.62, 0.86), rng.uniform(0.16, 0.30), 0.46), at=(rng.uniform(-0.08, 0.08), 0.985, z), sides=16))
    rough_up(merge(heap, soft=0.02, voxel=0.024, stuff=ORE), 0.050, 0.085, seed=9, detail=8)
    for i in range(46):
        z = -2.8 + i * 0.122
        x = rng.gauss(0, 0.17)
        rock((max(-0.36, min(0.36, x)), 1.04 + rng.uniform(0, 0.07) - abs(x) * 0.10, z), rng.uniform(0.09, 0.26), 100 + i, (ORE, ORE_2, ORE, COPPER)[i % 4] if i % 9 else COPPER)
    for i in range(14):
        rock((rng.choice(SIDES) * rng.uniform(0.35, 0.62), 0.02, rng.uniform(-3.0, 3.0)), rng.uniform(0.05, 0.13), 200 + i, ORE)

wear_size(0.9)
with asset("ingots", triangles=9000):
    # Bars as they came out of the mould: wider at the bottom, sunk in on top, and marked. On beams, held by straps.
    rng = random.Random(14)

    def bar(long, wide, at, turn, stuff, seed):
        a, b = wide / 2, wide / 2 - 0.035
        thing = plate([(-a, 0), (a, 0), (b, 0.198), (-b, 0.198)], long, at=at, turn=(0, turn, 0), along="Z", round=0.016, steps=3, stuff=stuff)
        rough_up(thing, 0.006, 0.12, seed=seed, levels=2)
        return thing

    for z in (-0.78, 0, 0.78):
        beam = box((1.56, 0.12, 0.13), at=(0, 0.06, z), turn=(0, rng.uniform(-1.5, 1.5), 0), round=0.012, stuff=WOOD)
        rough_up(beam, 0.004, 0.05, seed=int(z * 10) + 20)
    y = 0.118
    for row in range(4):
        stuff = COPPER if row == 3 else CAST
        if row % 2 == 0:
            for i in range(5):
                bar(2.2 + rng.uniform(-0.04, 0.04), 0.292, ((i - 2) * 0.298, y, rng.uniform(-0.03, 0.03)), rng.uniform(-0.6, 0.6), stuff, row * 9 + i)
        else:
            for i in range(7 if row == 1 else 4):
                turn = 90 + (rng.uniform(-1, 1) if row == 1 else rng.uniform(-6, 6))
                bar(1.48, 0.292, (rng.uniform(-0.02, 0.02), y, (i - 3) * 0.306), turn, stuff, row * 9 + i)
        y += 0.196
    for z in (-0.52, 0.52):
        for side in SIDES:
            box((0.007, y - 0.30, 0.036), at=(side * 0.756, 0.12 + (y - 0.30) / 2, z), round=0.001, stuff=STEEL)
        box((1.52, 0.006, 0.036), at=(0, y - 0.193 if z > 0 else y + 0.004, z), round=0.001, stuff=STEEL)
