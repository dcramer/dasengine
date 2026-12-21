"""What one sees through the windows. Everything is made at about a tenth of its size, and the game shows it 9.5 times as large.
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


PALE = paint((0.30, 0.31, 0.31), rough=0.46, wear=0.55, dirt=0.75)
GREY = paint((0.16, 0.17, 0.18), rough=0.50, wear=0.5, dirt=0.85)
RUST = paint((0.20, 0.085, 0.035), rough=0.62, wear=0.7, dirt=0.9)
COLD = light((0.55, 0.80, 1.0), 1.0)


def plate(rng, angle, around, wide, long, stuff, out=0.0, tilt=0.0):
    """One plate of the skin. `around` is the angle about the tube: 0 is up, and 90 looks to the middle of the ring."""
    a = math.radians(around)
    at = on_ring(angle, -math.sin(a) * (0.865 + out), math.cos(a) * (0.865 + out))
    box((long, 0.035, wide), at=at, turn=(-around + tilt, angle, 0), round=0.009, steps=1, stuff=stuff)


def skin(rng, half, gone=lambda angle, around: False):
    """Plates of many sizes all around, a hand apart, so that dark lines run between them."""
    for row in range(14):
        around = row * 360 / 14
        angle = -half + 0.25
        while angle < half - 0.4:
            wide = min(rng.choice((1.1, 1.6, 2.3)), half - 0.2 - angle)
            middle = angle + wide / 2
            angle += wide
            # Where the windows are.
            if around in (3 * 360 / 14, 4 * 360 / 14) or gone(middle, around) or wide < 0.5:
                continue
            stuff = rng.choices((PALE, HULL, GREY, DARK, RUST, AMBER), (9, 6, 5, 2, 1, 0.4))[0]
            plate(rng, middle, around, 0.345, math.radians(wide) * RADIUS - 0.03, stuff, rng.choice((0, 0, 0, 0.02, 0.035)))


def frames(half, angles=(-3.75, 0.0, 3.75)):
    for angle in (-half, half):
        ring(0.93, 0.17, at=on_ring(angle), turn=(0, angle, 90), sides=36, stuff=DARK)
    for angle in angles:
        ring(0.90, 0.07, at=on_ring(angle, -0.02), turn=(0, angle, 90), sides=36, stuff=STEEL)


wear_size(6.0)
with asset("hull", triangles=22000):
    rng = random.Random(4)
    half = PART / 2
    # Straight between its frames, as real ones are built. The dark tube shows between the plates.
    limb(on_ring(-half - 0.3), on_ring(half + 0.3), 0.84, 0.84, sides=32, stuff=DARK)
    skin(rng, half)
    frames(half)
    # A long band of windows towards the middle, set back between two ledges. Some rooms are dark, and some are cold.
    for up in (-0.46, 0.46):
        box((math.radians(PART) * RADIUS - 0.3, 0.05, 0.12), at=on_ring(0, -0.80, up), round=0.012, stuff=PALE)
    for row, up in enumerate((-0.30, 0.02, 0.31)):
        for i in range(24):
            angle = -half + 0.55 + i * 0.60
            dark = rng.random() < 0.42
            stuff = DARK if dark else (COLD if rng.random() < 0.18 else WARM)
            box((0.135, 0.13 if row == 1 else 0.075, 0.04), at=on_ring(angle, -0.845 + abs(up) * 0.18, up), turn=(0, angle, 0), round=0.006, steps=1, stuff=stuff)
            box((0.022, 0.24, 0.06), at=on_ring(angle + 0.30, -0.86 + abs(up) * 0.18, up), turn=(0, angle, 0), round=0.004, steps=1, stuff=STEEL)
    # Boxes, hatches, tanks and pipes on its back and on top.
    for i in range(18):
        angle, up = rng.uniform(-6.6, 6.6), rng.choice((-1, 1))
        size = (rng.uniform(0.2, 0.7), rng.uniform(0.10, 0.26), rng.uniform(0.2, 0.5))
        at = on_ring(angle, rng.uniform(-0.3, 0.35), up * 0.90)
        box(size, at=at, turn=(0, angle, 0), round=0.015, stuff=rng.choice((DARK, GREY, PALE, AMBER)))
        box((size[0] * 0.7, 0.03, size[2] * 0.7), at=(at[0], at[1] + up * size[1] / 2, at[2]), turn=(0, angle, 0), round=0.006, stuff=STEEL)
    for out in (-0.42, -0.36, 0.10):
        pipe([on_ring(a, out, 0.97) for a in (-7.4, -3.7, 0, 3.7, 7.4)], 0.030, bend=0.05, sides=8, stuff=STEEL)
    for side in SIDES:
        tube(0.17, 0.90, at=on_ring(side * 2.4, 0.42, 0.90), turn=(0, side * 2.4, 90), sides=24, round=0.05, stuff=FOIL)
    # A rail for those who work outside.
    for i in range(15):
        angle = -half + 0.5 + i
        box((0.015, 0.16, 0.015), at=on_ring(angle, -0.58, 0.80), stuff=AMBER, round=0)
    pipe([on_ring(a, -0.58, 0.88) for a in (-7.2, -3.6, 0, 3.6, 7.2)], 0.011, bend=0.05, sides=6, stuff=AMBER)
    box((0.05, 0.60, 0.05), at=on_ring(5.6, 0, 1.15), stuff=STEEL)
    ball((0.10, 0.10, 0.10), at=on_ring(5.6, 0, 1.47), sides=16, stuff=RED)

with asset("works", triangles=22000):
    # A part without windows: fins that give off heat, tanks and a lock for ships.
    rng = random.Random(9)
    half = PART / 2
    limb(on_ring(-half - 0.3), on_ring(half + 0.3), 0.84, 0.84, sides=32, stuff=DARK)
    skin(rng, half)
    frames(half, (-2.5, 2.5))
    for i in range(12):
        angle = -6.6 + i * 0.36
        box((0.03, 1.5, 0.9), at=on_ring(angle, 0.1, 1.55), turn=(0, angle, 0), round=0.004, steps=1, stuff=PALE)
    box((1.7, 0.12, 0.5), at=on_ring(-4.6, 0.1, 0.92), turn=(0, -4.6, 0), round=0.02, stuff=GREY)
    for i in range(3):
        angle = 3.2 + i * 1.5
        ball((0.52, 0.52, 0.52), at=on_ring(angle, -0.72, 0.62), sides=28, stuff=FOIL)
        ring(0.27, 0.05, at=on_ring(angle, -0.72, 0.62), sides=28, stuff=DARK)
    # The lock looks to the middle, with lamps around it.
    tube(0.50, 0.55, at=on_ring(0, -1.0, 0), along="Z", hole=0.36, sides=36, round=0.02, stuff=PALE)
    tube(0.36, 0.05, at=on_ring(0, -0.95, 0), along="Z", sides=32, round=0.01, stuff=AMBER)
    for i in range(8):
        a = math.radians(i * 45)
        ball((0.05, 0.05, 0.05), at=(math.sin(a) * 0.43, math.cos(a) * 0.43, on_ring(0, -1.29)[2]), sides=10, stuff=COLD)
    for up in (-0.75, 0.75):
        pipe([on_ring(a, -0.62, up) for a in (-7.4, -3.7, 0, 3.7, 7.4)], 0.05, bend=0.05, sides=10, stuff=STEEL)
    for i in range(10):
        box((rng.uniform(0.2, 0.6), 0.2, rng.uniform(0.2, 0.5)), at=on_ring(rng.uniform(-6.5, 6.5), rng.uniform(-0.3, 0.3), -0.92), round=0.015, stuff=rng.choice((DARK, GREY, AMBER)))

with asset("wreck", triangles=22000):
    # Where the ice hit it. The skin is torn off, the ribs stand open, and something still glows inside.
    rng = random.Random(17)
    half = PART / 2
    limb(on_ring(-half - 0.3), on_ring(-3.4), 0.84, 0.84, sides=32, stuff=DARK)
    limb(on_ring(5.2), on_ring(half + 0.3), 0.84, 0.84, sides=32, stuff=DARK)
    torn = lambda angle, around: -3.2 + rng.uniform(-1.0, 1.0) < angle < 5.0 + rng.uniform(-1.2, 0.8)
    skin(rng, half, torn)
    frames(half, (-3.4, 5.2))
    for i in range(7):
        angle = -2.2 + i * 1.12
        ring(0.80, 0.055, at=on_ring(angle, rng.uniform(-0.04, 0.04), rng.uniform(-0.05, 0.05)), turn=(rng.uniform(-3, 3), angle, 90 + rng.uniform(-4, 4)), sides=24, stuff=rng.choice((STEEL, RUST, DARK)))
    for i in range(9):
        a = math.radians(i * 40)
        up, out = math.cos(a) * 0.80, math.sin(a) * 0.80
        if i in (2, 3):
            continue
        limb(on_ring(-3.4, out, up), on_ring(5.2 if i % 3 else rng.uniform(-1, 3), out, up), 0.030, sides=6, stuff=STEEL)
    # Floors with what was in the rooms, open to the stars.
    box((2.7, 0.05, 1.15), at=on_ring(0.6, 0, -0.12), round=0.01, stuff=GREY)
    for i in range(16):
        box([rng.uniform(0.06, 0.26) for _ in range(3)], at=on_ring(rng.uniform(-2.8, 4.6), rng.uniform(-0.45, 0.45), rng.uniform(-0.05, 0.12)), turn=[rng.uniform(-30, 30) for _ in range(3)], round=0.008, stuff=rng.choice((DARK, PALE, AMBER, RUST)))
    # Plates bent outwards, and cables that hang into nothing.
    for i in range(16):
        around = rng.uniform(0, 360)
        plate(rng, rng.choice((-3.0, 4.9)) + rng.uniform(-0.5, 0.5), around, 0.33, rng.uniform(0.3, 0.7), rng.choice((PALE, GREY, RUST)), rng.uniform(0.05, 0.28), rng.uniform(-50, 50))
    for i in range(7):
        start = on_ring(rng.uniform(-3, 5), rng.uniform(-0.7, 0.2), rng.choice((-0.7, 0.7)))
        x, y, z = start
        points = [start, (x + rng.uniform(-0.3, 0.3), y - 0.5, z - 0.4), (x + rng.uniform(-0.5, 0.5), y - rng.uniform(0.8, 1.5), z - rng.uniform(0.3, 0.9))]
        pipe(points, 0.014, bend=0.2, sides=6, stuff=rng.choice((DARK, AMBER, RUST)))
    for angle in (-1.2, 2.9):
        ball((0.10, 0.06, 0.10), at=on_ring(angle, 0.1, 0.02), sides=12, stuff=RED)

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

with asset("dish", triangles=9000):
    limb((0, 0, 0), (0, 1.6, 0), 0.16, 0.10, sides=20, stuff=STEEL)
    lathe([(0, 0), (0.6, 0.06), (1.2, 0.26), (1.7, 0.56), (2.0, 0.84), (2.03, 0.80), (1.72, 0.50), (1.2, 0.19), (0.6, -0.02), (0, -0.08)], at=(0, 1.75, 0), turn=(-50, 0, 0), sides=56, stuff=PALE)
    for i in range(16):
        a = math.radians(i * 22.5)
        way = lambda far, up: turned((math.cos(a) * far, up, math.sin(a) * far), (-50, 0, 0)) + Vector((0, 1.75, 0))
        limb(way(0.35, 0.05), way(1.2, 0.275), 0.014, sides=5, stuff=GREY)
        limb(way(1.2, 0.275), way(2.0, 0.855), 0.014, sides=5, stuff=GREY)
    ring(2.02, 0.05, at=turned((0, 0.84, 0), (-50, 0, 0)) + Vector((0, 1.75, 0)), turn=(-50, 0, 0), sides=56, stuff=STEEL)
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
