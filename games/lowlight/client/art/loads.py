"""What stands about in most rooms: a skip with broken ore, a cold store on feet, a wall of armour that was put up in a hurry, and a
bench where somebody was in the middle of a repair. Their feet are at 0 and each fills its solid box in shared/src/map.rs."""

import random

from das_art import *
from das_gear import *
from das_stores import *
from das_works import motor, rock

OLIVE = paint((0.20, 0.19, 0.12), rough=0.55, wear=0.85, dirt=0.9)
BLUE = paint((0.075, 0.14, 0.20), rough=0.46, wear=0.75, dirt=0.75)
WHITE = paint((0.50, 0.50, 0.46), rough=0.40, wear=0.7, dirt=0.85, seed=6)
AMBER = paint((0.66, 0.32, 0.030), rough=0.5, wear=0.9, dirt=0.85, seed=2)
RED = paint((0.42, 0.060, 0.030), rough=0.5, wear=0.8, dirt=0.75, seed=4)
GREY = paint((0.22, 0.24, 0.25), rough=0.5, wear=0.75, dirt=0.8)
DARK = paint((0.045, 0.049, 0.055), rough=0.46, wear=0.7, dirt=0.7)
STEEL = bare((0.42, 0.42, 0.44), rough=0.28, dirt=0.5)
WORN = bare((0.20, 0.20, 0.21), rough=0.40, dirt=0.7)
BRASS = bare((0.52, 0.34, 0.14), rough=0.30, dirt=0.5)
RUBBER = plastic((0.020, 0.020, 0.022), rough=0.7, dirt=0.6)
SHELL = plastic((0.030, 0.034, 0.036), rough=0.55, dirt=0.7)
CARD = plastic((0.30, 0.20, 0.105), rough=0.88, dirt=0.75)
TAPE = plastic((0.40, 0.33, 0.20), rough=0.35, dirt=0.5)
ORE = stone((0.17, 0.145, 0.125), rough=0.8, seed=3)
RUSTY = stone((0.26, 0.125, 0.070), rough=0.75, seed=8)
SAND = cloth((0.30, 0.23, 0.13), rough=0.9, dirt=0.9, thread=0.004)
MOSS = cloth((0.10, 0.12, 0.08), rough=0.85, dirt=0.9, thread=0.004)
SCREEN = light((0.25, 0.72, 1.0), 0.5)
COLD = light((0.45, 0.85, 1.0), 0.8)
SIDES = (-1, 1)

wear_size(1.5)
with asset("low", triangles=16000):
    # A skip: sloped ends, ribs of folded plate, a rim that forks have bent, and ore heaped in it.
    side_view = [(-0.66, 0.14), (0.66, 0.14), (0.86, 0.98), (-0.86, 0.98)]
    tub = plate(side_view, 1.66, along="Z", round=0.020, steps=3, stuff=OLIVE)
    dents(tub, 4, 0.022, 0.45)
    cut(tub, plate([(-0.62, 0.20), (0.62, 0.20), (0.83, 1.10), (-0.83, 1.10)], 1.58, along="Z", round=0.010), round=0.006)
    for side in SIDES:
        for x in (-0.50, -0.17, 0.17, 0.50):
            limb((x * 0.95, 0.16, side * 0.845), (x * 1.18, 0.94, side * 0.845), 0.034, 0.034, sides=8, stuff=OLIVE)
        for z in (-0.55, 0, 0.55):
            limb((side * 0.675, 0.16, z), (side * 0.865, 0.94, z), 0.034, 0.034, sides=8, stuff=OLIVE)
    rim = pipe([(-0.87, 0.985, -0.84), (0.87, 0.985, -0.84), (0.87, 0.985, 0.84), (-0.87, 0.985, 0.84), (-0.87, 0.985, -0.80)], 0.036, bend=0.05, stuff=WORN)
    dents(rim, 7, 0.018, 0.5)
    for x in (-0.42, 0.42):
        # Pockets for a fork, open at both ends.
        tube_box = box((0.30, 0.13, 1.70), at=(x, 0.075, 0), round=0.010, stuff=DARK)
        cut(tube_box, box((0.25, 0.085, 1.90), at=(x, 0.075, 0), round=0.006), round=0.003)
    for x in SIDES:
        for z in SIDES:
            ring(0.055, 0.014, at=(x * 0.80, 1.02, z * 0.80), turn=(90, 45 * x * z, 0), sides=24, stuff=STEEL)
    sign = box((0.84, 0.26, 0.012), at=(0, 0.60, -0.885), round=0.004, stuff=AMBER)
    words("BITS 31", at=(0, 0.60, -0.891), facing=(0, 0, -1), on=sign, high=0.15, color=(0.04, 0.04, 0.04), worn=0.5)
    bolts([(x, y, -0.891) for x in (-0.39, 0.39) for y in (0.51, 0.69)], (0, 0, -1), on=sign, size=0.022)
    with skin("ore"):
        rng = random.Random(31)
        box((1.44, 0.10, 1.50), at=(0, 0.80, 0), round=0.02, stuff=ORE)
        for i in range(46):
            a, far = rng.uniform(0, math.tau), math.sqrt(rng.random())
            x, z = math.cos(a) * far * 0.68, math.sin(a) * far * 0.68
            rock((x, 0.84 + 0.23 * (1 - far * far) + rng.uniform(-0.03, 0.03), z), rng.uniform(0.17, 0.34), 100 + i, RUSTY if i % 5 == 0 else ORE)
        for a, b, thick in (((-0.70, 0.96, 0.30), (0.42, 1.24, -0.20), 0.030), ((-0.52, 1.00, -0.52), (0.62, 1.16, 0.50), 0.024)):
            limb(a, b, thick, thick, sides=14, stuff=STEEL)

wear_size(1.4)
with asset("tall", triangles=18000):
    # A cold store on feet: thick walls with round corners, a door with a lever and a seal, and a machine on its roof that lost its cover.
    for x in SIDES:
        for z in SIDES:
            box((0.16, 0.14, 0.16), at=(x * 0.74, 0.07, z * 0.74), round=0.014, stuff=DARK)
    body = box((1.72, 1.74, 1.70), at=(0, 1.01, 0.02), round=0.10, steps=5, stuff=WHITE)
    dents(body, 8, 0.012, 0.5)
    for side in SIDES:
        for i in range(5):
            z = (i - 2) * 0.27
            cut(body, box((0.05, 1.24, 0.15), at=(side * 0.86, 1.02, z), round=0.022, steps=4), round=0.010, steps=3)
        sign = box((0.012, 0.15, 0.62), at=(side * 0.866, 1.765, 0), round=0.004, stuff=BLUE)
        words("COLD 08", at=(side * 0.872, 1.765, 0), facing=(side, 0, 0), on=sign, high=0.095, worn=0.4)
    recess(body, (0, 0, 1), (0, 1.02, 0.87), 1.24, 1.20, deep=0.04, stuff=GREY)
    louvres((0, 0.80, 0.856), (0, 0, 1), 0.86, 11, apart=0.050, stuff=WORN)
    box((1.40, 1.46, 0.035), at=(0, 1.00, -0.84), round=0.050, steps=4, stuff=RUBBER)
    door = box((1.34, 1.40, 0.10), at=(0, 1.00, -0.885), round=0.055, steps=5, stuff=WHITE)
    inner = recess(door, (0, 0, -1), (0, 1.16, -0.935), 0.88, 0.76, deep=0.030, stuff=BLUE)
    cut(inner, box((0.40, 0.26, 0.20), at=(0.14, 1.32, -0.93), round=0.05, steps=4), round=0.004)
    box((0.40, 0.26, 0.02), at=(0.14, 1.32, -0.912), round=0.006, stuff=COLD)
    for y in (0.52, 1.48):
        tube(0.030, 0.20, at=(-0.71, y, -0.905), sides=20, round=0.006, stuff=STEEL)
        box((0.24, 0.075, 0.024), at=(-0.58, y, -0.945), round=0.008, stuff=STEEL)
    # The lever, and the two hooks that it works.
    tube(0.050, 0.06, at=(0.53, 1.00, -0.955), along="Z", sides=28, round=0.010, stuff=WORN)
    limb((0.53, 1.00, -0.985), (0.34, 0.74, -0.995), 0.020, 0.026, sides=16, stuff=RED)
    for y in (0.44, 1.56):
        limb((0.53, 1.00, -0.950), (0.56, y, -0.950), 0.013, sides=10, stuff=STEEL)
        box((0.12, 0.07, 0.05), at=(0.62, y, -0.940), round=0.012, stuff=WORN)
    bolts([(x, y, -0.92) for x in (-0.40, 0.40) for y in (0.82, 1.50)], (0, 0, -1), on=inner, size=0.020)
    louvres((0, 0.52, -0.938), (0, 0, -1), 0.60, 4, apart=0.040, stuff=WORN)
    with skin("machine"):
        deck = box((1.50, 0.05, 1.46), at=(0, 1.90, 0.02), round=0.014, stuff=DARK)
        fan = box((0.80, 0.40, 0.76), at=(-0.30, 2.12, 0.28), round=0.030, steps=3, stuff=GREY)
        cut(fan, tube(0.30, 0.30, at=(-0.30, 2.30, 0.28), sides=48), round=0.008)
        for i in range(7):
            a = math.tau * i / 7
            box((0.225, 0.010, 0.085), at=(-0.30 + math.cos(a) * 0.15, 2.20, 0.28 - math.sin(a) * 0.15), turn=(24, math.degrees(a), 0), round=0.003, stuff=WORN)
        tube(0.065, 0.08, at=(-0.30, 2.21, 0.28), sides=24, round=0.014, stuff=DARK)
        for radius in (0.10, 0.18, 0.26):
            ring(radius, 0.005, at=(-0.30, 2.325, 0.28), sides=36, stuff=STEEL)
        for turn in (0, 60, 120):
            limb((-0.30 + math.cos(math.radians(turn)) * 0.31, 2.325, 0.28 + math.sin(math.radians(turn)) * 0.31), (-0.30 - math.cos(math.radians(turn)) * 0.31, 2.325, 0.28 - math.sin(math.radians(turn)) * 0.31), 0.005, sides=8, stuff=STEEL)
        motor((0.40, 2.10, 0.34), 0.16, 0.46, BLUE, DARK, along="Z")
        tank = lathe([(0, 0), (0.12, 0.02), (0.15, 0.08), (0.15, 0.34), (0.12, 0.40), (0, 0.42)], at=(0.44, 1.92, -0.40), sides=36, round=0.01, stuff=RED)
        coil((-0.34, 1.94, -0.42), 0.20, 0.018, 4, BRASS, seed=3)
        hose([(0.44, 2.32, -0.40), (0.44, 2.40, -0.34), (0.42, 2.38, 0.0), (0.40, 2.24, 0.12)], 0.018, sides=12, stuff=BRASS)
        hose([(0.30, 1.98, -0.42), (0.10, 2.00, -0.58), (-0.10, 1.98, -0.50), (-0.16, 1.98, -0.42)], 0.018, sides=12, stuff=BRASS)
        hose([(0.56, 2.04, 0.20), (0.74, 1.98, 0.30), (0.83, 1.80, 0.60), (0.80, 1.30, 0.86), (0.50, 1.22, 0.90)], 0.022, sides=12, stuff=RUBBER)
        valve((0.18, 2.06, -0.42), (0, 0, 0), radius=0.06)
    cage(0.80, 1.88, 2.38, 0.78, thick=0.020, stuff=AMBER)

wear_size(1.5)
with asset("barrier", triangles=18000):
    # Three slabs of armour on feet, none of them straight, sacks against their joints, and one that something has clawed open.
    for i, (lean, swing, stuff) in enumerate(((3.0, 1.2, AMBER), (-2.0, -1.0, GREY), (2.4, 2.0, OLIVE))):
        z = (i - 1) * 1.62
        slab = plate([(-0.78, 0.10), (0.78, 0.10), (0.78, 0.92), (0.66, 1.08), (-0.66, 1.08), (-0.78, 0.92)], 0.085, at=(0, 0, z), turn=(0, 90 + swing, 0), along="Z", round=0.012, steps=3, stuff=stuff)
        dents(slab, 20 + i, 0.016, 0.45)
        fields = [recess(slab, (side, 0, 0), (side * 0.0425, 0.62, z), 1.18, 0.56, deep=0.018, stuff=stuff) for side in SIDES]
        if i == 1:
            for k in range(4):
                hose_at = z - 0.34 + k * 0.13
                for torn in (slab, *fields):
                    cut(torn, limb((0, 0.96 - k * 0.03, hose_at - 0.05), (0, 0.42, hose_at + 0.16), 0.034, 0.010, sides=10), round=0.002)
        bolts([(-0.045, y, z + k) for y in (0.22, 0.98) for k in (-0.58, -0.2, 0.2, 0.58)], (-1, 0, 0), on=slab, size=0.024)
        bolts([(0.045, y, z + k) for y in (0.22, 0.98) for k in (-0.58, -0.2, 0.2, 0.58)], (1, 0, 0), on=slab, size=0.024)
        for k in (-0.52, 0.52):
            box((0.58, 0.045, 0.10), at=(0, 0.024, z + k), turn=(0, lean, 0), round=0.010, stuff=WORN)
            for side in SIDES:
                limb((side * 0.26, 0.05, z + k), (side * 0.05, 0.60, z + k), 0.020, 0.020, sides=12, stuff=WORN)
        words(("WARDEN", "KEEP LOW", "WARDEN")[i], at=(-0.031, 0.74, z), facing=(-1, 0, 0), on=fields[0], high=0.11, worn=0.7)
        pipe([(-0.0, 1.07, z - 0.16), (0.0, 1.13, z - 0.16), (0.0, 1.13, z + 0.16), (0.0, 1.07, z + 0.16)], 0.014, bend=0.03, stuff=STEEL)
    with skin("sacks"):
        for i, (x, y, z, turn, stuff) in enumerate(((0.17, 0.05, -0.82, 88, SAND), (0.16, 0.22, -0.78, 95, MOSS), (0.15, 0.38, -0.84, 84, SAND), (0.17, 0.05, 0.80, 92, SAND), (0.16, 0.22, 0.84, 86, SAND),
                                                    (-0.17, 0.05, -0.80, 91, SAND), (-0.16, 0.22, -0.82, 86, SAND), (-0.17, 0.05, 0.82, 87, MOSS), (-0.16, 0.22, 0.78, 94, SAND), (-0.15, 0.38, 0.82, 90, SAND))):
            sack((x, y, z), (0.62, 0.19, 0.27), stuff, turn=turn, seed=40 + i)

wear_size(1.0)
with asset("bench", triangles=26000):
    # 5 m of bench: a top that was cut and burnt on, drawers of which one hangs open, and a repair that nobody finished.
    top = box((5.0, 0.085, 1.40), at=(0, 0.955, 0), round=0.014, steps=3, stuff=STEEL)
    for side in SIDES:
        plate([(side * 0.690, 0.90), (side * 0.712, 0.90), (side * 0.712, 0.995), (side * 0.690, 1.004)][::int(side)], 5.0, along="X", round=0.004, stuff=WORN)
    for x in (-2.36, -0.76, 0.76, 2.36):
        for z in SIDES:
            limb((x, 0.02, z * 0.60), (x, 0.92, z * 0.56), 0.042, 0.042, sides=20, stuff=DARK)
            tube(0.065, 0.025, at=(x, 0.013, z * 0.60), sides=24, round=0.005, stuff=RUBBER)
        limb((x, 0.24, -0.59), (x, 0.24, 0.59), 0.026, 0.026, sides=14, stuff=DARK)
    for i in range(9):
        box((4.70, 0.018, 0.075), at=(0, 0.262, (i - 4) * 0.128), round=0.004, stuff=WORN)
    with skin("drawers"):
        for x in SIDES:
            case = box((1.34, 0.56, 1.10), at=(x * 1.56, 0.62, 0), round=0.020, steps=3, stuff=BLUE)
            for side in SIDES:
                for i in range(3):
                    for k in SIDES:
                        out = 0.22 if (x, side, i, k) == (-1, -1, 2, 1) else 0.0
                        y, z = 0.42 + i * 0.185, side * (0.556 + out)
                        front = box((0.60, 0.160, 0.026), at=(x * 1.56 + k * 0.32, y, z), round=0.010, steps=3, stuff=BLUE)
                        pipe([(x * 1.56 + k * 0.32 - 0.12, y + 0.025, z), (x * 1.56 + k * 0.32 - 0.12, y + 0.025, z + side * 0.034), (x * 1.56 + k * 0.32 + 0.12, y + 0.025, z + side * 0.034), (x * 1.56 + k * 0.32 + 0.12, y + 0.025, z)], 0.008, bend=0.014, sides=10, stuff=STEEL)
                        if out:
                            for s in SIDES:
                                box((0.012, 0.11, 0.26), at=(x * 1.56 + k * 0.32 + s * 0.26, y - 0.01, z + 0.12), round=0.003, stuff=WORN)
                            box((0.52, 0.010, 0.26), at=(x * 1.56 + k * 0.32, y - 0.06, z + 0.12), round=0.002, stuff=WORN)
                            for n in range(5):
                                limb((x * 1.56 + k * 0.32 - 0.20 + n * 0.09, y - 0.035, z + 0.05), (x * 1.56 + k * 0.32 - 0.16 + n * 0.09, y - 0.03, z + 0.20), 0.010, 0.013, sides=10, stuff=(RED, STEEL, AMBER)[n % 3])
    with skin("drawers"):
        moulded((-0.32, 0.272, 0.16), (0.60, 0.30, 0.44), 12, SHELL, STEEL, RUBBER)
        carton((0.34, 0.272, -0.16), (0.46, 0.34, 0.40), -14, CARD, TAPE, seed=5, open_=True)
        can((0.42, 0.272, 0.36), 0.10, 0.28, RED, STEEL, seed=4)
        coil((-0.20, 0.572, 0.16), 0.15, 0.014, 4, RUBBER, seed=6)
    with skin("work"):
        # A vice.
        box((0.22, 0.05, 0.28), at=(-2.02, 1.020, -0.46), round=0.012, stuff=BLUE)
        lathe([(0, 0), (0.10, 0), (0.085, 0.05), (0.07, 0.07), (0, 0.07)], at=(-2.02, 1.04, -0.46), sides=32, round=0.006, stuff=BLUE)
        for z, stuff in ((-0.56, BLUE), (-0.40, BLUE)):
            box((0.20, 0.13, 0.070), at=(-2.02, 1.165, z), round=0.018, steps=3, stuff=stuff)
            box((0.19, 0.045, 0.020), at=(-2.02, 1.215, z + (0.040 if z < -0.5 else -0.040)), round=0.003, stuff=STEEL)
        tube(0.018, 0.34, at=(-2.02, 1.135, -0.66), along="Z", sides=16, round=0.002, stuff=STEEL)
        limb((-2.14, 1.10, -0.83), (-1.90, 1.17, -0.83), 0.008, sides=10, stuff=STEEL)
        limb((-2.02, 1.19, -0.48), (-1.94, 1.58, -0.47), 0.020, 0.020, sides=14, stuff=BRASS)
        # What was being repaired: a pump, open, with its lid and its bolts next to it.
        motor((0.30, 1.17, 0.10), 0.16, 0.42, GREY, DARK, along="X")
        lathe([(0.10, 0), (0.17, 0), (0.18, 0.02), (0.18, 0.07), (0.10, 0.07)], at=(0.78, 1.000, 0.22), sides=36, round=0.004, stuff=STEEL)
        for i in range(7):
            a = i * 0.9
            tube(0.010, 0.034, at=(0.62 + math.cos(a) * 0.07 * (1 + i % 2), 1.008, -0.20 + math.sin(a) * 0.07), along="X" if i % 2 else "Z", sides=8, round=0.002, stuff=STEEL)
        hose([(0.12, 1.20, 0.16), (-0.02, 1.24, 0.24), (-0.10, 1.04, 0.34), (-0.34, 1.015, 0.30), (-0.52, 1.015, 0.44)], 0.012, sides=10, stuff=AMBER)
        hose([(0.12, 1.14, 0.04), (0.0, 1.10, -0.06), (-0.10, 1.015, -0.10), (-0.24, 1.015, -0.30)], 0.010, sides=10, stuff=RED)
        # Spanners, in the order in which somebody laid them down.
        for i in range(6):
            x, long, lean = -0.62 - i * 0.085, 0.17 + i * 0.022, (i * 53) % 9 - 4
            limb((x, 1.006, -0.40), (x + lean * 0.004, 1.006, -0.40 + long), 0.008, 0.008, sides=8, stuff=STEEL)
            for end in (0, long):
                ring(0.018 + i * 0.0015, 0.006, at=(x + lean * 0.004 * (end > 0), 1.006, -0.40 + end), sides=16, stuff=STEEL)
        # A box of tools with its lid up.
        chest = box((0.54, 0.20, 0.28), at=(-1.18, 1.10, 0.24), turn=(0, 14, 0), round=0.014, steps=3, stuff=RED)
        cut(chest, box((0.50, 0.20, 0.24), at=(-1.18, 1.14, 0.24), turn=(0, 14, 0), round=0.006), round=0.003)
        for i in range(6):
            limb((-1.38 + i * 0.075, 1.08, 0.20 + (i % 2) * 0.07), (-1.35 + i * 0.075, 1.235, 0.24 + (i % 3) * 0.04), 0.012, 0.015, sides=10, stuff=(AMBER, STEEL, SHELL)[i % 3])
        lid = box((0.54, 0.030, 0.28), at=(-1.145, 1.315, 0.395), turn=(-74, 14, 0), round=0.012, steps=3, stuff=RED)
        # A lamp on an arm, and a screen that still shows something.
        tube(0.075, 0.03, at=(1.46, 1.012, 0.42), sides=32, round=0.008, stuff=DARK)
        pipe([(1.46, 1.02, 0.42), (1.46, 1.42, 0.46), (1.26, 1.58, 0.16)], 0.013, bend=0.02, sides=14, stuff=STEEL)
        lathe([(0.02, 0.05), (0.045, 0.045), (0.10, -0.045), (0.094, -0.045), (0.04, 0.03), (0.02, 0.035)], at=(1.25, 1.555, 0.14), turn=(24, 0, 0), sides=32, round=0.002, stuff=AMBER)
        ball((0.055, 0.055, 0.055), at=(1.25, 1.548, 0.137), sides=20, stuff=light((1.0, 0.72, 0.40), 1.0))
        box((0.42, 0.028, 0.30), at=(1.30, 1.012, -0.28), turn=(0, -18, 0), round=0.010, steps=3, stuff=SHELL)
        box((0.37, 0.004, 0.25), at=(1.30, 1.027, -0.28), turn=(0, -18, 0), round=0.001, stuff=SCREEN)
        moulded((2.05, 1.000, 0.20), (0.52, 0.24, 0.36), 78, OLIVE, STEEL, RUBBER)
        can((1.76, 1.000, 0.50), 0.055, 0.17, BLUE, STEEL, seed=2)
        can((2.10, 1.000, -0.42), 0.075, 0.22, WHITE, STEEL, seed=3)
        can((1.88, 1.000, -0.48), 0.050, 0.14, RED, STEEL, seed=6, lies=35)
