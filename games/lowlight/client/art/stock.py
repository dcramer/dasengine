"""Shops and stores: a counter, a pallet of sacks and cases, a machine tool and a rack that is full of what people need. Their feet
are at 0 and each fills its solid box in shared/src/map.rs. They take the place of the plain ones in rooms.py."""

from das_art import *
from das_gear import *
from das_stores import *
from das_works import motor

OLIVE = paint((0.22, 0.21, 0.13), rough=0.55, wear=0.75, dirt=0.8)
BLUE = paint((0.075, 0.14, 0.20), rough=0.46, wear=0.7, dirt=0.7)
CREAM = paint((0.46, 0.44, 0.37), rough=0.42, wear=0.65, dirt=0.8, seed=5)
AMBER = paint((0.66, 0.32, 0.030), rough=0.5, wear=0.8, dirt=0.75, seed=2)
RED = paint((0.42, 0.060, 0.030), rough=0.5, wear=0.8, dirt=0.75, seed=4)
GREY = paint((0.22, 0.24, 0.25), rough=0.5, wear=0.7, dirt=0.75)
DARK = paint((0.045, 0.049, 0.055), rough=0.46, wear=0.65, dirt=0.6)
STEEL = bare((0.42, 0.42, 0.44), rough=0.28, dirt=0.5, brushed="Z")
WORN = bare((0.20, 0.20, 0.21), rough=0.40, dirt=0.6)
BRASS = bare((0.52, 0.34, 0.14), rough=0.30, dirt=0.5)
RUBBER = plastic((0.020, 0.020, 0.022), rough=0.7, dirt=0.6)
SHELL = plastic((0.030, 0.034, 0.036), rough=0.55, dirt=0.7)
CARD = plastic((0.30, 0.20, 0.105), rough=0.88, dirt=0.75)
TAPE = plastic((0.40, 0.33, 0.20), rough=0.35, dirt=0.5)
SAND = cloth((0.30, 0.23, 0.13), rough=0.9, dirt=0.9, thread=0.004)
MOSS = cloth((0.10, 0.12, 0.08), rough=0.85, dirt=0.9, thread=0.004)
STRAP = cloth((0.50, 0.19, 0.030), dirt=0.7, thread=0.003)
GLASS = glass((0.020, 0.030, 0.030), rough=0.10)
SCREEN = light((0.25, 0.72, 1.0), 0.5)
LAMP = light((1.0, 0.46, 0.12), 1.0)
SIDES = (-1, 1)

wear_size(1.2)
with asset("counter", triangles=16000):
    # Pressed doors in a frame, one of them open, under a top of steel with a rolled edge. 3 m along Z.
    box((0.80, 0.10, 2.84), at=(0, 0.05, 0), round=0.008, stuff=DARK)
    body = box((0.88, 0.90, 2.90), at=(0, 0.55, 0), round=0.020, steps=3, stuff=CREAM)
    top = plate([(-0.485, 1.012), (0.485, 1.012), (0.500, 1.026), (0.500, 1.060), (0.480, 1.078), (0.440, 1.072), (-0.440, 1.072), (-0.480, 1.078), (-0.500, 1.060), (-0.500, 1.026)], 3.0, along="Z", round=0.006, steps=3, stuff=STEEL)
    cut(top, box((0.44, 0.10, 0.62), at=(0.02, 1.10, 0.95), round=0.05, steps=4), round=0.008)
    box((0.41, 0.012, 0.59), at=(0.02, 1.046, 0.95), round=0.004, stuff=WORN)
    for i in range(9):
        box((0.38, 0.010, 0.012), at=(0.02, 1.056, 0.70 + i * 0.0625), round=0.003, stuff=STEEL)
    for side in SIDES:
        for i in range(4):
            z = (i - 1.5) * 0.70
            if side < 0 and i == 1:
                # Open: a dark hole with cans in it, and the door on its hinge.
                cut(body, box((0.70, 0.66, 0.58), at=(side * 0.40, 0.55, z), round=0.01), round=0.004)
                box((0.60, 0.014, 0.56), at=(side * 0.12, 0.53, z), round=0.003, stuff=WORN)
                for k, (x, dz, high, stuff) in enumerate(((-0.30, -0.16, 0.19, RED), (-0.26, 0.05, 0.23, CREAM), (-0.32, 0.19, 0.15, OLIVE), (-0.12, -0.05, 0.21, AMBER))):
                    can((x, 0.538, z + dz), 0.066, high, stuff, WORN, seed=k)
                carton((-0.22, 0.225, z), (0.30, 0.22, 0.40), 8, CARD, TAPE, seed=3)
                leaf = box((0.60, 0.68, 0.028), at=(-0.74, 0.55, z + 0.33), turn=(0, 16, 0), round=0.010, steps=3, stuff=CREAM)
                box((0.46, 0.54, 0.012), at=(-0.744, 0.55, z + 0.315), turn=(0, 16, 0), round=0.005, stuff=GREY)
                continue
            leaf = box((0.030, 0.72, 0.64), at=(side * 0.452, 0.56, z), round=0.012, steps=3, stuff=CREAM if i % 3 else GREY)
            inner = recess(leaf, (side, 0, 0), (side * 0.467, 0.60, z), 0.50, 0.44, deep=0.016, stuff=CREAM if i % 3 else GREY)
            pipe([(side * 0.466, 0.86, z - 0.13), (side * 0.500, 0.86, z - 0.13), (side * 0.500, 0.86, z + 0.13), (side * 0.466, 0.86, z + 0.13)], 0.009, bend=0.018, stuff=STEEL)
            louvres((side * 0.470, 0.285, z), (side, 0, 0), 0.40, 4, apart=0.028, stuff=WORN)
            for y in (0.30, 0.82):
                box((0.016, 0.075, 0.022), at=(side * 0.470, y, z + 0.318), round=0.004, stuff=WORN)
    for side in SIDES:
        end = recess(body, (0, 0, side), (0, 0.55, side * 1.45), 0.66, 0.66, deep=0.022, stuff=GREY)
        bolts([(x, y, side * 1.436) for x in (-0.28, 0.28) for y in (0.29, 0.81)], (0, 0, side), on=end, size=0.018)
    with skin("things"):
        # What was left on it.
        moulded((0.10, 1.074, -1.02), (0.46, 0.20, 0.32), 74, SHELL, STEEL, RUBBER)
        can((-0.24, 1.074, -0.42), 0.055, 0.17, RED, STEEL, seed=2)
        can((-0.16, 1.074, -0.28), 0.045, 0.13, CREAM, STEEL, seed=5, lies=30)
        coil((0.22, 1.070, -0.34), 0.13, 0.010, 4, RUBBER, seed=2)
        box((0.25, 0.012, 0.34), at=(-0.18, 1.082, 0.22), turn=(0, 14, 0), round=0.004, stuff=DARK)
        box((0.21, 0.004, 0.28), at=(-0.18, 1.089, 0.22), turn=(0, 14, 0), round=0.001, stuff=SCREEN)
        pipe([(0.36, 1.07, 1.02), (0.36, 1.32, 1.02), (0.13, 1.34, 1.02), (0.13, 1.22, 1.02)], 0.016, bend=0.07, stuff=STEEL)
        valve((0.40, 1.12, 0.84), (0, 0, 0), radius=0.045, stuff=RED)

wear_size(1.4)
with asset("stand", triangles=16000):
    # A pallet that was packed in a hurry: sacks over cases, and a strap that holds none of it.
    for x in SIDES:
        box((0.12, 0.09, 1.58), at=(x * 0.62, 0.045, 0), round=0.012, stuff=WORN)
    box((0.12, 0.09, 1.58), at=(0, 0.045, 0), round=0.012, stuff=WORN)
    for i in range(7):
        box((1.58, 0.030, 0.165), at=(0, 0.105, (i - 3) * 0.234), turn=(0, 0, (i % 3 - 1) * 0.6), round=0.007, stuff=WORN)
    with skin("load"):
        moulded((-0.40, 0.12, -0.44), (0.74, 0.42, 0.62), 4, OLIVE, STEEL, RUBBER)
        moulded((0.40, 0.12, -0.42), (0.72, 0.34, 0.60), -5, SHELL, STEEL, RUBBER)
        carton((0.44, 0.46, -0.40), (0.52, 0.34, 0.44), 12, CARD, TAPE, seed=6)
        can((-0.56, 0.54, -0.50), 0.13, 0.36, RED, STEEL, seed=3)
        can((-0.26, 0.54, -0.42), 0.12, 0.32, CREAM, STEEL, seed=4)
    with skin("load"):
        for i, (x, y, z, stuff, turn) in enumerate(((-0.40, 0.115, 0.30, SAND, 3), (0.40, 0.115, 0.32, SAND, -6), (-0.38, 0.33, 0.34, MOSS, -9), (0.38, 0.33, 0.30, SAND, 8), (0.02, 0.54, 0.30, SAND, 84), (0.05, 0.735, 0.34, MOSS, 12))):
            sack((x, y, z), (0.80, 0.25, 0.62), stuff, turn=turn, seed=i)
    for z in (0.16, 0.48):
        strapped((-0.80, 0.12, z), (0.80, 0.12, z + 0.02), 0.004, STRAP)
        box((0.055, 0.016, 0.062), at=(0.74, 0.26, z + 0.02), turn=(0, 0, -62), round=0.004, stuff=STEEL)

wear_size(1.8)
with asset("cabinet", triangles=24000):
    # A machine that cut metal: a leaning hood with a door that stands open, a chuck and a turret inside, a panel on an arm, and
    # a tray where the shavings came out. 3.2 m along Z, its door looks to +X and -X.
    base = plate([(-0.70, 0.0), (0.70, 0.0), (0.70, 0.34), (0.60, 0.50), (-0.60, 0.50), (-0.70, 0.34)], 3.16, along="Z", round=0.022, steps=3, stuff=DARK)
    hull = plate([(-0.64, 0.50), (0.64, 0.50), (0.66, 0.92), (0.50, 1.96), (0.40, 2.05), (-0.40, 2.05), (-0.50, 1.96), (-0.66, 0.92)], 2.36, at=(0, 0, -0.38), along="Z", round=0.030, steps=4, stuff=CREAM)
    for side in SIDES:
        cut(hull, box((0.66, 0.78, 1.20), at=(side * 0.56, 1.34, -0.46), round=0.05, steps=4), round=0.008)
    box((0.10, 0.90, 1.30), at=(0, 1.34, -0.46), round=0.01, stuff=DARK)
    for side in SIDES:
        lean = side * 8.7
        for z, stuff in ((-0.90, None),):
            # The door has slid to one side.
            door = box((0.030, 0.86, 0.68), at=(side * 0.612, 1.38, z), turn=(0, 0, lean), round=0.014, steps=3, stuff=CREAM)
            cut(door, box((0.20, 0.50, 0.42), at=(side * 0.612, 1.42, z), turn=(0, 0, lean), round=0.05, steps=4), round=0.004)
            box((0.012, 0.52, 0.44), at=(side * 0.606, 1.42, z), turn=(0, 0, lean), round=0.004, stuff=GLASS)
        pipe([(side * 0.640, 1.18, -0.60), (side * 0.690, 1.18, -0.60), (side * 0.645, 1.60, -0.60), (side * 0.600, 1.60, -0.60)], 0.013, bend=0.03, stuff=STEEL)
        for y, x in ((0.93, 0.672), (1.83, 0.532)):
            box((0.030, 0.034, 2.10), at=(side * x, y, -0.40), turn=(0, 0, lean), round=0.006, stuff=STEEL)
        louvres((side * 0.692, 0.22, -0.90), (side, 0, 0), 0.80, 5, apart=0.036, stuff=WORN)
        lid = box((0.028, 0.26, 0.62), at=(side * 0.700, 0.20, 0.20), round=0.010, steps=3, stuff=GREY)
        bolts([(side * 0.716, y, z) for y in (0.11, 0.29) for z in (-0.05, 0.45)], (side, 0, 0), on=lid, size=0.020)
    with skin("works"):
        for side in SIDES:
            tube(0.17, 0.20, at=(side * 0.33, 1.32, -0.96), along="Z", sides=48, round=0.012, stuff=STEEL)
            for i in range(3):
                a = math.tau * i / 3 + 0.4
                box((0.055, 0.10, 0.10), at=(side * 0.33 + math.sin(a) * 0.095, 1.32 + math.cos(a) * 0.095, -0.83), turn=(0, 0, -math.degrees(a)), round=0.008, stuff=WORN)
            tube(0.042, 0.42, at=(side * 0.33, 1.32, -0.66), along="Z", sides=28, round=0.004, stuff=BRASS)
            lathe([(0, 0), (0.15, 0), (0.17, 0.02), (0.17, 0.10), (0.15, 0.12), (0, 0.12)], at=(side * 0.33, 1.42, -0.02), turn=(90, 0, 0), sides=8, round=0.008, stuff=GREY)
            for i in range(8):
                a = math.tau * i / 8
                tube(0.016, 0.13, at=(side * 0.33 + math.sin(a) * 0.125, 1.42 + math.cos(a) * 0.125, -0.07), along="Z", sides=12, round=0.002, stuff=STEEL)
            hose([(side * 0.22, 1.72, -0.10), (side * 0.30, 1.62, -0.20), (side * 0.34, 1.50, -0.34), (side * 0.34, 1.42, -0.42)], 0.012, sides=10, stuff=AMBER)
            # Shavings.
            for i in range(9):
                coil((side * (0.30 + 0.06 * (i % 3)), 0.955 + 0.008 * (i % 2), -0.96 + i * 0.115), 0.030 + 0.006 * (i % 3), 0.0035, 2, STEEL if i % 3 else BRASS, seed=i, turn=(i * 40, i * 70, 0))
    with skin("works"):
        motor((0, 0.86, 1.18), 0.30, 0.66, BLUE, DARK, along="Z")
        box((0.74, 0.12, 0.70), at=(0, 0.52, 1.16), round=0.014, stuff=WORN)
        tank = box((0.50, 0.40, 0.44), at=(0, 1.44, 1.06), round=0.050, steps=4, stuff=GREY)
        recess(tank, (0, 0, 1), (0, 1.44, 1.28), 0.34, 0.24, deep=0.018, stuff=GREY)
        valve((0.28, 1.44, 1.06), (0, 0, -90), radius=0.075, stuff=RED)
        for x, bow, stuff in ((0.14, 0.22, RUBBER), (0.0, 0.30, BRASS), (-0.14, 0.18, RUBBER)):
            hose([(x, 1.62, 1.06), (x, 1.80 + bow * 0.4, 1.04), (x * 0.8, 2.02 + bow * 0.2, 0.84 + bow * 0.1), (x * 0.7, 2.00, 0.66)], 0.024, sides=14, stuff=stuff)
        for side in SIDES:
            # A panel on an arm.
            pipe([(side * 0.38, 2.04, 0.58), (side * 0.38, 2.12, 0.58), (side * 0.58, 2.12, 0.66), (side * 0.60, 1.74, 0.72)], 0.022, bend=0.06, stuff=GREY)
            desk = box((0.11, 0.48, 0.46), at=(side * 0.60, 1.44, 0.72), turn=(0, 0, side * 6), round=0.024, steps=4, stuff=DARK)
            box((0.012, 0.21, 0.35), at=(side * 0.665, 1.545, 0.72), turn=(0, 0, side * 6), round=0.003, stuff=SCREEN)
            for i in range(12):
                box((0.014, 0.026, 0.034), at=(side * (0.660 + 0.004 * (i // 6)), 1.385 - (i // 6) * 0.045, 0.60 + (i % 6) * 0.046), turn=(0, 0, side * 6), round=0.005, stuff=GREY if i % 5 else AMBER)
            tube(0.026, 0.040, at=(side * 0.668, 1.262, 0.88), along="X", sides=24, round=0.008, stuff=RED)
    for z in (-1.20, -0.62):
        hatch = box((0.62, 0.040, 0.48), at=(0, 2.062, z), round=0.012, steps=3, stuff=CREAM)
        bolts([(x, 2.083, z + dz) for x in (-0.27, 0.27) for dz in (-0.20, 0.20)], (0, 1, 0), on=hatch, size=0.020)
    for i in range(3):
        tube(0.045, 0.075, at=(0.24, 2.080 + i * 0.078, 0.20), sides=28, round=0.008, stuff=(RED, LAMP, GREY)[i])
    tube(0.12, 0.10, at=(-0.18, 2.09, 0.12), sides=36, round=0.014, stuff=WORN)

wear_size(1.3)
with asset("shelf", triangles=30000):
    # A rack, 5 m along Z and open to both sides. Its boards are mesh, and nothing on it stands straight.
    for z in (-2.45, -0.82, 0.82, 2.45):
        for x in SIDES:
            post = box((0.070, 2.58, 0.075), at=(x * 0.455, 1.30, z), round=0.008, stuff=BLUE)
            for i in range(17):
                cut(post, box((0.10, 0.045, 0.018), at=(x * 0.500, 0.22 + i * 0.145, z), round=0.004), round=0.001, steps=1)
            box((0.115, 0.014, 0.150), at=(x * 0.440, 0.007, z), round=0.003, stuff=WORN)
        for low, high, way in ((0.22, 0.90, 1), (1.02, 1.70, -1), (1.82, 2.48, 1)):
            limb((-0.44 * way, low, z), (0.44 * way, high, z), 0.012, sides=10, stuff=WORN)
    for y in (0.16, 0.96, 1.76, 2.52):
        for x in SIDES:
            plate([(x * 0.420, y - 0.055), (x * 0.490, y - 0.055), (x * 0.490, y + 0.045), (x * 0.470, y + 0.045), (x * 0.470, y + 0.012), (x * 0.420, y + 0.012)][::int(x)], 4.92, along="Z", round=0.004, stuff=AMBER)
        box((0.86, 0.008, 4.86), at=(0, y + 0.004, 0), round=0.002, stuff=DARK)
        for i in range(41):
            box((0.90, 0.007, 0.010), at=(0, y + 0.012, (i - 20) * 0.119), round=0.002, stuff=WORN)
    with skin("low"):
        moulded((0.00, 0.178, -1.95), (0.78, 0.44, 0.72), 86, OLIVE, STEEL, RUBBER)
        sack((0.02, 0.178, -1.20), (0.74, 0.24, 0.56), SAND, turn=6, seed=1)
        sack((-0.02, 0.385, -1.18), (0.72, 0.23, 0.54), MOSS, turn=-7, seed=2)
        carton((0.02, 0.178, -0.38), (0.62, 0.52, 0.62), 4, CARD, TAPE, seed=2)
        can((-0.18, 0.178, 0.26), 0.15, 0.50, BLUE, STEEL, seed=1)
        can((0.17, 0.178, 0.34), 0.15, 0.50, RED, STEEL, seed=6)
        moulded((0.00, 0.178, 1.30), (0.76, 0.36, 0.66), 93, SHELL, STEEL, RUBBER)
        moulded((0.02, 0.538, 1.34), (0.60, 0.22, 0.48), 84, AMBER, STEEL, RUBBER)
        carton((0.00, 0.178, 2.05), (0.64, 0.46, 0.56), -6, CARD, TAPE, seed=8, open_=True)
    with skin("above"):
        carton((0.00, 0.978, -1.98), (0.60, 0.40, 0.60), 5, CARD, TAPE, seed=11)
        carton((0.04, 1.380, -2.00), (0.44, 0.26, 0.40), -14, CARD, TAPE, seed=12)
        for i, (x, z, stuff) in enumerate(((-0.22, -1.38, CREAM), (0.06, -1.42, RED), (0.28, -1.30, CREAM), (-0.10, -1.14, OLIVE))):
            can((x, 0.978, z), 0.115, 0.30 + 0.05 * (i % 2), stuff, STEEL, seed=i + 3)
        moulded((0.00, 0.978, -0.22), (0.84, 0.34, 0.60), 88, SHELL, STEEL, RUBBER)
        coil((0.00, 1.316, -0.24), 0.23, 0.020, 4, AMBER, seed=5)
        sack((0.00, 0.978, 0.52), (0.62, 0.30, 0.50), SAND, turn=82, seed=4)
        moulded((0.00, 0.978, 1.72), (1.10, 0.44, 0.66), 90, OLIVE, STEEL, RUBBER)
    with skin("above"):
        coil((0.00, 1.778, -1.96), 0.30, 0.026, 5, RUBBER, seed=7)
        carton((0.00, 1.778, -1.26), (0.56, 0.34, 0.50), 9, CARD, TAPE, seed=15)
        moulded((0.00, 1.778, -0.20), (0.92, 0.46, 0.70), 91, BLUE, STEEL, RUBBER)
        can((-0.08, 1.778, 0.46), 0.12, 0.40, AMBER, STEEL, seed=9, lies=84)
        sack((0.02, 1.778, 1.22), (0.70, 0.26, 0.54), MOSS, turn=-5, seed=7)
        sack((0.00, 2.005, 1.26), (0.66, 0.22, 0.50), SAND, turn=11, seed=8)
        carton((0.02, 1.778, 1.98), (0.58, 0.44, 0.54), -8, CARD, TAPE, seed=17)
