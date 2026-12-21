"""What stands about in the station, and what its walls and ceilings carry.

What stands has its foot at 0 and is exactly as large as its solid box in shared/src/map.rs. What hangs on a wall touches it at
Z = 0 and faces -Z. What hangs from a ceiling touches it at Y = 0. Runs are 2 m long, along X, and fit onto each other."""

from das_art import *

OLIVE = paint((0.23, 0.22, 0.145), rough=0.55, wear=0.6, dirt=0.7)
BLUE = paint((0.10, 0.17, 0.24), rough=0.45, wear=0.55, dirt=0.6)
GREY = paint((0.27, 0.29, 0.30), rough=0.5, wear=0.5, dirt=0.6)
DARK = paint((0.040, 0.044, 0.050), rough=0.45, wear=0.5, dirt=0.5)
AMBER = paint((0.66, 0.36, 0.035), rough=0.5, wear=0.6, dirt=0.6)
STEEL = bare((0.42, 0.42, 0.44), rough=0.32, brushed="Y")
WORN = bare((0.20, 0.20, 0.21), rough=0.38)
ZINC = bare((0.36, 0.37, 0.38), rough=0.42, dirt=0.5)
BRASS = bare((0.55, 0.34, 0.14), rough=0.3, dirt=0.4)
RUBBER = plastic((0.022, 0.022, 0.024), rough=0.7)
GREEN = light((0.20, 1.0, 0.45), 0.7)
SIDES = (-1, 1)


wear_size(2.2)
with asset("pillar", triangles=6500):
    # Four steel posts around a shaft with cables, and a shoe at each end.
    box((0.80, 5.9, 0.80), at=(0, 3.0, 0), round=0.02, stuff=DARK)
    for x in SIDES:
        for z in SIDES:
            box((0.20, 5.9, 0.055), at=(x * 0.44, 3.0, z * 0.545), round=0.010, stuff=GREY)
            box((0.055, 5.9, 0.20), at=(x * 0.545, 3.0, z * 0.44), round=0.010, stuff=GREY)
    for y, high in ((0.20, 0.40), (5.85, 0.30)):
        shoe = box((1.2, high, 1.2), at=(0, y, 0), round=0.025, steps=3, stuff=AMBER if y < 1 else GREY)
        for turn in range(4):
            way, side = turned((0, 0, -1), (0, turn * 90, 0)), turned((1, 0, 0), (0, turn * 90, 0))
            bolts([way * 0.60 + side * x + Vector((0, y, 0)) for x in (-0.48, -0.16, 0.16, 0.48)], way, on=shoe, size=0.034)
    with skin("bands"):
        for y in (1.35, 2.75, 4.15):
            for turn in range(4):
                way, side = turned((0, 0, -1), (0, turn * 90, 0)), turned((1, 0, 0), (0, turn * 90, 0))
                bar = box((1.12, 0.17, 0.035), at=way * 0.575 + Vector((0, y, 0)), turn=(0, turn * 90, 0), round=0.008, stuff=GREY)
                bolts([way * 0.593 + side * x + Vector((0, y, 0)) for x in (-0.46, -0.38, 0.38, 0.46)], way, on=bar, size=0.024)
        for turn in range(4):
            way, side = turned((0, 0, -1), (0, turn * 90, 0)), turned((1, 0, 0), (0, turn * 90, 0))
            for i in range(3):
                tube(0.030 + 0.008 * (i % 2), 5.2, at=way * 0.455 + side * (i - 1) * 0.11 + Vector((0, 3.0, 0)), sides=16, round=0, stuff=(ZINC, BRASS, RUBBER)[(i + turn) % 3])
        plate_ = box((0.42, 0.42, 0.03), at=(0, 2.05, -0.505), round=0.010, stuff=AMBER)
        words("C-3", at=(0, 2.05, -0.52), facing=(0, 0, -1), on=plate_, high=0.16, color=(0.03, 0.03, 0.03))

with asset("tank", triangles=9000):
    # A vessel for coolant that stands on a ring.
    lathe([(0, 0), (1.40, 0), (1.45, 0.05), (1.45, 0.30), (1.30, 0.36), (0, 0.36)], sides=72, round=0.02, stuff=DARK)
    lathe([(1.28, 0.34), (1.36, 0.50), (1.38, 0.70), (1.38, 3.70), (1.32, 4.00), (1.10, 4.24), (0.70, 4.38), (0, 4.42)], sides=72, round=0.05, steps=4, stuff=STEEL)
    with skin("bands"):
        for y in (0.95, 1.95, 2.95):
            band(1.385, 0.14, 0.030, at=(0, y, 0), sides=72, stuff=GREY)
        for i in range(8):
            angle = math.radians(i * 45 + 22.5)
            foot = box((0.16, 0.62, 0.12), at=(1.40 * math.sin(angle), 0.46, 1.40 * math.cos(angle)), turn=(0, math.degrees(angle), 0), round=0.014, stuff=AMBER)
        lathe([(0.34, 4.36), (0.44, 4.40), (0.44, 4.50), (0.36, 4.54), (0, 4.56)], sides=48, round=0.012, stuff=DARK)
        for side in SIDES:
            # A gauge and pipes, in front and behind.
            z = side * 1.38
            board = box((0.62, 0.80, 0.10), at=(0, 1.45, z), round=0.018, stuff=DARK)
            tube(0.15, 0.05, at=(-0.12, 1.60, z + side * 0.06), along="Z", sides=40, round=0.008, stuff=WORN)
            tube(0.125, 0.052, at=(-0.12, 1.60, z + side * 0.062), along="Z", sides=40, round=0.002, stuff=light((0.75, 0.78, 0.70), 0.25))
            limb((-0.12, 1.60, z + side * 0.090), (-0.05, 1.68, z + side * 0.090), 0.006, sides=8, stuff=RUBBER)
            for i in range(3):
                box((0.07, 0.035, 0.03), at=(0.17, 1.72 - i * 0.11, z + side * 0.055), round=0.006, stuff=GREEN if i == 0 else WORN)
            words("COOLANT", at=(0, 1.22, z + side * 0.05), facing=(0, 0, side), on=board, high=0.085)
            for x in (0.52, 0.72):
                hose([(x, 0.10, side * 1.30), (x, 0.60, side * 1.36), (x, 2.40, side * 1.30), (x * 0.9, 3.60, side * 1.27), (x * 0.6, 4.16, side * 0.95), (x * 0.4, 4.42, side * 0.30)], 0.050, sides=16, stuff=ZINC if x < 0.6 else BRASS)
                for y in (0.95, 1.95, 2.95):
                    box((0.15, 0.07, 0.16), at=(x, y, side * 1.32), round=0.010, stuff=DARK)
            # A wheel to close it.
            ring(0.17, 0.018, at=(-0.62, 0.86, side * 1.36), turn=(90, 0, 0), sides=40, stuff=AMBER)
            for turn in (0, 60, 120):
                box((0.33, 0.022, 0.022), at=(-0.62, 0.86, side * 1.36), turn=(0, 0, turn), round=0.005, stuff=AMBER)

wear_size(1.8)
with asset("rib", triangles=3500):
    # A post that holds up a long way, 0.6 wide and 0.9 deep.
    box((0.40, 3.4, 0.86), at=(0, 1.70, 0), round=0.016, stuff=GREY)
    for side in SIDES:
        box((0.57, 3.4, 0.10), at=(0, 1.70, side * 0.385), round=0.014, stuff=GREY)
        for y in (0.75, 1.70, 2.65):
            box((0.09, 0.06, 0.70), at=(side * 0.245, y, 0), round=0.010, stuff=GREY)
        tube(0.035, 3.3, at=(side * 0.245, 1.70, 0.12), sides=16, round=0, stuff=BRASS)
        tube(0.028, 3.3, at=(side * 0.240, 1.70, -0.10), sides=16, round=0, stuff=RUBBER)
    shoe = box((0.60, 0.26, 0.90), at=(0, 0.13, 0), round=0.016, stuff=AMBER)
    for side in SIDES:
        bolts([(side * 0.30, 0.13, z) for z in (-0.32, 0, 0.32)], (side, 0, 0), on=shoe, size=0.028)
        bolts([(x, 0.13, side * 0.45) for x in (-0.2, 0.2)], (0, 0, side), on=shoe, size=0.028)

# Walls and ceilings.
wear_size(1.3)
with asset("skirting", triangles=700):
    channel = box((2.0, 0.20, 0.07), at=(0, 0.10, -0.035), round=0.008, stuff=DARK)
    box((1.96, 0.12, 0.02), at=(0, 0.11, -0.072), round=0.006, stuff=GREY)
    for x in (-0.94, 0, 0.94):
        clip = box((0.06, 0.22, 0.030), at=(x, 0.11, -0.072), round=0.006, stuff=WORN)

with asset("tray", triangles=2600):
    # Cables on a tray that stands out from the wall. Its upper edge is at 0.
    for z in (-0.06, -0.36):
        box((2.0, 0.075, 0.012), at=(0, -0.10, z), round=0.003, stuff=ZINC)
    for i in range(8):
        box((0.045, 0.012, 0.30), at=((i - 3.5) * 0.25, -0.135, -0.21), round=0.003, stuff=ZINC)
    for i, (radius, stuff) in enumerate(((0.026, RUBBER), (0.020, AMBER), (0.032, RUBBER), (0.018, BLUE), (0.030, RUBBER), (0.022, GREY))):
        z = -0.095 - i * 0.047
        lift = 0.012 * math.sin(i * 2.1)
        # Both ends are the same, so that the next piece goes on.
        hose([(-1.0, -0.10, z), (-0.5, -0.10 + lift, z + 0.006), (0, -0.104, z - 0.004), (0.5, -0.10 - lift * 0.4, z + 0.005), (1.0, -0.10, z)], radius, sides=10, stuff=stuff)
    for x in (-0.5, 0.5):
        box((0.05, 0.34, 0.03), at=(x, -0.20, -0.015), round=0.005, stuff=WORN)
        box((0.045, 0.035, 0.38), at=(x, -0.160, -0.20), round=0.005, stuff=WORN)
        limb((x, -0.345, -0.02), (x, -0.17, -0.34), 0.012, sides=8, stuff=WORN)

with asset("pipes", triangles=3000):
    # Three pipes of different size on brackets. The upper edge is at 0.
    for y, radius, stuff in ((-0.12, 0.075, ZINC), (-0.32, 0.055, BLUE), (-0.47, 0.035, BRASS)):
        z = -0.05 - radius
        tube(radius, 2.0, at=(0, y, z), along="X", sides=28, round=0, stuff=stuff)
        ring_at = 0.62 if radius > 0.06 else -0.34
        for x in (ring_at - 0.022, ring_at + 0.022):
            band(radius + 0.022, 0.034, 0.030, at=(x, y, z), turn=(0, 0, 90), sides=28, stuff=WORN)
        for x in (-0.75, 0.25):
            band(radius, 0.05, 0.010, at=(x, y, z), turn=(0, 0, 90), sides=28, stuff=DARK)
            box((0.05, 0.05, abs(z)), at=(x, y, z / 2), round=0.006, stuff=DARK)
    for x in (-0.75, 0.25):
        box((0.07, 0.52, 0.025), at=(x, -0.29, -0.0125), round=0.006, stuff=DARK)

with asset("duct", triangles=1800):
    # A duct for air under a ceiling.
    body = box((2.0, 0.42, 0.62), at=(0, -0.30, 0), round=0.012, stuff=ZINC)
    for x in (-0.97, 0.97):
        box((0.045, 0.49, 0.69), at=(x, -0.30, 0), round=0.007, stuff=WORN)
    for side in SIDES:
        for a, b in ((-0.9, 0), (0, 0.9)):
            groove([(a, -0.49, side * 0.31), (b, -0.12, side * 0.31)], (0, 0, side), on=body, wide=0.016, deep=0.010)
            groove([(a, -0.12, side * 0.31), (b, -0.49, side * 0.31)], (0, 0, side), on=body, wide=0.016, deep=0.010)
    box((0.62, 0.03, 0.36), at=(0.35, -0.515, 0), round=0.006, stuff=DARK)
    for i in range(6):
        box((0.56, 0.010, 0.036), at=(0.35, -0.532, (i - 2.5) * 0.052), turn=(30, 0, 0), round=0.002, stuff=WORN)
    for x in (-0.60, 0.80):
        for side in SIDES:
            tube(0.008, 0.11, at=(x, -0.05, side * 0.335), sides=8, round=0, stuff=WORN)
        box((0.04, 0.02, 0.74), at=(x, -0.525, 0), round=0.004, stuff=WORN)
        for side in SIDES:
            box((0.04, 0.52, 0.012), at=(x, -0.27, side * 0.350), round=0.003, stuff=WORN)

wear_size(1.8)
with asset("beam", triangles=900):
    # A beam under a ceiling, like an H on its side.
    for y in (-0.018, -0.342):
        box((2.0, 0.036, 0.26), at=(0, y, 0), round=0.006, stuff=GREY)
    web = box((2.0, 0.32, 0.030), at=(0, -0.18, 0), round=0.004, stuff=GREY)
    for x in (-0.985, 0):
        for side in SIDES:
            box((0.030, 0.30, 0.11), at=(x, -0.18, side * 0.070), round=0.005, stuff=GREY)
    for side in SIDES:
        bolts([(x, y, side * 0.015) for x in (-0.80, -0.70, 0.70, 0.80) for y in (-0.10, -0.26)], (0, 0, side), on=web, size=0.020)

with asset("lamp", triangles=1500):
    # The housing of a lamp. Its glass is a box of its own, 0.25 m under the ceiling.
    box((1.44, 0.10, 0.50), at=(0, -0.05, 0), round=0.012, stuff=DARK)
    for side in SIDES:
        box((1.40, 0.24, 0.05), at=(0, -0.17, side * 0.205), turn=(side * 14, 0, 0), round=0.010, stuff=GREY)
        box((0.06, 0.24, 0.42), at=(side * 0.68, -0.17, 0), round=0.012, stuff=AMBER)
    for i in range(5):
        for side in SIDES:
            box((0.014, 0.012, 0.24), at=((i - 2) * 0.24, -0.300, side * 0.10), round=0.003, stuff=WORN)

wear_size(2.4)
with asset("gate", triangles=6000):
    # Around a way that is 4 m wide and 3.4 m high. It lies on the wall and leaves the way itself free.
    outer = [(-2.42, 0), (-2.0, 0), (-2.0, 3.4), (2.0, 3.4), (2.0, 0), (2.42, 0), (2.42, 3.40), (2.05, 3.86), (-2.05, 3.86), (-2.42, 3.40)]
    frame = plate(outer, 0.16, at=(0, 0, -0.08), along="Z", round=0.016, stuff=GREY)
    for side in SIDES:
        inner = box((0.10, 3.4, 0.24), at=(side * 2.052, 1.70, -0.12), round=0.014, stuff=DARK)
        foot = box((0.38, 0.70, 0.26), at=(side * 2.22, 0.35, -0.13), round=0.022, stuff=AMBER)
        bolts([(side * 2.22 + x, y, -0.26) for x in (-0.13, 0.13) for y in (0.14, 0.56)], (0, 0, -1), on=foot, size=0.032)
        for y in (1.25, 2.15, 3.05):
            box((0.24, 0.07, 0.05), at=(side * 2.24, y, -0.175), round=0.010, stuff=WORN)
        box((0.05, 1.50, 0.05), at=(side * 2.30, 1.90, -0.17), round=0.010, stuff=DARK)
        box((0.022, 1.42, 0.05), at=(side * 2.30, 1.90, -0.178), round=0.006, stuff=light((1.0, 0.62, 0.20), 0.8))
    with skin("top"):
        box((4.1, 0.10, 0.24), at=(0, 3.452, -0.12), round=0.014, stuff=DARK)
        case_ = box((1.70, 0.30, 0.20), at=(0, 3.66, -0.16), round=0.022, stuff=DARK)
        for x in (-1.45, 1.45):
            tube(0.075, 0.12, at=(x, 3.66, -0.20), along="Z", sides=32, round=0.010, stuff=WORN)
            ball((0.13, 0.13, 0.09), at=(x, 3.66, -0.255), stuff=light((1.0, 0.45, 0.10), 0.8))
        for i in range(11):
            box((0.07, 0.20, 0.03), at=((i - 5) * 0.135, 3.66, -0.262), turn=(0, 0, 24), round=0.006, stuff=AMBER)

with asset("hatch", triangles=3000):
    # Around a low way, 2 m wide and 1.2 m high.
    outer = [(-1.24, 0), (-1.0, 0), (-1.0, 1.2), (1.0, 1.2), (1.0, 0), (1.24, 0), (1.24, 1.26), (1.06, 1.46), (-1.06, 1.46), (-1.24, 1.26)]
    frame = plate(outer, 0.12, at=(0, 0, -0.06), along="Z", round=0.014, stuff=AMBER)
    bolts([(x, y, -0.12) for x in (-1.12, 1.12) for y in (0.15, 0.60, 1.05)] + [(x, 1.33, -0.12) for x in (-0.8, -0.27, 0.27, 0.8)], (0, 0, -1), on=frame, size=0.032)
    for side in SIDES:
        box((0.05, 1.2, 0.17), at=(side * 1.027, 0.60, -0.085), round=0.010, stuff=DARK)
    box((2.1, 0.05, 0.17), at=(0, 1.227, -0.085), round=0.010, stuff=DARK)
