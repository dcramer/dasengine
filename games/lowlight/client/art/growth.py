"""What the brood's nest spreads over floors and walls. The game lays these pieces around everything that the brood has grown.

Mats lie on the ground at Y 0. Climbers have their back at Z 0, like the walls, and stand far enough out to cover broken ice."""

import random

from mathutils import Quaternion

from das_art import *

FLESH = hide((0.125, 0.026, 0.028), under=(0.20, 0.052, 0.036), scale=0.060, wet=0.9, veins=1.0, spots=(0.085, 0.018, 0.026))
ROOT = chitin((0.050, 0.020, 0.024), edge=(0.26, 0.10, 0.07))
SACK = hide((0.60, 0.20, 0.040), under=(0.34, 0.06, 0.012), scale=0.040, wet=1.0, veins=1.0, glow=(0.90, 0.25, 0.05))

wear_size(1.8)


def crawl(rng, start, way, long, thick, steps=5, bend=0.35, lift=0.35):
    """A root that lies on the ground and winds."""
    points, at = [], Vector(start)
    turn = 0.0
    for i in range(steps + 1):
        part = i / steps
        points.append(Vector((at.x, thick * (lift * (1 - part)), at.z)))
        turn += rng.uniform(-bend, bend)
        way = Quaternion((0, 1, 0), turn * 0.6) @ Vector(way)
        at = at + way * (long / steps)
    return horn(points, thick, tip=thick * 0.10, sides=14)


def mat(name, seed, wide, count, triangles):
    """Roots that run outward and over each other, on a thin skin with holes in it."""
    rng = random.Random(seed)
    with asset(name, triangles=triangles, bend=60):
        lumps = []
        for i in range(11):
            angle, far = rng.uniform(0, math.tau), rng.uniform(0.0, 0.34) * wide
            size = rng.uniform(0.16, 0.34) * wide
            lumps.append(ball((size, rng.uniform(0.035, 0.07), size * rng.uniform(0.4, 0.9)), at=(math.cos(angle) * far, 0.0, math.sin(angle) * far), turn=(0, rng.uniform(0, 180), 0)))
        for i in range(count):
            angle = math.tau * i / count + rng.uniform(-0.35, 0.35)
            way = Vector((math.cos(angle), 0, math.sin(angle)))
            start = way * wide * rng.uniform(-0.22, 0.10)
            thick = rng.uniform(0.040, 0.095)
            lumps.append(crawl(rng, start, way, wide * rng.uniform(0.50, 0.80), thick, steps=7, bend=0.75, lift=0.55))
            for k in range(2):
                side = Quaternion((0, 1, 0), rng.choice((-1, 1)) * rng.uniform(0.5, 1.1)) @ way
                lumps.append(crawl(rng, way * wide * rng.uniform(0.12, 0.34), side, wide * rng.uniform(0.18, 0.36), thick * rng.uniform(0.35, 0.6), bend=0.8, lift=0.6))
        rough_up(merge(lumps, soft=0.012, voxel=0.013, stuff=FLESH), 0.014, 0.11, seed=seed)


mat("mat-1", 3, 2.3, 13, 3000)
mat("mat-2", 8, 2.0, 11, 2600)
mat("mat-3", 14, 1.5, 9, 1800)


def climb(name, seed, high, trunks, triangles):
    """Roots that wind up a wall and branch, with thin skins of flesh stretched between them."""
    rng = random.Random(seed)
    with asset(name, triangles=triangles, bend=60):
        webs, roots = [], []
        for i in range(trunks):
            x = (i + 0.5) / trunks * 2.0 - 1.0 + rng.uniform(-0.12, 0.12)
            top = high * rng.uniform(0.50, 1.0)
            thick = rng.uniform(0.045, 0.110)
            line = [Vector((x + rng.uniform(-0.35, 0.35), 0.0, -rng.uniform(0.7, 1.0))), Vector((x + rng.uniform(-0.1, 0.1), 0.05, -0.46))]
            for k in range(1, 9):
                x += rng.uniform(-0.17, 0.17)
                line.append(Vector((x, top * k / 8, -0.27 - 0.045 * math.sin(k * 2.2 + i))))
            roots.append(horn(line, thick, tip=thick * 0.10, sides=16))
            for k in range(2, 9):
                side = rng.choice((-1, 1))
                a, long = line[k], rng.uniform(0.6, 1.25)
                roots.append(horn([a, a + Vector((side * 0.16 * long, rng.uniform(0.02, 0.22), 0.0)), a + Vector((side * 0.34 * long, rng.uniform(0.08, 0.50), 0.05)),
                                   a + Vector((side * 0.46 * long, rng.uniform(0.20, 0.80), 0.10))], thick * rng.uniform(0.30, 0.50), tip=0.004, sides=12))
            for k in range(1, 5):
                a = line[k + 1]
                webs.append(ball((rng.uniform(0.45, 0.85) * (1.15 - k * 0.15), rng.uniform(0.5, 0.9), 0.10), at=(a.x + rng.uniform(-0.15, 0.15), a.y, -0.235), turn=(0, 0, rng.uniform(-40, 40))))
        for i in range(5):
            webs.append(ball((rng.uniform(0.5, 0.9), rng.uniform(0.10, 0.18), rng.uniform(0.7, 1.1)), at=(rng.uniform(-0.9, 0.9), 0.0, -0.42), turn=(0, rng.uniform(0, 90), 0)))
        rough_up(merge(webs + roots, soft=0.014, voxel=0.016, stuff=FLESH), 0.015, 0.12, seed=seed)


climb("climb-1", 21, 3.7, 7, 4200)
climb("climb-2", 34, 2.6, 6, 3200)

with asset("sacks", triangles=1900, bend=60):
    rng = random.Random(6)
    with skin("foot"):
        foot = [ball((0.95, 0.20, 0.80), at=(0, 0, 0))]
        for i in range(7):
            angle = math.tau * i / 7 + rng.uniform(-0.2, 0.2)
            foot.append(crawl(rng, Vector((math.cos(angle), 0, math.sin(angle))) * 0.25, Vector((math.cos(angle), 0, math.sin(angle))), rng.uniform(0.35, 0.6), 0.055, lift=1.0))
        rough_up(merge(foot, soft=0.018, voxel=0.013, stuff=ROOT), 0.014, 0.10, seed=1)
    with skin("sacks"):
        for i, (x, z, w) in enumerate(((0.0, 0.02, 0.34), (0.24, -0.10, 0.24), (-0.22, -0.12, 0.27), (0.12, 0.25, 0.22), (-0.17, 0.22, 0.19), (0.36, 0.14, 0.14), (-0.38, 0.06, 0.15))):
            rough_up(ball((w, w * 1.45, w), at=(x, w * 0.48, z), turn=(z * 60, 0, -x * 60), stuff=SACK), 0.009, 0.07, seed=i)
