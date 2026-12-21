"""The two caves in the ice: broken walls of it, blocks to hide behind, icicles, and crystals that shine.

Wall parts are 2 m wide and reach a little further, so that they grow into each other. Their back is at Z 0."""

import random

from das_art import *
from das_works import shard

ICE = up_close(ice(color=(0.13, 0.31, 0.40), snow=0.55), "ice")
DEEP = up_close(ice(color=(0.10, 0.30, 0.42), rough=0.10, snow=0.45, seed=3), "ice")
# For what shares its skin with light.
FOOT = ice(color=(0.13, 0.31, 0.40), snow=0.55)
CRYSTAL = light((0.05, 0.42, 0.85), 1.6)
SIDES = (-1, 1)

wear_size(2.5)


def slab(rng, x, low, high, wide, out):
    """One broken piece that stands against the wall, with a slanted top."""
    middle = (low + high) / 2
    turn = (rng.uniform(-9, 9), rng.uniform(-34, 34), rng.uniform(-14, 14))
    return shard((x, middle, 0.02), (wide * 1.1, (high - low) * 1.1, out * 2.3), turn, rng.randrange(10_000), corners=12)


def wall(name, seed, high, foot, triangles=4200):
    rng = random.Random(seed)
    with asset(name, triangles=triangles, bend=42):
        parts = [box((2.5, high, 0.16), at=(0, high / 2, -0.02), round=0.0, steps=1)]
        x = -1.15
        while x < 1.15:
            wide = rng.uniform(0.35, 0.75)
            low = 0.0
            while low < high:
                tall = rng.uniform(0.8, 2.2)
                # Thickest at the foot, where it has come down, and under the ceiling.
                out = rng.uniform(0.03, 0.27) + foot * max(0.0, 0.16 - low * 0.12)
                parts.append(slab(rng, x + wide / 2, low - 0.1, min(low + tall, high) + 0.1, wide * 1.25, out))
                low += tall
            x += wide
        for i in range(int(6 * foot)):
            size = rng.uniform(0.18, 0.46)
            parts.append(shard((rng.uniform(-1.1, 1.1), size * 0.2, -rng.uniform(0.16, 0.34)), (size, size * 0.8, size),
                               [rng.uniform(0, 90) for _ in range(3)], rng.randrange(10_000), corners=9))
        rough_up(merge(parts, soft=0.005, voxel=0.022, stuff=ICE), 0.012, 0.40, seed=seed, kind="ridges")


for number in range(1, 5):
    wall(f"ice-{number}", number * 11, 4.5, 1.0)
wall("ice-top", 71, 1.9, 0.0, triangles=2000)


def fits(thing, wide, high):
    """Whoever hides behind it, or walks into it, meets a box of this size."""
    low = [min(v.co[i] for v in thing.data.vertices) for i in range(3)]
    top = [max(v.co[i] for v in thing.data.vertices) for i in range(3)]
    for v in thing.data.vertices:
        v.co.x = ((v.co.x - low[0]) / (top[0] - low[0]) - 0.5) * wide * 1.12
        v.co.y = (v.co.y - low[1]) / (top[1] - low[1]) * high * 1.05 - 0.04
        v.co.z = ((v.co.z - low[2]) / (top[2] - low[2]) - 0.5) * wide * 1.12


def rubble(rng, seed, wide, count):
    """What broke off and lies around it."""
    parts = []
    for i in range(count):
        size, angle = wide * rng.uniform(0.07, 0.20), rng.uniform(0, math.tau)
        far = wide * rng.uniform(0.40, 0.50)
        parts.append(shard((math.cos(angle) * far, size * 0.28, math.sin(angle) * far), (size * 1.3, size * 0.7, size), [rng.uniform(-30, 30), rng.uniform(0, 360), rng.uniform(-30, 30)], seed * 50 + i, corners=8))
    return parts


def block(name, seed, wide, high, slabs, triangles):
    """Stands for a solid box of this size: plates of ice that were pushed up against each other until they broke."""
    rng = random.Random(seed)
    with asset(name, triangles=triangles, bend=30):
        # One large piece that carries the others.
        parts = [shard((0, high * 0.36, 0), (wide * 0.74, high * 0.80, wide * 0.68), (rng.uniform(-6, 6), rng.uniform(0, 90), rng.uniform(-6, 6)), seed, corners=12)]
        for i in range(slabs):
            angle = i * math.tau / slabs + rng.uniform(-0.35, 0.35)
            tall, broad, thick = high * rng.uniform(0.62, 1.10), wide * rng.uniform(0.42, 0.66), wide * rng.uniform(0.13, 0.26)
            far = wide * rng.uniform(0.18, 0.32)
            # Each leans on the middle, and none by the same angle.
            lean = rng.uniform(8, 34)
            turn = Matrix.Rotation(-angle + math.pi / 2, 4, "Y") @ Matrix.Rotation(math.radians(-lean), 4, "X") @ Matrix.Rotation(math.radians(rng.uniform(-24, 24)), 4, "Z")
            own = [math.degrees(v) for v in turn.to_euler()]
            parts.append(shard((math.cos(angle) * far, tall * 0.42, math.sin(angle) * far), (broad, tall, thick), own, seed * 20 + i, corners=10))
        parts += rubble(rng, seed, wide, 12)
        ice_ = merge(parts, soft=0.004, voxel=0.013 * max(wide, high) / 1.8, stuff=DEEP)
        fits(ice_, wide, high)
        # Broken faces have shallow bowls, and edges that have melted a little.
        rough_up(ice_, 0.012, 0.22, seed=seed)


def fall(name, seed, wide, high, triangles):
    """Water that ran down and froze: strands that grew into each other, thick where they begin and where they end."""
    rng = random.Random(seed)
    with asset(name, triangles=triangles, bend=34):
        parts = []
        for i in range(15):
            angle, far = i * 2.4, wide * 0.36 * math.sqrt((i + 0.5) / 15)
            points = []
            for k in range(9):
                part = k / 8
                out = far * (0.62 + 1.5 * (part - 0.5) ** 2) + rng.uniform(-0.03, 0.03)
                points.append((math.cos(angle + part * 0.4) * out, high * part, math.sin(angle + part * 0.4) * out))
            for a, b in zip(points, points[1:]):
                swell = [wide * (0.085 + 0.20 * (p[1] / high - 0.52) ** 2) * rng.uniform(0.88, 1.15) for p in (a, b)]
                parts.append(limb(a, b, swell[0], swell[1], sides=14))
        # Some never reached the floor.
        for i in range(9):
            angle, long = rng.uniform(0, math.tau), rng.uniform(0.6, 2.2)
            x, z = math.cos(angle) * wide * 0.40, math.sin(angle) * wide * 0.40
            parts.append(limb((x, high, z), (x * 0.94, high - long, z * 0.94), 0.075, 0.006, sides=10))
        parts += rubble(rng, seed, wide, 14)
        ice_ = merge(parts, soft=0.022, voxel=0.020, stuff=DEEP)
        fits(ice_, wide, high)
        rough_up(ice_, 0.014, 0.12, seed=seed, kind="ridges")


block("berg", 5, 1.8, 1.8, 6, 7000)
block("berg-2", 23, 1.8, 1.8, 7, 7000)
block("lump", 8, 1.2, 1.2, 5, 5000)
fall("column", 13, 1.25, 6.0, 9000)

with asset("icicles", triangles=1500, bend=50):
    rng = random.Random(4)
    parts = [box((2.3, 0.14, 0.40), at=(0, 0.0, -0.18), round=0.0, steps=1)]
    for i in range(17):
        long = rng.uniform(0.18, 0.55) * (1.7 if i % 5 == 0 else 1.0)
        x, z = rng.uniform(-1.05, 1.05), -rng.uniform(0.05, 0.34)
        parts.append(limb((x, 0.02, z), (x + rng.uniform(-0.02, 0.02), -long, z), 0.050 + long * 0.05, 0.004, sides=10))
    rough_up(merge(parts, soft=0.006, voxel=0.014, stuff=DEEP), 0.010, 0.10, seed=4)

with asset("crystals", triangles=1800, bend=20):
    rng = random.Random(9)
    foot = [box((1.3, 0.34, 0.60), at=(0, 0.10, -0.12), turn=(8, 0, 3), round=0.0, steps=1), box((0.8, 0.5, 0.4), at=(-0.2, 0.18, -0.10), turn=(4, 20, -6), round=0.0, steps=1)]
    with skin("foot"):
        rough_up(merge(foot, soft=0.02, voxel=0.030, stuff=FOOT), 0.030, 0.25, seed=2, kind="ridges")
    for i in range(11):
        long, thick = rng.uniform(0.35, 1.15), rng.uniform(0.035, 0.085)
        lean, side = rng.uniform(5, 38), rng.uniform(-34, 34)
        lathe([(thick, 0), (thick * 1.12, long * 0.72), (0.002, long)], at=(rng.uniform(-0.42, 0.42), 0.14, -0.10 - rng.uniform(0, 0.14)), turn=(-lean, 0, side),
              sides=6, round=0.004, steps=1, stuff=CRYSTAL)
