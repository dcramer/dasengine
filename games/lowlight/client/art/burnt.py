"""What burns in the station: bags, a crate that has fallen in on itself, and a drum, all charred, with embers in the cracks."""

import random

from das_art import *
from das_gear import *

CHAR = stone(color=(0.020, 0.017, 0.015), rough=0.95, seed=2)
ASH = stone(color=(0.12, 0.11, 0.10), rough=1.0, seed=5)
SCORCHED = paint((0.075, 0.055, 0.040), rough=0.8, wear=0.8, dirt=0.9)
IRON_ = bare((0.13, 0.11, 0.10), rough=0.6, dirt=0.8)
EMBER = light((1.0, 0.16, 0.015), 2.2)

wear_size(0.7)
with asset("burnt", triangles=7000):
    rng = random.Random(4)
    lumps = [ball((0.42, 0.12, 0.38), at=(0, 0.02, 0))]
    for i in range(13):
        own = rng.uniform(0.09, 0.20)
        a, far = rng.uniform(0, math.tau), rng.uniform(0.0, 0.42)
        lumps.append(box((own * 1.7, own * 0.7, own * 1.2), at=(math.cos(a) * far, 0.05 + (0.45 - far) * 0.40, math.sin(a) * far), turn=(rng.uniform(-40, 40), rng.uniform(0, 180), rng.uniform(-40, 40)), round=0.02))
    rough_up(merge(lumps, soft=0.012, voxel=0.014, stuff=CHAR), 0.022, 0.09, seed=3, kind="ridges")
    with skin("more"):
        for i in range(9):
            a = i * 0.71 + rng.uniform(-0.2, 0.2)
            foot, tip = Vector((math.cos(a) * 0.50, 0.03, math.sin(a) * 0.50)), Vector((math.cos(a + 0.4) * 0.10, rng.uniform(0.20, 0.42), math.sin(a + 0.4) * 0.10))
            beam_ = limb(foot, tip, rng.uniform(0.022, 0.040), 0.016, sides=10, stuff=CHAR if i % 3 else SCORCHED)
            rough_up(beam_, 0.012, 0.06, seed=i, levels=2)
        can = lathe([(0, 0), (0.15, 0), (0.155, 0.02), (0.148, 0.16), (0.156, 0.18), (0.148, 0.20), (0.150, 0.40), (0.13, 0.41), (0.12, 0.38), (0, 0.38)], at=(-0.42, 0.14, 0.30), turn=(78, 40, 0), sides=36, round=0.004, stuff=IRON_)
        rough_up(can, 0.022, 0.14, seed=8, levels=1)
        for i in range(26):
            a, far, own = rng.uniform(0, math.tau), rng.uniform(0.40, 0.85), rng.uniform(0.012, 0.045)
            chip = ball((own, own * 0.5, own * 1.3), at=(math.cos(a) * far, own * 0.2, math.sin(a) * far), turn=(0, rng.uniform(0, 180), 0), sides=7, stuff=rng.choice((CHAR, ASH, CHAR)))
    with skin("embers"):
        for i in range(20):
            a, far, own = rng.uniform(0, math.tau), rng.uniform(0.05, 0.42), rng.uniform(0.018, 0.045)
            coal = ball((own * 1.3, own * 0.8, own), at=(math.cos(a) * far, 0.07 + (0.45 - far) * 0.36, math.sin(a) * far), turn=(rng.uniform(0, 60), rng.uniform(0, 180), 0), sides=8, stuff=EMBER if i % 2 else CHAR)
