"""What one sees through the windows. Everything is made at a sixth of its size, and the game shows it six times as large.
The great ring lies around the station with a radius of 20 m here, and "hull" is one of its 24 parts, seen from the middle at -Z."""

import random

from das_art import *

HULL = paint((0.13, 0.135, 0.14), rough=0.50, wear=0.45, dirt=0.85)
DARK = paint((0.050, 0.054, 0.060), rough=0.5, wear=0.4, dirt=0.5)
AMBER = paint((0.66, 0.25, 0.03), rough=0.5, wear=0.5, dirt=0.6)
STEEL = bare((0.45, 0.45, 0.47), rough=0.32)
FOIL = bare((0.62, 0.42, 0.16), rough=0.30, dirt=0.3)
CELL = glass((0.010, 0.020, 0.060), rough=0.12)
WARM = light((1.0, 0.66, 0.32), 1.0)
RED = light((1.0, 0.08, 0.03), 1.0)
SIDES = (-1, 1)
RADIUS = 20.0
PART = 15.0


def on_ring(angle, out=0.0, up=0.0):
    a = math.radians(angle)
    return (math.sin(a) * (RADIUS + out), up, math.cos(a) * (RADIUS + out) - RADIUS)


wear_size(6.0)
with asset("hull", triangles=9000):
    rng = random.Random(4)
    half = PART / 2
    # Straight between its frames, as real ones are built.
    limb(on_ring(-half - 0.3), on_ring(half + 0.3), 0.86, 0.86, sides=40, stuff=HULL)
    for angle in (-half, half):
        ring(0.90, 0.16, at=on_ring(angle), turn=(0, angle, 90), sides=48, stuff=DARK)
    for angle in (-3.75, 0.0, 3.75):
        ring(0.875, 0.055, at=on_ring(angle, -0.02), turn=(0, angle, 90), sides=48, stuff=STEEL)
    # Two rows of windows towards the middle. Some are dark.
    for row, up in enumerate((-0.16, 0.22)):
        for i in range(22):
            if rng.random() < 0.34:
                continue
            angle = -half + 0.7 + i * 0.63
            box((0.105, 0.085, 0.05), at=on_ring(angle, -0.80, up), turn=(0, angle, 0), round=0.008, stuff=WARM if rng.random() < 0.75 else DARK)
    # Boxes, tanks and pipes on its back and on top.
    for i in range(15):
        angle, up = rng.uniform(-6.6, 6.6), rng.choice((-1, 1))
        box((rng.uniform(0.2, 0.7), rng.uniform(0.10, 0.30), rng.uniform(0.2, 0.55)), at=on_ring(angle, rng.uniform(-0.35, 0.35), up * 0.84), turn=(0, angle, 0), round=0.015, stuff=rng.choice((DARK, HULL, HULL, AMBER)))
    for out in (-0.42, 0.10):
        pipe([on_ring(a, out, 0.90) for a in (-7.4, -3.7, 0, 3.7, 7.4)], 0.035, bend=0.05, sides=10, stuff=STEEL)
    for side in SIDES:
        tube(0.17, 0.90, at=on_ring(side * 2.4, 0.42, 0.86), turn=(0, side * 2.4, 90), sides=24, round=0.05, stuff=FOIL)
    box((0.05, 0.60, 0.05), at=on_ring(5.6, 0, 1.10), stuff=STEEL)
    ball((0.10, 0.10, 0.10), at=on_ring(5.6, 0, 1.42), sides=16, stuff=RED)

with asset("spoke", triangles=9000):
    # From the ring inwards, 9 m along +Z. A tube in a cage of struts.
    limb((0, 0, 0), (0, 0, 9.0), 0.26, 0.26, sides=24, stuff=HULL)
    for x in SIDES:
        for y in SIDES:
            box((0.07, 0.07, 9.0), at=(x * 0.55, y * 0.55, 4.5), round=0.01, stuff=DARK)
    for i in range(10):
        z = i * 1.0
        for x in SIDES:
            box((0.05, 1.10, 0.05), at=(x * 0.55, 0, z), round=0.006, stuff=STEEL)
            box((1.10, 0.05, 0.05), at=(0, x * 0.55, z), round=0.006, stuff=STEEL)
            if i < 9:
                limb((x * 0.55, -0.55, z), (x * 0.55, 0.55, z + 1.0), 0.022, sides=6, stuff=STEEL)
                limb((-0.55, x * 0.55, z), (0.55, x * 0.55, z + 1.0), 0.022, sides=6, stuff=STEEL)
        if i % 3 == 1:
            ring(0.29, 0.06, at=(0, 0, z), turn=(90, 0, 0), sides=32, stuff=AMBER)
    ball((0.09, 0.09, 0.09), at=(0.55, 0.64, 4.0), sides=16, stuff=RED)

with asset("wing", triangles=9000):
    # Panels that drink the sun, on a mast 7 m high.
    limb((0, 0, 0), (0, 7.2, 0), 0.09, 0.06, sides=16, stuff=STEEL)
    for side in SIDES:
        for row in range(4):
            middle = (side * 1.62, 1.5 + row * 1.55, 0)
            box((2.80, 1.42, 0.05), at=middle, round=0.012, stuff=FOIL)
            for i in range(6):
                for front in SIDES:
                    box((0.42, 1.30, 0.02), at=(middle[0] + (i - 2.5) * 0.455, middle[1], front * 0.030), round=0.004, stuff=CELL)
        limb((side * 0.15, 0.6, 0.06), (side * 3.0, 6.9, 0.06), 0.028, sides=8, stuff=STEEL)
    ball((0.10, 0.10, 0.10), at=(0, 7.3, 0), sides=16, stuff=RED)

with asset("dish", triangles=6000):
    limb((0, 0, 0), (0, 1.6, 0), 0.16, 0.10, sides=20, stuff=STEEL)
    lathe([(0, 0), (0.6, 0.06), (1.2, 0.26), (1.7, 0.56), (2.0, 0.84), (2.03, 0.80), (1.72, 0.50), (1.2, 0.19), (0.6, -0.02), (0, -0.08)], at=(0, 1.75, 0), turn=(-50, 0, 0), sides=56, stuff=HULL)
    for i in range(3):
        a = math.radians(i * 120)
        limb(turned((math.cos(a) * 1.6, 0.52, math.sin(a) * 1.6), (-50, 0, 0)) + Vector((0, 1.75, 0)), turned((0, 1.5, 0), (-50, 0, 0)) + Vector((0, 1.75, 0)), 0.022, sides=8, stuff=STEEL)
    ball((0.22, 0.22, 0.22), at=turned((0, 1.5, 0), (-50, 0, 0)) + Vector((0, 1.75, 0)), sides=20, stuff=AMBER)

with asset("floe", triangles=4000, bend=30):
    # Ice that drifts along with the station.
    rng = random.Random(12)
    # Broken, so with flat sides and sharp edges.
    parts = [box([rng.uniform(0.5, 1.3) for _ in range(3)], at=[rng.uniform(-0.35, 0.35) for _ in range(3)], turn=[rng.uniform(0, 90) for _ in range(3)], round=0.0, steps=1) for _ in range(7)]
    rough_up(merge(parts, soft=0.0, voxel=0.04, stuff=ice(color=(0.10, 0.17, 0.21), frost=(0.38, 0.42, 0.45), snow=0.3)), 0.07, 0.35, seed=12)
