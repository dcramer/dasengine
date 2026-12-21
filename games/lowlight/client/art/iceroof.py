"""What closes the caves above and below: broken ice that hangs from the ceiling, plates that were pushed over each other on the
floor, and what has slid down along the walls. The caves themselves are in cave.py.

The roof hangs from Y 0 downwards, 3 m wide each way, and its neighbours grow into it. Plates on the floor stay so low that feet
do not sink into them."""

import random

from das_art import *
from das_works import shard

ICE = up_close(ice(color=(0.13, 0.31, 0.40), snow=0.30, seed=5), "ice")
FLOOR = up_close(ice(color=(0.12, 0.29, 0.38), rough=0.13, snow=0.50, seed=8), "ice")

wear_size(2.5)


def roof(name, seed, tips):
    rng = random.Random(seed)
    with asset(name, triangles=5200, bend=34):
        parts = [box((3.3, 0.20, 3.3), at=(0, 0.02, 0), round=0.0, steps=1)]
        for i in range(26):
            x, z = rng.uniform(-1.55, 1.55), rng.uniform(-1.55, 1.55)
            wide, down = rng.uniform(0.5, 1.25), rng.uniform(0.16, 0.50)
            parts.append(shard((x, -down * 0.28, z), (wide, down * 1.3, wide * rng.uniform(0.45, 0.9)),
                               (rng.uniform(-20, 20), rng.uniform(0, 360), rng.uniform(-20, 20)), seed * 40 + i, corners=11))
        for i in range(tips):
            # They hang in groups, where water found a way through.
            group = i % 4
            x, z = [(-0.9, 0.5), (0.7, -0.8), (0.3, 0.9), (-0.4, -1.0)][group]
            x, z = x + rng.gauss(0, 0.20), z + rng.gauss(0, 0.20)
            long = rng.uniform(0.25, 0.60) * (1.5 if i % 7 == 0 else 1.0)
            parts.append(limb((x, 0.0, z), (x + rng.uniform(-0.02, 0.02), -0.12 - long, z), 0.045 + long * 0.06, 0.004, sides=10))
        rough_up(merge(parts, soft=0.006, voxel=0.024, stuff=ICE), 0.012, 0.25, seed=seed)


roof("ice-roof-1", 3, 22)
roof("ice-roof-2", 17, 9)

with asset("ice-plates", triangles=3000, bend=30):
    rng = random.Random(31)
    parts = []
    for i in range(17):
        angle, far = i * 2.39996, 1.35 * math.sqrt((i + 0.5) / 17)
        wide = rng.uniform(0.6, 1.1)
        # Each lies on the edge of the next, so one side is up by a finger.
        parts.append(shard((math.cos(angle) * far, -0.030, math.sin(angle) * far), (wide, 0.115, wide * rng.uniform(0.6, 1.0)),
                           (rng.uniform(-2.2, 2.2), rng.uniform(0, 360), rng.uniform(-2.2, 2.2)), 900 + i, corners=12))
    rough_up(merge(parts, soft=0.004, voxel=0.018, stuff=FLOOR), 0.006, 0.20, seed=31)

with asset("ice-drift", triangles=3600, bend=32):
    rng = random.Random(47)
    parts = [ball((2.5, 0.42, 1.1), at=(0, -0.02, -0.12), sides=24)]
    for i in range(20):
        size = rng.uniform(0.12, 0.46)
        x, z = rng.uniform(-1.05, 1.05), -abs(rng.gauss(0.18, 0.22))
        parts.append(shard((x, size * 0.22, z), (size * 1.2, size * 0.8, size), [rng.uniform(-35, 35), rng.uniform(0, 360), rng.uniform(-35, 35)], 700 + i, corners=9))
    rough_up(merge(parts, soft=0.012, voxel=0.018, stuff=FLOOR), 0.012, 0.18, seed=47)
