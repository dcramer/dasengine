"""The cafeteria: where a hundred people ate three times a day, with the meal still on the tables."""

import random

from das_art import *
from das_gear import *

SHELL = paint((0.58, 0.56, 0.50), rough=0.34, wear=0.35, dirt=0.6)
TEAL = paint((0.045, 0.20, 0.21), rough=0.40, wear=0.5, dirt=0.6)
DARK = paint((0.040, 0.044, 0.050), rough=0.45, wear=0.5, dirt=0.5)
STEEL = bare((0.45, 0.45, 0.47), rough=0.26, brushed="X", dirt=0.35)
WORN = bare((0.20, 0.20, 0.21), rough=0.40, dirt=0.6)
TOP = plastic((0.50, 0.43, 0.33), rough=0.30, dirt=0.5)
TRAY = plastic((0.40, 0.13, 0.035), rough=0.45, dirt=0.5)
CUP = plastic((0.62, 0.62, 0.58), rough=0.30, dirt=0.4)
SEAT = cloth((0.17, 0.055, 0.038), dirt=0.6, folds=0.5)
FOOD = stone((0.12, 0.065, 0.025), rough=0.9)
MOLD = stone((0.075, 0.11, 0.050), rough=0.95)
PANE = glass((0.012, 0.020, 0.028), rough=0.05)
WARM = light((1.0, 0.72, 0.40), 1.0)
BLUE = light((0.30, 0.72, 1.0), 0.9)
GREEN = light((0.25, 1.0, 0.50), 0.8)
RED = light((1.0, 0.12, 0.05), 1.0)
SIDES = (-1, 1)

wear_size(1.0)
with asset("mess-table", triangles=18000):
    # A long table on one foot, with stools that fold out of it.
    top = box((2.9, 0.055, 0.82), at=(0, 0.755, 0), round=0.025, steps=3, stuff=TOP)
    box((2.94, 0.030, 0.86), at=(0, 0.735, 0), round=0.012, stuff=STEEL)
    box((2.3, 0.10, 0.16), at=(0, 0.66, 0), round=0.02, stuff=DARK)
    for x in (-0.85, 0.85):
        box((0.20, 0.62, 0.24), at=(x, 0.33, 0), round=0.05, steps=3, stuff=SHELL)
        foot = box((0.46, 0.05, 0.62), at=(x, 0.03, 0), round=0.018, stuff=WORN)
        bolts([(x + a * 0.17, 0.056, b * 0.25) for a in SIDES for b in SIDES], (0, 1, 0), on=foot, size=0.018)
    for z in SIDES:
        for i, x in enumerate((-1.05, -0.35, 0.35, 1.05)):
            gone = z > 0 and i == 2
            pipe([(x, 0.62, z * 0.06), (x, 0.24, z * 0.30), (x, 0.24, z * 0.66), (x, 0.42 if not gone else 0.30, z * 0.68)], 0.026, bend=0.07, sides=14, stuff=WORN)
            if not gone:
                tube(0.185, 0.050, at=(x, 0.455, z * 0.68), sides=32, round=0.020, steps=3, stuff=SEAT)
                tube(0.170, 0.020, at=(x, 0.425, z * 0.68), sides=32, round=0.005, stuff=STEEL)
    with skin("meal"):
        rng = random.Random(5)
        for i, (x, z, turn) in enumerate(((-1.05, -0.20, 4), (-0.38, 0.21, -9), (0.40, -0.19, 14), (1.02, 0.12, 62))):
            tray = box((0.42, 0.022, 0.30), at=(x, 0.794, z), turn=(0, turn, 0), round=0.008, stuff=TRAY)
            put = lambda a, b, c: Vector((x, 0.80, z)) + turned((a, b, c), (0, turn, 0))
            lathe([(0, 0.004), (0.045, 0.004), (0.085, 0.030), (0.082, 0.032), (0.042, 0.010), (0, 0.010)], at=put(-0.08, 0, -0.03), sides=28, round=0.001, stuff=CUP)
            meal = ball((0.10, 0.035, 0.09), at=put(-0.08, 0.018, -0.03), sides=18, stuff=MOLD if i % 2 else FOOD)
            rough_up(meal, 0.018, 0.03, seed=i, levels=3)
            fallen = i == 3
            lathe([(0, 0), (0.030, 0), (0.038, 0.095), (0.034, 0.095), (0.027, 0.006), (0, 0.006)], at=put(0.13, 0.006 if not fallen else 0.034, 0.06), turn=(0, 0, 0 if not fallen else 88), sides=24, round=0.001, stuff=CUP)
            box((0.020, 0.006, 0.17), at=put(0.07, 0.016, -0.03), round=0.002, stuff=STEEL)
            box((0.12, 0.030, 0.08), at=put(0.12, 0.022, -0.08), turn=(0, turn, 0), round=0.006, stuff=STEEL)
        for i in range(8):
            box((0.09, 0.002, 0.10), at=(rng.uniform(-1.3, 1.3), 0.785, rng.uniform(-0.32, 0.32)), turn=(0, rng.uniform(0, 90), 0), round=0.0005, stuff=CUP)

wear_size(1.2)
with asset("servery", triangles=26000):
    # Food came out of it on its own. Front to -Z.
    body = box((3.4, 0.92, 0.92), at=(0, 0.46, 0.06), round=0.030, steps=3, stuff=SHELL)
    rough_up(body, 0.006, 0.4, seed=3, levels=1, detail=2)
    box((3.44, 0.040, 1.06), at=(0, 0.94, 0), round=0.012, stuff=STEEL)
    for i in range(5):
        recess(body, (0, 0, -1), (-1.36 + i * 0.68, 0.48, -0.40), 0.58, 0.62, deep=0.014, stuff=TEAL)
    for k in range(3):
        pipe([(-1.66, 0.86, -0.56 - k * 0.075), (1.66, 0.86, -0.56 - k * 0.075)], 0.014, bend=0.02, sides=12, stuff=STEEL)
    for x in (-1.3, 0, 1.3):
        limb((x, 0.834, -0.38), (x, 0.834, -0.73), 0.014, sides=10, stuff=WORN)
        limb((x, 0.62, -0.39), (x, 0.826, -0.68), 0.011, sides=10, stuff=WORN)
    with skin("food"):
        rng = random.Random(9)
        for i in range(5):
            x = -1.32 + i * 0.66
            box((0.56, 0.030, 0.42), at=(x, 0.965, 0.02), round=0.010, stuff=WORN)
            heap = ball((0.48, 0.10, 0.34), at=(x, 0.975, 0.02), sides=26, stuff=(FOOD, MOLD, TRAY, FOOD, MOLD)[i])
            rough_up(heap, 0.040, 0.050, seed=i, levels=4)
            if i in (1, 3):
                limb((x + 0.10, 0.99, 0.0), (x + 0.27, 1.16, -0.16), 0.010, sides=8, stuff=STEEL)
    with skin("hood"):
        plate([(-1.62, 0), (1.62, 0), (1.62, 0.36), (-1.62, 0.36)], 0.012, at=(0, 1.12, -0.36), turn=(-18, 0, 0), along="Z", round=0.003, stuff=PANE)
        for x in (-1.58, -0.54, 0.54, 1.58):
            limb((x, 0.94, -0.30), (x, 1.13, -0.355), 0.012, sides=10, stuff=STEEL)
            limb((x, 1.13, -0.355), (x, 1.47, -0.465), 0.012, sides=10, stuff=STEEL)
        hood = box((3.4, 0.30, 0.86), at=(0, 2.02, 0.10), round=0.05, steps=3, stuff=SHELL, taper=(0.97, 0.80))
        rough_up(hood, 0.006, 0.4, seed=4, levels=1, detail=2)
        box((3.1, 0.020, 0.10), at=(0, 1.865, 0.02), round=0.005, stuff=WARM)
        for x in SIDES:
            limb((x * 1.60, 0.95, 0.40), (x * 1.60, 1.95, 0.40), 0.040, sides=14, stuff=STEEL)
        for i in range(3):
            x = -1.1 + i * 1.1
            box((0.90, 0.24, 0.030), at=(x, 2.06, -0.335), turn=(-9, 0, 0), round=0.010, stuff=DARK)
            for k in range(3):
                long = rng.uniform(0.28, 0.66)
                box((long, 0.022, 0.006), at=(x - 0.38 + long / 2, 2.125 - k * 0.058, -0.358 + k * 0.009), turn=(-9, 0, 0), round=0.001, stuff=(WARM, BLUE, RED)[i] if k == 0 else BLUE)
        for i in range(12):
            tube(0.105, 0.012, at=(1.36 + rng.uniform(-0.01, 0.01), 0.975 + i * 0.014, 0.36), sides=26, round=0.004, stuff=CUP)

wear_size(1.4)
with asset("dispenser", triangles=16000):
    # Drinks, meals and medicine for whoever shows a hand. It still hums.
    body = box((1.10, 2.10, 0.86), at=(0, 1.07, 0), round=0.060, steps=4, stuff=TEAL)
    rough_up(body, 0.008, 0.5, seed=6, levels=1, detail=2)
    for x in SIDES:
        box((0.10, 0.06, 0.70), at=(x * 0.42, 0.03, 0), round=0.010, stuff=WORN)
        louvres((x * 0.55, 0.40, 0.05), (x, 0, 0), 0.50, 6, stuff=WORN)
    cut(body, box((0.66, 1.26, 0.40), at=(-0.13, 1.28, -0.34), round=0.030))
    box((0.64, 1.24, 0.02), at=(-0.13, 1.28, -0.15), round=0.004, stuff=DARK)
    rng = random.Random(7)
    for row in range(5):
        y = 0.72 + row * 0.24
        box((0.64, 0.014, 0.24), at=(-0.13, y, -0.27), round=0.003, stuff=STEEL)
        for i in range(6):
            if rng.random() < 0.28:
                continue
            tube(0.036, 0.13 + 0.02 * (row % 2), at=(-0.385 + i * 0.102, y + 0.078, -0.30 + rng.uniform(-0.02, 0.02)), sides=18, round=0.008, stuff=rng.choice((TRAY, CUP, SHELL, STEEL)))
    box((0.03, 1.20, 0.02), at=(0.175, 1.28, -0.40), round=0.005, stuff=BLUE)
    box((0.03, 1.20, 0.02), at=(-0.435, 1.28, -0.40), round=0.005, stuff=BLUE)
    screen = box((0.20, 0.34, 0.03), at=(0.36, 1.52, -0.435), round=0.010, stuff=DARK)
    for k in range(4):
        box((0.13 - 0.02 * (k % 2), 0.020, 0.006), at=(0.35, 1.62 - k * 0.055, -0.453), round=0.001, stuff=GREEN if k else WARM)
    ring(0.055, 0.008, at=(0.36, 1.22, -0.435), turn=(90, 0, 0), sides=28, stuff=GREEN)
    recess(body, (0, 0, -1), (-0.13, 0.42, -0.43), 0.62, 0.26, deep=0.05, stuff=DARK)
    words("EAT  DRINK  REST", at=(-0.02, 2.01, -0.432), facing=(0, 0, -1), on=body, high=0.080, color=(0.85, 0.78, 0.62))
