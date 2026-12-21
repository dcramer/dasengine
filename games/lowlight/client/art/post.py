"""The core of the wardens: a command post. Somebody sits in the middle of it and sees the whole station."""

import random

from das_art import *
from das_gear import *

BASE = paint((0.17, 0.19, 0.20), rough=0.5, wear=0.6, dirt=0.7)
DARK = paint((0.036, 0.040, 0.046), rough=0.42, wear=0.5, dirt=0.5)
BAND = paint((0.62, 0.22, 0.025), wear=0.6, dirt=0.6)
OLIVE = paint((0.105, 0.115, 0.060), rough=0.5, wear=0.6, dirt=0.6)
STEEL = bare((0.45, 0.45, 0.47), rough=0.28, brushed="Y")
WORN = bare((0.20, 0.20, 0.21), rough=0.36)
RUBBER = plastic((0.022, 0.022, 0.024), rough=0.7)
SEAT = cloth((0.060, 0.050, 0.042), dirt=0.6, thread=0.003, folds=0.7)
PACK = cloth((0.105, 0.095, 0.055), dirt=0.6, thread=0.003, folds=0.7)
PANE = glass((0.010, 0.016, 0.022), rough=0.05)
BLUE = light((0.25, 0.72, 1.0), 1.0)
DIM = light((0.10, 0.34, 0.52), 0.55)
WARM = light((1.0, 0.62, 0.22), 1.0)
RED = light((1.0, 0.09, 0.04), 1.0)
SIDES = (-1, 1)


def screen(at, size, turn, seed, stuff=BLUE):
    """A screen in a frame, with lines and bars on it."""
    rng, (wide, high) = random.Random(seed), size
    on = lambda x, y, z: Vector(at) + turned((x, y, z), turn)
    box((wide + 0.07, high + 0.07, 0.055), at=at, turn=turn, round=0.014, steps=3, stuff=DARK)
    box((wide, high, 0.010), at=on(0, 0, -0.026), turn=turn, round=0.004, stuff=PANE)
    for i in range(int(high / 0.050)):
        long = rng.uniform(0.12, 0.52) * wide
        box((long, 0.016, 0.006), at=on(-wide * 0.44 + long / 2, high * 0.40 - i * 0.050, -0.033), turn=turn, round=0.001, stuff=stuff if rng.random() < 0.6 else DIM)
    for i in range(5):
        tall = rng.uniform(0.2, 0.8) * high * 0.7
        box((wide * 0.045, tall, 0.006), at=on(wide * (0.16 + i * 0.065), -high * 0.40 + tall / 2, -0.033), turn=turn, round=0.001, stuff=WARM if i == 3 else stuff)


wear_size(1.2)
with asset("post", triangles=44000):
    # A deck of plates on a frame, with cables under it.
    deck = lathe([(0, 0.06), (1.62, 0.06), (1.66, 0.10), (1.62, 0.26), (1.50, 0.30), (0, 0.30)], sides=12, round=0.020, stuff=BASE)
    rough_up(deck, 0.010, 0.5, seed=3, levels=2, detail=2)
    for i in range(12):
        a = math.radians(i * 30 + 15)
        box((0.17, 0.12, 0.17), at=(math.sin(a) * 1.46, 0.05, math.cos(a) * 1.46), turn=(0, i * 30 + 15, 0), round=0.015, stuff=WORN)
        if i % 3 == 0:
            strip_ = box((0.60, 0.030, 0.03), at=(math.sin(a) * 1.565, 0.18, math.cos(a) * 1.565), turn=(0, i * 30 + 15, 0), round=0.006, stuff=BLUE)
    for i in range(7):
        box((1.9, 0.014, 0.05), at=(0, 0.307, -0.62 + i * 0.13), round=0.005, stuff=WORN)
    with skin("map"):
        # Behind the seat, the station as a wheel of light, as large as a door is high.
        wall = box((2.36, 1.62, 0.16), at=(0, 1.62, 1.18), turn=(5, 0, 0), round=0.040, steps=3, stuff=DARK)
        rough_up(wall, 0.006, 0.4, seed=5, levels=1, detail=2)
        on = lambda x, y, z: Vector((0, 1.62, 1.18)) + turned((x, y, z), (5, 0, 0))
        box((2.16, 1.42, 0.012), at=on(0, 0, -0.080), turn=(5, 0, 0), round=0.006, stuff=PANE)
        for radius, stuff, thick in ((0.18, WARM, 0.014), (0.40, BLUE, 0.012), (0.60, DIM, 0.009)):
            ring(radius, thick, at=on(-0.22, 0, -0.090), turn=(95, 0, 0), flat=0.4, sides=72, stuff=stuff)
        for i in range(9):
            a = i * 40 + 12
            x, y = math.sin(math.radians(a)), math.cos(math.radians(a))
            box((0.010, 0.20, 0.006), at=on(-0.22 + x * 0.29, y * 0.29, -0.090), turn=(5, 0, -a), round=0.001, stuff=DIM)
            room = (0.17, 0.12) if i % 2 else (0.13, 0.17)
            box((*room, 0.006), at=on(-0.22 + x * 0.51, y * 0.51, -0.092), turn=(5, 0, -a), round=0.012, stuff=(BLUE, DIM, DIM, BLUE, RED, DIM, BLUE, DIM, RED)[i])
        rng = random.Random(4)
        for i in range(16):
            long = rng.uniform(0.10, 0.34)
            box((long, 0.018, 0.006), at=on(0.56 + long / 2, 0.56 - i * 0.072, -0.090), turn=(5, 0, 0), round=0.001, stuff=RED if i in (4, 5) else (BLUE if i % 3 else WARM))
        for x in SIDES:
            limb((x * 1.05, 0.28, 1.34), (x * 1.05, 2.40, 1.36), 0.060, sides=16, stuff=BAND)
            limb((x * 1.05, 0.30, 1.40), (x * 0.70, 1.30, 1.30), 0.026, sides=12, stuff=WORN)
            for k in range(3):
                hose([(x * 0.8, 1.0 - k * 0.12, 1.28), (x * (1.0 + k * 0.05), 0.66, 1.46), (x * 1.2, 0.36, 1.30 - k * 0.1), (x * 1.36, 0.34, 0.8 - k * 0.2), (x * 1.44, 0.20, 0.40 - k * 0.2)], 0.018 + 0.005 * k, stuff=(RUBBER, BAND, RUBBER)[k])
    with skin("seat"):
        # The seat, worn by whoever had to watch.
        lathe([(0, 0.30), (0.34, 0.30), (0.30, 0.36), (0.09, 0.40), (0.075, 0.62), (0.16, 0.66), (0, 0.66)], at=(0, 0, 0.24), sides=36, round=0.010, stuff=WORN)
        parts = [box((0.60, 0.17, 0.58), at=(0, 0.76, 0.20), round=0.070, steps=4, stuff=SEAT),
                 box((0.58, 0.86, 0.17), at=(0, 1.20, 0.52), turn=(13, 0, 0), round=0.070, steps=4, stuff=SEAT),
                 box((0.36, 0.22, 0.15), at=(0, 1.72, 0.63), turn=(13, 0, 0), round=0.060, steps=4, stuff=SEAT)]
        for i, part in enumerate(parts):
            rough_up(part, 0.012, 0.16, seed=i, levels=2)
        box((0.66, 0.92, 0.06), at=(0, 1.18, 0.63), turn=(13, 0, 0), round=0.025, stuff=DARK)
        for x in SIDES:
            box((0.12, 0.07, 0.50), at=(x * 0.40, 1.00, 0.16), round=0.028, steps=3, stuff=DARK)
            limb((x * 0.26, 0.74, 0.30), (x * 0.40, 0.76, 0.30), 0.028, sides=12, stuff=WORN)
            limb((x * 0.40, 0.76, 0.30), (x * 0.40, 0.98, 0.26), 0.028, sides=12, stuff=WORN)
            tube(0.017, 0.12, at=(x * 0.40, 1.08, -0.02), sides=16, round=0.005, stuff=RUBBER)
            box((0.05, 0.012, 0.05), at=(x * 0.40, 1.040, 0.10), round=0.004, stuff=RED if x > 0 else WARM)
    with skin("desk"):
        # Consoles in a crescent before it, open where one gets in.
        for i, a in enumerate((-78, -40, 40, 78)):
            way = turned((0, 0, -1), (0, a, 0))
            foot = way * 1.12
            body = box((0.68, 0.62, 0.34), at=foot + Vector((0, 0.60, 0)), turn=(0, a, 0), round=0.035, steps=3, stuff=BASE, taper=(0.94, 0.84))
            rough_up(body, 0.006, 0.3, seed=i + 2, levels=1, detail=2)
            box((0.70, 0.050, 0.44), at=foot * 0.94 + Vector((0, 0.94, 0)), turn=(14, a + 180, 0), round=0.016, stuff=DARK)
            for k in range(14):
                off = turned((-0.27 + (k % 7) * 0.090, 0.030, 0.09 - (k // 7) * 0.10), (14, a + 180, 0))
                box((0.050, 0.020, 0.050), at=foot * 0.94 + Vector((0, 0.94, 0)) + off, turn=(14, a + 180, 0), round=0.005, stuff=(WARM if k == 3 else RED if k == 9 else BLUE) if k in (3, 5, 9) else WORN)
            screen(foot * 1.06 + Vector((0, 1.24, 0)), (0.58, 0.38), (-10, a + 180, 0), 20 + i, BLUE if i != 2 else WARM)
            limb(foot * 1.10 + Vector((0, 0.86, 0)), foot * 1.10 + Vector((0, 1.16, 0)), 0.030, sides=12, stuff=WORN)
            hose([foot * 1.12 + Vector((0, 1.16, 0)), foot * 1.30 + Vector((0, 0.96, 0)), foot * 1.27 + Vector((0.03, 0.60, 0)), foot * 1.22 + Vector((0.02, 0.32, 0))], 0.016, stuff=RUBBER)
        tube(0.040, 0.11, at=(-0.78, 1.03, -0.66), sides=24, round=0.008, stuff=OLIVE)
        bag((1.02, 0.395, 0.62), 0.56, 0.12, PACK, turn=70, seed=5)
        box((0.42, 0.26, 0.30), at=(-1.10, 0.43, 0.62), turn=(0, 24, 0), round=0.028, steps=3, stuff=OLIVE)
        box((0.43, 0.030, 0.31), at=(-1.10, 0.51, 0.62), turn=(0, 24, 0), round=0.008, stuff=DARK)
    with skin("mast"):
        # What it hears the station with, and where it gets its breath from.
        limb((0.94, 2.36, 1.28), (0.96, 3.25, 1.30), 0.022, 0.010, sides=12, stuff=WORN)
        for y in (2.75, 2.95, 3.12):
            limb((0.80, y, 1.29), (1.10, y, 1.29), 0.006, sides=8, stuff=WORN)
        ball((0.05, 0.05, 0.05), at=(0.96, 3.27, 1.30), sides=16, stuff=RED)
        dish = lathe([(0, 0), (0.12, 0.02), (0.24, 0.08), (0.33, 0.18), (0.335, 0.175), (0.24, 0.065), (0.12, 0.005), (0, -0.012)], at=(-0.78, 2.56, 1.20), turn=(-48, 24, 0), sides=40, round=0.002, stuff=STEEL)
        limb((-0.78, 2.38, 1.30), (-0.78, 2.57, 1.21), 0.030, sides=12, stuff=WORN)
        # They stand on a shelf that is bolted to the deck.
        box((1.24, 0.05, 0.50), at=(0.04, 0.46, 1.50), round=0.012, stuff=DARK)
        for x in (-0.42, 0.50):
            box((0.09, 0.42, 0.40), at=(x, 0.25, 1.46), round=0.012, stuff=DARK)
        vessel = tube(0.20, 1.06, at=(0.42, 1.02, 1.52), sides=36, round=0.06, steps=4, stuff=STEEL)
        for y in (0.70, 1.02, 1.34):
            ring(0.205, 0.022, at=(0.42, y, 1.52), flat=0.8, sides=40, stuff=DARK)
        tube(0.17, 1.00, at=(-0.36, 0.98, 1.52), sides=36, round=0.05, steps=4, stuff=OLIVE)
        band(0.172, 0.06, 0.010, at=(-0.36, 1.16, 1.52), stuff=BAND)
        pipe([(0.42, 1.54, 1.52), (0.42, 1.76, 1.52), (-0.36, 1.76, 1.52), (-0.36, 1.46, 1.52)], 0.030, bend=0.08, sides=16, stuff=WORN)
        valve((0.05, 1.84, 1.52), (0, 0, 0), radius=0.070)
